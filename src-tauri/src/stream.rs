//! The app side of live streaming: Go Live / End Stream over `fcap-stream`'s
//! multistream engine (Phase 6), fed by the same program-frame readback and
//! mixer taps the recorder uses — on its **own** tap and state, so the stream
//! and the local recording never touch each other.
//!
//! Go Live publishes to **every enabled target at once**, direct to each
//! platform. Targets with equal encode settings share one encode (the tee
//! lane); different settings encode separately. Each target reports its own
//! health + bitrate, and one dead target never takes a healthy one down.
//!
//! The stream keys are secrets: they exist here only inside the publish URLs
//! on their way into the lane maker, are never logged, and every visible
//! status carries service labels instead.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};

use fcap_audio::RecordTap;
use fcap_encode::{
    tee_safe, EncPreset, FailoverDecision, FailoverLadder, FfmpegSink, RateControl, RcMode,
    RecordSink, RecordSpec, RtmpMonitor, RtmpPlan, VideoCodec,
};
use fcap_stream::{
    LaneCells, LaneIo, LaneMaker, MemberSpec, MemberStatus, MultiHandle, MultiSession,
    RehearsalSink, ShapeProfile, StreamProtocol, StreamState, StreamTarget,
};

use crate::audio::AudioRuntime;
use crate::commands::recording::EncodeState;
use crate::settings::SettingsStore;
use crate::studio::StudioState;

struct ActiveStream {
    session: Option<MultiSession>,
    handle: MultiHandle,
    services: String,
    /// CAP-N49: this session is a dry run — every lane publishes to one of
    /// the owned loopback sinks below and nothing leaves the machine.
    rehearsal: bool,
    /// CAP-N48: the armed simulator profile id ("hotelWifi" | ...) while a
    /// shaped rehearsal runs — `None` on a real Go Live or a calm dry run.
    simulator: Option<String>,
    /// The rehearsal lanes' loopback sink servers (empty on a real Go
    /// Live). Held purely for the session's lifetime — dropping this
    /// stream drops them, which stops their drain threads.
    _rehearsal_sinks: Vec<RehearsalSink>,
}

/// Managed Tauri state: the (single) live multistream.
pub struct StreamBridgeState {
    inner: Mutex<Option<ActiveStream>>,
    /// Serializes Go Live (it does catalog + child I/O before registering).
    starting: AtomicBool,
    /// Lock-free "is a session up" for the render loop's per-frame check.
    active: AtomicBool,
    /// Which canvases this session's targets consume (set at Go Live).
    wants_main: AtomicBool,
    wants_vertical: AtomicBool,
    /// The feed the render loop pushes into (cloned out under one lock).
    feed: Mutex<Option<MultiHandle>>,
    /// The last **failed** DTO, kept after teardown so the UI's failure banner
    /// persists (a clean End Stream clears it; the next Go Live clears it).
    terminal: Mutex<Option<StreamDto>>,
    /// When the current session went live — the CAP-M15 "time since live"
    /// clock. Read gated on `active`, so a stale instant is harmless.
    since: Mutex<Option<Instant>>,
    /// Expected bytes per frame for each canvas, latched at Go Live.
    ///
    /// The encoder is fed raw frames of a fixed size, so a single wrong-sized
    /// buffer does not glitch one frame — it shifts every byte after it and the
    /// broadcast is diagonal garbage for the rest of the show, while the status
    /// still reads "live". Nothing else stops that: the canvas CAN change
    /// mid-session (a collection switch, a pack import, a snapshot restore) and
    /// none of those paths is guarded. Dropping the frame freezes the picture
    /// honestly instead, which is recoverable.
    frame_bytes: [AtomicUsize; 2],
}

impl StreamBridgeState {
    pub fn new() -> Self {
        StreamBridgeState {
            inner: Mutex::new(None),
            starting: AtomicBool::new(false),
            active: AtomicBool::new(false),
            wants_main: AtomicBool::new(false),
            wants_vertical: AtomicBool::new(false),
            feed: Mutex::new(None),
            terminal: Mutex::new(None),
            since: Mutex::new(None),
            frame_bytes: [AtomicUsize::new(0), AtomicUsize::new(0)],
        }
    }

    /// Latch the byte size of each canvas at Go Live. `0` = no expectation.
    pub fn set_frame_geometry(&self, main: Option<(u32, u32)>, vertical: Option<(u32, u32)>) {
        let bytes = |dims: Option<(u32, u32)>| dims.map_or(0, |(w, h)| w as usize * h as usize * 4);
        self.frame_bytes[0].store(bytes(main), Ordering::Relaxed);
        self.frame_bytes[1].store(bytes(vertical), Ordering::Relaxed);
    }

