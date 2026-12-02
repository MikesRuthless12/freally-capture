//! Post-record **remux**: rewrap an mkv recording as mp4 — stream copy, no
//! re-encode, no quality change — through the labeled ffmpeg component.
//! (mkv is the crash-tolerant recording default; mp4 is what editors and
//! phones expect. Remux gives both without paying for a second encode.)
//! Also the replay buffer's **concat-copy** (Phase 6): stitch the ring's
//! TS segments into one playable file, again without re-encoding.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::ffmpeg::{command, run_with_timeout, Ffmpeg};

/// The input's video codec name ("h264", "hevc", "av1", …), parsed from the
/// `-i` banner — HEVC needs the `hvc1` sample-entry tag in mp4 or Apple
/// players refuse it.
fn probe_video_codec(ffmpeg: &Ffmpeg, input: &Path) -> Option<String> {
    let mut cmd = command(ffmpeg);
    cmd.args(["-hide_banner", "-i"]).arg(input);
    // No output mapped: ffmpeg prints the banner and exits non-zero — the
    // stderr is what we came for.
    let output = run_with_timeout(cmd, Duration::from_secs(30)).ok()?;
    let banner = String::from_utf8_lossy(&output.stderr);
    for line in banner.lines() {
        if let Some(at) = line.find("Video: ") {
            let codec: String = line[at + 7..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            if !codec.is_empty() {
                return Some(codec);
            }
        }
    }
    None
}

/// `name.mkv` → a non-colliding sibling `name.mp4` / `name (2).mp4` / ….
fn unique_mp4_sibling(input: &Path) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("recording");
    let first = input.with_file_name(format!("{stem}.mp4"));
    if !first.exists() {
        return first;
    }
    for index in 2..1000 {
        let candidate = input.with_file_name(format!("{stem} ({index}).mp4"));
        if !candidate.exists() {
            return candidate;
        }
    }
    input.with_file_name(format!("{stem}.remux.mp4"))
}

/// Remux `input` (mkv) to a sibling mp4: `-map 0 -c copy`, faststart, and
/// the `hvc1` tag when the video is HEVC. Blocking — minutes on very long
/// recordings (still pure I/O; nothing is re-encoded).
pub fn remux_to_mp4(ffmpeg: &Ffmpeg, input: &Path) -> Result<PathBuf, String> {
    if input.extension().and_then(|ext| ext.to_str()) != Some("mkv") {
        return Err("remux takes an mkv recording".to_string());
    }
    if !input.is_file() {
        return Err(format!("{} is not a file", input.display()));
    }
    let output = unique_mp4_sibling(input);
    let codec = probe_video_codec(ffmpeg, input);

    let mut cmd = command(ffmpeg);
    cmd.args(["-hide_banner", "-v", "error", "-y", "-i"])
        .arg(input);
    cmd.args(["-map", "0", "-c", "copy"]);
    if codec.as_deref() == Some("hevc") {
        cmd.args(["-tag:v", "hvc1"]);
    }
    cmd.args(["-movflags", "+faststart", "-f", "mp4"])
        .arg(&output);

    let result = run_with_timeout(cmd, Duration::from_secs(30 * 60))?;
    if !result.status.success() {
        let _ = std::fs::remove_file(&output);
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!(
            "remux failed ({}): {}",
            result.status,
            stderr.trim().chars().take(300).collect::<String>()
        ));
    }
    Ok(output)
}

