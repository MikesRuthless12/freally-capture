//! The recording sinks: the **owned `.frec` writer** (lossless, zero
//! dependencies) and the **labeled ffmpeg muxer** (wire codecs into
//! mp4/mkv/mov/webm, up to 6 AAC/Opus tracks, file splitting) — both behind
//! [`crate::recorder::RecordSink`], fed by the one pacing thread.
//!
//! ## How ffmpeg is fed
//!
//! Video goes down **stdin** as raw RGBA at the spec'd CFR rate — ffmpeg
//! derives timestamps from frame count, which is what makes pause/resume
//! gapless. Each audio track rides its own **localhost TCP socket** (raw
//! f32le): a listener binds on `127.0.0.1:0`, ffmpeg connects to it as an
//! input, and the listener accepts **exactly one** connection then closes —
//! nothing else can attach afterwards, and a lost race fails the recording
//! loudly rather than corrupting it silently. These sockets never leave the
//! machine; the privacy invariant (nothing outbound but the user's own
//! targets) stands.
//!
//! Every input gets its own writer thread with a bounded queue so a slow
//! encoder backpressures honestly (counted, surfaced) instead of
//! deadlocking the mux interleave.

use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::ffmpeg::Ffmpeg;
use crate::freally_video::{FrecSpec, FrecWriter, PixelFormat};
use crate::recorder::{RecordSink, RecordSpec};

/// The containers a recording can land in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Container {
    /// The owned lossless codec — the default; needs nothing fetched.
    Frec,
    Mkv,
    Mp4,
    Mov,
    Webm,
}

impl Container {
    pub fn extension(self) -> &'static str {
        match self {
            Container::Frec => "frec",
            Container::Mkv => "mkv",
            Container::Mp4 => "mp4",
            Container::Mov => "mov",
            Container::Webm => "webm",
        }
    }

    /// The ffmpeg muxer name (wire containers only).
    fn muxer(self) -> &'static str {
        match self {
            Container::Frec => unreachable!("frec never goes through ffmpeg"),
            Container::Mkv => "matroska",
            Container::Mp4 => "mp4",
            Container::Mov => "mov",
            Container::Webm => "webm",
        }
    }
}

/// Rate-control mode (mirrored in the UI).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RcMode {
    Cbr,
    Vbr,
    Cqp,
}

/// Encoder rate control, mapped per encoder family by [`video_args`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateControl {
    pub mode: RcMode,
    pub bitrate_kbps: u32,
    /// Constant-quality value for [`RcMode::Cqp`] (0–51 scale).
    pub cq: u8,
}

/// The quality/speed trade every encoder family maps onto its own knob
/// (x264 `-preset`, NVENC `p1–p7`, AMF `-quality`, …).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EncPreset {
    Quality,
    #[default]
    Balanced,
    Performance,
}

/// Global (pre-input) ffmpeg args an encoder needs — VAAPI brings up its
/// hardware device here. The device is left for ffmpeg to auto-select (bare
/// `vaapi=va`, no node path) so this matches exactly how the encoder was
/// smoke-verified (`crate::ffmpeg::smoke_test_encoder`); pinning a specific
/// `/dev/dri/renderD*` node here could point at a different GPU than the one
/// that verified, making a "confirmed" encoder fail at record time.
pub fn global_args(encoder_id: &str) -> Vec<String> {
    if encoder_id.ends_with("_vaapi") {
        vec![
            "-init_hw_device".into(),
            "vaapi=va".into(),
            "-filter_hw_device".into(),
            "va".into(),
        ]
    } else {
        Vec::new()
    }
}

/// The output-side video args for an encoder + rate control + quality/perf
/// preset + keyframe interval. Pure — every family's shape is unit-tested.
pub fn video_args(
    encoder_id: &str,
    rc: &RateControl,
    preset: EncPreset,
    keyint_frames: u32,
) -> Vec<String> {
    let mut args: Vec<String> = vec!["-c:v".into(), encoder_id.into()];
    let bitrate = format!("{}k", rc.bitrate_kbps.max(100));
    let maxrate = format!("{}k", rc.bitrate_kbps.max(100) * 2);
    let bufsize = format!("{}k", rc.bitrate_kbps.max(100) * 2);
    let cq = rc.cq.min(51).to_string();

    let software = matches!(
        encoder_id,
        "libx264" | "libx265" | "libaom-av1" | "libsvtav1"
    );
    match encoder_id {
        "libx264" | "libx265" => {
            let speed = match preset {
                EncPreset::Quality => "slow",
                EncPreset::Balanced => "veryfast",
                EncPreset::Performance => "ultrafast",
            };
            args.extend(["-preset".into(), speed.into()]);
            match rc.mode {
                RcMode::Cbr => args.extend([
                    "-b:v".into(),
                    bitrate.clone(),
                    "-minrate".into(),
                    bitrate.clone(),
                    "-maxrate".into(),
                    bitrate,
                    "-bufsize".into(),
                    bufsize,
                ]),
                RcMode::Vbr => args.extend([
                    "-b:v".into(),
                    bitrate,
                    "-maxrate".into(),
                    maxrate,
                    "-bufsize".into(),
                    bufsize,
                ]),
                RcMode::Cqp => args.extend(["-crf".into(), cq]),
            }
        }
        "libaom-av1" => {
            let cpu_used = match preset {
                EncPreset::Quality => "4",
                EncPreset::Balanced => "8",
                EncPreset::Performance => "10",
            };
            args.extend([
                "-usage".into(),
                "realtime".into(),
                "-cpu-used".into(),
                cpu_used.into(),
            ]);
            match rc.mode {
                RcMode::Cqp => args.extend(["-crf".into(), cq, "-b:v".into(), "0".into()]),
                _ => args.extend(["-b:v".into(), bitrate]),
            }
        }
        "libsvtav1" => {
            let speed = match preset {
                EncPreset::Quality => "6",
                EncPreset::Balanced => "10",
                EncPreset::Performance => "12",
            };
            args.extend(["-preset".into(), speed.into()]);
            match rc.mode {
                RcMode::Cqp => args.extend(["-crf".into(), cq]),
                _ => args.extend(["-b:v".into(), bitrate]),
            }
        }
        id if id.ends_with("_nvenc") => {
            let speed = match preset {
                EncPreset::Quality => "p7",
                EncPreset::Balanced => "p5",
                EncPreset::Performance => "p2",
            };
            args.extend(["-preset".into(), speed.into()]);
            match rc.mode {
                RcMode::Cbr => args.extend(["-rc".into(), "cbr".into(), "-b:v".into(), bitrate]),
                RcMode::Vbr => args.extend([
                    "-rc".into(),
                    "vbr".into(),
                    "-b:v".into(),
                    bitrate,
                    "-maxrate".into(),
                    maxrate,
                ]),
                RcMode::Cqp => args.extend(["-rc".into(), "constqp".into(), "-qp".into(), cq]),
            }
        }
        id if id.ends_with("_qsv") => {
            let speed = match preset {
                EncPreset::Quality => "veryslow",
                EncPreset::Balanced => "medium",
                EncPreset::Performance => "veryfast",
            };
            args.extend(["-preset".into(), speed.into()]);
            match rc.mode {
                RcMode::Cbr => {
                    args.extend(["-b:v".into(), bitrate.clone(), "-maxrate".into(), bitrate])
                }
                RcMode::Vbr => args.extend(["-b:v".into(), bitrate, "-maxrate".into(), maxrate]),
                RcMode::Cqp => args.extend(["-global_quality".into(), cq]),
            }
        }
        id if id.ends_with("_amf") => {
            let quality = match preset {
                EncPreset::Quality => "quality",
                EncPreset::Balanced => "balanced",
                EncPreset::Performance => "speed",
            };
            args.extend(["-quality".into(), quality.into()]);
            match rc.mode {
                RcMode::Cbr => args.extend(["-rc".into(), "cbr".into(), "-b:v".into(), bitrate]),
                RcMode::Vbr => args.extend([
                    "-rc".into(),
                    "vbr_peak".into(),
                    "-b:v".into(),
                    bitrate,
                    "-maxrate".into(),
                    maxrate,
                ]),
                RcMode::Cqp => args.extend([
                    "-rc".into(),
                    "cqp".into(),
                    "-qp_i".into(),
                    cq.clone(),
                    "-qp_p".into(),
                    cq,
                ]),
            }
        }
        id if id.ends_with("_videotoolbox") => match rc.mode {
            RcMode::Cqp => {
                // VT quality runs 1–100 (higher = better); map the 0–51
                // CQP scale (lower = better) onto it.
                let quality = (100u32.saturating_sub(2 * rc.cq.min(51) as u32)).max(1);
                args.extend(["-q:v".into(), quality.to_string()]);
            }
            _ => args.extend(["-b:v".into(), bitrate]),
        },
        id if id.ends_with("_vaapi") => match rc.mode {
            RcMode::Cbr => args.extend(["-rc_mode".into(), "CBR".into(), "-b:v".into(), bitrate]),
            RcMode::Vbr => args.extend([
                "-rc_mode".into(),
                "VBR".into(),
                "-b:v".into(),
                bitrate,
                "-maxrate".into(),
                maxrate,
            ]),
            RcMode::Cqp => args.extend(["-rc_mode".into(), "CQP".into(), "-qp".into(), cq]),
        },
        _ => args.extend(["-b:v".into(), bitrate]),
    }

    args.extend(["-g".into(), keyint_frames.max(1).to_string()]);
    if software {
        // rgba input would negotiate yuv444 on x264 — players choke; pin
        // the universally-safe format. Hardware wrappers negotiate nv12
        // themselves.
        args.extend(["-pix_fmt".into(), "yuv420p".into()]);
    }
    // VAAPI's upload chain rides `color_and_scale_args` (one -vf per encode).
    args
}