    /// Whether a frame is the size this session was started for.
    fn frame_fits(&self, lane: usize, len: usize) -> bool {
        let expected = self.frame_bytes[lane].load(Ordering::Relaxed);
        expected == 0 || expected == len
    }

    /// When the running session went live; `None` while not live.
    pub fn live_since(&self) -> Option<Instant> {
        if !self.is_live() {
            return None;
        }
        *self
            .since
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn lock_terminal(&self) -> std::sync::MutexGuard<'_, Option<StreamDto>> {
        self.terminal
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn lock_inner(&self) -> std::sync::MutexGuard<'_, Option<ActiveStream>> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Whether a stream session is up at all (either canvas) — the quit
    /// guard's check (CAP-M23).
    pub fn is_live(&self) -> bool {
        self.active.load(Ordering::Relaxed)
    }

    /// Whether the render loop should hand this state program frames.
    pub fn wants_frames(&self) -> bool {
        self.active.load(Ordering::Relaxed) && self.wants_main.load(Ordering::Relaxed)
    }

    /// Whether the render loop should hand this state vertical-canvas frames.
    pub fn wants_vertical_frames(&self) -> bool {
        self.active.load(Ordering::Relaxed) && self.wants_vertical.load(Ordering::Relaxed)
    }

    /// Push the newest program frame (never blocks; a lane drops honestly
    /// when its encoder can't keep up).
    pub fn push_video(&self, pixels: Arc<Vec<u8>>) {
        let feed = self
            .feed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(handle) = feed.as_ref() {
            // Never forward a wrong-sized frame — see `frame_bytes`.
            if self.frame_fits(0, pixels.len()) {
                handle.push_frame(0, pixels);
            }
        }
    }

    /// Push the newest vertical-canvas frame to its lanes.
    pub fn push_video_vertical(&self, pixels: Arc<Vec<u8>>) {
        let feed = self
            .feed
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(handle) = feed.as_ref() {
            if self.frame_fits(1, pixels.len()) {
                handle.push_frame(1, pixels);
            }
        }
    }

    /// Convert the live session statuses into the DTO (or the sticky
    /// terminal / idle when no session runs).
    pub fn status(&self) -> StreamDto {
        let inner = self.lock_inner();
        match inner.as_ref() {
            None => self.lock_terminal().clone().unwrap_or_else(StreamDto::idle),
            Some(active) => {
                let statuses = active.handle.statuses();
                let (reconnects, frames_dropped) = active.handle.totals();
                let targets: Vec<StreamTargetDto> =
                    statuses.iter().map(StreamTargetDto::from).collect();
                StreamDto {
                    state: aggregate_state(&statuses).to_string(),
                    error: statuses.iter().find_map(|status| match &status.state {
                        StreamState::Ended { error: Some(err) } => {
                            Some(format!("{}: {err}", status.label))
                        }
                        _ => None,
                    }),
                    elapsed_sec: active.handle.elapsed().as_secs(),
                    reconnects,
                    frames_dropped,
                    service: active.services.clone(),
                    rehearsal: active.rehearsal,
                    simulator: active.simulator.clone(),
                    targets,
                }
            }
        }
    }
}

impl Default for StreamBridgeState {
    fn default() -> Self {
        Self::new()
    }
}

/// The one honest rollup for the Go Live button: live while anything
/// publishes, reconnecting while anything retries, failed only when it's
/// over and something died.
fn aggregate_state(statuses: &[MemberStatus]) -> &'static str {
    if statuses
        .iter()
        .any(|status| status.state == StreamState::Live)
    {
        "live"
    } else if statuses
        .iter()
        .any(|status| matches!(status.state, StreamState::Reconnecting { .. }))
    {
        "reconnecting"
    } else if statuses
        .iter()
        .any(|status| matches!(status.state, StreamState::Ended { error: Some(_) }))
    {
        "failed"
    } else {
        "ended"
    }
}

/// One target's slice of the `stream` event payload.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamTargetDto {
    /// The settings row this target came from.
    pub id: usize,
    pub label: String,
    /// "live" | "reconnecting" | "failed" | "ended".
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub reconnects: u32,
    pub frames_dropped: u64,
    /// Publish bitrate: measured where the muxer reports it, the configured
    /// rate on a shared (tee) lane, 0 while down.
    pub kbps: u32,
    /// How many other targets share this target's encode.
    pub shared: usize,
}

