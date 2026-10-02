//! The bug report (owner, 2026-10-01): an error the app made, or a crash,
//! offered to the person as a report on Freally Capture's report page — and
//! the local crash loop that gets a dying studio back on screen.
//!
//! `freally-report` (Freally MIDI Master's shared crate, tag `shared-v7`) makes
//! the report — the facts, signed with HMAC-SHA-256, as the report page's
//! address — and keeps a panic for the next launch. This module decides
//! **when** Capture offers one. It is MIDI Master's port of Freally Flipcopy's
//! `report.rs` (a bridge whose errors are sentences, not keys) onto Capture's
//! Tauri commands:
//!
//! - ⛔ **Only for a failure of the app, never a refusal or the world.** Every
//!   `Err(String)` a command answers with is a refusal — no camera connected,
//!   a stream key the service rejected, a full disk, an encoder the person
//!   picked that this machine does not offer — *unless* it was made by
//!   [`fault`] (or [`task_failed`], or [`fault_unless_disk_full`]), which are
//!   called only where Capture itself failed: an encoder it could not start, a
//!   recording it could not write or finalize, a capture pipeline that broke, a
//!   worker it started that died. [`REPORTABLE`] is the one list of what those
//!   are, `the_reportable_faults_are_the_apps_failures` pins it by name, and
//!   `every_reportable_fault_is_made_somewhere` holds each to a real call site.
//! - ⛔ **The page holds an id, never the facts.** [`fault`] is
//!   `#[track_caller]`: where the error was made (`file:line:col`) is kept here,
//!   in a bounded ledger of recent faults ([`MAX_FAULTS`]). The page asks for
//!   the id of the words it is showing (`bug_report_find`) and opens it by that
//!   id (`bug_report_open`); this signs what the ledger holds. The location
//!   always comes from Rust — a page cannot forge where the app failed.
//! - ⛔ **A build without a key offers nothing** ([`Key::from_build`]): every
//!   development and CI build has none, so no fault is recorded, no Report
//!   button appears and no crash is kept. Only `scripts/release-build.mjs`
//!   builds with one.
//! - ⛔ **Nothing before the EULA is accepted.** Every command answers as a
//!   keyless build would until the current agreement is accepted, so the gate
//!   never sits under a Report button or a crash banner.
//! - ⛔ **Nothing is sent, and there is no network code here.** Reporting asks
//!   the operating system to open the report page in the person's browser
//!   (`freally_report::open`, which refuses every address but the report
//!   site's); the page shows the facts read-only and only the person presses
//!   Send. The old GitHub-issue / Gmail / `mailto:` paths are gone.
//!
//! ⚠ **No panic is caught here, and that is Capture's, not an omission.**
//! Flipcopy builds `panic = "unwind"` and turns a panic it catches on a worker
//! thread into a fault. This workspace builds release `panic = "abort"` (the
//! root `Cargo.toml`), and a keyed build is always a release build — so in
//! every build that can report, a panic is a crash: the hook [`keep_crashes`]
//! installs keeps it, and the next launch offers it (`bug_report_pending`).
//!
//! # The crash loop (local, unchanged in spirit)
//!
//! A dying studio cannot show its own error window — the webview is going away
//! with it. So the panic hook spawns **this same executable** as a tiny
//! Tauri-free helper (`--crash-notice <pid>`), then lets the process die. The
//! helper shows a native "stopped unexpectedly" message box, waits for the
//! crashed process to actually exit, and relaunches the studio, where the crash
//! banner offers the report (keyed builds only).
//!
//! The notice fires **only when a panic is guaranteed to be fatal** — release
//! builds set `panic = "abort"`. Under `unwind` (debug) a worker-thread panic
//! leaves the app running, and a "restart?" box would be a lie.
//!
//! The panic hook also keeps a **scrubbed** crash text on this machine (newest
//! [`KEEP_CRASH_TEXTS`] only): it is the "logs" of the user-initiated
//! diagnostics bundle (`diagnostics.rs`), which never leaves the machine either.
//!
//! To drill the loop on demand, launch with `--test-crash` (see
//! [`arm_test_crash`]). There is deliberately **no button and no IPC command**
//! for it — a "crash the app" control has no business shipping in a live
//! studio.
//!
//! The message box is native on every OS: `MessageBoxW` on Windows, `NSAlert` on
//! macOS, and GTK3 on Linux. `rfd` is pinned to `default-features = false,
//! features = ["gtk3"]` to match `tauri-plugin-dialog` — cargo unions features
//! across the graph, and rfd's build script aborts outright if both `gtk3` and
//! `xdg-portal` end up enabled. If the dialog cannot open at all, `rfd` reports
//! `Cancel` — indistinguishable from the user declining — so the studio simply
//! stays closed; the crash is on disk either way and the next launch offers it.

use std::collections::VecDeque;
use std::fmt::Display;
use std::io;
use std::panic::Location;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use freally_report::{crash, Facts, Key, Kind};
use serde::Serialize;
use tauri::State;

use crate::settings::SettingsStore;

/// The product's slug on the report page and in the backend.
pub const SLUG: &str = "capture";

/// The most faults kept for `bug_report_open`; the oldest goes first.
pub const MAX_FAULTS: usize = 16;

/// What a report says Capture was running as — a desktop app, never a plugin.
const HOST: &str = "standalone";

/// `debug` or `release`: what a report says this build is.
pub const BUILD: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "release"
};

/// What a report says a fault was — the `type` on the report page.
pub mod faults {
    /// A worker the app started — a command's blocking task, an export or
    /// download thread — died or could not be started at all.
    pub const TASK_FAILED: &str = "task.failed";
    /// An encoder the app could not start, or one that took a stream down.
    pub const ENCODER_FAILED: &str = "encoder.failed";
    /// A recording (or a saved replay) the app could not create, write or
    /// finalize — never one a full disk stopped.
    pub const RECORDING_FAILED: &str = "recording.failed";
    /// The OS capture pipeline failed under a source (`CaptureError::Backend`)
    /// — never a missing, denied or unsupported source.
    pub const CAPTURE_FAILED: &str = "capture.failed";
    /// An export, trim, remux or normalize of the app's own recording failed.
    pub const EXPORT_FAILED: &str = "export.failed";
    /// A file of the app's own it could not save (the settings).
    pub const NOT_SAVED: &str = "files.notSaved";
}