/// The `-vf` chain + color metadata every wire encode gets (TASK-609):
/// the RGB→YUV conversion pinned to **Rec.709** (swscale silently defaults
/// to BT.601, which shifts HD colors), an optional output **downscale**
/// (record/stream at a different resolution than the canvas), and VAAPI's
/// nv12 upload. Dimensions floor to even (yuv420 needs it). HDR is out of
/// scope honestly: the canvas is 8-bit SDR — these tags say exactly that.
pub fn color_and_scale_args(encoder_id: &str, scale: Option<(u32, u32)>) -> Vec<String> {
    let mut chain: Vec<String> = Vec::new();
    match scale {
        Some((width, height)) => chain.push(format!(
            "scale={}:{}:flags=bicubic:out_color_matrix=bt709",
            (width.max(2) / 2) * 2,
            (height.max(2) / 2) * 2
        )),
        None => chain.push("scale=out_color_matrix=bt709".to_string()),
    }
    if encoder_id.ends_with("_vaapi") {
        chain.push("format=nv12".into());
        chain.push("hwupload".into());
    }
    vec![
        "-vf".into(),
        chain.join(","),
        "-color_primaries".into(),
        "bt709".into(),
        "-color_trc".into(),
        "bt709".into(),
        "-colorspace".into(),
        "bt709".into(),
        "-color_range".into(),
        "tv".into(),
    ]
}

/// The audio-encoder args for a container (`aac` everywhere it is legal;
/// webm requires Opus).
pub fn audio_args(container: Container, bitrate_kbps: u32) -> Vec<String> {
    let bitrate = format!("{}k", bitrate_kbps.clamp(32, 512));
    match container {
        Container::Frec => unreachable!("frec never goes through ffmpeg"),
        Container::Webm => vec!["-c:a".into(), "libopus".into(), "-b:a".into(), bitrate],
        _ => vec!["-c:a".into(), "aac".into(), "-b:a".into(), bitrate],
    }
}

// ---------------------------------------------------------------------------
// The owned `.frec` sink
// ---------------------------------------------------------------------------

/// Lossless recording through the owned codec — video + PCM tracks, with
/// frame-boundary file splitting (each part is a standalone playable file).
pub struct FrecSink {
    spec: RecordSpec,
    writer: Option<FrecWriter>,
    /// Split threshold in frames (`None` = never split).
    split_frames: Option<u64>,
    /// Frames written into the current part.
    part_frames: u64,
    /// Frames written into all finished parts (rebases audio positions).
    frames_before_part: u64,
    base_path: PathBuf,
    part: u32,
    finished: Vec<PathBuf>,
    /// CAP-N42: the frames carry real transparency (header flags bit).
    alpha: bool,
}

impl FrecSink {
    pub fn create(
        spec: RecordSpec,
        path: PathBuf,
        split_minutes: Option<u32>,
    ) -> Result<Self, String> {
        Self::create_with_options(spec, path, split_minutes, false, false)
    }

    /// CAP-N42/N43: create with the full option set — `alpha` flags the
    /// frames as carrying real transparency; `event_splits` says the session
    /// may cut on demand (scene switch / marker / rundown step), so files
    /// are named in part mode from the first one.
    pub fn create_with_options(
        spec: RecordSpec,
        path: PathBuf,
        split_minutes: Option<u32>,
        alpha: bool,
        event_splits: bool,
    ) -> Result<Self, String> {
        let split_frames =
            split_minutes.map(|minutes| minutes.max(1) as u64 * 60 * spec.fps as u64);
        let parts = split_frames.is_some() || event_splits;
        let first = part_path(&path, parts, 1);
        let writer =
            FrecWriter::create(&first, frec_spec(&spec, alpha)).map_err(|err| err.to_string())?;
        Ok(FrecSink {
            spec,
            writer: Some(writer),
            split_frames,
            part_frames: 0,
            frames_before_part: 0,
            base_path: path,
            part: 1,
            finished: vec![first],
            alpha,
        })
    }

    fn rotate(&mut self) -> Result<(), String> {
        if let Some(writer) = self.writer.take() {
            writer.finish().map_err(|err| err.to_string())?;
        }
        self.frames_before_part += self.part_frames;
        self.part_frames = 0;
        self.part += 1;
        let next = part_path(&self.base_path, true, self.part);
        self.writer = Some(
            FrecWriter::create(&next, frec_spec(&self.spec, self.alpha))
                .map_err(|err| err.to_string())?,
        );
        self.finished.push(next);
        Ok(())
    }

    /// The current part's audio origin, in samples (exact for the rates the
    /// app records: 48000 divides by 24/25/30/60 fps evenly enough — the
    /// division is per whole frames, not per second).
    fn audio_base(&self) -> u64 {
        self.frames_before_part * 48_000 / self.spec.fps.max(1) as u64
    }
}

fn frec_spec(spec: &RecordSpec, alpha: bool) -> FrecSpec {
    FrecSpec {
        width: spec.width,
        height: spec.height,
        fps_num: spec.fps,
        fps_den: 1,
        pixel_format: PixelFormat::Rgba8,
        audio_tracks: spec.tracks.len() as u8,
        sample_rate: 48_000,
        alpha,
    }
}

/// `base` → a sibling `{stem} part{suffix}.{ext}` — the one split-part naming
/// scheme, shared by the owned `.frec` writer (a formatted number) and the
/// ffmpeg segment muxer (a literal `%03d` template) so the two can never drift.
fn part_sibling(base: &Path, suffix: &str, default_ext: &str) -> PathBuf {
    let stem = base
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("recording");
    let ext = base
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or(default_ext);
    base.with_file_name(format!("{stem} part{suffix}.{ext}"))
}

/// `name.ext` → `name part001.ext` when splitting, `name.ext` otherwise.
fn part_path(base: &Path, splitting: bool, part: u32) -> PathBuf {
    if !splitting {
        return base.to_path_buf();
    }
    part_sibling(base, &format!("{part:03}"), "frec")
}

impl RecordSink for FrecSink {
    fn write_video(&mut self, pixels: &Arc<Vec<u8>>) -> Result<(), String> {
        if let Some(split) = self.split_frames {
            if self.part_frames >= split {
                self.rotate()?;
            }
        }
        let writer = self.writer.as_mut().expect("writer while recording");
        writer.write_frame(pixels).map_err(|err| err.to_string())?;
        self.part_frames += 1;
        Ok(())
    }

    fn write_audio(&mut self, slot: usize, sample_pos: u64, samples: &[f32]) -> Result<(), String> {
        let base = self.audio_base();
        // Blocks from before this part's first frame (rotation race) rebase
        // to 0 — a one-block nudge at worst, inaudible and lossless.
        let part_pos = sample_pos.saturating_sub(base);
        let writer = self.writer.as_mut().expect("writer while recording");
        writer
            .write_audio(slot as u8, part_pos, samples)
            .map_err(|err| err.to_string())
    }

    /// CAP-N43: cut to a new part now. A minimum part length of one second
    /// guards against event storms (a rundown step that also switches the
    /// scene, a mashed marker key) producing confetti files — the second
    /// request inside the window is simply already satisfied.
    fn split_now(&mut self) -> Result<(), String> {
        if self.part_frames < u64::from(self.spec.fps.max(1)) {
            return Ok(());
        }
        self.rotate()
    }

    fn finish(mut self: Box<Self>) -> Result<Vec<PathBuf>, String> {
        if let Some(writer) = self.writer.take() {
            writer.finish().map_err(|err| err.to_string())?;
        }
        Ok(self.finished)
    }
}

// ---------------------------------------------------------------------------
// The labeled ffmpeg sink
// ---------------------------------------------------------------------------

/// What the ffmpeg sink writes and how (built by the app from settings).
#[derive(Debug, Clone)]
pub struct WirePlan {
    pub container: Container,
    pub encoder_id: String,
    pub rate_control: RateControl,
    pub preset: EncPreset,
    pub keyframe_sec: f32,
    pub audio_bitrate_kbps: u32,
    /// Split into playable segments every N minutes (`None` = one file).
    pub split_minutes: Option<u32>,
    /// Encode at this size instead of the canvas size (TASK-609 downscale).
    pub scale: Option<(u32, u32)>,
    /// The output path (used as a `part%03d` template when splitting).
    pub path: PathBuf,
}

struct AudioLane {
    tx: Option<mpsc::SyncSender<Vec<f32>>>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// The next stereo-frame position this lane expects. A gap (an upstream
    /// block dropped on the engine→pacer hop) is silence-padded to it, so the
    /// stream ffmpeg receives stays positionally exact and A/V never drifts.
    next_pos: u64,
}

/// Wire-codec recording through the on-demand ffmpeg component: one child
/// process, video over stdin, one localhost socket per audio track.
///
/// **Backpressure, never silent drops:** both feeds use *blocking* bounded
/// sends (like [`FrecSink`], which blocks on disk I/O). If ffmpeg falls
/// behind, the writes block and the recorder's pacing thread slows with it —
/// so the frames/samples ffmpeg receives always match what the recorder
/// counted, and neither stream can silently shorten against the other. A dead
/// child surfaces as a `Disconnected` send error, not a lost frame.
pub struct FfmpegSink {
    child: Child,
    video_tx: Option<mpsc::SyncSender<Arc<Vec<u8>>>>,
    video_thread: Option<std::thread::JoinHandle<()>>,
    lanes: Vec<AudioLane>,
    stderr_thread: Option<std::thread::JoinHandle<Vec<u8>>>,
    /// Set on finish/drop so a lane still waiting for ffmpeg to connect
    /// (`accept()`) stops waiting instead of hanging finalize forever.
    connect_cancel: Arc<AtomicBool>,
    paths: Vec<PathBuf>,
    split: bool,
}