impl From<&MemberStatus> for StreamTargetDto {
    fn from(status: &MemberStatus) -> Self {
        StreamTargetDto {
            id: status.id,
            label: status.label.clone(),
            state: match &status.state {
                StreamState::Live => "live",
                StreamState::Reconnecting { .. } => "reconnecting",
                StreamState::Ended { error: Some(_) } => "failed",
                StreamState::Ended { error: None } => "ended",
            }
            .to_string(),
            error: match &status.state {
                StreamState::Ended { error } => error.clone(),
                _ => None,
            },
            reconnects: status.reconnects,
            frames_dropped: status.frames_dropped,
            kbps: status.kbps,
            shared: status.shared_with,
        }
    }
}

/// The `stream` event payload / `stream_status` result.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamDto {
    /// "idle" | "live" | "reconnecting" | "failed" | "ended".
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub elapsed_sec: u64,
    pub reconnects: u32,
    pub frames_dropped: u64,
    /// The enabled services, joined (e.g. "Twitch + YouTube").
    pub service: String,
    /// CAP-N49: this session is a dry run against the owned loopback sinks —
    /// the UI badges every LIVE surface so a rehearsal can never read as a
    /// real broadcast (and vice versa).
    pub rehearsal: bool,
    /// CAP-N48: the armed simulator profile id while a shaped rehearsal
    /// runs (absent otherwise) — the UI shows which drill is in effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simulator: Option<String>,
    /// Per-target health + bitrate (empty when idle).
    pub targets: Vec<StreamTargetDto>,
}

impl StreamDto {
    fn idle() -> Self {
        StreamDto {
            state: "idle".to_string(),
            error: None,
            elapsed_sec: 0,
            reconnects: 0,
            frames_dropped: 0,
            service: String::new(),
            rehearsal: false,
            simulator: None,
            targets: Vec::new(),
        }
    }
}

fn emit_status<R: Runtime>(app: &AppHandle<R>) {
    let dto = app.state::<StreamBridgeState>().status();
    let _ = app.emit("stream", &dto);
}

struct ResetOnDrop<'a>(&'a AtomicBool);
impl Drop for ResetOnDrop<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// Resolve "auto" (or validate an explicit encoder) to a **verified H.264**
/// encoder — FLV/RTMP carries H.264; anything else fails at the ingest.
pub(crate) fn resolve_stream_encoder<R: Runtime>(
    app: &AppHandle<R>,
    wanted: &str,
) -> Result<String, String> {
    let catalog = crate::commands::recording::ensure_catalog(app)?;
    if wanted == "auto" {
        return catalog
            .best(VideoCodec::H264)
            .map(|desc| desc.id.clone())
            .ok_or_else(|| "no usable H.264 encoder was detected".to_string());
    }
    let desc = catalog.get(wanted).ok_or_else(|| {
        format!("encoder {wanted} is not offered on this machine — pick another in Settings")
    })?;
    if desc.verified == Some(false) {
        return Err(format!(
            "encoder {} is unavailable here: {} — pick another in Settings",
            desc.label, desc.note
        ));
    }
    if desc.codec != VideoCodec::H264 {
        return Err(
            "streaming needs an H.264 encoder (RTMP, SRT and WHIP all carry it)".to_string(),
        );
    }
    Ok(desc.id.clone())
}

/// Everything one target needs at spawn time. Holds the publish URL (key
/// included) and the WHIP bearer — no `Debug`, never logged.
#[derive(Clone)]
struct TargetPlan {
    id: usize,
    label: String,
    url: String,
    encoder_id: String,
    bitrate_kbps: u32,
    audio_bitrate_kbps: u32,
    keyframe_sec: f32,
    fps: u32,
    track: u8,
    /// 0 = program canvas, 1 = vertical; with that canvas's dimensions.
    canvas: u8,
    width: u32,
    height: u32,
    /// Publish at this size instead of the canvas size (TASK-609).
    scale: Option<(u32, u32)>,
    protocol: StreamProtocol,
    /// The WHIP bearer token (SECRET) — the target's key, header-borne.
    auth: Option<String>,
}

/// Go Live: validate every enabled target, build the multistream engine
/// (shared encodes where settings match), tap the mixer once.
pub fn start<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    start_with(app, false)
}

/// CAP-N49 "Go Live (rehearsal)": the identical pipeline — encoders, mux,
/// lanes, supervisor reconnect logic, stats, alarms — but every lane
/// publishes MPEG-TS to an owned loopback sink, so zero bytes leave the
/// machine. Stream keys and ingest URLs are never touched.
pub fn start_rehearsal<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    start_with(app, true)
}