/// ⛔ **The faults that are the app's failures** — the only errors that offer a
/// Report button. Every other error a command answers with is a refusal or the
/// world and never offers one.
pub const REPORTABLE: [&str; 6] = [
    faults::TASK_FAILED,
    faults::ENCODER_FAILED,
    faults::RECORDING_FAILED,
    faults::CAPTURE_FAILED,
    faults::EXPORT_FAILED,
    faults::NOT_SAVED,
];

/// Whether `error_type` is one of the app's failures.
pub fn reportable(error_type: &str) -> bool {
    REPORTABLE.contains(&error_type)
}

/// The key this build was made with — `FREALLY_REPORT_KEY` at compile time,
/// which only `scripts/release-build.mjs` sets — read once.
pub fn build_key() -> Option<Key> {
    static KEY: OnceLock<Option<Key>> = OnceLock::new();
    KEY.get_or_init(|| Key::from_build(option_env!("FREALLY_REPORT_KEY")))
        .clone()
}

/// The facts every report from this build shares.
fn facts() -> Facts {
    Facts::new(SLUG, env!("CARGO_PKG_VERSION"), BUILD, HOST)
}

/// Where crashes are kept: the pending report (`crash-pending.json`) and the
/// local scrubbed crash texts (`crash-<ms>.txt`) share this one folder; each
/// half reads only its own file names.
fn crash_dir() -> Option<PathBuf> {
    crate::paths::data_dir().map(|dir| dir.join("crash-reports"))
}

/// ⛔ **Keep every panic for the next launch** — in a build that can report
/// one, with a folder to keep it in. Called from `main` **after**
/// [`install_panic_hook`], which chains the logging hook: this chains both, so
/// a panic writes the pending report, then the local crash text (and spawns the
/// crash notice), then the log line.
pub fn keep_crashes() {
    if build_key().is_none() {
        return;
    }
    if let Some(dir) = crash_dir() {
        crash::install(&dir, facts());
    }
}

/// A crash kept from an earlier run (`bug_report_pending`), for the banner
/// that offers to report it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingCrash {
    pub message: String,
    /// Where it panicked, `file:line:col`, with no local path in it.
    pub location: String,
    /// Unix seconds.
    pub time: u64,
}

/// A fault the page was shown, kept so `bug_report_open` can sign it.
#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    pub id: u32,
    /// The words the page was given — what `bug_report_find` matches.
    pub shown: String,
    pub facts: Facts,
}

/// How a report page is opened: the OS's browser, or a test's recorder.
pub type Opener = Arc<dyn Fn(&str) -> io::Result<()> + Send + Sync>;

/// The faults this process made, and the key that signs them.
///
/// ⚠ **One ledger for the process ([`global`]).** A fault is made deep inside
/// a recording, an export or the render loop, none of which hold the Tauri
/// state — and nothing in a fault belongs to one window.
pub struct Reports {
    key: Option<Key>,
    /// Where a crash is kept (`crash-pending.json`).
    crash_dir: Option<PathBuf>,
    faults: Mutex<VecDeque<Fault>>,
    next: AtomicU32,
    open: Opener,
}

/// ⛔ Never the key: a `Debug` must not print the secret.
impl std::fmt::Debug for Reports {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reports")
            .field("offered", &self.offered())
            .finish_non_exhaustive()
    }
}

/// The process's ledger: this build's key and this machine's crash folder.
///
/// ⚠ **Under `cfg(test)` it holds a test key and opens nothing**, so a unit
/// test can see a real call site record its fault, and no test ever starts a
/// browser or writes into the person's crash folder.
pub fn global() -> &'static Reports {
    static GLOBAL: OnceLock<Reports> = OnceLock::new();
    GLOBAL.get_or_init(|| {
        #[cfg(not(test))]
        {
            Reports::new(build_key(), crash_dir())
        }
        #[cfg(test)]
        {
            Reports::opening_with(Some(tests::key()), None, Arc::new(|_: &str| Ok(())))
        }
    })
}

/// ⛔ **Make `message` a reportable fault of type `error_type`, here** — the
/// door an error becomes the app's failure through. `#[track_caller]`: the
/// report names the line that called this. The message comes back unchanged,
/// for the `Err` it goes on to be.
///
/// ⚠ **Call it where the final words are made.** The page finds a fault by the
/// exact text it was shown, so a fault whose message a caller then rewords is a
/// fault no page can find.
#[track_caller]
pub fn fault(error_type: &'static str, message: impl Into<String>) -> String {
    let message = message.into();
    global().record(Kind::Error, error_type, &message, Location::caller());
    message
}

/// [`fault`] — unless the words say the disk is full ([`disk_full`]), which is
/// the world, not the app: the message comes back unchanged either way.
#[track_caller]
pub fn fault_unless_disk_full(error_type: &'static str, message: impl Into<String>) -> String {
    let message = message.into();
    if !disk_full(&message) {
        global().record(Kind::Error, error_type, &message, Location::caller());
    }
    message
}

/// A worker the app started died (a blocking task's `JoinError`) or could not
/// start: the words every command used before (`"<what> task failed: <err>"`),
/// made a [`faults::TASK_FAILED`] fault at the caller's line.
#[track_caller]
pub fn task_failed(what: &str, err: impl Display) -> String {
    let message = format!("{what} task failed: {err}");
    global().record(
        Kind::Error,
        faults::TASK_FAILED,
        &message,
        Location::caller(),
    );
    message
}

/// Whether `text` says the disk (or the volume) is full — a full disk is the
/// world, not the app, so it never offers a report. `io::Error` prints the OS
/// code (`ERROR_DISK_FULL` 112 on Windows, `ENOSPC` 28 elsewhere); ffmpeg's
/// stderr says it in words.
pub fn disk_full(text: &str) -> bool {
    let text = text.to_ascii_lowercase();
    [
        "no space left on device",
        "not enough space on the disk",
        "disk full",
        "(os error 112)",
        "(os error 28)",
    ]
    .iter()
    .any(|sign| text.contains(sign))
}

impl Reports {
    pub fn new(key: Option<Key>, crash_dir: Option<PathBuf>) -> Self {
        Self::opening_with(key, crash_dir, Arc::new(freally_report::open))
    }

    /// No key and nowhere to keep a crash: nothing is ever offered.
    #[cfg(test)]
    pub fn off() -> Self {
        Self::new(None, None)
    }