/// `name.ext` → a non-colliding `name (<suffix>).ext` sibling.
fn suffixed_sibling(input: &Path, suffix: &str) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("recording");
    let ext = input
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("mp4");
    let first = input.with_file_name(format!("{stem} ({suffix}).{ext}"));
    if !first.exists() {
        return first;
    }
    for index in 2..1000 {
        let candidate = input.with_file_name(format!("{stem} ({suffix} {index}).{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    input.with_file_name(format!("{stem}.{suffix}.{ext}"))
}

/// `<input stem>.<ext>` beside `input`, appending ` (2)`, ` (3)`… until free —
/// so transcoding to a different container never clobbers an existing sibling.
fn unique_with_extension(input: &Path, ext: &str) -> PathBuf {
    let first = input.with_extension(ext);
    if !first.exists() {
        return first;
    }
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("audio");
    for index in 2..10_000 {
        let candidate = input.with_file_name(format!("{stem} ({index}).{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    first
}

/// CAP-N34 post-record loudness normalization: measure + gain a finished wire
/// recording to `target_lufs` with a `ceiling_db` true-peak limit via ffmpeg's
/// `loudnorm`, writing a `(normalized)` sibling — the video is stream-copied,
/// only the audio is re-encoded. The owned `.frec` isn't touched (export it to
/// a wire file first). Blocking; minutes on long files.
pub fn normalize_loudness(
    ffmpeg: &Ffmpeg,
    input: &Path,
    target_lufs: f32,
    ceiling_db: f32,
) -> Result<PathBuf, String> {
    let ext = input
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "frec" {
        return Err("normalize the exported wire file, not the owned .frec".to_owned());
    }
    if !matches!(ext.as_str(), "mp4" | "mkv" | "mov" | "webm") {
        return Err("normalize takes an mp4/mkv/mov/webm recording".to_owned());
    }
    if !input.is_file() {
        return Err(format!("{} is not a file", input.display()));
    }
    let target = target_lufs.clamp(-30.0, -5.0);
    let ceiling = ceiling_db.clamp(-9.0, 0.0);
    let output = suffixed_sibling(input, "normalized");
    // webm carries Opus/Vorbis; everything else takes AAC.
    let audio_codec = if ext == "webm" { "libopus" } else { "aac" };
    let filter = format!("loudnorm=I={target:.1}:TP={ceiling:.1}:LRA=11");

    let mut cmd = command(ffmpeg);
    cmd.args(["-hide_banner", "-v", "error", "-y", "-i"])
        .arg(input);
    cmd.args([
        "-map",
        "0",
        "-c:v",
        "copy",
        "-af",
        &filter,
        "-c:a",
        audio_codec,
    ])
    .arg(&output);
    let result = run_with_timeout(cmd, Duration::from_secs(60 * 60))?;
    if !result.status.success() {
        let _ = std::fs::remove_file(&output);
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!(
            "normalize failed ({}): {}",
            result.status,
            stderr.trim().chars().take(300).collect::<String>()
        ));
    }
    Ok(output)
}

/// CAP-N38: transcode a finished WAV to FLAC or Opus via the labeled ffmpeg
/// component (a sibling `.flac` / `.opus`). The owned WAV is written on-device;
/// the compressed formats are the only part that needs the bridge.
pub fn transcode_wav(ffmpeg: &Ffmpeg, input: &Path, codec: &str) -> Result<PathBuf, String> {
    if input.extension().and_then(|ext| ext.to_str()) != Some("wav") {
        return Err("audio transcode takes a wav file".to_owned());
    }
    if !input.is_file() {
        return Err(format!("{} is not a file", input.display()));
    }
    let (ext, encoder) = match codec {
        "flac" => ("flac", "flac"),
        "opus" => ("opus", "libopus"),
        other => return Err(format!("unsupported audio codec: {other}")),
    };
    // The `.wav` is intermediate and gets deleted, so the target `.flac`/`.opus`
    // must be uniqueness-checked on its OWN extension — otherwise two recordings
    // resolving to the same stem (static template, same-second `{time}`) would
    // let the second transcode overwrite the first's compressed output.
    let output = unique_with_extension(input, ext);
    let mut cmd = command(ffmpeg);
    cmd.args(["-hide_banner", "-v", "error", "-y", "-i"])
        .arg(input);
    cmd.args(["-c:a", encoder]).arg(&output);
    let result = run_with_timeout(cmd, Duration::from_secs(30 * 60))?;
    if !result.status.success() {
        let _ = std::fs::remove_file(&output);
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!(
            "audio transcode failed ({}): {}",
            result.status,
            stderr.trim().chars().take(300).collect::<String>()
        ));
    }
    Ok(output)
}

/// `name.mkv` → a non-colliding `name (repaired).mkv` sibling (CAP-M11).
fn repaired_sibling(input: &Path) -> PathBuf {
    suffixed_sibling(input, "repaired")
}

/// Salvage an interrupted recording (CAP-M11): a tolerant stream-copy remux
/// into a `(repaired)` sibling — rebuilds the mkv index/duration, turns a
/// fragmented mp4/mov into a classic faststart file — and never touches the
/// original. Blocking (pure I/O, no re-encode).
pub fn repair_recording(ffmpeg: &Ffmpeg, input: &Path) -> Result<PathBuf, String> {
    let ext = input
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "frec" {
        return Err(
            "the owned .frec format is crash-safe by design — nothing to repair".to_owned(),
        );
    }
    if !input.is_file() {
        return Err(format!("{} is not a file", input.display()));
    }
    let output = repaired_sibling(input);
    let mut cmd = command(ffmpeg);
    cmd.args(["-hide_banner", "-v", "error", "-y"]);
    // Tolerate the damage at the truncation point instead of aborting there.
    cmd.args(["-err_detect", "ignore_err", "-i"]).arg(input);
    cmd.args(["-map", "0", "-c", "copy"]);
    if matches!(ext.as_str(), "mp4" | "mov") {
        cmd.args(["-movflags", "+faststart"]);
    }
    cmd.arg(&output);

    let result = run_with_timeout(cmd, Duration::from_secs(30 * 60))?;
    let salvaged = std::fs::metadata(&output)
        .map(|meta| meta.len() > 0)
        .unwrap_or(false);
    // A truncated tail routinely makes ffmpeg exit non-zero AFTER writing
    // out everything readable — non-empty output IS the salvage. Only an
    // empty/missing output is a failure.
    if !salvaged {
        let _ = std::fs::remove_file(&output);
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!(
            "repair failed ({}): {}",
            result.status,
            stderr.trim().chars().take(300).collect::<String>()
        ));
    }
    Ok(output)
}

/// One `file '…'` line for the concat demuxer's list, quoted by
/// `concat_quoted`; a name holding a line break is refused (S-31).
fn concat_list_line(path: &Path) -> Result<String, String> {
    let quoted = crate::decode::concat_quoted(&path.to_string_lossy())?;
    Ok(format!("file {quoted}\n"))
}

/// Stitch `segments` (MPEG-TS, same codec parameters — the replay ring's
/// output) into `out` with `-c copy`: no re-encode, sub-second even for
/// minutes of buffer. The newest segment may still be mid-write; TS cuts
/// cleanly so the copy simply takes what has been flushed.
pub fn concat_copy(ffmpeg: &Ffmpeg, segments: &[PathBuf], out: &Path) -> Result<(), String> {
    if segments.is_empty() {
        return Err("the replay buffer is still empty — nothing to save yet".to_string());
    }
    // The whole list is made before its file is, so a refused name leaves no
    // half-written list behind.
    let lines = segments
        .iter()
        .map(|segment| concat_list_line(segment))
        .collect::<Result<String, String>>()?;
    let list_path = out.with_extension("concat.txt");
    {
        let mut list = std::fs::File::create(&list_path)
            .map_err(|err| format!("could not write the concat list: {err}"))?;
        list.write_all(lines.as_bytes())
            .map_err(|err| format!("could not write the concat list: {err}"))?;
    }
    let mut cmd = command(ffmpeg);
    cmd.args([
        "-hide_banner",
        "-v",
        "error",
        "-y",
        "-f",
        "concat",
        "-safe",
        "0",
        "-i",
    ])
    .arg(&list_path);
    cmd.args(["-map", "0", "-c", "copy"]).arg(out);
    let result = run_with_timeout(cmd, Duration::from_secs(10 * 60));
    let _ = std::fs::remove_file(&list_path);
    let result = result?;
    if !result.status.success() {
        let _ = std::fs::remove_file(out);
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!(
            "replay save failed ({}): {}",
            result.status,
            stderr.trim().chars().take(300).collect::<String>()
        ));
    }
    Ok(())
}

/// FFMETADATA value escaping: `=`, `;`, `#` and `\` are special, and a
/// newline would start a new key — labels are user-adjacent text (scene
/// names, rule names), so escape defensively.
fn ffmeta_escape(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    for c in label.chars() {
        match c {
            '=' | ';' | '#' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '\n' | '\r' => out.push(' '),
            other => out.push(other),
        }
    }
    out
}

/// The FFMETADATA chapter block for labeled markers `(ms, label)` — CAP-N44
/// typed markers carry their event label into the chapter titles. Each
/// chapter runs to the next marker (the last to `total_ms`, or +1 s).
fn ffmetadata_chapters(markers: &[(u64, String)], total_ms: Option<u64>) -> String {
    let mut text = String::from(";FFMETADATA1\n");
    for (index, (start, label)) in markers.iter().enumerate() {
        let end = markers
            .get(index + 1)
            .map(|(ms, _)| *ms)
            .or(total_ms.filter(|total| total > start))
            .unwrap_or(start + 1_000);
        text.push_str(&format!(
            "[CHAPTER]\nTIMEBASE=1/1000\nSTART={start}\nEND={end}\ntitle={}\n",
            ffmeta_escape(label)
        ));
    }
    text
}

/// Embed labeled markers as chapters into an **mkv** recording (TASK-610 +
/// CAP-N44): a stream-copy remux with the chapter metadata attached,
/// replacing the original file. Non-mkv containers get a sidecar (the app
/// writes it) — mp4 chapter atoms are not worth a full rewrite of a fresh
/// recording.
pub fn write_mkv_chapters(
    ffmpeg: &Ffmpeg,
    input: &Path,
    markers: &[(u64, String)],
    total_ms: Option<u64>,
) -> Result<(), String> {
    if markers.is_empty() {
        return Ok(());
    }
    if input.extension().and_then(|ext| ext.to_str()) != Some("mkv") {
        return Err("chapters embed into mkv recordings".to_string());
    }
    let meta_path = input.with_extension("ffmeta.txt");
    std::fs::write(&meta_path, ffmetadata_chapters(markers, total_ms))
        .map_err(|err| format!("could not write the chapter metadata: {err}"))?;
    let tmp_path = input.with_extension("chapters.tmp.mkv");

    let mut cmd = command(ffmpeg);
    cmd.args(["-hide_banner", "-v", "error", "-y", "-i"])
        .arg(input);
    cmd.args(["-f", "ffmetadata", "-i"]).arg(&meta_path);
    cmd.args(["-map", "0", "-map_chapters", "1", "-c", "copy"])
        .arg(&tmp_path);
    let result = run_with_timeout(cmd, Duration::from_secs(10 * 60));
    let _ = std::fs::remove_file(&meta_path);
    let result = result?;
    if !result.status.success() {
        let _ = std::fs::remove_file(&tmp_path);
        let stderr = String::from_utf8_lossy(&result.stderr);
        return Err(format!(
            "chapter embed failed ({}): {}",
            result.status,
            stderr.trim().chars().take(300).collect::<String>()
        ));
    }
    std::fs::rename(&tmp_path, input).map_err(|err| {
        let _ = std::fs::remove_file(&tmp_path);
        format!("could not replace the recording with its chaptered copy: {err}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapter_metadata_runs_each_marker_to_the_next() {
        let markers = vec![
            (5_000, "Marker 1".to_owned()),
            (12_000, "Scene: Gameplay".to_owned()),
        ];
        let text = ffmetadata_chapters(&markers, Some(30_000));
        assert!(text.starts_with(";FFMETADATA1"));
        assert!(text.contains("START=5000\nEND=12000\ntitle=Marker 1"));
        assert!(text.contains("START=12000\nEND=30000\ntitle=Scene: Gameplay"));
        // Without a known total, the last chapter gets a nominal second.
        let open_ended = ffmetadata_chapters(&[(7_000, "Marker 1".to_owned())], None);
        assert!(open_ended.contains("START=7000\nEND=8000"));
    }

    /// CAP-N44: labels are user-adjacent text (scene/rule names) — the
    /// FFMETADATA specials must not break the chapter block.
    #[test]
    fn chapter_titles_escape_ffmetadata_specials() {
        let markers = vec![(0, "Rule: a=b;c#d\\e\nnewline".to_owned())];
        let text = ffmetadata_chapters(&markers, None);
        assert!(
            text.contains("title=Rule: a\\=b\\;c\\#d\\\\e newline"),
            "specials escape, newlines flatten: {text}"
        );
    }

    /// S-31 (Gemini, 2026-12-01): the concat demuxer reads its list a line
    /// at a time, so a line break in a segment's name ended the quoted name
    /// and the rest became directives of its own (`file '…'` of anything,
    /// with `-safe 0`). Such a name is refused before the list is written.
    #[test]
    fn a_segment_name_with_a_line_break_is_refused() {
        let dir = std::env::temp_dir().join(format!("fcap-test-concat-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ffmpeg = Ffmpeg {
            path: dir.join("no-such-ffmpeg"),
            version: String::new(),
        };
        let bad = dir.join("a.ts\nfile '/elsewhere/secret.ts'");
        let err = concat_copy(&ffmpeg, &[bad], &dir.join("out.mp4")).unwrap_err();
        assert!(err.contains("line break"), "{err}");
    }

    #[test]
    fn concat_list_lines_escape_quotes() {
        assert_eq!(
            concat_list_line(Path::new("C:/tmp/replay-000000001.ts")).unwrap(),
            "file 'C:/tmp/replay-000000001.ts'\n"
        );
        assert_eq!(
            concat_list_line(Path::new("/tmp/it's here.ts")).unwrap(),
            "file '/tmp/it'\\''s here.ts'\n"
        );
    }

    #[test]
    fn concat_of_nothing_is_refused() {
        let fake = Ffmpeg {
            path: PathBuf::from("ffmpeg-not-real"),
            version: "test".to_string(),
        };
        let err = concat_copy(&fake, &[], Path::new("out.mkv")).unwrap_err();
        assert!(err.contains("empty"));
    }

    #[test]
    fn sibling_names_avoid_collisions() {
        let dir = std::env::temp_dir().join(format!(
            "fcap-remux-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let input = dir.join("take.mkv");
        std::fs::write(&input, b"x").expect("write");

        let first = unique_mp4_sibling(&input);
        assert_eq!(first.file_name().unwrap(), "take.mp4");
        std::fs::write(&first, b"x").expect("write");
        let second = unique_mp4_sibling(&input);
        assert_eq!(second.file_name().unwrap(), "take (2).mp4");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn non_mkv_inputs_are_refused() {
        let fake = Ffmpeg {
            path: PathBuf::from("ffmpeg-not-real"),
            version: "test".to_string(),
        };
        let err = remux_to_mp4(&fake, Path::new("clip.mp4")).unwrap_err();
        assert!(err.contains("mkv"));
    }

    #[test]
    fn repaired_names_keep_the_extension_and_avoid_collisions() {
        let dir = std::env::temp_dir().join(format!(
            "fcap-repair-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let input = dir.join("take.mp4");
        std::fs::write(&input, b"x").expect("write");

        let first = repaired_sibling(&input);
        assert_eq!(first.file_name().unwrap(), "take (repaired).mp4");
        std::fs::write(&first, b"x").expect("write");
        let second = repaired_sibling(&input);
        assert_eq!(second.file_name().unwrap(), "take (repaired 2).mp4");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn frec_needs_no_repair_and_says_so() {
        let fake = Ffmpeg {
            path: PathBuf::from("ffmpeg-not-real"),
            version: "test".to_string(),
        };
        let err = repair_recording(&fake, Path::new("take.frec")).unwrap_err();
        assert!(err.contains("crash-safe by design"));
    }

    #[test]
    fn normalize_refuses_frec_and_non_wire_inputs() {
        let fake = Ffmpeg {
            path: PathBuf::from("ffmpeg-not-real"),
            version: "test".to_string(),
        };
        let frec = normalize_loudness(&fake, Path::new("take.frec"), -16.0, -1.0).unwrap_err();
        assert!(frec.contains(".frec"));
        let other = normalize_loudness(&fake, Path::new("take.wav"), -16.0, -1.0).unwrap_err();
        assert!(other.contains("mp4/mkv/mov/webm"));
    }

    #[test]
    fn suffixed_siblings_avoid_collisions() {
        let dir = std::env::temp_dir().join(format!(
            "fcap-norm-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let input = dir.join("take.mp4");
        std::fs::write(&input, b"x").expect("write");
        let first = suffixed_sibling(&input, "normalized");
        assert_eq!(first.file_name().unwrap(), "take (normalized).mp4");
        std::fs::write(&first, b"x").expect("write");
        let second = suffixed_sibling(&input, "normalized");
        assert_eq!(second.file_name().unwrap(), "take (normalized 2).mp4");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