fn start_with<R: Runtime>(app: &AppHandle<R>, rehearsal: bool) -> Result<(), String> {
    let state = app.state::<StreamBridgeState>();
    if state.starting.swap(true, Ordering::SeqCst) {
        return Err("a stream is already starting".to_string());
    }
    let _reset = ResetOnDrop(&state.starting);
    if state.lock_inner().is_some() {
        return Err("a stream is already running".to_string());
    }
    *state.lock_terminal() = None; // a fresh Go Live clears the last failure

    let settings = app.state::<SettingsStore>().get().stream;
    settings.validate()?;
    // CAP-M09: the user asked Go Live to HOLD until the blocking checks are
    // green — enforce it HERE, where every path (button, hotkey, remote
    // API) converges. Missing keys and unusable encoders already hard-fail
    // below; errored sources and low disk are the two blockers nothing
    // else would catch. A CAP-N49 rehearsal is EXEMPT: a dry run is exactly
    // how the operator shakes out an errored source or low disk before the
    // show, so the hold must never refuse it.
    if settings.preflight_hold && !rehearsal {
        let errored = app.state::<crate::events::RuntimeStats>().errored_sources();
        if errored > 0 {
            return Err(format!(
                "pre-flight hold: {errored} source(s) are errored — fix them in Source health, or turn the hold off"
            ));
        }
        if let Some(minutes) = crate::alarms::preflight_disk_minutes(app) {
            if u64::from(minutes) * 60 < crate::alarms::LOW_DISK_CLEAR_SECS {
                return Err(format!(
                    "pre-flight hold: only ~{minutes} min of disk space left for the recording — free space, or turn the hold off"
                ));
            }
        }
    }
    let enabled: Vec<(usize, &crate::settings::StreamTargetSettings)> = settings
        .targets
        .iter()
        .enumerate()
        .filter(|(_, target)| target.enabled)
        .collect();
    if enabled.is_empty() {
        return Err("no stream target is enabled — add one in ⦿ Stream settings".to_string());
    }

    let ready = app.state::<EncodeState>().ready_ffmpeg().ok_or_else(|| {
        "streaming needs the ffmpeg component — install it from Components".to_string()
    })?;

    // SRT/WHIP ride the installed ffmpeg's own capabilities — probe them
    // honestly instead of failing with a cryptic spawn error. A rehearsal
    // publishes MPEG-TS over loopback TCP for every lane, so it needs
    // neither protocol even when the targets normally use them.
    let needs = |protocol: StreamProtocol| {
        !rehearsal
            && enabled
                .iter()
                .any(|(_, target)| target.service.protocol() == protocol)
    };
    if needs(StreamProtocol::Srt) || needs(StreamProtocol::Whip) {
        let support = fcap_encode::stream_support(&ready);
        if needs(StreamProtocol::Srt) && !support.srt {
            return Err(
                "the installed ffmpeg component has no SRT support — reinstall it from Components"
                    .to_string(),
            );
        }
        if needs(StreamProtocol::Whip) && !support.whip {
            return Err(
                "the installed ffmpeg component has no WHIP muxer (needs ffmpeg 7.1+) — reinstall it from Components"
                    .to_string(),
            );
        }
    }

    // Canvas geometry per target: the program canvas, or the second
    // (vertical) canvas when the target picks it — which must exist.
    let snapshot = app.state::<StudioState>().snapshot();
    let main_dims = (
        snapshot.collection.canvas_width,
        snapshot.collection.canvas_height,
    );
    let vertical_dims = snapshot
        .collection
        .vertical
        .map(|vertical| (vertical.width, vertical.height));

    // CAP-N48: the rehearsal network simulator. By construction it can only
    // shape the owned loopback sinks a dry run publishes to — a real Go
    // Live never touches this path, so a show can never be degraded by a
    // forgotten simulator toggle.
    let simulator: Option<ShapeProfile> = if rehearsal {
        let sim = &settings.simulator;
        match sim.profile.as_str() {
            "hotelWifi" => Some(ShapeProfile::hotel_wifi()),
            "mobileHotspot" => Some(ShapeProfile::mobile_hotspot()),
            "custom" => Some(ShapeProfile {
                bandwidth_kbps: sim.bandwidth_kbps,
                latency_ms: sim.latency_ms,
                jitter_ms: sim.jitter_ms,
                outage_every_s: sim.outage_every_s,
                outage_len_s: sim.outage_len_s,
                seed: 0x4841_564f_4333,
            })
            .filter(ShapeProfile::is_active),
            _ => None,
        }
    } else {
        None
    };
    let simulator_profile = simulator
        .is_some()
        .then(|| settings.simulator.profile.clone());

    // CAP-N49: each rehearsal lane gets its OWN loopback sink server, so
    // multistream lane isolation drills for real (kill one sink, the others
    // keep publishing). Started before the plans so a bind failure aborts
    // cleanly; held in ActiveStream for the session's lifetime.
    let mut rehearsal_sinks: Vec<RehearsalSink> = Vec::new();
    let mut plans: Vec<TargetPlan> = Vec::new();
    for (id, target_settings) in &enabled {
        let url = if rehearsal {
            let sink = RehearsalSink::start_shaped(simulator)
                .map_err(|err| format!("could not start a rehearsal sink: {err}"))?;
            let url = sink.url();
            rehearsal_sinks.push(sink);
            url
        } else {
            let target = StreamTarget {
                service: target_settings.service,
                ingest_url: target_settings.ingest_url.clone(),
                key: target_settings.stream_key.clone(),
            };
            // The one place a key is consulted — a rehearsal never reads it,
            // so a dry run works before the keys exist.
            target
                .publish_url()
                .map_err(|err| format!("{}: {err}", target_settings.service.label()))?
        };
        let encoder_id = resolve_stream_encoder(app, &target_settings.encoder_id)
            .map_err(|err| format!("{}: {err}", target_settings.service.label()))?;
        let protocol = target_settings.service.protocol();
        let (canvas, (width, height)) = match target_settings.canvas {
            crate::settings::StreamCanvas::Main => (0u8, main_dims),
            crate::settings::StreamCanvas::Vertical => (
                1u8,
                vertical_dims.ok_or_else(|| {
                    format!(
                        "{} streams the vertical canvas — enable one in the studio first",
                        target_settings.service.label()
                    )
                })?,
            ),
        };
        plans.push(TargetPlan {
            id: *id,
            label: target_settings.service.label().to_string(),
            url,
            encoder_id,
            bitrate_kbps: target_settings.bitrate_kbps,
            audio_bitrate_kbps: target_settings.audio_bitrate_kbps,
            keyframe_sec: target_settings.keyframe_sec,
            fps: target_settings.fps,
            track: target_settings.track,
            canvas,
            width,
            height,
            scale: (target_settings.output_width > 0 && target_settings.output_height > 0)
                .then_some((target_settings.output_width, target_settings.output_height)),
            protocol,
            // A rehearsal lane never carries the WHIP bearer — no header,
            // no secret, no network.
            auth: (!rehearsal
                && protocol == StreamProtocol::Whip
                && !target_settings.stream_key.trim().is_empty())
            .then(|| target_settings.stream_key.trim().to_string()),
        });
    }

    // The signature decides encode sharing: everything that shapes the
    // bitstream, including the canvas and the audio track/codec feeding it.
    // RTMP and SRT both carry AAC so they can share; WHIP is Opus and never
    // does; the two canvases are different pictures and never share.
    let members: Vec<MemberSpec> = plans
        .iter()
        .map(|plan| MemberSpec {
            id: plan.id,
            label: plan.label.clone(),
            track: plan.track,
            canvas: plan.canvas,
            width: plan.width,
            height: plan.height,
            fps: plan.fps,
            signature: format!(
                "{}|{}|{}|{}|{}|{}|{}|c{}|s{:?}",
                plan.encoder_id,
                plan.bitrate_kbps,
                plan.audio_bitrate_kbps,
                plan.keyframe_sec.to_bits(),
                plan.fps,
                plan.track,
                if plan.protocol == StreamProtocol::Whip {
                    "opus"
                } else {
                    "aac"
                },
                plan.canvas,
                plan.scale
            ),
            tee_safe: plan.protocol != StreamProtocol::Whip && tee_safe(&plan.url),
            nominal_kbps: plan.bitrate_kbps + plan.audio_bitrate_kbps,
        })
        .collect();

    // CAP-M12: per-lane encoder failover. The catalog builds each lane's
    // ladder (configured → other hardware family → software) and maps ids
    // to honest labels for the toast.
    let failover_catalog = crate::commands::recording::ensure_catalog(app).ok();
    let app_for_lanes = app.clone();

    let maker: LaneMaker = {
        let plans = plans.clone();
        Box::new(move |ids: &[usize]| {
            let cells = LaneCells::new(ids);
            let members_cell = Arc::clone(&cells.members);
            let spawn_order = Arc::clone(&cells.spawn_order);
            let failures = Arc::clone(&cells.slave_failures);
            let bytes_out = Arc::clone(&cells.bytes_out);
            let plans = plans.clone();
            let ready = ready.clone();
            // The lane's failover ladder, consulted by every (re)spawn.
            let ladder: Arc<Mutex<Option<FailoverLadder>>> =
                Arc::new(Mutex::new(failover_catalog.as_ref().and_then(|catalog| {
                    ids.iter()
                        .find_map(|id| plans.iter().find(|plan| plan.id == *id))
                        .map(|plan| FailoverLadder::new(&plan.encoder_id, catalog))
                })));
            let catalog_for_labels = failover_catalog.clone();
            let app_events = app_for_lanes.clone();
            LaneIo {
                factory: Box::new(move |death: Option<&fcap_stream::SinkDeath>| {
                    // Publish to the lane's *current* members — a target the
                    // engine split out must not ride this lane's respawn.
                    let ids: Vec<usize> = members_cell
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .clone();
                    let lane_plans: Vec<&TargetPlan> = ids
                        .iter()
                        .filter_map(|id| plans.iter().find(|plan| plan.id == *id))
                        .collect();
                    let Some(first) = lane_plans.first() else {
                        return Err("this lane has no targets left".to_string());
                    };
                    // CAP-M12: the supervisor hands this factory WHY the
                    // last sink died — the real stderr tail and how long it
                    // actually lived (never inflated by backoff). The
                    // ladder classifies it exactly like the recording
                    // watchdog: an encoder fault switches, a network flap
                    // keeps its encoder, and an unclassifiable error needs
                    // two consecutive fast deaths before it moves.
                    let encoder_id = {
                        let mut guard = ladder
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        match guard.as_mut() {
                            Some(ladder) => {
                                if let Some(death) = death {
                                    let blame = fcap_encode::classify_fault(&death.error);
                                    if let FailoverDecision::Switch { from, to } =
                                        ladder.on_fault(blame, death.lived)
                                    {
                                        crate::recording::announce_fallback(
                                            &app_events,
                                            "stream",
                                            &from,
                                            &to,
                                            catalog_for_labels.as_ref(),
                                        );
                                    }
                                }
                                ladder.current().to_string()
                            }
                            None => first.encoder_id.clone(),
                        }
                    };
                    let plan = RtmpPlan {
                        encoder_id,
                        rate_control: RateControl {
                            mode: RcMode::Cbr,
                            bitrate_kbps: first.bitrate_kbps,
                            cq: 23,
                        },
                        preset: EncPreset::Performance,
                        keyframe_sec: first.keyframe_sec,
                        audio_bitrate_kbps: first.audio_bitrate_kbps,
                        urls: lane_plans.iter().map(|plan| plan.url.clone()).collect(),
                        scale: first.scale,
                        auth_bearer: first.auth.clone(),
                    };
                    let spec = RecordSpec {
                        width: first.width,
                        height: first.height,
                        fps: first.fps,
                        tracks: vec![0], // the sink's single lane
                    };
                    // Fresh spawn: reset telemetry so a stale slave report
                    // can never mismap onto the new member order.
                    failures
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .clear();
                    *spawn_order
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = ids;
                    let monitor = RtmpMonitor {
                        slave_failures: Arc::clone(&failures),
                        bytes_out: Arc::clone(&bytes_out),
                    };
                    Ok(
                        Box::new(FfmpegSink::spawn_rtmp(&ready, &spec, &plan, &monitor)?)
                            as Box<dyn RecordSink>,
                    )
                }),
                cells,
            }
        })
    };

    let mut services: Vec<String> = Vec::new();
    for plan in &plans {
        if !services.contains(&plan.label) {
            services.push(plan.label.clone());
        }
    }
    let services = services.join(" + ");

    let session = MultiSession::start(members, maker);
    let handle = session.handle();

    // One mixer tap for every streamed track; the handle routes each block
    // to the lanes streaming that track.
    let mut mask: u8 = 0;
    for plan in &plans {
        mask |= 1 << (plan.track - 1);
    }
    let tap_handle = handle.clone();
    app.state::<AudioRuntime>()
        .engine
        .set_stream_tap(Some(RecordTap {
            tracks: mask,
            sink: Box::new(move |blocks| {
                for (track_index, samples) in blocks {
                    tap_handle.push_audio(*track_index, samples);
                }
            }),
        }));

    *state
        .feed
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(handle.clone());
    *state.lock_inner() = Some(ActiveStream {
        session: Some(session),
        handle,
        services: services.clone(),
        rehearsal,
        simulator: simulator_profile,
        _rehearsal_sinks: rehearsal_sinks,
    });
    state
        .wants_main
        .store(plans.iter().any(|plan| plan.canvas == 0), Ordering::Relaxed);
    state
        .wants_vertical
        .store(plans.iter().any(|plan| plan.canvas == 1), Ordering::Relaxed);
    // Latch what a frame must measure for this session. The canvas can still be
    // changed underneath us (collection switch, pack import, snapshot restore —
    // none of them is guarded while live), and the encoders are fed fixed-size
    // raw frames, so a single mis-sized buffer would desync the byte stream for
    // the rest of the broadcast.
    state.set_frame_geometry(Some(main_dims), vertical_dims);
    *state
        .since
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(Instant::now());
    state.active.store(true, Ordering::Relaxed);
    emit_status(app);
    if rehearsal {
        println!("stream: REHEARSAL (loopback, nothing sent) → {services}");
    } else {
        println!("stream: live → {services}");
    }

    // TASK-508: optionally bring the local recording up with the stream —
    // best-effort, and its failure never stops the stream. NEVER on a
    // CAP-N49 rehearsal: a dry run is "nothing leaves the machine and
    // nothing lands on disk", so auto-record must not silently write a real
    // recording file for every rehearsal.
    if !rehearsal
        && settings.auto_record
        && !app
            .state::<crate::recording::RecordingState>()
            .wants_frames()
    {
        if let Err(err) = crate::recording::start(app) {
            eprintln!("stream: auto-record could not start: {err}");
        }
    }
    Ok(())
}