impl FfmpegSink {
    pub fn spawn(ffmpeg: &Ffmpeg, spec: &RecordSpec, plan: &WirePlan) -> Result<Self, String> {
        if plan.container == Container::Frec {
            return Err("the frec container uses the owned writer, not ffmpeg".to_string());
        }
        // One listener per audio track, bound before ffmpeg starts.
        let mut listeners = Vec::new();
        for _ in &spec.tracks {
            let listener = TcpListener::bind("127.0.0.1:0")
                .map_err(|err| format!("could not bind a loopback audio socket: {err}"))?;
            listeners.push(listener);
        }

        let keyint = (plan.keyframe_sec.max(0.25) * spec.fps as f32).round() as u32;
        let mut cmd = crate::ffmpeg::command(ffmpeg);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        cmd.args(["-hide_banner", "-v", "error", "-y"]);
        cmd.args(global_args(&plan.encoder_id));
        // Input 0: raw RGBA video on stdin, CFR at the spec'd rate.
        cmd.args([
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &format!("{}x{}", spec.width, spec.height),
            "-r",
            &spec.fps.to_string(),
            "-i",
            "pipe:0",
        ]);
        // Inputs 1..=n: one f32le stereo stream per track over loopback.
        for listener in &listeners {
            let port = listener.local_addr().map_err(|err| err.to_string())?.port();
            cmd.args([
                "-f",
                "f32le",
                "-ar",
                "48000",
                "-ac",
                "2",
                "-i",
                &format!("tcp://127.0.0.1:{port}"),
            ]);
        }
        cmd.args(["-map", "0:v"]);
        for index in 1..=listeners.len() {
            cmd.args(["-map", &format!("{index}:a")]);
        }
        cmd.args(video_args(
            &plan.encoder_id,
            &plan.rate_control,
            plan.preset,
            keyint,
        ));
        cmd.args(color_and_scale_args(&plan.encoder_id, plan.scale));
        if !spec.tracks.is_empty() {
            cmd.args(audio_args(plan.container, plan.audio_bitrate_kbps));
        }

        let split = plan.split_minutes.is_some();
        let out_path = if split {
            segment_template(&plan.path)
        } else {
            plan.path.clone()
        };
        if let Some(minutes) = plan.split_minutes {
            cmd.args([
                "-f",
                "segment",
                "-segment_time",
                &(minutes.max(1) * 60).to_string(),
                "-reset_timestamps",
                "1",
                "-segment_format",
                plan.container.muxer(),
            ]);
            if matches!(plan.container, Container::Mp4 | Container::Mov) {
                cmd.args([
                    "-segment_format_options",
                    "movflags=+frag_keyframe+empty_moov",
                ]);
            }
        } else {
            cmd.args(["-f", plan.container.muxer()]);
            if matches!(plan.container, Container::Mp4 | Container::Mov) {
                // CAP-M11: fragmented writing — the moov up front and an
                // index flush per fragment (each keyframe), so a crash or
                // power cut leaves a playable file instead of a moov-less
                // brick (`+faststart` wrote the index only at finalize).
                // `repair_recording` (or Remux) yields a classic faststart
                // file when an editor insists on one.
                cmd.args(["-movflags", "+frag_keyframe+empty_moov"]);
            }
        }
        cmd.arg(&out_path);

        let mut child =
            ChildGuard(Some(cmd.spawn().map_err(|err| {
                format!("could not start the ffmpeg component: {err}")
            })?));
        let stdin = child.child().stdin.take().expect("stdin piped");
        let stderr = child.child().stderr.take().expect("stderr piped");
        let stderr_thread = std::thread::Builder::new()
            .name("fcap-rec-ffmpeg-err".into())
            .spawn(move || read_tail(stderr, STDERR_TAIL))
            .map_err(|err| err.to_string())?;

        let connect_cancel = Arc::new(AtomicBool::new(false));
        let (video_tx, video_thread) = spawn_video_writer(stdin)?;

        let mut lanes = Vec::new();
        for listener in listeners {
            lanes.push(spawn_audio_writer(listener, Arc::clone(&connect_cancel))?);
        }

        Ok(FfmpegSink {
            child: child.keep(),
            video_tx: Some(video_tx),
            video_thread: Some(video_thread),
            lanes,
            stderr_thread: Some(stderr_thread),
            connect_cancel,
            paths: vec![out_path],
            split,
        })
    }

    /// CAP-N42: spawn the **alpha-preserving** export sink — RGBA in, an NLE
    /// master out (`.mov`): ProRes 4444 (`yuva444p10le`) or QTRLE (`argb`),
    /// with PCM audio (a master carries lossless audio, not AAC). Codecs run
    /// through the same labeled, on-demand ffmpeg component; nothing is
    /// bundled. No splitting, no scaling — this is a faithful transcode.
    pub fn spawn_alpha(
        ffmpeg: &Ffmpeg,
        spec: &RecordSpec,
        codec: AlphaCodec,
        path: &Path,
    ) -> Result<Self, String> {
        let mut listeners = Vec::new();
        for _ in &spec.tracks {
            let listener = TcpListener::bind("127.0.0.1:0")
                .map_err(|err| format!("could not bind a loopback audio socket: {err}"))?;
            listeners.push(listener);
        }

        let mut cmd = crate::ffmpeg::command(ffmpeg);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        cmd.args(["-hide_banner", "-v", "error", "-y"]);
        cmd.args([
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &format!("{}x{}", spec.width, spec.height),
            "-r",
            &spec.fps.to_string(),
            "-i",
            "pipe:0",
        ]);
        for listener in &listeners {
            let port = listener.local_addr().map_err(|err| err.to_string())?.port();
            cmd.args([
                "-f",
                "f32le",
                "-ar",
                "48000",
                "-ac",
                "2",
                "-i",
                &format!("tcp://127.0.0.1:{port}"),
            ]);
        }
        cmd.args(["-map", "0:v"]);
        for index in 1..=listeners.len() {
            cmd.args(["-map", &format!("{index}:a")]);
        }
        match codec {
            AlphaCodec::Prores4444 => {
                cmd.args([
                    "-c:v",
                    "prores_ks",
                    "-profile:v",
                    "4444",
                    "-pix_fmt",
                    "yuva444p10le",
                ]);
            }
            AlphaCodec::Qtrle => {
                cmd.args(["-c:v", "qtrle", "-pix_fmt", "argb"]);
            }
        }
        if !spec.tracks.is_empty() {
            cmd.args(["-c:a", "pcm_s16le"]);
        }
        cmd.args(["-f", "mov"]);
        cmd.arg(path);

        let mut child =
            ChildGuard(Some(cmd.spawn().map_err(|err| {
                format!("could not start the ffmpeg component: {err}")
            })?));
        let stdin = child.child().stdin.take().expect("stdin piped");
        let stderr = child.child().stderr.take().expect("stderr piped");
        let stderr_thread = std::thread::Builder::new()
            .name("fcap-alpha-ffmpeg-err".into())
            .spawn(move || read_tail(stderr, STDERR_TAIL))
            .map_err(|err| err.to_string())?;

        let connect_cancel = Arc::new(AtomicBool::new(false));
        let (video_tx, video_thread) = spawn_video_writer(stdin)?;
        let mut lanes = Vec::new();
        for listener in listeners {
            lanes.push(spawn_audio_writer(listener, Arc::clone(&connect_cancel))?);
        }

        Ok(FfmpegSink {
            child: child.keep(),
            video_tx: Some(video_tx),
            video_thread: Some(video_thread),
            lanes,
            stderr_thread: Some(stderr_thread),
            connect_cancel,
            paths: vec![path.to_path_buf()],
            split: false,
        })
    }
}

/// CAP-N42: the alpha-preserving export codecs — both classic, both `.mov`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaCodec {
    /// ProRes 4444 (10-bit + alpha) — the NLE-standard master.
    Prores4444,
    /// QuickTime Animation (RLE, lossless + alpha) — the maximal-compat one.
    Qtrle,
}

/// What a live stream pushes and how: one H.264 encode published to one or
/// more URLs. One audio lane — the program mix. The container/protocol
/// follows each URL's scheme: `rtmp(s)://` = FLV+AAC, `srt://` =
/// MPEG-TS+AAC, `http(s)://` = the WHIP muxer (WebRTC, H.264+**Opus**).
/// One URL is a plain publish; several share this single encode through
/// ffmpeg's `tee` muxer (Phase 6 multistream — WHIP never shares: its audio
/// codec differs). The URLs embed the stream keys, so this struct redacts
/// them from `Debug` (never logged).
#[derive(Clone)]
pub struct RtmpPlan {
    pub encoder_id: String,
    pub rate_control: RateControl,
    pub preset: EncPreset,
    pub keyframe_sec: f32,
    pub audio_bitrate_kbps: u32,
    /// The full publish URLs, keys included.
    /// One = plain publish; several = one shared encode fanned out via `tee`.
    pub urls: Vec<String>,
    /// Publish at this size instead of the canvas size (TASK-609 downscale).
    pub scale: Option<(u32, u32)>,
    /// The WHIP bearer token (SECRET). It rides ffmpeg's `-authorization`
    /// option (the WebRTC `Authorization` header) and stays out of the
    /// publish URL, out of every log, and out of any error string (Debug is
    /// redacted; the stderr scrubber masks it). The one place it is visible
    /// is the ffmpeg child's argv — same-user-readable, the *same* exposure
    /// as the on-disk key and the RTMP/SRT keys that ride the publish URL;
    /// this is a single-user local app, so a same-user process reading argv
    /// already has the settings file. Only meaningful for one `http(s)://`
    /// URL.
    pub auth_bearer: Option<String>,
}

impl std::fmt::Debug for RtmpPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RtmpPlan")
            .field("encoder_id", &self.encoder_id)
            .field("rate_control", &self.rate_control)
            .field("preset", &self.preset)
            .field("keyframe_sec", &self.keyframe_sec)
            .field("audio_bitrate_kbps", &self.audio_bitrate_kbps)
            .field(
                "urls",
                &format!("[{} redacted publish urls]", self.urls.len()),
            )
            .field(
                "auth_bearer",
                &self.auth_bearer.as_ref().map(|_| "[redacted]"),
            )
            .finish()
    }
}

/// Live telemetry a running RTMP sink reports back (Phase 6 multistream):
/// per-slave tee failures and the muxer's bytes-out counter. The stream
/// engine polls these; the channels outlive any single (re)spawn.
#[derive(Clone, Default)]
pub struct RtmpMonitor {
    /// Tee slave indexes (the order of [`RtmpPlan::urls`]) ffmpeg reported
    /// failed while the process kept publishing the rest (`onfail=ignore`).
    pub slave_failures: Arc<Mutex<Vec<usize>>>,
    /// Total bytes the muxer wrote (from `-progress`). Stays 0 when the
    /// muxer can't tell (tee reports no aggregate size) — the caller falls
    /// back to the configured bitrate, honestly.
    pub bytes_out: Arc<AtomicU64>,
}