    /// As [`Reports::new`], opening report pages with `open` (a test's recorder).
    pub fn opening_with(key: Option<Key>, crash_dir: Option<PathBuf>, open: Opener) -> Self {
        Self {
            key,
            crash_dir,
            faults: Mutex::default(),
            next: AtomicU32::new(1),
            open,
        }
    }

    /// Whether this build can make a report at all.
    pub fn offered(&self) -> bool {
        self.key.is_some()
    }

    fn faults(&self) -> MutexGuard<'_, VecDeque<Fault>> {
        self.faults.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keep a fault the page was shown as `shown`, made at `at`; its id. None
    /// in a build that cannot report, and for a type that is not one of the
    /// app's failures. The oldest goes past [`MAX_FAULTS`].
    ///
    /// ⚠ **The same failure again keeps the id it has.** Auto-recover retries a
    /// broken capture on a backoff and a watchdog can say the same thing twice;
    /// a new entry each time would push every other fault out of the ledger —
    /// and would leave a page that already holds the id with one that no
    /// longer opens.
    pub fn record(
        &self,
        kind: Kind,
        error_type: &str,
        shown: &str,
        at: &Location<'_>,
    ) -> Option<u32> {
        debug_assert!(reportable(error_type), "{error_type} is not in REPORTABLE");
        if !self.offered() || !reportable(error_type) {
            return None;
        }
        let mut faults = self.faults();
        if let Some(same) = faults
            .iter()
            .find(|fault| fault.facts.error_type == error_type && fault.shown == shown)
        {
            return Some(same.id);
        }
        let location = freally_report::clean_location(at.file(), at.line(), at.column());
        let facts = facts().failure(kind, error_type, &without_home(shown), &location);
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        while faults.len() >= MAX_FAULTS {
            faults.pop_front();
        }
        faults.push_back(Fault {
            id,
            shown: shown.to_owned(),
            facts,
        });
        Some(id)
    }

    /// The newest fault the page was shown as `shown` — none for a refusal, or
    /// in a build that cannot report.
    pub fn find(&self, shown: &str) -> Option<u32> {
        if !self.offered() || shown.is_empty() {
            return None;
        }
        self.faults()
            .iter()
            .rev()
            .find(|fault| fault.shown == shown)
            .map(|fault| fault.id)
    }

    /// The fault kept under `id`.
    pub fn fault(&self, id: u32) -> Option<Fault> {
        self.faults().iter().find(|fault| fault.id == id).cloned()
    }

    /// The fault kept under `id`, signed, opened on the report page in `lang`
    /// (empty: the page follows the browser's language).
    pub fn open(&self, id: u32, lang: &str) -> Result<(), String> {
        let key = self.key.as_ref().ok_or_else(unavailable)?;
        let fault = self.fault(id).ok_or_else(unavailable)?;
        (self.open)(&freally_report::url(&fault.facts, key, lang)).map_err(|_| unavailable())
    }

    /// The crash kept from an earlier run, if this build keeps crashes.
    fn kept(&self) -> Option<Facts> {
        if !self.offered() {
            return None;
        }
        crash::pending(self.crash_dir.as_deref()?)
    }

    /// The crash kept from an earlier run — none in a build that cannot
    /// report it.
    pub fn pending(&self) -> Option<PendingCrash> {
        let kept = self.kept()?;
        Some(PendingCrash {
            message: without_home(&kept.message),
            location: kept.location,
            time: kept.time,
        })
    }

    /// Report the kept crash (`send`) — then, or instead, forget it. A report
    /// the OS would not open is kept, to try again.
    pub fn kept_crash(&self, send: bool, lang: &str) -> Result<(), String> {
        if send {
            let key = self.key.as_ref().ok_or_else(unavailable)?;
            let mut kept = self.kept().ok_or_else(unavailable)?;
            kept.message = without_home(&kept.message);
            (self.open)(&freally_report::url(&kept, key, lang)).map_err(|_| unavailable())?;
        }
        if let Some(dir) = &self.crash_dir {
            crash::clear(dir);
        }
        Ok(())
    }
}

/// The report's own refusal. ⚠ Never a fault: a Report button that could not
/// open is not itself a thing to report.
fn unavailable() -> String {
    "the report page could not be opened".to_owned()
}

/// `text` with the home folder written `~`: a path in an error, or a panic's
/// message, can name the person, and a report carries no local path
/// (`freally_report::clean_location` does the same for a location).
pub fn without_home(text: &str) -> String {
    ["USERPROFILE", "HOME"]
        .into_iter()
        .filter_map(std::env::var_os)
        .fold(text.to_owned(), |text, home| {
            replace_ignoring_case(
                &text,
                home.to_string_lossy().trim_end_matches(|c| c == '\\' || c == '/'),
                "~",
            )
        })
}

/// `text` with every `from` (ASCII case ignored, as Windows paths are) made `to`.
fn replace_ignoring_case(text: &str, from: &str, to: &str) -> String {
    if from.is_empty() {
        return text.to_owned();
    }
    // ⚠ ASCII lowering keeps every byte where it was, so an index into one is
    // an index into the other, on the same character boundary
    let (lower, from) = (text.to_ascii_lowercase(), from.to_ascii_lowercase());
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(found) = lower[at..].find(&from) {
        out.push_str(&text[at..at + found]);
        out.push_str(to);
        at += found + from.len();
    }
    out.push_str(&text[at..]);
    out
}

// --- The EULA gate: nothing before the agreement is accepted -----------------

/// `bug_report_find`, behind the EULA gate.
fn find_in(reports: &Reports, store: &SettingsStore, message: &str) -> Option<u32> {
    if !crate::eula::accepted(store) {
        return None;
    }
    reports.find(message)
}

/// `bug_report_open`, behind the EULA gate.
fn open_in(
    reports: &Reports,
    store: &SettingsStore,
    report: u32,
    lang: &str,
) -> Result<(), String> {
    if !crate::eula::accepted(store) {
        return Err(unavailable());
    }
    reports.open(report, lang)
}

/// `bug_report_pending`, behind the EULA gate.
fn pending_in(reports: &Reports, store: &SettingsStore) -> Option<PendingCrash> {
    if !crate::eula::accepted(store) {
        return None;
    }
    reports.pending()
}

/// `bug_report_crash`, behind the EULA gate.
fn crash_in(
    reports: &Reports,
    store: &SettingsStore,
    send: bool,
    lang: &str,
) -> Result<(), String> {
    if !crate::eula::accepted(store) {
        return Err(unavailable());
    }
    reports.kept_crash(send, lang)
}