/// Tear the session down (drop the tap, feed, and session; join the lanes'
/// RTMP flushes) and set the sticky terminal DTO — `None` for a clean end,
/// `Some(failed)` when a target spent its retries. Idempotent.
fn teardown<R: Runtime>(app: &AppHandle<R>, terminal: Option<StreamDto>) {
    let state = app.state::<StreamBridgeState>();
    let session = state
        .lock_inner()
        .as_mut()
        .and_then(|active| active.session.take());
    state.active.store(false, Ordering::Relaxed);
    state.wants_main.store(false, Ordering::Relaxed);
    state.wants_vertical.store(false, Ordering::Relaxed);
    state.set_frame_geometry(None, None);
    *state
        .feed
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    app.state::<AudioRuntime>().engine.set_stream_tap(None);
    if let Some(session) = session {
        let _ = session.stop();
    }
    *state.lock_inner() = None;
    *state.lock_terminal() = terminal;
    emit_status(app);
}

/// End Stream: flush the goodbyes, drop the tap, report the final status.
pub fn stop<R: Runtime>(app: &AppHandle<R>) -> Result<StreamDto, String> {
    if app.state::<StreamBridgeState>().lock_inner().is_none() {
        return Err("no stream is running".to_string());
    }
    teardown(app, None); // a deliberate End Stream clears any failure
    println!("stream: ended");
    Ok(StreamDto::idle())
}

