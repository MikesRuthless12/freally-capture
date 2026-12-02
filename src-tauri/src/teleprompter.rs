//! Teleprompter (CAP-N58): a smooth-scrolling script shared across surfaces.
//!
//! One session-scoped state holds the script, scroll speed, font size, and
//! mirror flag, plus a **lazily computed** scroll offset — `base_offset` at the
//! last control change, advanced by `speed × elapsed` while playing (an
//! `Instant`, so no timer thread and pause reads the exact position). Every
//! surface — the dock, a fullscreen projector, and the LAN panel — reads the
//! same state and animates locally between control changes, resyncing whenever
//! a `teleprompter` event fires. Scroll is controllable from the dock, hotkeys,
//! MIDI/OSC, and the LAN panel (the shared command allowlist).
//!
//! Offset is measured in **lines** (line-heights); each surface maps it to
//! pixels via its own font size, so a bigger projector scrolls the same text at
//! the same reading pace. The script is session-scoped (not persisted).

use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};

/// A script this big is almost certainly a paste error — cap the allocation.
const MAX_SCRIPT: usize = 200_000;
/// Scroll speed is in **characters per second** (a real reading pace) so a long
/// wrapped paragraph reads sanely; it used to be typed-lines/sec, which raced on
/// paragraphs that wrap to many on-screen rows.
const MIN_SPEED: f32 = 1.0;
const MAX_SPEED: f32 = 60.0;
const MIN_FONT: f32 = 12.0;
const MAX_FONT: f32 = 240.0;
/// Multiplier applied by the faster/slower control steps.
const SPEED_STEP: f32 = 1.25;
/// Characters jumped by a single rewind/forward step ("a little bit at a time").
const STEP_CHARS: f32 = 5.0;
/// A ` -- ` caesura pauses the scroll this long by default (seconds).
const CAESURA_DEFAULT_SECS: f32 = 0.75;
/// Cap one caesura pause so a paste error can't wedge the scroll.
const CAESURA_MAX_SECS: f32 = 30.0;
/// The user-settable default-pause range for a bare ` -- ` (the operator slider).
const CAESURA_MIN_DEFAULT: f32 = 0.75;
const CAESURA_MAX_DEFAULT: f32 = 2.0;
/// Max start-countdown pre-roll (seconds) before scrolling begins.
const COUNTDOWN_MAX: f32 = 10.0;

/// A parsed caesura: a spot where the scroll crawls slowly (pausing), lighting
/// the two dashes one at a time. Positions are in the same `offset` unit the
/// scroll uses -- a GLOBAL visible-character index -- so the timing is one
/// uniform piecewise function that survives line wrapping.
#[derive(Debug, Clone, Copy)]
struct Caesura {
    /// Scroll offset (visible-char index) where the pause begins.
    pos: f32,
    /// Token width in characters (the two dashes we crawl across).
    width: f32,
    /// Pause length in seconds.
    dur: f32,
}

/// Find inline ` -- ` caesuras: exactly two dashes fenced by a space, a newline,
/// or the text edge on each side, with an optional trailing pause length in
/// seconds (` -- ` uses the default; ` --2 ` / ` --0.5 ` set their own). Positions
/// are GLOBAL visible-char indices -- newlines are NOT counted, matching the UI's
/// per-character `data-ch` spans exactly.
fn parse_caesuras(script: &str, default_secs: f32) -> Vec<Caesura> {
    let chars: Vec<char> = script.chars().collect();
    let n = chars.len();
    // Newline as a char value (10), written without a `\n` literal on purpose.
    let is_nl = |c: char| c as u32 == 10;
    let mut out = Vec::new();
    let mut vis = 0usize; // visible-char index (newlines excluded)
    let mut i = 0;
    while i < n {
        if is_nl(chars[i]) {
            i += 1;
            continue;
        }
        let fenced_before = i == 0 || chars[i - 1] == ' ' || is_nl(chars[i - 1]);
        if fenced_before && chars[i] == '-' && i + 1 < n && chars[i + 1] == '-' {
            let mut j = i;
            while j < n && chars[j] == '-' {
                j += 1;
            }
            if j - i == 2 {
                let num_start = j;
                while j < n && (chars[j].is_ascii_digit() || chars[j] == '.') {
                    j += 1;
                }
                let fenced_after = j >= n || chars[j] == ' ' || is_nl(chars[j]);
                if fenced_after {
                    let num: String = chars[num_start..j].iter().collect();
                    let dur = num
                        .parse::<f32>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .map(|v| v.clamp(0.0, CAESURA_MAX_SECS))
                        .unwrap_or(default_secs);
                    out.push(Caesura {
                        pos: vis as f32,
                        width: 2.0,
                        dur,
                    });
                    vis += j - i; // consumed dashes + digits are all visible chars
                    i = j;
                    continue;
                }
            }
        }
        vis += 1;
        i += 1;
    }
    out
}