/// Whether a stream plan's publish targets may be published to: the checks
/// `spawn_rtmp` makes before anything starts.
pub(crate) fn check_publish(plan: &RtmpPlan) -> Result<(), String> {
    if plan.urls.is_empty() {
        return Err("a stream needs at least one publish URL".to_string());
    }
    // The WHIP bearer token rides an HTTP header: a line break in it wrote
    // headers of its own into the request, and over plain http:// it went
    // out readable to anyone on the path. Without a token, plain http://
    // stays allowed: a LAN media server with no auth is a real setup, and
    // there is nothing to give away (Gemini's review, S-30).
    if let Some(token) = plan.auth_bearer.as_deref().filter(|t| !t.is_empty()) {
        if token.chars().any(char::is_control) {
            return Err(
                "the WHIP bearer token holds a line break or another control character".to_string(),
            );
        }
        if plan
            .urls
            .iter()
            .any(|u| u.starts_with("http://") && !is_loopback_host(u))
        {
            return Err(
                "a WHIP bearer token is sent only over https:// (or to this machine)".to_string(),
            );
        }
    }
    for url in &plan.urls {
        // `tcp://` is CAP-N49's rehearsal lane and stays loopback-only:
        // a dry run must not be able to point raw TCP at the internet. The
        // whole authority is checked, not a prefix: ffmpeg reads
        // `127.0.0.1:1234@` as login details, so `tcp://127.0.0.1:1234@
        // elsewhere:9000` reached `elsewhere` (Gemini's review, S-30).
        if url.starts_with("tcp://") && !is_loopback_tcp(url) {
            return Err("a tcp:// rehearsal sink must be 127.0.0.1".to_string());
        }
        if !(url.starts_with("rtmp://")
            || url.starts_with("rtmps://")
            || url.starts_with("srt://")
            || url.starts_with("tcp://")
            || url.starts_with("http://")
            || url.starts_with("https://"))
        {
            return Err(
                "the publish URL must be rtmp(s)://, srt://, or http(s):// (WHIP)".to_string(),
            );
        }
        if plan.urls.len() > 1 {
            if url_format(url) == "whip" {
                return Err("a WHIP target cannot share an encode".to_string());
            }
            if !tee_safe(url) {
                return Err("this publish URL cannot share an encode — give it its own".to_string());
            }
        }
    }
    Ok(())
}

/// A URL's authority: everything between `://` and the path, query or
/// fragment (login details and port included).
fn authority(url: &str) -> &str {
    let rest = url.split_once("://").map_or("", |(_, rest)| rest);
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    &rest[..end]
}

/// `tcp://127.0.0.1:<port>` exactly: no login details, a numeric port.
fn is_loopback_tcp(url: &str) -> bool {
    url.starts_with("tcp://")
        && authority(url)
            .strip_prefix("127.0.0.1:")
            .is_some_and(|port| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether a URL's host is this machine (127.0.0.1, localhost or ::1). A
/// URL with login details never counts: `localhost@elsewhere` is elsewhere.
fn is_loopback_host(url: &str) -> bool {
    let auth = authority(url);
    if auth.contains('@') {
        return false;
    }
    let host = match auth.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => auth.split(':').next().unwrap_or(""),
    };
    host == "127.0.0.1" || host == "::1" || host.eq_ignore_ascii_case("localhost")
}

/// Whether a publish URL can ride inside a tee output spec without any
/// escaping ambiguity. Tee splits slaves on `|`, reads `[options]` prefixes,
/// and honors backslash/quote escapes — rather than escape, a URL using any
/// of those characters simply gets its own ffmpeg process.
pub fn tee_safe(url: &str) -> bool {
    !url.contains(['|', '[', ']', '\'', '\\'])
}

/// The output format a publish URL's scheme implies. `tcp://` is the
/// CAP-N49 rehearsal lane — MPEG-TS to the app's own loopback sink (the
/// same payload format SRT carries), so a dry run exercises the real
/// encoder + mux + socket path with zero bytes leaving the machine.
fn url_format(url: &str) -> &'static str {
    if url.starts_with("srt://") || url.starts_with("tcp://") {
        "mpegts"
    } else if url.starts_with("http://") || url.starts_with("https://") {
        "whip"
    } else {
        "flv"
    }
}

/// The `tee` muxer output spec: each slave publishes its scheme's container
/// (FLV for RTMP, MPEG-TS for SRT), keeps publishing when a sibling fails
/// (`onfail=ignore` — the engine splits the failed one out to its own
/// reconnecting session), and FLV slaves skip the duration/filesize header
/// fields a live ingest can't know.
fn tee_output(urls: &[String]) -> String {
    urls.iter()
        .map(|url| match url_format(url) {
            "flv" => format!("[f=flv:flvflags=no_duration_filesize:onfail=ignore]{url}"),
            format => format!("[f={format}:onfail=ignore]{url}"),
        })
        .collect::<Vec<_>>()
        .join("|")
}

/// The rolling replay ring's encoder plan (Phase 6): the same rawvideo +
/// one-audio-lane plumbing as a stream, muxed into small **MPEG-TS
/// segments** in `dir` — TS because it cuts cleanly mid-stream, so the
/// in-progress segment can ride a save. The stream crate's ring logic
/// prunes old segments; Save concat-copies the tail without re-encoding.
#[derive(Debug, Clone)]
pub struct ReplayPlan {
    pub encoder_id: String,
    pub rate_control: RateControl,
    pub preset: EncPreset,
    pub audio_bitrate_kbps: u32,
    /// Segment granularity — also the keyframe cadence, so every segment
    /// starts decodable.
    pub segment_sec: u32,
    /// The ring directory (transient; the app owns its lifetime).
    pub dir: PathBuf,
    /// First segment number for this (re)spawn — continues the ring's
    /// numbering across an encoder respawn instead of colliding at 0.
    pub start_number: u64,
}

/// The replay ring's segment filename prefix/extension — shared with the
/// ring logic in `fcap-stream` so the two can never drift.
pub const REPLAY_SEGMENT_PREFIX: &str = "replay-";
pub const REPLAY_SEGMENT_EXT: &str = "ts";

impl FfmpegSink {
    /// Spawn the replay ring's encoder: segments land in `plan.dir` as
    /// `replay-%09d.ts`, one keyframe per segment boundary. The sink itself
    /// never deletes or returns files — the ring owner does.
    pub fn spawn_replay(
        ffmpeg: &Ffmpeg,
        spec: &RecordSpec,
        plan: &ReplayPlan,
    ) -> Result<Self, String> {
        if spec.tracks.len() != 1 {
            return Err("the replay buffer carries exactly one audio track".to_string());
        }
        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|err| format!("could not bind a loopback audio socket: {err}"))?;
        let port = listener.local_addr().map_err(|err| err.to_string())?.port();

        let keyint = plan.segment_sec.max(1) * spec.fps.max(1);
        let mut cmd = crate::ffmpeg::command(ffmpeg);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        cmd.args(["-hide_banner", "-v", "error", "-y"]);
        cmd.args(global_args(&plan.encoder_id));
        cmd.args([
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &format!("{}x{}", spec.width, spec.height),
            "-r",
            &spec.fps.to_string(),
            "-i",
            "pipe:0",
        ]);
        cmd.args([
            "-f",
            "f32le",
            "-ar",
            "48000",
            "-ac",
            "2",
            "-i",
            &format!("tcp://127.0.0.1:{port}"),
        ]);
        cmd.args(["-map", "0:v", "-map", "1:a"]);
        cmd.args(video_args(
            &plan.encoder_id,
            &plan.rate_control,
            plan.preset,
            keyint,
        ));
        cmd.args(color_and_scale_args(&plan.encoder_id, None));
        cmd.args(audio_args(Container::Mp4, plan.audio_bitrate_kbps)); // AAC in TS
        cmd.args([
            "-f",
            "segment",
            "-segment_time",
            &plan.segment_sec.max(1).to_string(),
            "-reset_timestamps",
            "1",
            "-segment_format",
            "mpegts",
            "-segment_start_number",
            &plan.start_number.to_string(),
        ]);
        cmd.arg(
            plan.dir
                .join(format!("{REPLAY_SEGMENT_PREFIX}%09d.{REPLAY_SEGMENT_EXT}")),
        );

        let mut child =
            ChildGuard(Some(cmd.spawn().map_err(|err| {
                format!("could not start the ffmpeg component: {err}")
            })?));
        let stdin = child.child().stdin.take().expect("stdin piped");
        let stderr = child.child().stderr.take().expect("stderr piped");
        let stderr_thread = std::thread::Builder::new()
            .name("fcap-replay-ffmpeg-err".into())
            .spawn(move || read_tail(stderr, STDERR_TAIL))
            .map_err(|err| err.to_string())?;

        let connect_cancel = Arc::new(AtomicBool::new(false));
        let (video_tx, video_thread) = spawn_video_writer(stdin)?;
        let lanes = vec![spawn_audio_writer(listener, Arc::clone(&connect_cancel))?];

        Ok(FfmpegSink {
            child: child.keep(),
            video_tx: Some(video_tx),
            video_thread: Some(video_thread),
            lanes,
            stderr_thread: Some(stderr_thread),
            connect_cancel,
            paths: Vec::new(), // the ring owner tracks the segment files
            split: false,
        })
    }
}