// --- Tauri commands ----------------------------------------------------------

/// The app's failure the page was shown as `message`: its report id, or `null`
/// — a refusal, a build that cannot report, or an agreement not yet accepted.
#[tauri::command]
pub fn bug_report_find(store: State<'_, SettingsStore>, message: String) -> Option<u32> {
    find_in(global(), &store, &message)
}

/// Open the report page for the fault kept under `report`, signed, in `lang`
/// (the person's language). Errs when it could not be opened — the fault was
/// dropped from the ledger, or the OS would not open a browser.
#[tauri::command]
pub fn bug_report_open(
    store: State<'_, SettingsStore>,
    report: u32,
    lang: String,
) -> Result<(), String> {
    open_in(global(), &store, report, &lang)
}

/// The crash kept from the last run, if this build can report it.
#[tauri::command]
pub fn bug_report_pending(store: State<'_, SettingsStore>) -> Option<PendingCrash> {
    pending_in(global(), &store)
}

/// Report the kept crash (`send`), or forget it; it is gone either way once
/// this answers `Ok`. Errs when the report page could not be opened — and then
/// the crash is still kept, to try again.
#[tauri::command]
pub fn bug_report_crash(
    store: State<'_, SettingsStore>,
    send: bool,
    lang: String,
) -> Result<(), String> {
    crash_in(global(), &store, send, &lang)
}

// --- The local crash loop ----------------------------------------------------

/// Argv flag that turns this executable into the post-crash notice helper:
/// `freally-capture --crash-notice <pid-of-the-process-that-died>`.
const CRASH_NOTICE_FLAG: &str = "--crash-notice";
/// Argv flag that crashes the studio on purpose a few seconds after launch, to
/// drill the crash loop. Deliberately not a button and not an IPC command.
const TEST_CRASH_FLAG: &str = "--test-crash";
/// How long the helper will wait for the crashed process to leave the process
/// table before relaunching. The single-instance guard would otherwise fold the
/// relaunch into the dying app and we'd end up with no studio at all.
const EXIT_WAIT: std::time::Duration = std::time::Duration::from_millis(250);
const EXIT_WAIT_TRIES: u32 = 40; // ≤ 10 s, then relaunch anyway
/// How many local crash texts are kept for the diagnostics bundle; older ones
/// are removed at launch.
pub const KEEP_CRASH_TEXTS: usize = 5;

/// Redact the OS user's home path + username from `text` — the local crash
/// text and the diagnostics bundle carry no personal identifiers, and both
/// are shown to the person before they go anywhere.
pub fn scrub(text: &str) -> String {
    let mut out = text.to_string();
    if let Some(dirs) = directories::UserDirs::new() {
        let home = dirs.home_dir().to_string_lossy().to_string();
        if !home.is_empty() {
            out = out.replace(&home, "<home>");
            // Also the bare username, if it's not a trivially-short substring.
            if let Some(name) = std::path::Path::new(&home)
                .file_name()
                .and_then(|n| n.to_str())
            {
                if name.len() >= 3 {
                    out = out.replace(name, "<user>");
                }
            }
        }
    }
    out
}

/// The always-anonymous system line (no personal data) — the diagnostics
/// bundle's header.
pub fn diagnostics() -> String {
    format!(
        "App: Freally Capture {}\nOS: {} / {}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

/// Install the local panic hook (call once, before [`keep_crashes`]): a panic
/// writes a scrubbed crash text to the local crash folder and, when it is
/// certain to be fatal, spawns the crash notice; then the previous hook runs.
/// Old crash texts past [`KEEP_CRASH_TEXTS`] are tidied here, at launch —
/// never inside the hook, where less work is worth more.
pub fn install_panic_hook() {
    if let Some(dir) = crash_dir() {
        prune_crash_texts(&dir, KEEP_CRASH_TEXTS);
    }
    let previous = std::panic::take_hook();
    // The closure's `info` type is inferred (not named) so this compiles on the
    // 1.80 MSRV — the `PanicHookInfo` type name only stabilized in 1.81.
    std::panic::set_hook(Box::new(move |info| {
        let location = info
            .location()
            .map(|loc| format!("{}:{}", loc.file(), loc.line()))
            .unwrap_or_else(|| "unknown".to_string());
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(no message)".to_string());
        let backtrace = std::backtrace::Backtrace::force_capture();
        let raw = format!("Panic at {location}\nMessage: {message}\n\nBacktrace:\n{backtrace}\n");
        write_crash(&scrub(&raw));
        // Only when this panic is certain to kill the process. Release builds
        // set `panic = "abort"`; under unwind, a worker thread can panic while
        // the studio keeps running, and an error box offering to restart would
        // be wrong. `--test-crash` exits by hand, so the drill still works in
        // debug.
        if cfg!(panic = "abort") {
            spawn_crash_notice();
        }
        previous(info);
    }));
}

/// Spawn this same executable as the `--crash-notice` helper and hand it our
/// pid. It outlives us: it waits for this process to disappear, then relaunches
/// the studio. Best-effort — a failure here just means no error window, and the
/// crash is still on disk for the next manual launch.
///
/// At most once per process. `panic = "abort"` does not stop the world instantly,
/// so two threads can panic close enough together to run the hook twice — which
/// would put two "stopped unexpectedly" dialogs on screen for one crash.
fn spawn_crash_notice() {
    static SPAWNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if SPAWNED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let _ = std::process::Command::new(exe)
        .arg(CRASH_NOTICE_FLAG)
        .arg(std::process::id().to_string())
        .spawn();
}

/// Is `pid` still in the process table?
///
/// Identity is the raw pid, so a pid the OS has already recycled onto an
/// unrelated process reads as "still alive". The cost is bounded and benign: at
/// worst [`wait_for_exit`] burns its full timeout before relaunching anyway.
fn process_alive(pid: u32) -> bool {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
    let pid = Pid::from_u32(pid);
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    system.process(pid).is_some()
}

/// Block until the crashed process is gone (bounded — we relaunch regardless
/// rather than strand the user with no studio).
fn wait_for_exit(pid: u32) {
    for _ in 0..EXIT_WAIT_TRIES {
        if !process_alive(pid) {
            return;
        }
        std::thread::sleep(EXIT_WAIT);
    }
}

/// With no pid to watch there is nothing to poll, so wait a fixed interval
/// instead of relaunching immediately. Relaunching while the corpse still holds
/// the single-instance lock forwards the new launch into the dying app, which
/// then exits — leaving the user with no studio at all.
fn wait_blind() {
    std::thread::sleep(EXIT_WAIT * 8);
}

/// What the "stopped unexpectedly" box says. ⛔ It promises only what the next
/// launch will do: a build that can report offers to, on the report page where
/// the person decides; one that cannot only says the crash stayed here.
fn crash_notice_text(offered: bool) -> &'static str {
    if offered {
        "The studio hit an unexpected error and had to close.\n\n\
         Nothing has been sent anywhere. When it starts again, Freally Capture \
         offers to report the crash on its report page in your browser, where \
         you decide whether to send it.\n\n\
         Restart Freally Capture now?"
    } else {
        "The studio hit an unexpected error and had to close.\n\n\
         A crash report was saved on this machine. Nothing has been sent \
         anywhere.\n\n\
         Restart Freally Capture now?"
    }
}

/// If argv says we are the `--crash-notice <pid>` helper, run that whole flow
/// and return `true` so `main` exits without ever building a Tauri app (which
/// would also trip the single-instance guard). Otherwise return `false` and let
/// the studio boot normally.
pub fn run_crash_notice(args: &[String]) -> bool {
    let Some(flag_at) = args.iter().position(|arg| arg == CRASH_NOTICE_FLAG) else {
        return false;
    };
    let dead_pid = args
        .get(flag_at + 1)
        .and_then(|arg| arg.parse::<u32>().ok());

    let answer = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Freally Capture stopped unexpectedly")
        .set_description(crash_notice_text(build_key().is_some()))
        .set_buttons(rfd::MessageButtons::YesNo)
        .show();

    if answer != rfd::MessageDialogResult::Yes {
        return true;
    }

    // The crashed process holds the single-instance lock until the OS reaps it.
    // Relaunching first would forward into the corpse and exit.
    match dead_pid {
        Some(pid) => wait_for_exit(pid),
        // A malformed or absent pid must not mean "skip the wait" — that is the
        // very race this helper exists to lose gracefully.
        None => wait_blind(),
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).spawn();
    }
    true
}