struct Inner {
    script: String,
    /// Scroll speed in lines per second.
    speed: f32,
    /// Reading font size in px (the reference the dock/projector scale from).
    font_size: f32,
    /// Mirror horizontally (for a beam-splitter teleprompter glass).
    mirror: bool,
    /// Scroll offset (lines) at the last control change.
    base_offset: f32,
    /// `Some(play-start instant)` while playing; `None` when paused.
    play_started: Option<Instant>,
    /// The default pause (seconds) a bare ` -- ` uses — operator-settable.
    caesura_default: f32,
    /// Caesuras parsed from the current script (sorted by position), where the
    /// scroll crawls slowly to make a pause. Recomputed on script/default change.
    caesuras: Vec<Caesura>,
    /// Total visible characters (newlines excluded); the scroll caps here so the
    /// offset stops at the last line instead of counting past the end.
    total_chars: f32,
    /// Start-countdown pre-roll (seconds) before scrolling begins; 0 = off.
    countdown_secs: f32,
    /// Countdown remaining baked into the CURRENT play session (seconds): the
    /// scroll clock ignores its first `lead_in` seconds, so every surface shows
    /// the same pre-roll and then begins scrolling in sync.
    lead_in: f32,
}

impl Inner {
    /// The current scroll offset (lines): the base plus what has scrolled since
    /// play began, or just the base while paused. Caesuras insert flat crawls:
    /// scrolling proceeds at `speed`, but each caesura region (its two dashes) is
    /// traversed over its `dur` seconds instead — a fixed-time pause regardless
    /// of speed, during which the sweep lights the dashes one at a time. The UI
    /// mirrors this exact function so every surface animates in step.
    fn offset(&self) -> f32 {
        let Some(started) = self.play_started else {
            return self.base_offset.min(self.total_chars);
        };
        let s = self.speed.max(1e-4);
        let mut off = self.base_offset;
        // The scroll clock ignores the first `lead_in` seconds — the pre-roll
        // countdown — so scrolling holds at `base_offset` until it elapses.
        let mut rem = (started.elapsed().as_secs_f32() - self.lead_in).max(0.0);
        for c in &self.caesuras {
            let end = c.pos + c.width;
            if end <= off {
                continue; // already scrolled past this caesura
            }
            // Scroll normally up to the caesura start (when we're before it).
            if c.pos > off {
                let t = (c.pos - off) / s;
                if rem < t {
                    return off + rem * s;
                }
                rem -= t;
                off = c.pos;
            }
            // Crawl across the remaining part of the region over `dur` seconds.
            let w = c.width.max(1e-6);
            let crawl_time = c.dur * ((end - off) / w);
            if rem < crawl_time {
                return off + (w / c.dur.max(1e-6)) * rem;
            }
            rem -= crawl_time;
            off = end;
        }
        (off + rem * s).min(self.total_chars)
    }

    /// Freeze the current offset into `base_offset` and restart the play clock,
    /// so a change to `speed` (or a resume) is continuous.
    fn rebase(&mut self) {
        self.base_offset = self.offset().max(0.0);
        if let Some(started) = self.play_started {
            // Preserve the remaining pre-roll across a mid-countdown change.
            self.lead_in = (self.lead_in - started.elapsed().as_secs_f32()).max(0.0);
            self.play_started = Some(Instant::now());
        }
    }

    /// Seconds left in the current start-countdown pre-roll (0 when not counting).
    fn countdown_remaining(&self) -> f32 {
        match self.play_started {
            Some(started) => (self.lead_in - started.elapsed().as_secs_f32()).max(0.0),
            None => 0.0,
        }
    }

    /// Stop scrolling, freezing the exact current position.
    fn pause(&mut self) {
        if self.play_started.is_some() {
            self.base_offset = self.offset().max(0.0);
            self.play_started = None;
        }
    }