// -- commands -----------------------------------------------------------------

/// Go Live with every enabled target. Off the UI thread — first-run encoder
/// detection + the ffmpeg child spawns are blocking.
#[tauri::command]
pub async fn stream_start<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || start(&app))
        .await
        .map_err(|err| crate::bugreport::task_failed("stream start", err))?
}

/// CAP-N49: Go Live (rehearsal) — the full pipeline against the owned
/// loopback sinks; zero bytes leave the machine.
#[tauri::command]
pub async fn stream_start_rehearsal<R: Runtime>(app: AppHandle<R>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || start_rehearsal(&app))
        .await
        .map_err(|err| crate::bugreport::task_failed("rehearsal start", err))?
}

/// End the stream. Off the UI thread — the lane joins flush the RTMP
/// goodbyes, which can block on a stalled connection.
#[tauri::command]
pub async fn stream_stop<R: Runtime>(app: AppHandle<R>) -> Result<StreamDto, String> {
    tauri::async_runtime::spawn_blocking(move || stop(&app))
        .await
        .map_err(|err| crate::bugreport::task_failed("stream stop", err))?
}

/// The current stream status (the `stream` event pushes the same shape).
#[tauri::command]
pub fn stream_status(state: tauri::State<'_, StreamBridgeState>) -> StreamDto {
    state.status()
}