/// When the crash happened, written into the local crash text itself: both the
/// user's wall clock (with its UTC offset) and UTC. The text never leaves the
/// machine unless the person attaches the diagnostics bundle by hand.
fn crash_time_line() -> String {
    let now = chrono::Local::now();
    format!(
        "Crashed: {} (UTC {})",
        now.format("%Y-%m-%d %H:%M:%S %z"),
        now.with_timezone(&chrono::Utc).format("%Y-%m-%d %H:%M:%S"),
    )
}

/// Write one scrubbed crash text. Runs inside the panic hook: never panics.
fn write_crash(scrubbed: &str) {
    let Some(dir) = crash_dir() else { return };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let stamped = format!("{}\n{scrubbed}", crash_time_line());
    let _ = std::fs::write(dir.join(format!("crash-{ts}.txt")), stamped);
}

/// The local crash texts in `dir`, newest first.
fn crash_texts(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut texts: Vec<(u128, PathBuf)> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("txt"))
        .map(|path| {
            let mtime = std::fs::metadata(&path)
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis())
                .unwrap_or(0);
            (mtime, path)
        })
        .collect();
    texts.sort();
    texts.reverse();
    texts.into_iter().map(|(_, path)| path).collect()
}

/// Remove all but the newest `keep` local crash texts in `dir`. ⚠ Only
/// `.txt`: the pending report (`crash-pending.json`) is not this half's file.
fn prune_crash_texts(dir: &Path, keep: usize) {
    for stale in crash_texts(dir).into_iter().skip(keep) {
        let _ = std::fs::remove_file(stale);
    }
}

/// The newest local crash text (already scrubbed), if any — the diagnostics
/// bundle's `logs.txt`.
pub fn latest_crash_text() -> Option<String> {
    let dir = crash_dir()?;
    let newest = crash_texts(&dir).into_iter().next()?;
    std::fs::read_to_string(newest).ok()
}

/// Open an https URL with the OS default handler. The URL is one the app built
/// or vetted (https only, no control chars) and passed as a single argv entry —
/// no shell. ⛔ `mailto:` went with the emailed bug report.
fn open_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("refusing to open a non-https URL".into());
    }
    if url.chars().any(char::is_control) {
        return Err("invalid URL".into());
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .map_err(|err| format!("could not open the link: {err}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(url)
            .spawn()
            .map_err(|err| format!("could not open the link: {err}"))?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|err| format!("could not open the link: {err}"))?;
    }
    Ok(())
}

/// Open a vetted external link (menu-bar Help links, the About dialog) in the
/// OS default browser. This Tauri webview never follows an `<a target="_blank">`
/// to the system browser, so UI link items hand the URL here instead. Reuses
/// `open_url`'s https-only rule — a `file:`/`javascript:`/`mailto:` URL is
/// refused.
#[tauri::command]
pub fn open_external(url: String) -> Result<(), String> {
    open_url(&url)
}