    /// Start scrolling from the current position (continuous from a pause).
    fn resume(&mut self) {
        if self.play_started.is_none() {
            self.rebase();
            // A start countdown runs only when beginning a take from the top.
            self.lead_in = if self.base_offset <= 0.0 {
                self.countdown_secs
            } else {
                0.0
            };
            self.play_started = Some(Instant::now());
        }
    }

    /// Jump back to the top, keeping the play/pause state.
    fn rewind(&mut self) {
        self.base_offset = 0.0;
        if self.play_started.is_some() {
            self.play_started = Some(Instant::now());
        }
    }
}

/// Managed state: the shared teleprompter every surface renders.
pub struct TeleprompterState {
    inner: Mutex<Inner>,
}

/// The teleprompter snapshot every surface renders (emitted on every change).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeleprompterDto {
    pub script: String,
    pub speed: f32,
    pub font_size: f32,
    pub mirror: bool,
    /// Current scroll offset in lines (each surface maps it to pixels).
    pub offset: f32,
    pub playing: bool,
    /// The default pause (seconds) a bare ` -- ` caesura uses.
    pub caesura_secs: f32,
    /// Start-countdown pre-roll (seconds) before scrolling; 0 = off.
    pub countdown_secs: f32,
    /// Seconds remaining in the current start countdown (0 when not counting).
    pub countdown_remaining: f32,
}

impl TeleprompterState {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner {
                script: String::new(),
                speed: 12.0,
                font_size: 48.0,
                mirror: false,
                base_offset: 0.0,
                play_started: None,
                caesura_default: CAESURA_DEFAULT_SECS,
                caesuras: Vec::new(),
                total_chars: 0.0,
                countdown_secs: 0.0,
                lead_in: 0.0,
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The current snapshot for a surface to render.
    pub fn dto(&self) -> TeleprompterDto {
        let inner = self.lock();
        TeleprompterDto {
            script: inner.script.clone(),
            speed: inner.speed,
            font_size: inner.font_size,
            mirror: inner.mirror,
            offset: inner.offset().max(0.0),
            playing: inner.play_started.is_some(),
            caesura_secs: inner.caesura_default,
            countdown_secs: inner.countdown_secs,
            countdown_remaining: inner.countdown_remaining(),
        }
    }

    /// Replace the script (truncated to the cap) and rewind to the top.
    pub fn set_script(&self, text: String) {
        let mut inner = self.lock();
        inner.script = if text.len() > MAX_SCRIPT {
            text.chars().take(MAX_SCRIPT).collect()
        } else {
            text
        };
        inner.caesuras = parse_caesuras(&inner.script, inner.caesura_default);
        inner.total_chars = inner.script.chars().filter(|&c| c as u32 != 10).count() as f32;
        inner.rewind();
    }

    /// Set the default pause (seconds) a bare ` -- ` uses (clamped to the slider
    /// range) and re-parse so existing bare caesuras adopt the new length.
    pub fn set_caesura_secs(&self, secs: f32) {
        let mut inner = self.lock();
        // Freeze the current position first so re-timing the caesuras mid-play is
        // continuous (no visible jump), mirroring set_speed.
        inner.rebase();
        inner.caesura_default = crate::numbers::clamp_finite(
            secs,
            CAESURA_MIN_DEFAULT,
            CAESURA_MAX_DEFAULT,
            inner.caesura_default,
        );
        inner.caesuras = parse_caesuras(&inner.script, inner.caesura_default);
    }

    /// Set the start-countdown pre-roll (seconds) before scrolling; 0 disables it.
    /// Takes effect on the next play from the top (an in-progress take is
    /// unaffected).
    pub fn set_countdown(&self, secs: f32) {
        let mut inner = self.lock();
        inner.countdown_secs =
            crate::numbers::clamp_finite(secs, 0.0, COUNTDOWN_MAX, inner.countdown_secs);
    }

    pub fn set_speed(&self, speed: f32) {
        let mut inner = self.lock();
        inner.rebase();
        inner.speed = crate::numbers::clamp_finite(speed, MIN_SPEED, MAX_SPEED, inner.speed);
    }

    pub fn set_font(&self, font_size: f32) {
        let mut inner = self.lock();
        inner.font_size =
            crate::numbers::clamp_finite(font_size, MIN_FONT, MAX_FONT, inner.font_size);
    }

    pub fn set_mirror(&self, mirror: bool) {
        self.lock().mirror = mirror;
    }