/// Parse ffmpeg's tee slave-failure report — `Slave muxer #N failed…` (the
/// same shape for a failed open and a failed write) — to the slave index.
fn parse_slave_failure(line: &str) -> Option<usize> {
    let rest = &line[line.find("Slave muxer #")? + "Slave muxer #".len()..];
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// Parse a `-progress` key=value line's `total_size` (absent/`N/A` → None).
fn parse_progress_size(line: &str) -> Option<u64> {
    line.strip_prefix("total_size=")?.trim().parse().ok()
}

impl FfmpegSink {
    /// Spawn the labeled ffmpeg component publishing FLV to one or more
    /// RTMP(S) ingests. The streaming twin of [`FfmpegSink::spawn`]: the
    /// same rawvideo-stdin and loopback-audio plumbing and backpressure
    /// rules, with the muxer output aimed at the network instead of a file.
    /// Several URLs share this single encode through the `tee` muxer — a
    /// failed slave is reported into `monitor` while the rest keep
    /// publishing. `spec.tracks` must name exactly one mixer track (the
    /// stream's program audio).
    pub fn spawn_rtmp(
        ffmpeg: &Ffmpeg,
        spec: &RecordSpec,
        plan: &RtmpPlan,
        monitor: &RtmpMonitor,
    ) -> Result<Self, String> {
        if spec.tracks.len() != 1 {
            return Err("a stream carries exactly one audio track".to_string());
        }
        check_publish(plan)?;
        let whip = plan.urls.len() == 1 && url_format(&plan.urls[0]) == "whip";

        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|err| format!("could not bind a loopback audio socket: {err}"))?;
        let port = listener.local_addr().map_err(|err| err.to_string())?.port();

        let keyint = (plan.keyframe_sec.max(0.25) * spec.fps as f32).round() as u32;
        let mut cmd = crate::ffmpeg::command(ffmpeg);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped()) // `-progress` rides stdout (input is stdin)
            .stderr(Stdio::piped());
        cmd.args(["-hide_banner", "-v", "error", "-y"]);
        cmd.args(["-progress", "pipe:1", "-stats_period", "1"]);
        cmd.args(global_args(&plan.encoder_id));
        cmd.args([
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &format!("{}x{}", spec.width, spec.height),
            "-r",
            &spec.fps.to_string(),
            "-i",
            "pipe:0",
        ]);
        cmd.args([
            "-f",
            "f32le",
            "-ar",
            "48000",
            "-ac",
            "2",
            "-i",
            &format!("tcp://127.0.0.1:{port}"),
        ]);
        cmd.args(["-map", "0:v", "-map", "1:a"]);
        cmd.args(video_args(
            &plan.encoder_id,
            &plan.rate_control,
            plan.preset,
            keyint,
        ));
        cmd.args(color_and_scale_args(&plan.encoder_id, plan.scale));
        if whip {
            // WebRTC: no B-frames (RTP H.264 reordering breaks receivers).
            cmd.args(["-bf", "0"]);
        }
        // FLV/MPEG-TS carry AAC; WHIP (WebRTC) requires Opus — the Webm
        // audio branch maps exactly onto that.
        let audio_container = if whip {
            Container::Webm
        } else {
            Container::Mp4
        };
        cmd.args(audio_args(audio_container, plan.audio_bitrate_kbps));
        if plan.urls.len() == 1 {
            match url_format(&plan.urls[0]) {
                "mpegts" => {
                    cmd.args(["-f", "mpegts"]);
                }
                "whip" => {
                    cmd.args(["-f", "whip"]);
                    if let Some(token) = plan.auth_bearer.as_deref().filter(|t| !t.is_empty()) {
                        cmd.args(["-authorization", token]);
                    }
                }
                _ => {
                    cmd.args(["-f", "flv", "-flvflags", "no_duration_filesize"]);
                }
            }
            cmd.arg(&plan.urls[0]);
        } else {
            // The tee muxer does NOT propagate its slave formats'
            // global-header requirement to the encoder (a documented tee
            // caveat), so without this the FLV/AAC slaves carry no
            // AVCDecoderConfigurationRecord / AudioSpecificConfig and the
            // ingest rejects the publish. A single-target `-f flv` sets the
            // flag itself; the shared-encode path must set it explicitly.
            cmd.args(["-flags", "+global_header"]);
            cmd.args(["-f", "tee"]);
            cmd.arg(tee_output(&plan.urls));
        }

        let mut child =
            ChildGuard(Some(cmd.spawn().map_err(|err| {
                format!("could not start the ffmpeg component: {err}")
            })?));
        let stdin = child.child().stdin.take().expect("stdin piped");
        let stdout = child.child().stdout.take().expect("stdout piped");
        let stderr = child.child().stderr.take().expect("stderr piped");

        // ffmpeg echoes output URLs — **keys included** — into stderr when an
        // ingest rejects the connection (a wrong/expired key, the single most
        // common failure). That tail flows into the user-visible error, so
        // scrub every publish URL out at the source, line by line: no secret
        // survives into any string this sink hands back. The same reader
        // watches for tee slave-failure reports so the stream engine can
        // split a dead target out while the healthy ones keep publishing.
        let mut secrets: Vec<Vec<u8>> =
            plan.urls.iter().flat_map(|url| secret_forms(url)).collect();
        if let Some(token) = plan.auth_bearer.as_deref().filter(|t| !t.is_empty()) {
            secrets.push(token.as_bytes().to_vec());
        }
        let failures = Arc::clone(&monitor.slave_failures);
        let stderr_thread = std::thread::Builder::new()
            .name("fcap-stream-ffmpeg-err".into())
            .spawn(move || {
                use std::io::BufRead;
                let mut tail: Vec<u8> = Vec::new();
                let mut reader = std::io::BufReader::new(stderr);
                let mut line = Vec::new();
                loop {
                    line.clear();
                    match reader.read_until(b'\n', &mut line) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {}
                    }
                    let mut scrubbed = line.clone();
                    for secret in &secrets {
                        scrubbed = scrub_secret(&scrubbed, secret);
                    }
                    if let Some(slave) = parse_slave_failure(&String::from_utf8_lossy(&scrubbed)) {
                        let mut failed = failures
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        if failed.len() < 64 {
                            failed.push(slave);
                        }
                    }
                    tail.extend_from_slice(&scrubbed);
                    if tail.len() > STDERR_TAIL {
                        tail.drain(..tail.len() - STDERR_TAIL);
                    }
                }
                tail
            })
            .map_err(|err| err.to_string())?;

        // `-progress` reports the muxer's bytes-out ~1 Hz — the honest
        // measured bitrate for the stats dock (tee reports no aggregate
        // size; the counter simply stays 0 there and the engine falls back
        // to the configured bitrate).
        let bytes_out = Arc::clone(&monitor.bytes_out);
        std::thread::Builder::new()
            .name("fcap-stream-ffmpeg-progress".into())
            .spawn(move || {
                use std::io::BufRead;
                for line in std::io::BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    if let Some(size) = parse_progress_size(&line) {
                        bytes_out.store(size, Ordering::Relaxed);
                    }
                }
            })
            .map_err(|err| err.to_string())?;

        let connect_cancel = Arc::new(AtomicBool::new(false));
        let (video_tx, video_thread) = spawn_video_writer(stdin)?;
        let lanes = vec![spawn_audio_writer(listener, Arc::clone(&connect_cancel))?];

        Ok(FfmpegSink {
            child: child.keep(),
            video_tx: Some(video_tx),
            video_thread: Some(video_thread),
            lanes,
            stderr_thread: Some(stderr_thread),
            connect_cancel,
            paths: Vec::new(), // a stream produces no files
            split: false,
        })
    }
}

/// Every form a publish URL's secret can take in ffmpeg's stderr: the URL as
/// configured, the URL with its default port written in (`:1935` for rtmp,
/// `:443` for rtmps), and the stream key alone, its last path segment, when
/// it is long enough to be a key rather than a word like `live` (Gemini's
/// review, S-15: only the URL as configured was scrubbed).
fn secret_forms(url: &str) -> Vec<Vec<u8>> {
    let mut forms = vec![url.as_bytes().to_vec()];
    let default_port = if url.starts_with("rtmps://") {
        Some(("rtmps://", ":443"))
    } else if url.starts_with("rtmp://") {
        Some(("rtmp://", ":1935"))
    } else {
        None
    };
    if let Some((scheme, port)) = default_port {
        let rest = &url[scheme.len()..];
        if let Some(slash) = rest.find('/') {
            let host = &rest[..slash];
            if !host.contains(':') {
                forms.push(format!("{scheme}{host}{port}{}", &rest[slash..]).into_bytes());
            }
        }
    }
    let path = url.split(['?', '#']).next().unwrap_or(url);
    if let Some(key) = path.rsplit('/').next().filter(|k| k.len() >= 8) {
        forms.push(key.as_bytes().to_vec());
    }
    forms
}

/// Replace every occurrence of `secret` in `haystack` with `[redacted]` — the
/// stream key must never survive an ffmpeg stderr tail into a visible error.
/// A byte-level replace (stderr is arbitrary bytes; the URL is ASCII).
fn scrub_secret(haystack: &[u8], secret: &[u8]) -> Vec<u8> {
    if secret.is_empty() || haystack.len() < secret.len() {
        return haystack.to_vec();
    }
    const MASK: &[u8] = b"[redacted]";
    let mut out = Vec::with_capacity(haystack.len());
    let mut i = 0;
    while i < haystack.len() {
        if haystack[i..].starts_with(secret) {
            out.extend_from_slice(MASK);
            i += secret.len();
        } else {
            out.push(haystack[i]);
            i += 1;
        }
    }
    out
}

/// `name.mkv` → `name part%03d.mkv` for the segment muxer.
fn segment_template(base: &Path) -> PathBuf {
    part_sibling(base, "%03d", "mkv")
}

/// Expand a written `part%03d` template to the files that actually exist.
fn expand_segments(template: &Path) -> Vec<PathBuf> {
    let Some(name) = template.file_name().and_then(|name| name.to_str()) else {
        return vec![template.to_path_buf()];
    };
    let mut paths = Vec::new();
    for index in 0..10_000 {
        let candidate = template.with_file_name(name.replace("%03d", &format!("{index:03}")));
        if candidate.is_file() {
            paths.push(candidate);
        } else if index > 0 {
            break; // segments are sequential from 000
        }
    }
    if paths.is_empty() {
        vec![template.to_path_buf()]
    } else {
        paths
    }
}

type VideoWriter = (mpsc::SyncSender<Arc<Vec<u8>>>, std::thread::JoinHandle<()>);

/// How much of ffmpeg's stderr a sink keeps for its error message.
const STDERR_TAIL: usize = 4096;

/// The last `cap` bytes `reader` gives before it ends, held as they arrive:
/// the whole stream was read into memory and only cut at the end, so a long
/// recording's warnings grew without bound (Gemini's review, B-21).
fn read_tail(mut reader: impl std::io::Read, cap: usize) -> Vec<u8> {
    let mut tail = Vec::with_capacity(cap * 2);
    let mut chunk = [0u8; 4096];
    loop {
        let read = match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => read,
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        tail.extend_from_slice(&chunk[..read]);
        if tail.len() > cap {
            tail.drain(..tail.len() - cap);
        }
    }
    tail
}

/// A spawned ffmpeg that is killed and reaped if the sink is never made: an
/// error after the spawn dropped the child, and a dropped `Child` runs on
/// (Gemini's review, B-21).
struct ChildGuard(Option<Child>);

impl ChildGuard {
    fn child(&mut self) -> &mut Child {
        self.0.as_mut().expect("the child is held until kept")
    }