/// ⛔ A stream that ended because its **encoder** failed is the app's fault:
/// the failure banner offers a bug report beside its words. One that the
/// network, the ingest or a rejected key ended is the world's, and never does.
/// The banner names the first failed target (`StreamBridgeState::status`), so
/// that target's own error is the one classified — never the label-prefixed
/// sentence, whose service name could read as a network sign.
#[track_caller]
fn report_encoder_failure(dto: &StreamDto) {
    let blamed = dto
        .targets
        .iter()
        .find_map(|target| target.error.as_deref())
        .is_some_and(|raw| fcap_encode::classify_fault(raw) == fcap_encode::Blame::Encoder);
    if let (true, Some(shown)) = (blamed, &dto.error) {
        crate::bugreport::fault(crate::bugreport::faults::ENCODER_FAILED, shown.clone());
    }
}

/// ~1 Hz status while a session runs (the elapsed clock + honest per-target
/// health); winds down when the app is gone.
pub fn spawn_status_thread<R: Runtime>(app: AppHandle<R>) {
    std::thread::Builder::new()
        .name("fcap-stream-status".into())
        .spawn(move || loop {
            let state = app.state::<StreamBridgeState>();
            let has_session = state.lock_inner().is_some();
            if has_session {
                // A stream where EVERY target ended on its own (retries
                // spent / all done) tears down here, keeping a failed DTO
                // as the sticky terminal so the UI's failure banner
                // persists. While any target still publishes or retries,
                // the stream stays up — one dead target never ends it.
                let all_ended = state.lock_inner().as_ref().is_some_and(|active| {
                    let statuses = active.handle.statuses();
                    !statuses.is_empty()
                        && statuses
                            .iter()
                            .all(|status| matches!(status.state, StreamState::Ended { .. }))
                });
                if all_ended {
                    let dto = state.status();
                    let terminal = (dto.state == "failed").then_some(dto);
                    if let Some(failed) = &terminal {
                        report_encoder_failure(failed);
                    }
                    teardown(&app, terminal);
                } else if app.emit("stream", &state.status()).is_err() {
                    return;
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        })
        .expect("stream status thread spawns");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_sized_frame_is_refused_so_the_broadcast_cannot_desync() {
        // The encoder is fed fixed-size raw frames, so a single mis-sized
        // buffer shifts every byte after it — the stream turns to diagonal
        // garbage for the rest of the show while the status still reads
        // "live". The canvas really can change mid-session (a collection
        // switch, a pack import, a snapshot restore; none of those paths is
        // guarded while live), so this is reachable without any hostile input.
        let state = StreamBridgeState::new();
        state.set_frame_geometry(Some((1920, 1080)), Some((1080, 1920)));

        let main_bytes = 1920 * 1080 * 4;
        assert!(state.frame_fits(0, main_bytes), "the size it went live at");
        assert!(
            !state.frame_fits(0, 1280 * 720 * 4),
            "a canvas change mid-session must be dropped, not forwarded"
        );

        // The vertical lane is tracked separately — it has its own geometry.
        assert!(state.frame_fits(1, 1080 * 1920 * 4));
        assert!(
            !state.frame_fits(1, 640 * 480 * 4),
            "the vertical lane keeps its own expectation"
        );
        // Honest limit of a length check: 1080×1920 and 1920×1080 hold the same
        // number of bytes, so a *transposed* canvas passes. The push sites only
        // receive an `Arc<Vec<u8>>` with no dimensions, so length is all that is
        // available there — and it still catches the case that actually occurs,
        // which is a canvas resized to a different area.
        assert!(state.frame_fits(1, main_bytes));

        // Cleared on teardown: with no session there is no expectation, and a
        // zero must never be read as "every frame is wrong".
        state.set_frame_geometry(None, None);
        assert!(state.frame_fits(0, main_bytes));
        assert!(state.frame_fits(0, 12_345));
    }

    /// A failed stream as the banner shows it: one target, ended with `raw`.
    fn failed(label: &str, raw: &str) -> StreamDto {
        StreamDto {
            state: "failed".to_string(),
            error: Some(format!("{label}: {raw}")),
            targets: vec![StreamTargetDto {
                id: 0,
                label: label.to_string(),
                state: "failed".to_string(),
                error: Some(raw.to_string()),
                reconnects: 3,
                frames_dropped: 0,
                kbps: 0,
                shared: 0,
            }],
            ..StreamDto::idle()
        }
    }

    /// ⛔ The encoder taking a stream down offers a bug report beside the
    /// banner's words; the network, the ingest or a rejected key never does.
    #[test]
    fn only_an_encoder_that_failed_offers_a_report() {
        use crate::bugreport::{faults, global, tests::made};

        let encoder = failed("Twitch", "Cannot open encoder h264_nvenc (report test)");
        report_encoder_failure(&encoder);
        let shown = encoder.error.as_deref().unwrap();
        assert_eq!(made(shown).facts.error_type, faults::ENCODER_FAILED);

        for world in [
            failed("Twitch", "Connection refused (report test)"),
            failed("YouTube", "the ingest rejected the stream key (report test)"),
            // a service name that reads like a network sign changes nothing
            failed("Custom RTMP", "handshake timed out (report test)"),
        ] {
            report_encoder_failure(&world);
            let shown = world.error.as_deref().unwrap();
            assert_eq!(global().find(shown), None, "{shown} is the world's");
        }
    }
}