    /// Apply a control action (play / pause / toggle / faster / slower / top).
    /// `value` is the target speed for `setSpeed`.
    pub fn apply(&self, action: &str, value: Option<f32>) -> Result<(), String> {
        let mut inner = self.lock();
        match action {
            "play" | "start" => inner.resume(),
            "pause" | "stop" => inner.pause(),
            "toggle" => {
                if inner.play_started.is_some() {
                    inner.pause();
                } else {
                    inner.resume();
                }
            }
            "faster" => {
                inner.rebase();
                inner.speed = (inner.speed * SPEED_STEP).clamp(MIN_SPEED, MAX_SPEED);
            }
            "slower" => {
                inner.rebase();
                inner.speed = (inner.speed / SPEED_STEP).clamp(MIN_SPEED, MAX_SPEED);
            }
            "setSpeed" => {
                let v = value.ok_or("setSpeed needs a value")?;
                inner.rebase();
                inner.speed = crate::numbers::clamp_finite(v, MIN_SPEED, MAX_SPEED, inner.speed);
            }
            // Nudge the reading position a little without changing play state
            // (rewind/fast-forward "a little bit at a time"). `value` overrides
            // the default step (lines); negative steps back.
            "stepBack" => {
                inner.rebase();
                let step = value.filter(|v| v.is_finite()).unwrap_or(STEP_CHARS);
                inner.base_offset = (inner.base_offset - step.abs()).max(0.0);
            }
            "stepForward" => {
                inner.rebase();
                let step = value.filter(|v| v.is_finite()).unwrap_or(STEP_CHARS);
                inner.base_offset = (inner.base_offset + step.abs()).min(inner.total_chars);
            }
            // Jump to an absolute scroll position (lines from the top) — the
            // seek bar's scrubber. Keeps the play/pause state; a playing scroll
            // continues from where it was dropped.
            "seek" => {
                let v = value.ok_or("seek needs a value")?;
                inner.base_offset =
                    crate::numbers::clamp_finite(v, 0.0, inner.total_chars, inner.base_offset);
                // Scrubbing cancels any remaining start-countdown pre-roll, so the
                // scroll resumes from the seeked position instead of re-holding and
                // flashing the countdown again.
                inner.lead_in = 0.0;
                if inner.play_started.is_some() {
                    inner.play_started = Some(Instant::now());
                }
            }
            "top" | "reset" | "rewind" => inner.rewind(),
            other => return Err(format!("unknown teleprompter action: {other}")),
        }
        Ok(())
    }
}

impl Default for TeleprompterState {
    fn default() -> Self {
        Self::new()
    }
}

/// Emit the current snapshot so every surface resyncs.
fn broadcast<R: Runtime>(app: &AppHandle<R>) {
    let dto = app.state::<TeleprompterState>().dto();
    if let Err(err) = app.emit("teleprompter", dto) {
        eprintln!("teleprompter: emit failed: {err}");
    }
}

/// The control entry point shared by hotkeys, MIDI/OSC, and the LAN panel
/// (through the command allowlist). Applies the action and broadcasts.
pub fn control<R: Runtime>(
    app: &AppHandle<R>,
    action: &str,
    value: Option<f32>,
) -> Result<(), String> {
    app.state::<TeleprompterState>().apply(action, value)?;
    broadcast(app);
    Ok(())
}

// -- commands -----------------------------------------------------------------

/// The current teleprompter snapshot (a surface's initial read).
#[tauri::command]
pub fn teleprompter_get(state: tauri::State<'_, TeleprompterState>) -> TeleprompterDto {
    state.dto()
}

#[tauri::command]
pub fn teleprompter_set_script(
    app: AppHandle,
    state: tauri::State<'_, TeleprompterState>,
    text: String,
) {
    state.set_script(text);
    broadcast(&app);
}

#[tauri::command]
pub fn teleprompter_set_speed(
    app: AppHandle,
    state: tauri::State<'_, TeleprompterState>,
    speed: f32,
) {
    state.set_speed(speed);
    broadcast(&app);
}

#[tauri::command]
pub fn teleprompter_set_font(
    app: AppHandle,
    state: tauri::State<'_, TeleprompterState>,
    size: f32,
) {
    state.set_font(size);
    broadcast(&app);
}

#[tauri::command]
pub fn teleprompter_set_mirror(
    app: AppHandle,
    state: tauri::State<'_, TeleprompterState>,
    mirror: bool,
) {
    state.set_mirror(mirror);
    broadcast(&app);
}

#[tauri::command]
pub fn teleprompter_set_caesura(
    app: AppHandle,
    state: tauri::State<'_, TeleprompterState>,
    secs: f32,
) {
    state.set_caesura_secs(secs);
    broadcast(&app);
}

#[tauri::command]
pub fn teleprompter_set_countdown(
    app: AppHandle,
    state: tauri::State<'_, TeleprompterState>,
    secs: f32,
) {
    state.set_countdown(secs);
    broadcast(&app);
}

/// Play / pause / toggle / faster / slower / top — also reachable from the
/// command allowlist (hotkeys, MIDI, OSC, LAN panel).
#[tauri::command]
pub fn teleprompter_control(
    app: AppHandle,
    action: String,
    value: Option<f32>,
) -> Result<(), String> {
    control(&app, &action, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-40 (Gemini, 2026-12-01): NaN passes through `clamp`, so a NaN from
    /// the window became the scroll speed or the position, and the
    /// teleprompter scrolled nowhere, for good.
    #[test]
    fn a_number_that_is_not_finite_changes_nothing() {
        let s = TeleprompterState::new();
        s.set_script("a".repeat(100));
        s.set_speed(10.0);
        s.set_speed(f32::NAN);
        s.set_font(f32::INFINITY);
        s.apply("setSpeed", Some(f32::NAN)).unwrap();
        s.apply("seek", Some(f32::NAN)).unwrap();
        s.apply("stepForward", Some(f32::NAN)).unwrap();
        let dto = s.dto();
        assert_eq!(dto.speed, 10.0);
        assert!(dto.font_size.is_finite());
        assert!(dto.offset.is_finite());
        assert!(dto.offset < 100.0, "a NaN step is not a jump to the end");
    }

    #[test]
    fn play_advances_and_pause_freezes() {
        let s = TeleprompterState::new();
        s.set_script("a".repeat(100));
        s.set_speed(10.0);
        assert_eq!(s.dto().offset, 0.0);
        s.apply("play", None).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));
        let mid = s.dto().offset;
        assert!(mid > 0.0, "playing advances the offset");
        s.apply("pause", None).unwrap();
        let paused = s.dto().offset;
        std::thread::sleep(std::time::Duration::from_millis(30));
        assert_eq!(s.dto().offset, paused, "paused offset is frozen");
        assert!(paused >= mid);
    }