    /// The sink is made: the child is its to stop.
    fn keep(mut self) -> Child {
        self.0.take().expect("the child is held until kept")
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn spawn_video_writer(mut stdin: ChildStdin) -> Result<VideoWriter, String> {
    // 8 frames in flight (~130 ms at 60 fps) — deep enough to absorb encoder
    // jitter, shallow enough that memory stays bounded (8 × frame size). A
    // full queue *blocks* the sender (the pacer), never drops.
    let (tx, rx) = mpsc::sync_channel::<Arc<Vec<u8>>>(8);
    let thread = std::thread::Builder::new()
        .name("fcap-rec-video".into())
        .spawn(move || {
            while let Ok(frame) = rx.recv() {
                if stdin.write_all(&frame).is_err() {
                    break; // ffmpeg died — the pacer sees the send error next
                }
            }
            // Sender dropped (or ffmpeg died): stdin drops here → EOF →
            // ffmpeg flushes and finalizes the container.
        })
        .map_err(|err| err.to_string())?;
    Ok((tx, thread))
}

/// How long a lane waits for ffmpeg to connect before giving up (ffmpeg
/// connects within milliseconds in practice; this only bounds a child that
/// died at launch and will never connect).
const AUDIO_CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

/// How long a feed will backpressure before declaring ffmpeg wedged. Normal
/// backpressure drains within a frame period; this only trips if ffmpeg stops
/// reading entirely while still alive (e.g. a full recording disk), so the
/// pacer surfaces an error instead of blocking forever.
const WRITE_STALL_TIMEOUT: Duration = Duration::from_secs(10);

/// The longest audio gap padded with silence: a minute at 48 kHz. A real gap
/// is a few dropped blocks; the position comes from a `.frec` file on export,
/// and an absurd one allocated its whole gap at once and aborted (Gemini's
/// review, B-19).
const MAX_SILENCE_GAP_FRAMES: u64 = 60 * 48_000;

/// How many stereo frames of silence fill the gap before `sample_pos`, or an
/// error when the jump is too far to be a dropped block.
fn silence_gap(next_pos: u64, sample_pos: u64) -> Result<usize, String> {
    let gap = sample_pos.saturating_sub(next_pos);
    if gap > MAX_SILENCE_GAP_FRAMES {
        return Err(format!(
            "the audio jumps ahead by {gap} frames, more than a minute: the recording is damaged"
        ));
    }
    Ok(gap as usize)
}

/// The result of a bounded send onto a feed channel.
enum SendOutcome {
    Sent,
    /// The receiver is gone — the child died / closed the pipe.
    Gone,
    /// The queue stayed full past [`WRITE_STALL_TIMEOUT`] — ffmpeg is alive
    /// but not draining (wedged).
    Wedged,
}

/// Send `msg`, backpressuring (never dropping) but bounded so a wedged ffmpeg
/// can't block the pacer — and therefore `recording_stop` — forever.
fn send_bounded<T>(tx: &mpsc::SyncSender<T>, mut msg: T) -> SendOutcome {
    let deadline = Instant::now() + WRITE_STALL_TIMEOUT;
    loop {
        match tx.try_send(msg) {
            Ok(()) => return SendOutcome::Sent,
            Err(mpsc::TrySendError::Disconnected(_)) => return SendOutcome::Gone,
            Err(mpsc::TrySendError::Full(returned)) => {
                if Instant::now() >= deadline {
                    return SendOutcome::Wedged;
                }
                msg = returned;
                std::thread::sleep(Duration::from_millis(2));
            }
        }
    }
}

fn spawn_audio_writer(listener: TcpListener, cancel: Arc<AtomicBool>) -> Result<AudioLane, String> {
    // Non-blocking accept so the wait for ffmpeg's connect can be cancelled
    // (on finish/drop) or time out — a blocking accept() would hang finalize
    // forever if the child died before connecting.
    listener
        .set_nonblocking(true)
        .map_err(|err| err.to_string())?;
    let (tx, rx) = mpsc::sync_channel::<Vec<f32>>(512);
    let thread = std::thread::Builder::new()
        .name("fcap-rec-audio".into())
        .spawn(move || {
            let deadline = Instant::now() + AUDIO_CONNECT_TIMEOUT;
            let mut stream = loop {
                match listener.accept() {
                    // Accept exactly one connection (ffmpeg's), then drop the
                    // listener — nothing else can attach for the session.
                    Ok((stream, peer)) if peer.ip().is_loopback() => break stream,
                    Ok(_) => return, // never on a 127.0.0.1 bind, but don't trust it
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        if cancel.load(Ordering::Relaxed) || Instant::now() >= deadline {
                            return; // ffmpeg never connected — do not hang
                        }
                        std::thread::sleep(Duration::from_millis(15));
                    }
                    Err(_) => return,
                }
            };
            drop(listener);
            let _ = stream.set_nonblocking(false); // blocking writes from here
            let _ = stream.set_nodelay(true);
            let mut bytes = Vec::with_capacity(4096 * 8);
            while let Ok(samples) = rx.recv() {
                bytes.clear();
                for sample in &samples {
                    bytes.extend_from_slice(&sample.to_le_bytes());
                }
                if stream.write_all(&bytes).is_err() {
                    break;
                }
            }
            let _ = stream.shutdown(std::net::Shutdown::Write);
        })
        .map_err(|err| err.to_string())?;
    Ok(AudioLane {
        tx: Some(tx),
        thread: Some(thread),
        next_pos: 0,
    })
}

impl FfmpegSink {
    /// An honest error for a mid-recording death: the exit status + the
    /// child's last stderr lines (only joined once the child has exited —
    /// the reader thread EOFs exactly then).
    fn death_note(&mut self, context: &str) -> String {
        let status = self.child.try_wait().ok().flatten();
        let tail = if status.is_some() {
            self.stderr_thread
                .take()
                .and_then(|thread| thread.join().ok())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let tail = String::from_utf8_lossy(&tail);
        let tail = tail.trim();
        match (status, tail.is_empty()) {
            (Some(status), false) => format!("{context} (exited with {status}): {tail}"),
            (Some(status), true) => format!("{context} (exited with {status})"),
            (None, _) => context.to_string(),
        }
    }

    fn audio_send_error(&mut self, outcome: SendOutcome) -> String {
        match outcome {
            SendOutcome::Sent => String::new(), // never called on success
            SendOutcome::Gone => self.death_note("the ffmpeg component stopped accepting audio"),
            SendOutcome::Wedged => {
                "the ffmpeg component stopped reading audio — the recording disk may be full"
                    .to_string()
            }
        }
    }
}

impl RecordSink for FfmpegSink {
    fn write_video(&mut self, pixels: &Arc<Vec<u8>>) -> Result<(), String> {
        let Some(tx) = self.video_tx.clone() else {
            return Err("the sink is already finished".to_string());
        };
        // Bounded backpressure: if the encoder is behind, slow the pacer
        // rather than drop a frame — every frame the recorder counts is a
        // frame ffmpeg receives, so the CFR-by-count video can never shorten
        // against the audio. Bounded so a wedged (alive-but-not-reading)
        // ffmpeg surfaces an error instead of blocking `recording_stop`.
        match send_bounded(&tx, Arc::clone(pixels)) {
            SendOutcome::Sent => Ok(()),
            SendOutcome::Gone => {
                Err(self.death_note("the ffmpeg component stopped accepting video"))
            }
            SendOutcome::Wedged => Err(
                "the ffmpeg component stopped reading video — the recording disk may be full"
                    .to_string(),
            ),
        }
    }

    fn write_audio(&mut self, slot: usize, sample_pos: u64, samples: &[f32]) -> Result<(), String> {
        // Own a clone of the sender + a copy of the position so no borrow of
        // `self` is held across `death_note` (which needs `&mut self`).
        let (tx, next_pos) = match self.lanes.get(slot) {
            Some(lane) => match &lane.tx {
                Some(tx) => (tx.clone(), lane.next_pos),
                None => return Err("the sink is already finished".to_string()),
            },
            None => return Err(format!("no audio lane {slot}")),
        };
        // Silence-pad any gap: if an upstream block was dropped on the
        // engine→pacer hop, this block's absolute position jumps ahead of what
        // we've sent. Filling the gap with silence keeps the positionless
        // stream ffmpeg reads exactly aligned, so audio never drifts against
        // the (CFR-by-count) video. `sample_pos`/`next_pos` are stereo frames;
        // interleaved samples are twice that.
        let gap = silence_gap(next_pos, sample_pos)?;
        if gap > 0 {
            let silence = vec![0.0f32; gap * 2];
            match send_bounded(&tx, silence) {
                SendOutcome::Sent => {}
                outcome => return Err(self.audio_send_error(outcome)),
            }
        }
        // Bounded backpressure (never drop) — same contract as video.
        match send_bounded(&tx, samples.to_vec()) {
            SendOutcome::Sent => {}
            outcome => return Err(self.audio_send_error(outcome)),
        }
        self.lanes[slot].next_pos = sample_pos + (samples.len() / 2) as u64;
        Ok(())
    }