/// `--test-crash`: let the studio start normally, then kill it a few seconds in,
/// so the whole crash → error window → restart → report loop can be drilled the
/// way a user would actually meet it. The relaunch carries no arguments, so it
/// comes back clean rather than crashing again.
///
/// This is a **drill hook, not a feature**: no button, no IPC command, nothing a
/// user can reach by clicking. `exit(101)` (a panic-like code) rather than a real
/// `panic!` makes it behave identically under debug's `unwind` and release's
/// `abort`, so the shipped exe drills exactly as it ships. A keyed build also
/// keeps the drill as a pending report — its message says it is a test — so the
/// next launch's banner can be drilled too.
pub fn arm_test_crash(args: &[String]) {
    if !args.iter().any(|arg| arg == TEST_CRASH_FLAG) {
        return;
    }
    eprintln!("{TEST_CRASH_FLAG}: this process will crash on purpose in 5 seconds");
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(5));
        const MESSAGE: &str = "TEST CRASH — triggered by --test-crash; no real fault occurred.";
        write_crash(&scrub(&format!(
            "Panic at src/testcrash.rs:1\nMessage: {MESSAGE}\n\nBacktrace:\n(test)\n"
        )));
        if let (Some(_), Some(dir)) = (build_key(), crash_dir()) {
            let here = Location::caller();
            let kept = facts().failure(
                Kind::Panic,
                "panic in thread 'test-crash'",
                MESSAGE,
                &freally_report::clean_location(here.file(), here.line(), here.column()),
            );
            let _ = crash::write(&dir, &kept);
        }
        spawn_crash_notice();
        std::process::exit(101);
    });
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A key for tests (never a product's).
    pub(crate) fn key() -> Key {
        Key::from_hex("k1", &"11".repeat(32)).unwrap()
    }

    /// Every report page asked for, in order.
    pub(crate) type Opened = Arc<Mutex<Vec<String>>>;

    /// Reports with a key, keeping crashes in `dir`, opening into a list.
    pub(crate) fn recording(dir: Option<&Path>) -> (Reports, Opened) {
        let opened = Opened::default();
        let into = opened.clone();
        let reports = Reports::opening_with(
            Some(key()),
            dir.map(Path::to_path_buf),
            Arc::new(move |url: &str| {
                into.lock().unwrap().push(url.to_owned());
                Ok(())
            }),
        );
        (reports, opened)
    }

    /// A fresh folder of a test's own.
    pub(crate) fn test_dir(name: &str) -> PathBuf {
        let id = freally_report::crash_id();
        let dir = std::env::temp_dir().join(format!("fcap-bugreport-{name}-{id}"));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The facts a report page was opened with: its `p`, decoded.
    pub(crate) fn facts_in(url: &str) -> serde_json::Value {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let p = url
            .split_once("#p=")
            .and_then(|(_, rest)| rest.split_once("&s="))
            .map(|(p, _)| p)
            .unwrap_or_else(|| panic!("no payload in {url}"));
        let (mut bits, mut count, mut bytes) = (0u32, 0, Vec::new());
        for c in p.bytes() {
            bits = (bits << 6) | ALPHABET.iter().position(|&a| a == c).unwrap() as u32;
            count += 6;
            if count >= 8 {
                count -= 8;
                bytes.push(((bits >> count) & 0xff) as u8);
            }
        }
        serde_json::from_slice(&bytes).unwrap()
    }

    /// The fault [`global`] holds for exactly `shown`, made by a real call site.
    pub(crate) fn made(shown: &str) -> Fault {
        let id = global()
            .find(shown)
            .unwrap_or_else(|| panic!("no fault was made for {shown:?}"));
        global().fault(id).unwrap()
    }

    #[track_caller]
    fn record(reports: &Reports, error_type: &str, shown: &str) -> Option<u32> {
        reports.record(Kind::Error, error_type, shown, Location::caller())
    }

    /// A settings store in a folder of the test's own, its agreement accepted
    /// or not.
    fn store(name: &str, accepted: bool) -> SettingsStore {
        let store = SettingsStore::load_from(test_dir(name).join("settings.json"));
        if accepted {
            store.accept_eula(crate::eula::EULA_VERSION).unwrap();
        }
        store
    }

    /// ⛔ Owner, 2026-10-01: a report is offered for the app's own failures,
    /// never for a refusal or the world — pinned by name, so a type cannot
    /// join (or leave) the list without this test changing with it.
    #[test]
    fn the_reportable_faults_are_the_apps_failures() {
        assert_eq!(
            REPORTABLE,
            [
                "task.failed",
                "encoder.failed",
                "recording.failed",
                "capture.failed",
                "export.failed",
                "files.notSaved",
            ]
        );
        assert!(!reportable("refusal"));
        assert!(!reportable(""));
    }

    /// ⛔ **No dead entries.** Each type in [`REPORTABLE`] is made by at least
    /// one real call site outside this module, so the list says what Capture
    /// actually reports, and a type whose last call site was deleted cannot
    /// linger in it.
    #[test]
    fn every_reportable_fault_is_made_somewhere() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut source = String::new();
        let mut stack = vec![dir];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs")
                    && path.file_name().is_some_and(|name| name != "bugreport.rs")
                {
                    source.push_str(&std::fs::read_to_string(&path).unwrap());
                }
            }
        }
        // what a call site that makes each type looks like
        let made_by = [
            (faults::TASK_FAILED, "bugreport::task_failed("),
            (faults::ENCODER_FAILED, "faults::ENCODER_FAILED"),
            (faults::RECORDING_FAILED, "faults::RECORDING_FAILED"),
            (faults::CAPTURE_FAILED, "faults::CAPTURE_FAILED"),
            (faults::EXPORT_FAILED, "faults::EXPORT_FAILED"),
            (faults::NOT_SAVED, "faults::NOT_SAVED"),
        ];
        assert_eq!(
            made_by.map(|(error_type, _)| error_type),
            REPORTABLE,
            "every reportable type, in order"
        );
        for (error_type, call) in made_by {
            assert!(source.contains(call), "nothing makes a {error_type} fault");
        }
        // ⛔ and the old sending paths are gone for good
        for gone in ["mailto:", "mail.google.com", "/issues/new"] {
            assert!(!source.contains(gone), "{gone} is back in the app");
        }
    }

    #[test]
    fn a_fault_gets_an_id_only_where_a_key_exists() {
        let (keyed, _) = recording(None);
        let id = record(&keyed, faults::NOT_SAVED, "could not save x").expect("an id");
        let fault = keyed.fault(id).unwrap();
        assert_eq!(fault.facts.kind, Kind::Error);
        assert_eq!(fault.facts.error_type, "files.notSaved");
        assert_eq!(fault.facts.product, "capture");
        assert_eq!(fault.facts.host, "standalone");
        assert!(
            fault.facts.location.starts_with("src-tauri/src/bugreport.rs:"),
            "where it was made: {}",
            fault.facts.location
        );
        assert_eq!(keyed.find("could not save x"), Some(id));
        assert_eq!(keyed.find("a refusal nobody recorded"), None);
        assert_eq!(keyed.find(""), None);

        let off = Reports::off();
        assert_eq!(record(&off, faults::NOT_SAVED, "could not save x"), None);
        assert_eq!(
            off.find("could not save x"),
            None,
            "a build without a key offers nothing"
        );
    }

    #[test]
    fn the_newest_fault_with_the_words_is_the_one_found() {
        let (reports, _) = recording(None);
        let first = record(&reports, faults::NOT_SAVED, "same words").unwrap();
        let second = record(&reports, faults::EXPORT_FAILED, "same words").unwrap();
        assert_ne!(first, second);
        assert_eq!(reports.find("same words"), Some(second));
    }

    /// ⚠ Auto-recover retrying a broken capture says the same thing again: the
    /// fault keeps the id a page may already hold, and takes one slot.
    #[test]
    fn the_same_failure_again_keeps_its_id() {
        let (reports, _) = recording(None);
        let first = record(&reports, faults::CAPTURE_FAILED, "the pipeline broke").unwrap();
        for _ in 0..MAX_FAULTS * 2 {
            let again = record(&reports, faults::CAPTURE_FAILED, "the pipeline broke");
            assert_eq!(again, Some(first));
        }
        assert_eq!(reports.faults().len(), 1);
        assert_eq!(reports.find("the pipeline broke"), Some(first));
    }

    #[test]
    fn the_ledger_keeps_the_newest_sixteen() {
        let (reports, _) = recording(None);
        let ids: Vec<u32> = (0..MAX_FAULTS + 4)
            .map(|n| record(&reports, faults::NOT_SAVED, &format!("fault {n}")).unwrap())
            .collect();
        assert_eq!(reports.faults().len(), MAX_FAULTS);
        assert!(ids[..4].iter().all(|id| reports.fault(*id).is_none()));
        assert!(ids[4..].iter().all(|id| reports.fault(*id).is_some()));
        assert_eq!(reports.find("fault 0"), None, "dropped with its fault");
    }

    /// The report says what the error said, with the home folder as `~` —
    /// while the page goes on matching the words it was actually shown.
    #[test]
    fn a_fault_carries_its_words_with_the_home_folder_as_a_tilde() {
        let home = std::env::var("USERPROFILE")
            .or_else(|_| std::env::var("HOME"))
            .unwrap();
        let shown = format!(
            "could not write {}{}Videos{}take.mkv: denied",
            home.to_uppercase(),
            std::path::MAIN_SEPARATOR,
            std::path::MAIN_SEPARATOR
        );
        let (reports, _) = recording(None);
        let id = record(&reports, faults::RECORDING_FAILED, &shown).unwrap();
        let fault = reports.fault(id).unwrap();
        assert_eq!(fault.shown, shown);
        assert_eq!(
            fault.facts.message.to_lowercase(),
            format!(
                "could not write ~{0}videos{0}take.mkv: denied",
                std::path::MAIN_SEPARATOR
            )
        );
        assert_eq!(replace_ignoring_case("aXbxc", "x", "~"), "a~b~c");
        assert_eq!(replace_ignoring_case("é/X/é", "x", "~"), "é/~/é");
    }

    #[test]
    fn a_fault_opens_signed_in_the_persons_language() {
        let (reports, opened) = recording(None);
        let id = record(&reports, faults::ENCODER_FAILED, "nvenc would not open").unwrap();
        reports.open(id, "pt-BR").unwrap();
        let url = opened.lock().unwrap().pop().unwrap();
        assert!(url.starts_with("https://freallyproducts.com/freally-capture/report/#p="));
        assert!(url.ends_with("&l=pt-BR"), "{url}");
        let facts = facts_in(&url);
        assert_eq!(
            (facts["type"].as_str(), facts["kid"].as_str()),
            (Some("encoder.failed"), Some("k1"))
        );
        assert_eq!(facts["message"], "nvenc would not open");
        assert_eq!(facts["product"], "capture");

        assert_eq!(reports.open(999, "en"), Err(unavailable()), "no such fault");
        assert_eq!(Reports::off().open(id, "en"), Err(unavailable()), "no key");
        let refusing = Reports::opening_with(
            Some(key()),
            None,
            Arc::new(|_: &str| Err(io::Error::other("no browser"))),
        );
        let id = record(&refusing, faults::ENCODER_FAILED, "x").unwrap();
        assert_eq!(
            refusing.open(id, "en"),
            Err(unavailable()),
            "the OS would not open it"
        );
    }

    /// The crash kept from an earlier run: offered, then reported or dismissed
    /// — and forgotten either way; in a build without a key, never offered.
    #[test]
    fn a_kept_crash_is_offered_then_reported_or_dismissed() {
        let dir = test_dir("kept");
        let kept = facts().failure(
            Kind::Panic,
            "panic in thread 'fcap-studio'",
            "the len is 3 but the index is 7",
            "src-tauri/src/studio.rs:212:17",
        );
        let (reports, opened) = recording(Some(&dir));
        assert_eq!(reports.pending(), None, "nothing kept");
        assert_eq!(reports.kept_crash(true, "en"), Err(unavailable()));

        crash::write(&dir, &kept).unwrap();
        let off = Reports::new(None, Some(dir.clone()));
        assert_eq!(off.pending(), None, "a build without a key offers nothing");
        assert_eq!(
            reports.pending(),
            Some(PendingCrash {
                message: kept.message.clone(),
                location: kept.location.clone(),
                time: kept.time,
            })
        );
        reports.kept_crash(false, "en").unwrap();
        assert_eq!(reports.pending(), None, "dismissed");
        assert!(opened.lock().unwrap().is_empty(), "and not opened");

        crash::write(&dir, &kept).unwrap();
        reports.kept_crash(true, "de").unwrap();
        let url = opened.lock().unwrap().pop().unwrap();
        let facts = facts_in(&url);
        assert_eq!(
            facts["crash_id"],
            kept.crash_id.as_str(),
            "the crash as it was kept"
        );
        assert_eq!(facts["kind"], "panic");
        assert!(url.ends_with("&l=de"));
        assert_eq!(reports.pending(), None, "reported, then forgotten");

        // a report the OS would not open is kept, to try again
        crash::write(&dir, &kept).unwrap();
        let refusing = Reports::opening_with(
            Some(key()),
            Some(dir.clone()),
            Arc::new(|_: &str| Err(io::Error::other("no browser"))),
        );
        assert_eq!(refusing.kept_crash(true, "en"), Err(unavailable()));
        assert!(refusing.pending().is_some(), "still kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ⛔ Nothing before the EULA is accepted: until then every command answers
    /// as a keyless build would — no id, no page, no kept crash.
    #[test]
    fn nothing_is_offered_before_the_eula_is_accepted() {
        let dir = test_dir("eula");
        let kept = facts().failure(Kind::Panic, "t", "kept before the gate", "a.rs:1:1");
        crash::write(&dir, &kept).unwrap();
        let (reports, opened) = recording(Some(&dir));
        let id = record(&reports, faults::TASK_FAILED, "a worker died").unwrap();

        let gated = store("eula-gated", false);
        assert_eq!(find_in(&reports, &gated, "a worker died"), None);
        assert_eq!(open_in(&reports, &gated, id, "en"), Err(unavailable()));
        assert_eq!(pending_in(&reports, &gated), None);
        assert_eq!(crash_in(&reports, &gated, true, "en"), Err(unavailable()));
        assert!(opened.lock().unwrap().is_empty(), "nothing opened");
        assert!(crash::pending(&dir).is_some(), "and nothing forgotten");

        let accepted = store("eula-accepted", true);
        assert_eq!(find_in(&reports, &accepted, "a worker died"), Some(id));
        assert_eq!(open_in(&reports, &accepted, id, "en"), Ok(()));
        assert!(pending_in(&reports, &accepted).is_some());
        assert_eq!(crash_in(&reports, &accepted, false, "en"), Ok(()));
        assert_eq!(pending_in(&reports, &accepted), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// ⛔ A worker that died keeps the words every command used before, and is
    /// a fault at the line that asked — the command's, never this module's
    /// helper's.
    #[test]
    fn a_task_that_died_is_a_fault_at_the_callers_line() {
        let line = line!() + 1;
        let message = task_failed("report test", "the task was cancelled");
        assert_eq!(message, "report test task failed: the task was cancelled");
        let fault = made(&message);
        assert_eq!(fault.facts.error_type, faults::TASK_FAILED);
        assert!(
            fault
                .facts
                .location
                .starts_with(&format!("src-tauri/src/bugreport.rs:{line}:")),
            "{}",
            fault.facts.location
        );
    }

    /// ⛔ A full disk is the world, not the app: the words come back unchanged
    /// and no Report button is offered beside them.
    #[test]
    fn a_full_disk_is_the_world_not_a_fault() {
        for full in [
            "could not write take.mkv: There is not enough space on the disk. (os error 112)",
            "write failed: No space left on device (os error 28)",
            "av_interleaved_write_frame(): No space left on device",
        ] {
            assert!(disk_full(full), "{full}");
            let message = fault_unless_disk_full(faults::RECORDING_FAILED, full);
            assert_eq!(message, full);
            assert_eq!(global().find(full), None, "{full} offered a report");
        }
        for not_full in [
            "the encoder could not open (os error 1128)",
            "could not write take.mkv: Access is denied. (os error 5)",
        ] {
            assert!(!disk_full(not_full), "{not_full}");
        }
        let failed = "the recorder thread panicked (report test)";
        let message = fault_unless_disk_full(faults::RECORDING_FAILED, failed);
        assert_eq!(made(&message).facts.error_type, faults::RECORDING_FAILED);
    }

    /// ⛔ **Never the key**, however the ledger is printed.
    #[test]
    fn a_debug_print_never_shows_the_key() {
        let (reports, _) = recording(None);
        let printed = format!("{reports:?}");
        assert!(!printed.contains(&"11".repeat(32)), "{printed}");
        assert!(printed.contains("offered: true"), "{printed}");
    }

    /// ⛔ The "stopped unexpectedly" box promises only what the next launch
    /// does — never a GitHub issue or an email, which are gone.
    #[test]
    fn the_crash_notice_promises_only_the_report_page() {
        for offered in [true, false] {
            let text = crash_notice_text(offered).to_lowercase();
            for gone in ["github", "email", "e-mail", "gmail"] {
                assert!(!text.contains(gone), "{gone} in {text:?}");
            }
            assert!(text.contains("nothing has been sent"), "{text:?}");
        }
        assert!(crash_notice_text(true).contains("report page"));
        assert!(!crash_notice_text(false).contains("report page"));
    }

    /// The local crash texts are bounded; the pending report beside them is
    /// not theirs to remove.
    #[test]
    fn only_the_newest_crash_texts_are_kept() {
        let dir = test_dir("prune");
        for n in 0..KEEP_CRASH_TEXTS + 3 {
            let path = dir.join(format!("crash-{n}.txt"));
            std::fs::write(&path, format!("crash {n}")).unwrap();
            // distinct, ordered mtimes
            let when = std::time::SystemTime::UNIX_EPOCH
                + std::time::Duration::from_secs(1_700_000_000 + n as u64);
            std::fs::File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(when)
                .unwrap();
        }
        crash::write(&dir, &facts()).unwrap();
        prune_crash_texts(&dir, KEEP_CRASH_TEXTS);
        let left = crash_texts(&dir);
        assert_eq!(left.len(), KEEP_CRASH_TEXTS);
        assert!(left[0].ends_with(format!("crash-{}.txt", KEEP_CRASH_TEXTS + 2)));
        assert!(!dir.join("crash-0.txt").exists(), "the oldest went");
        assert!(dir.join("crash-pending.json").is_file(), "not its file");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scrub_redacts_home_and_username() {
        // Whatever the real home is, scrubbing it must remove it.
        if let Some(dirs) = directories::UserDirs::new() {
            let home = dirs.home_dir().to_string_lossy().to_string();
            if !home.is_empty() {
                let text = format!("error opening {home}/Videos/secret.frec");
                let scrubbed = scrub(&text);
                assert!(!scrubbed.contains(&home), "home path must be redacted");
            }
        }
    }

    /// A normal launch — including one carrying a `.frec` path or a `freally://`
    /// deep link — must never be mistaken for the crash-notice helper, or the
    /// studio would show an error box instead of booting.
    #[test]
    fn run_crash_notice_ignores_a_normal_launch() {
        let normal = ["freally-capture.exe".to_string()];
        assert!(!run_crash_notice(&normal));

        let with_file = [
            "freally-capture.exe".to_string(),
            "C:/clips/take.frec".to_string(),
        ];
        assert!(!run_crash_notice(&with_file));

        let with_deep_link = [
            "freally-capture.exe".to_string(),
            "freally://join/abc".to_string(),
        ];
        assert!(!run_crash_notice(&with_deep_link));
    }

    #[test]
    fn open_url_refuses_anything_but_https() {
        assert!(open_url("file:///etc/passwd").is_err());
        assert!(open_url("javascript:alert(1)").is_err());
        assert!(open_url("mailto:someone@example.com?subject=x").is_err());
        assert!(open_url("http://example.com/").is_err());
        assert!(open_url("https://ok.example/\u{7}").is_err());
    }
}