    #[test]
    fn top_rewinds_and_toggle_flips() {
        let s = TeleprompterState::new();
        s.apply("play", None).unwrap();
        assert!(s.dto().playing);
        s.apply("toggle", None).unwrap();
        assert!(!s.dto().playing, "toggle pauses");
        s.apply("top", None).unwrap();
        assert_eq!(s.dto().offset, 0.0);
    }

    #[test]
    fn speed_steps_stay_bounded_and_continuous() {
        let s = TeleprompterState::new();
        for _ in 0..40 {
            s.apply("faster", None).unwrap();
        }
        assert!(s.dto().speed <= MAX_SPEED);
        for _ in 0..80 {
            s.apply("slower", None).unwrap();
        }
        assert!(s.dto().speed >= MIN_SPEED);
    }

    #[test]
    fn set_script_caps_length_and_rewinds() {
        let s = TeleprompterState::new();
        s.set_script("a".repeat(500));
        // Scroll a little, then pause at a nonzero offset.
        s.apply("play", None).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        s.apply("pause", None).unwrap();
        assert!(s.dto().offset > 0.0, "scrolled to a nonzero offset");
        // A new script rewinds to the top — checked while paused, so the
        // assertion is exact and free of any scheduling-timing dependency.
        s.set_script("x".repeat(MAX_SCRIPT + 1000));
        assert_eq!(s.dto().script.len(), MAX_SCRIPT);
        assert_eq!(s.dto().offset, 0.0, "a new script rewinds to the top");
    }