    fn finish(mut self: Box<Self>) -> Result<Vec<PathBuf>, String> {
        // Close every feed: the writer threads drain what's queued, then EOF
        // stdin / the sockets, and ffmpeg finalizes the container (faststart
        // can take a while on a long recording — the wait is generous). Cancel
        // first so a lane still waiting for ffmpeg to connect stops.
        self.connect_cancel.store(true, Ordering::Relaxed);
        self.video_tx.take();
        for lane in &mut self.lanes {
            lane.tx.take();
        }

        // Wait for the child to exit **before** joining the writer threads: a
        // writer can be blocked writing to a wedged (alive, not-reading) child,
        // so killing the child on the deadline is what unblocks the joins —
        // joining first would hang finalize forever.
        let deadline = Instant::now() + Duration::from_secs(180);
        let mut timed_out = false;
        let status = loop {
            match self.child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) => {
                    if Instant::now() > deadline {
                        let _ = self.child.kill();
                        let _ = self.child.wait();
                        timed_out = true;
                        break None;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(err) => return Err(format!("waiting for the ffmpeg component: {err}")),
            }
        };

        // The child is gone now (exited or killed) → the writers' stdin/socket
        // writes fail and their loops end, so these joins can't hang.
        if let Some(thread) = self.video_thread.take() {
            let _ = thread.join();
        }
        for lane in &mut self.lanes {
            if let Some(thread) = lane.thread.take() {
                let _ = thread.join();
            }
        }
        let stderr_tail = self
            .stderr_thread
            .take()
            .and_then(|thread| thread.join().ok())
            .unwrap_or_default();

        if timed_out {
            return Err("the ffmpeg component did not finalize the file in time".to_string());
        }
        let status = status.expect("set unless timed out");
        if !status.success() {
            return Err(format!(
                "the ffmpeg component exited with {status}: {}",
                String::from_utf8_lossy(&stderr_tail).trim()
            ));
        }
        if self.paths.is_empty() {
            return Ok(Vec::new()); // a stream sink produces no files
        }
        let template = self.paths.remove(0);
        Ok(if self.split {
            expand_segments(&template)
        } else {
            vec![template]
        })
    }
}

impl Drop for FfmpegSink {
    fn drop(&mut self) {
        // Belt-and-braces: a dropped-unfinished sink must not leak a child or
        // strand a lane parked in accept().
        self.connect_cancel.store(true, Ordering::Relaxed);
        self.video_tx.take();
        for lane in &mut self.lanes {
            lane.tx.take();
        }
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-21 (Gemini, 2026-12-01): a recording's whole stderr was read into
    /// memory and only cut to its last 4 KiB at the end; hours of warnings
    /// grew without bound.
    #[test]
    fn only_the_tail_of_stderr_is_held() {
        use std::io::Read;
        let said = (0..1_000_000u32)
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<u8>>();
        let tail = read_tail(std::io::Cursor::new(&said).take(said.len() as u64), 4096);
        assert_eq!(tail, said[said.len() - 4096..]);
        assert!(
            tail.capacity() <= 64 * 1024,
            "held {} bytes",
            tail.capacity()
        );
    }

    /// B-21: an error after ffmpeg was started (a writer thread that would not
    /// spawn) dropped the child without killing it: ffmpeg ran on, orphaned.
    #[test]
    fn a_sink_never_made_kills_its_ffmpeg() {
        let mut sleeper = if cfg!(windows) {
            let mut cmd = std::process::Command::new("ping");
            cmd.args(["-n", "60", "127.0.0.1"]);
            cmd
        } else {
            let mut cmd = std::process::Command::new("sleep");
            cmd.arg("60");
            cmd
        };
        let child = sleeper
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("a sleeper starts");
        let pid = child.id();
        drop(ChildGuard(Some(child)));
        assert!(!alive(pid), "the child outlived its guard");
    }

    fn alive(pid: u32) -> bool {
        if cfg!(windows) {
            let out = std::process::Command::new("tasklist")
                .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
                .output()
                .expect("tasklist runs");
            String::from_utf8_lossy(&out.stdout).contains(&format!("\"{pid}\""))
        } else {
            std::process::Command::new("kill")
                .args(["-0", &pid.to_string()])
                .status()
                .is_ok_and(|status| status.success())
        }
    }

    /// B-19 (Gemini, 2026-12-01): the gap was allocated whole, however far
    /// an untrusted `.frec` position jumped.
    #[test]
    fn an_absurd_audio_jump_is_refused_not_allocated() {
        assert_eq!(silence_gap(1_000, 1_480), Ok(480));
        assert_eq!(silence_gap(1_000, 900), Ok(0));
        assert!(silence_gap(0, u64::MAX).is_err());
        assert!(silence_gap(0, MAX_SILENCE_GAP_FRAMES + 1).is_err());
    }

    #[test]
    fn scrub_secret_removes_the_publish_url_from_stderr() {
        let url = b"rtmp://live.twitch.tv/app/live_abc123_secretkey";
        let stderr = b"[flv @ 0x1] Error opening output rtmp://live.twitch.tv/app/live_abc123_secretkey: I/O error\n";
        let scrubbed = scrub_secret(stderr, url);
        let text = String::from_utf8_lossy(&scrubbed);
        assert!(!text.contains("secretkey"), "key leaked: {text}");
        assert!(text.contains("[redacted]"));
        assert!(text.contains("Error opening output"), "the rest survives");
    }

    /// S-15 (Gemini, 2026-12-01): ffmpeg can log the stream key alone, or the
    /// URL with its default port written in; each form is scrubbed, not only
    /// the URL as configured. A short last segment (`live`) is not a key.
    #[test]
    fn every_form_of_a_publish_url_is_a_secret() {
        let forms = secret_forms("rtmp://live.example/app/live_abc123_secretkey");
        let line = b"playpath live_abc123_secretkey; rtmp://live.example:1935/app/live_abc123_secretkey failed";
        let mut scrubbed = line.to_vec();
        for form in &forms {
            scrubbed = scrub_secret(&scrubbed, form);
        }
        let text = String::from_utf8_lossy(&scrubbed);
        assert!(!text.contains("secretkey"), "key leaked: {text}");
        assert!(secret_forms("rtmps://host.example/live")
            .iter()
            .all(|f| f != b"live"));
    }

    #[test]
    fn scrub_secret_is_a_noop_without_the_secret() {
        assert_eq!(scrub_secret(b"clean line", b"nope"), b"clean line");
        assert_eq!(scrub_secret(b"anything", b""), b"anything");
    }

    #[test]
    fn tee_output_publishes_flv_per_slave_and_survives_a_sibling() {
        let urls = vec![
            "rtmp://live.twitch.tv/app/key1".to_string(),
            "rtmps://a.rtmp.youtube.com/live2/key2".to_string(),
        ];
        let spec = tee_output(&urls);
        assert_eq!(
            spec,
            "[f=flv:flvflags=no_duration_filesize:onfail=ignore]rtmp://live.twitch.tv/app/key1\
             |[f=flv:flvflags=no_duration_filesize:onfail=ignore]rtmps://a.rtmp.youtube.com/live2/key2"
        );
    }

    #[test]
    fn tee_output_muxes_each_slave_by_its_scheme() {
        let urls = vec![
            "rtmp://live.twitch.tv/app/key1".to_string(),
            "srt://relay.lan:8890?streamid=publish:cam".to_string(),
        ];
        assert_eq!(
            tee_output(&urls),
            "[f=flv:flvflags=no_duration_filesize:onfail=ignore]rtmp://live.twitch.tv/app/key1\
             |[f=mpegts:onfail=ignore]srt://relay.lan:8890?streamid=publish:cam"
        );
    }

    #[test]
    fn url_formats_follow_the_scheme() {
        assert_eq!(url_format("rtmp://a/b"), "flv");
        assert_eq!(url_format("rtmps://a/b"), "flv");
        assert_eq!(url_format("srt://host:9000"), "mpegts");
        assert_eq!(url_format("https://sfu/whip/x"), "whip");
        assert_eq!(url_format("http://sfu/whip/x"), "whip");
    }

    #[test]
    fn tee_safety_rejects_the_muxers_own_syntax() {
        assert!(tee_safe("rtmp://live.twitch.tv/app/live_123"));
        for bad in [
            "rtmp://host/app/key|extra",
            "rtmp://host/app/[key]",
            "rtmp://host/app/k'ey",
            "rtmp://host/app/k\\ey",
        ] {
            assert!(!tee_safe(bad), "{bad} should not ride a tee");
        }
    }

    #[test]
    fn slave_failures_parse_from_the_tee_report() {
        assert_eq!(
            parse_slave_failure(
                "[tee @ 0x55] Slave muxer #1 failed: Broken pipe, continuing with 1/2 slaves."
            ),
            Some(1)
        );
        assert_eq!(
            parse_slave_failure("[tee @ 0x55] Slave muxer #0 failed to open"),
            Some(0)
        );
        assert_eq!(parse_slave_failure("frame=  100 fps= 60"), None);
        assert_eq!(parse_slave_failure("Slave muxer #x failed"), None);
    }

    #[test]
    fn progress_size_parses_and_tolerates_na() {
        assert_eq!(parse_progress_size("total_size=123456"), Some(123_456));
        assert_eq!(parse_progress_size("total_size=N/A"), None);
        assert_eq!(parse_progress_size("out_time_ms=1000"), None);
    }

    fn plan_for(urls: &[&str], auth_bearer: Option<&str>) -> RtmpPlan {
        RtmpPlan {
            encoder_id: "libx264".into(),
            rate_control: rc(RcMode::Cbr),
            preset: EncPreset::Performance,
            keyframe_sec: 2.0,
            audio_bitrate_kbps: 160,
            urls: urls.iter().map(|u| u.to_string()).collect(),
            scale: None,
            auth_bearer: auth_bearer.map(str::to_string),
        }
    }

    /// S-30 (Gemini, 2026-12-01): the rehearsal lane's loopback-only rule
    /// was a prefix check, and ffmpeg reads `127.0.0.1:1234@` as login
    /// details, so `tcp://127.0.0.1:1234@elsewhere:9000` published raw TCP
    /// to `elsewhere`.
    #[test]
    fn a_rehearsal_sink_is_this_machine_and_nowhere_else() {
        assert!(check_publish(&plan_for(&["tcp://127.0.0.1:5000"], None)).is_ok());
        assert!(check_publish(&plan_for(&["tcp://127.0.0.1:5000?timeout=1"], None)).is_ok());
        for bad in [
            "tcp://127.0.0.1:1234@elsewhere.example:9000",
            "tcp://127.0.0.1:@elsewhere.example:9000",
            "tcp://127.0.0.1:x",
            "tcp://127.0.0.1:",
            "tcp://elsewhere.example:9000",
        ] {
            assert!(check_publish(&plan_for(&[bad], None)).is_err(), "{bad}");
        }
    }

    /// S-30: a WHIP bearer token went out over plain http:// to any host,
    /// and a line break in it added headers of its own to ffmpeg's request.
    #[test]
    fn a_whip_token_goes_only_over_https_or_to_this_machine() {
        let token = Some("tok-123");
        assert!(check_publish(&plan_for(&["https://sfu.example/whip/x"], token)).is_ok());
        assert!(check_publish(&plan_for(&["http://127.0.0.1:8080/whip"], token)).is_ok());
        assert!(check_publish(&plan_for(&["http://localhost:8080/whip"], token)).is_ok());
        assert!(check_publish(&plan_for(&["http://[::1]:8080/whip"], token)).is_ok());
        // Without a token there is nothing to give away: a LAN server stays reachable.
        assert!(check_publish(&plan_for(&["http://192.168.1.10:8080/whip"], None)).is_ok());
        for bad in [
            "http://sfu.example/whip/x",
            "http://192.168.1.10:8080/whip",
            "http://localhost@sfu.example/whip",
            "http://127.0.0.1.sfu.example/whip",
        ] {
            assert!(check_publish(&plan_for(&[bad], token)).is_err(), "{bad}");
        }
        for token in ["tok\r\nX-Injected: 1", "tok\n", "tok\0"] {
            let plan = plan_for(&["https://sfu.example/whip/x"], Some(token));
            assert!(check_publish(&plan).is_err(), "{token:?}");
        }
    }

    #[test]
    fn rtmp_plan_debug_redacts_every_url() {
        let plan = RtmpPlan {
            encoder_id: "libx264".into(),
            rate_control: rc(RcMode::Cbr),
            preset: EncPreset::Performance,
            keyframe_sec: 2.0,
            audio_bitrate_kbps: 160,
            urls: vec![
                "rtmp://live.twitch.tv/app/hunter2".into(),
                "rtmp://a.rtmp.youtube.com/live2/hunter3".into(),
            ],
            scale: None,
            auth_bearer: Some("hunter4-bearer".into()),
        };
        let printed = format!("{plan:?}");
        assert!(!printed.contains("hunter"), "keys leaked: {printed}");
        assert!(printed.contains("2 redacted publish urls"));
    }

    fn rc(mode: RcMode) -> RateControl {
        RateControl {
            mode,
            bitrate_kbps: 8000,
            cq: 23,
        }
    }

    #[test]
    fn x264_pins_yuv420p_and_maps_rate_control() {
        let cbr = video_args("libx264", &rc(RcMode::Cbr), EncPreset::Balanced, 120);
        assert!(cbr.windows(2).any(|w| w == ["-b:v", "8000k"]));
        assert!(cbr.windows(2).any(|w| w == ["-minrate", "8000k"]));
        assert!(cbr.windows(2).any(|w| w == ["-g", "120"]));
        assert!(cbr.windows(2).any(|w| w == ["-pix_fmt", "yuv420p"]));

        let cqp = video_args("libx264", &rc(RcMode::Cqp), EncPreset::Balanced, 120);
        assert!(cqp.windows(2).any(|w| w == ["-crf", "23"]));
        assert!(!cqp.iter().any(|arg| arg == "-b:v"));
    }

    #[test]
    fn nvenc_uses_its_rc_modes_and_no_forced_pix_fmt() {
        let cbr = video_args("h264_nvenc", &rc(RcMode::Cbr), EncPreset::Balanced, 60);
        assert!(cbr.windows(2).any(|w| w == ["-rc", "cbr"]));
        assert!(!cbr.iter().any(|arg| arg == "-pix_fmt"), "hw negotiates");

        let cqp = video_args("hevc_nvenc", &rc(RcMode::Cqp), EncPreset::Balanced, 60);
        assert!(cqp.windows(2).any(|w| w == ["-rc", "constqp"]));
        assert!(cqp.windows(2).any(|w| w == ["-qp", "23"]));
    }

    #[test]
    fn presets_change_every_family_knob() {
        let quality = video_args("libx264", &rc(RcMode::Cqp), EncPreset::Quality, 60);
        assert!(quality.windows(2).any(|w| w == ["-preset", "slow"]));
        let perf = video_args("libx264", &rc(RcMode::Cqp), EncPreset::Performance, 60);
        assert!(perf.windows(2).any(|w| w == ["-preset", "ultrafast"]));

        let nv_quality = video_args("h264_nvenc", &rc(RcMode::Cbr), EncPreset::Quality, 60);
        assert!(nv_quality.windows(2).any(|w| w == ["-preset", "p7"]));
        let nv_perf = video_args("h264_nvenc", &rc(RcMode::Cbr), EncPreset::Performance, 60);
        assert!(nv_perf.windows(2).any(|w| w == ["-preset", "p2"]));

        let amf = video_args("h264_amf", &rc(RcMode::Cbr), EncPreset::Quality, 60);
        assert!(amf.windows(2).any(|w| w == ["-quality", "quality"]));
        let qsv = video_args("h264_qsv", &rc(RcMode::Cbr), EncPreset::Performance, 60);
        assert!(qsv.windows(2).any(|w| w == ["-preset", "veryfast"]));
    }

    #[test]
    fn vaapi_brings_up_its_device_and_upload_chain() {
        let global = global_args("h264_vaapi");
        // Bare `vaapi=va` (no node path) so it matches the smoke-test device;
        // ffmpeg auto-selects the render node.
        assert!(global
            .windows(2)
            .any(|w| w == ["-init_hw_device", "vaapi=va"]));
        assert!(!global.iter().any(|arg| arg.contains("renderD")));
        let video = color_and_scale_args("h264_vaapi", None);
        assert!(video
            .windows(2)
            .any(|w| w == ["-vf", "scale=out_color_matrix=bt709,format=nv12,hwupload"]));
        assert!(global_args("h264_nvenc").is_empty());
    }

    #[test]
    fn every_wire_encode_pins_rec709_and_scales_even() {
        let plain = color_and_scale_args("libx264", None);
        assert!(plain
            .windows(2)
            .any(|w| w == ["-vf", "scale=out_color_matrix=bt709"]));
        assert!(plain.windows(2).any(|w| w == ["-colorspace", "bt709"]));
        assert!(plain.windows(2).any(|w| w == ["-color_range", "tv"]));

        let scaled = color_and_scale_args("libx264", Some((1281, 719)));
        assert!(
            scaled
                .windows(2)
                .any(|w| w == ["-vf", "scale=1280:718:flags=bicubic:out_color_matrix=bt709"]),
            "odd downscale dims floor to even: {scaled:?}"
        );
    }

    #[test]
    fn videotoolbox_maps_cq_onto_its_quality_scale() {
        let cqp = video_args(
            "h264_videotoolbox",
            &rc(RcMode::Cqp),
            EncPreset::Balanced,
            60,
        );
        assert!(cqp.windows(2).any(|w| w == ["-q:v", "54"])); // 100 - 2×23
    }

    #[test]
    fn webm_takes_opus_everything_else_aac() {
        assert!(audio_args(Container::Webm, 160)
            .windows(2)
            .any(|w| w == ["-c:a", "libopus"]));
        for container in [Container::Mp4, Container::Mkv, Container::Mov] {
            assert!(audio_args(container, 192)
                .windows(2)
                .any(|w| w == ["-c:a", "aac"]));
        }
    }

    #[test]
    fn part_paths_number_cleanly() {
        let base = Path::new("C:/rec/Freally Capture 2026.frec");
        assert_eq!(part_path(base, false, 1), base);
        assert_eq!(
            part_path(base, true, 2).file_name().unwrap(),
            "Freally Capture 2026 part002.frec"
        );
        let template = segment_template(Path::new("C:/rec/take.mkv"));
        assert_eq!(template.file_name().unwrap(), "take part%03d.mkv");
    }

    #[test]
    fn frec_sink_splits_at_the_frame_boundary_with_rebased_audio() {
        let dir = std::env::temp_dir().join(format!(
            "fcap-frecsink-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let spec = RecordSpec {
            width: 16,
            height: 8,
            fps: 60,
            tracks: vec![0],
        };
        // 1-minute split at 60 fps = 3600 frames — too slow for a unit
        // test; exercise rotation through the internal threshold instead.
        let mut sink =
            FrecSink::create(spec.clone(), dir.join("take.frec"), Some(1)).expect("create");
        sink.split_frames = Some(5); // rotate every 5 frames (test override)

        let frame = Arc::new(vec![7u8; spec.frame_bytes()]);
        let block = vec![0.5f32; 960];
        for index in 0..12u64 {
            sink.write_video(&frame).expect("video");
            sink.write_audio(0, index * 480, &block).expect("audio");
        }
        let paths = Box::new(sink).finish().expect("finish");
        assert_eq!(paths.len(), 3, "12 frames / 5 per part = 3 parts");
        for path in &paths {
            let mut reader = crate::freally_video::FrecReader::open(path).expect("each part opens");
            let mut frames = 0;
            let mut first_audio_pos = None;
            while let Some(chunk) = reader.next_chunk().expect("reads") {
                match chunk {
                    crate::freally_video::FrecChunk::Video { .. } => frames += 1,
                    crate::freally_video::FrecChunk::Audio { sample_pos, .. } => {
                        first_audio_pos.get_or_insert(sample_pos);
                    }
                }
            }
            assert!(frames > 0, "every part has frames");
            assert_eq!(
                first_audio_pos.unwrap_or(0) % 480,
                0,
                "part-local audio positions stay block-aligned"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// CAP-N43: an event split cuts a new part on demand; requests inside
    /// the 1-second minimum part length are absorbed (no confetti files);
    /// arming event splits names files in part mode from the first one.
    #[test]
    fn frec_sink_event_splits_cut_on_demand_with_a_minimum_part_length() {
        let dir = std::env::temp_dir().join(format!(
            "fcap-evsplit-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let spec = RecordSpec {
            width: 16,
            height: 8,
            fps: 5, // minimum part length = 5 frames — keeps the test tiny
            tracks: vec![],
        };
        let mut sink =
            FrecSink::create_with_options(spec.clone(), dir.join("take.frec"), None, false, true)
                .expect("create");

        let frame = Arc::new(vec![7u8; spec.frame_bytes()]);
        for _ in 0..3 {
            sink.write_video(&frame).expect("video");
        }
        // Too early: 3 < 5 frames in this part — absorbed, no rotation.
        sink.split_now().expect("early split absorbed");
        for _ in 0..3 {
            sink.write_video(&frame).expect("video");
        }
        // 6 frames in the part now — this one cuts.
        sink.split_now().expect("split");
        for _ in 0..2 {
            sink.write_video(&frame).expect("video");
        }
        let paths = Box::new(sink).finish().expect("finish");
        assert_eq!(paths.len(), 2, "one absorbed request, one real cut");
        assert_eq!(
            paths[0].file_name().unwrap(),
            "take part001.frec",
            "event-split sessions name in part mode from the first file"
        );
        let frames_of = |path: &std::path::Path| {
            let mut reader = crate::freally_video::FrecReader::open(path).expect("opens");
            let mut frames = 0;
            while let Some(chunk) = reader.next_chunk().expect("reads") {
                if matches!(chunk, crate::freally_video::FrecChunk::Video { .. }) {
                    frames += 1;
                }
            }
            frames
        };
        assert_eq!(
            frames_of(&paths[0]),
            6,
            "the cut lands exactly after frame 6"
        );
        assert_eq!(frames_of(&paths[1]), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn segment_expansion_walks_sequential_parts() {
        let dir = std::env::temp_dir().join(format!(
            "fcap-seg-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        for index in 0..3 {
            std::fs::write(dir.join(format!("take part{index:03}.mkv")), b"x").expect("write");
        }
        let found = expand_segments(&dir.join("take part%03d.mkv"));
        assert_eq!(found.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