    #[test]
    fn step_nudges_position_and_clamps_at_top() {
        let s = TeleprompterState::new();
        s.set_script("a".repeat(100));
        // Forward twice, then back once — net one step forward.
        s.apply("stepForward", None).unwrap();
        s.apply("stepForward", None).unwrap();
        let after_two = s.dto().offset;
        assert!(after_two > 0.0, "stepForward advances the offset");
        s.apply("stepBack", None).unwrap();
        assert!(s.dto().offset < after_two, "stepBack retreats the offset");
        // Stepping back past the top clamps at 0, never negative.
        for _ in 0..10 {
            s.apply("stepBack", None).unwrap();
        }
        assert_eq!(s.dto().offset, 0.0, "stepBack clamps at the top");
    }

    #[test]
    fn parses_inline_caesuras() {
        let d = CAESURA_DEFAULT_SECS;
        // Default duration; position = dash column / line length.
        let cs = parse_caesuras("aaaaa -- bbbbb", d);
        assert_eq!(cs.len(), 1);
        // "aaaaa " = 6 visible chars, so the first dash is at visible index 6.
        assert!((cs[0].pos - 6.0).abs() < 1e-4);
        assert!((cs[0].dur - d).abs() < 1e-6);

        // Custom seconds override the default.
        assert!((parse_caesuras("go --2 stop", d)[0].dur - 2.0).abs() < 1e-6);
        assert!((parse_caesuras("go --0.5 stop", d)[0].dur - 0.5).abs() < 1e-6);

        // A bare caesura adopts whatever default it's given.
        assert!((parse_caesuras("a -- b", 1.5)[0].dur - 1.5).abs() < 1e-6);

        // NOT caesuras: bullets, hyphenated words, three dashes, unfenced.
        assert!(parse_caesuras("- a bullet line", d).is_empty());
        assert!(parse_caesuras("well-known term", d).is_empty());
        assert!(parse_caesuras("a --- b", d).is_empty());
        assert!(parse_caesuras("a--b", d).is_empty());

        // Line edges count as a fence; the second line indexes correctly.
        let cs = parse_caesuras("-- first\nlast --", d);
        assert_eq!(cs.len(), 2);
        // Global visible-char indices (the newline is not counted): "-- first" is
        // 8 visible chars (0..7), then "last " → the second "--" starts at 13.
        assert_eq!(cs[0].pos.floor() as i32, 0);
        assert_eq!(cs[1].pos.floor() as i32, 13);
    }

    #[test]
    fn caesura_makes_the_end_take_longer() {
        // The same text reaches the end later when it contains a caesura pause.
        let plain = TeleprompterState::new();
        plain.set_speed(40.0);
        plain.set_script("aaaaaaaa bbbbbbbb".to_string());
        let cae = TeleprompterState::new();
        cae.set_speed(40.0);
        cae.set_script("aaaaaaaa --2 bbbbbbbb".to_string());
        // Advance both a fixed wall-time; the caesura one should lag (it dwells).
        plain.apply("play", None).unwrap();
        cae.apply("play", None).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(
            cae.dto().offset < plain.dto().offset,
            "the caesura scroll dwells and falls behind"
        );
    }

    #[test]
    fn unknown_action_is_refused() {
        let s = TeleprompterState::new();
        assert!(s.apply("explode", None).is_err());
    }

    #[test]
    fn countdown_holds_the_scroll_then_releases_it() {
        let s = TeleprompterState::new();
        s.set_script("a".repeat(200));
        s.set_speed(40.0);
        s.set_countdown(0.2); // 200ms pre-roll
        s.apply("play", None).unwrap();
        // Right after play: counting down, no scroll yet.
        assert_eq!(s.dto().offset, 0.0, "no scroll during the countdown");
        assert!(s.dto().playing, "the take is engaged during the countdown");
        assert!(
            s.dto().countdown_remaining > 0.0,
            "the countdown is ticking down"
        );
        // After the pre-roll elapses, scrolling begins and the countdown is done.
        std::thread::sleep(std::time::Duration::from_millis(320));
        assert!(s.dto().offset > 0.0, "scrolls once the countdown elapses");
        assert_eq!(s.dto().countdown_remaining, 0.0, "countdown finished");
    }

    #[test]
    fn countdown_only_runs_from_the_top() {
        let s = TeleprompterState::new();
        s.set_script("a".repeat(200));
        s.set_speed(40.0);
        s.set_countdown(5.0);
        // Nudge off the top, then play: no pre-roll when resuming mid-script.
        s.apply("stepForward", None).unwrap();
        s.apply("play", None).unwrap();
        assert_eq!(
            s.dto().countdown_remaining,
            0.0,
            "resuming mid-script skips the countdown"
        );
    }
}
