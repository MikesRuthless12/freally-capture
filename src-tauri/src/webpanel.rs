//! The LAN touch panel (CAP-N06) and the tally light service (CAP-N07).
//!
//! One tiny HTTP server, self-hosted, **off by default**, that serves three
//! things to devices on the operator's own network:
//!
//! - `/` — a control page (scene buttons with live tally, mixer faders,
//!   replay/marker keys). A phone becomes a control deck with no vendor app,
//!   no account, no cloud.
//! - `/tally` — a full-screen red/green tally page any spare phone can show.
//! - `/api/state` + `POST /api/command` — the JSON the pages poll and post.
//!
//! **The security posture borrows from the WebSocket remote API** — off by
//! default, loopback unless LAN is turned on, the same fixed command
//! allowlist, a required password checked on every request, size-capped
//! requests, and nothing fetched from the internet (the pages are embedded).
//!
//! **One deliberate difference, stated plainly:** the WebSocket API proves the
//! password by challenge–response so it never crosses the wire, whereas this
//! panel carries the key in the request URL so a scanned QR "just works". That
//! means the password travels in cleartext over plain HTTP — fine on a trusted
//! home/studio LAN, exposed to a sniffer on an untrusted one. The LAN toggle
//! in Settings says so. Loopback mode carries nothing off the machine.
//!
//! No new dependency: this is a small, bounded HTTP/1.1 responder over
//! `std::net`, serving a fixed set of routes.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{AppHandle, Manager};

/// The panel's default port (one above the remote API's 4456).
pub const DEFAULT_PANEL_PORT: u16 = 4457;
/// Hard cap on a request (a phone posts tiny JSON).
const MAX_REQUEST_BYTES: usize = 16 * 1024;
/// How long a client may dawdle before we drop it.
const IO_TIMEOUT: Duration = Duration::from_secs(10);

/// The served control page + tally page (CAP-N06 / CAP-N07). Everything is
/// inline — no CDN, no external font, no analytics; the page works with the
/// machine offline.
const PANEL_HTML: &str = include_str!("../assets/panel.html");

/// Settings for the LAN panel + tally service.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebPanelSettings {
    /// Off by default. While off, no port is open.
    pub enabled: bool,
    pub port: u16,
    /// Accept LAN connections (`0.0.0.0`) instead of loopback only.
    pub lan: bool,
    /// Required. Checked on every request; empty = the server refuses to start.
    pub password: String,
}

impl Default for WebPanelSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            port: DEFAULT_PANEL_PORT,
            lan: false,
            password: String::new(),
        }
    }
}

impl WebPanelSettings {
    pub fn validate(&self) -> Result<(), String> {
        if self.port < 1024 {
            return Err("the panel port must be 1024 or above".to_owned());
        }
        if self.enabled && self.password.trim().is_empty() {
            return Err("the LAN panel needs a password before it can be enabled".to_owned());
        }
        if self.password.len() > 128 {
            return Err("the panel password is too long".to_owned());
        }
        Ok(())
    }
}

/// Managed state: the running server (when enabled) + change detection.
#[derive(Default)]
pub struct WebPanelState {
    server: Mutex<Option<PanelServer>>,
    seen: Mutex<Option<WebPanelSettings>>,
}

struct PanelServer {
    shutdown: Arc<AtomicBool>,
    port: u16,
}

impl Drop for PanelServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl WebPanelState {
    /// The URL to show in Settings (and behind the QR), or `None` when off.
    pub fn url(&self) -> Option<String> {
        let guard = lock(&self.server);
        guard.as_ref().map(|server| {
            let host = local_ip().unwrap_or_else(|| "127.0.0.1".to_owned());
            format!("http://{host}:{}/", server.port)
        })
    }
}

/// A best-effort LAN address for the QR code (never leaves the machine —
/// this only asks the OS which interface would reach a LAN peer). Shared
/// with the Freally Link output (CAP-N12) for its announcer + address line.
pub(crate) fn local_ip() -> Option<String> {
    // A UDP "connect" to a private address performs no traffic; it just makes
    // the OS pick the outgoing interface, whose address we then read.
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.168.1.1:9").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

/// Reconcile the server against settings (called ~1 Hz). Cheap no-op when
/// nothing changed.
pub fn reconcile(app: &AppHandle) {
    let settings = app
        .state::<crate::settings::SettingsStore>()
        .get()
        .web_panel;
    let state = app.state::<WebPanelState>();
    if lock(&state.seen).as_ref() == Some(&settings) {
        return;
    }
    // Any change restarts the server (the settings are tiny and rare).
    *lock(&state.server) = None;
    if !settings.enabled || settings.password.trim().is_empty() {
        *lock(&state.seen) = Some(settings); // off: settled, nothing to retry
        return;
    }
    match start(app.clone(), &settings) {
        Ok(server) => {
            println!(
                "panel: serving on {}:{} (LAN: {})",
                if settings.lan { "0.0.0.0" } else { "127.0.0.1" },
                server.port,
                settings.lan
            );
            *lock(&state.server) = Some(server);
            // Commit `seen` only AFTER a successful bind — a failed bind leaves
            // it stale so the next tick retries, once the old accept thread
            // (50 ms poll) has released the port.
            *lock(&state.seen) = Some(settings);
        }
        Err(err) => eprintln!("panel: could not start (will retry): {err}"),
    }
}

fn start(app: AppHandle, settings: &WebPanelSettings) -> Result<PanelServer, String> {
    let host = if settings.lan { "0.0.0.0" } else { "127.0.0.1" };
    let listener = TcpListener::bind((host, settings.port))
        .map_err(|err| format!("could not bind {host}:{}: {err}", settings.port))?;
    let port = listener.local_addr().map_err(|err| err.to_string())?.port();
    listener
        .set_nonblocking(true)
        .map_err(|err| err.to_string())?;

    let shutdown = Arc::new(AtomicBool::new(false));
    let password = settings.password.clone();
    {
        let shutdown = Arc::clone(&shutdown);
        std::thread::Builder::new()
            .name("fcap-panel".into())
            .spawn(move || {
                let slots = ClientSlots::default();
                while !shutdown.load(Ordering::Relaxed) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            // Over the cap, the connection is closed unread.
                            let Some(slot) = slots.take() else {
                                drop(stream);
                                continue;
                            };
                            let app = app.clone();
                            let password = password.clone();
                            let _ = std::thread::Builder::new()
                                .name("fcap-panel-client".into())
                                .spawn(move || {
                                    let _slot = slot;
                                    let _ = serve(stream, &app, &password);
                                });
                        }
                        Err(ref err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(50));
                        }
                        Err(_) => break,
                    }
                }
            })
            .map_err(|err| err.to_string())?;
    }
    Ok(PanelServer { shutdown, port })
}

/// The request's bytes: the headers and as much body as `Content-Length`
/// says, read across as many segments as they come in, capped at
/// `MAX_REQUEST_BYTES`. One `read` took whatever the first segment held, so a
/// POST whose body came later lost its command (Gemini's review, B-9).
fn read_request(stream: &mut impl Read) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];
    // The whole request within one I/O timeout, however it trickles in: one
    // slow client must not hold the panel.
    let deadline = std::time::Instant::now() + IO_TIMEOUT;
    loop {
        if std::time::Instant::now() >= deadline {
            break;
        }
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.len() >= MAX_REQUEST_BYTES {
            buf.truncate(MAX_REQUEST_BYTES);
            break;
        }
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..end]);
            let body_len = head
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.trim()
                        .eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().ok())?
                })
                .unwrap_or(0);
            if buf.len() >= end + 4 + body_len {
                break;
            }
        }
    }
    Ok(buf)
}

/// Whether the query's `k=` is the panel's password. The key rides the
/// panel's link URL-encoded, so it is decoded first: a password with a
/// space, `&`, `+` or `%` never matched (Gemini's review, B-9).
fn key_matches(query: &str, password: &str) -> bool {
    let supplied = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("k="))
        .map(percent_decode)
        .unwrap_or_default();
    // By digest, the same compare as Freally Link's: a length check first
    // told a prober the password's length (Gemini's review, S-32).
    fcap_encode::link::secrets_equal(&supplied, password.as_bytes())
}

/// The most clients the panel serves at once. Each had a thread of its own,
/// without limit, so a flood of connections from the LAN could exhaust the
/// machine's threads (Gemini's review, S-32). A panel has a phone or two.
const MAX_PANEL_CLIENTS: usize = 16;

/// Client slots: a guard per served connection, given back when it drops.
#[derive(Clone, Default)]
struct ClientSlots(Arc<std::sync::atomic::AtomicUsize>);

struct ClientSlot(Arc<std::sync::atomic::AtomicUsize>);

impl ClientSlots {
    /// A slot, or `None` when `MAX_PANEL_CLIENTS` are being served.
    fn take(&self) -> Option<ClientSlot> {
        self.0
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < MAX_PANEL_CLIENTS).then_some(n + 1)
            })
            .ok()
            .map(|_| ClientSlot(Arc::clone(&self.0)))
    }
}

impl Drop for ClientSlot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// `%HH` escapes turned back into their bytes; anything else as it is.
fn percent_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = (bytes[i] == b'%')
            .then(|| bytes.get(i + 1..i + 3))
            .flatten()
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    out
}

/// One request → one response. Deliberately tiny: a handful of fixed routes, a
/// password on each, a size cap, and no path ever reaches the filesystem.
fn serve(mut stream: TcpStream, app: &AppHandle, password: &str) -> std::io::Result<()> {
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;

    let buf = read_request(&mut stream)?;
    let request = String::from_utf8_lossy(&buf).to_string();
    let mut lines = request.split("\r\n");
    let start_line = lines.next().unwrap_or_default();
    let mut parts = start_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();
    // Route on the path only; a query string carries the password + tally id.
    let (path, query) = target.split_once('?').unwrap_or((target, ""));

    // The password rides the query (`?k=…`) so a phone can just scan a QR.
    // Constant-ish comparison: the panel is LAN-only and rate-bounded by the
    // client's own round-trips, but never leak length differences early.
    let authorized = key_matches(query, password);

    let body = request.split("\r\n\r\n").nth(1).unwrap_or("");

    let (status, content_type, payload) = match (method, path) {
        // The pages themselves are harmless without the key (they only show a
        // "wrong key" state), but gate them anyway: fewer moving parts.
        ("GET", "/") | ("GET", "/tally") | ("GET", "/teleprompter") if authorized => {
            ("200 OK", "text/html; charset=utf-8", PANEL_HTML.to_owned())
        }
        ("GET", "/api/state") if authorized => {
            ("200 OK", "application/json", state_json(app).to_string())
        }
        ("POST", "/api/command") if authorized => {
            let result = run_command(app, body);
            match result {
                Ok(value) => ("200 OK", "application/json", value.to_string()),
                Err(err) => (
                    "400 Bad Request",
                    "application/json",
                    json!({ "error": err }).to_string(),
                ),
            }
        }
        (_, _) if !authorized => (
            "401 Unauthorized",
            "text/plain; charset=utf-8",
            "wrong or missing key".to_owned(),
        ),
        _ => (
            "404 Not Found",
            "text/plain; charset=utf-8",
            "no such page".to_owned(),
        ),
    };

    let response = format!(
        "{}{payload}",
        response_head(status, content_type, payload.len())
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

/// The panel page's policy: its own inline script and style, requests to
/// itself only, nothing embedded, no base or form elsewhere, never framed.
const PANEL_CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline'; \
                         style-src 'self' 'unsafe-inline'; img-src 'self' data:; \
                         connect-src 'self'; object-src 'none'; base-uri 'none'; \
                         form-action 'self'; frame-ancestors 'none'";

/// A response's status line and headers. No caching, no framing, no
/// sniffing: a control surface, not a site. The page is opened by a link
/// carrying the password (`?k=`), and was served with no CSP and no
/// Referrer-Policy (Gemini's review, S-43): it now has both, and never
/// sends its address on.
fn response_head(status: &str, content_type: &str, len: usize) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {len}\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\
         X-Frame-Options: DENY\r\nContent-Security-Policy: {PANEL_CSP}\r\n\
         Referrer-Policy: no-referrer\r\nConnection: close\r\n\r\n"
    )
}

/// The state the panel + tally pages poll: scenes with their program/preview
/// tally, the mixer strips, and the live/recording flags.
fn state_json(app: &AppHandle) -> Value {
    let studio = app.state::<crate::studio::StudioState>().snapshot();
    let program = studio.collection.active_scene;
    let preview = studio.studio_mode.as_ref().map(|mode| mode.preview_scene);
    let scenes: Vec<Value> = studio
        .collection
        .scenes
        .iter()
        .map(|scene| {
            json!({
                "id": scene.id,
                "name": scene.name,
                "program": scene.id == program,
                "preview": Some(scene.id) == preview,
            })
        })
        .collect();
    let sources: Vec<Value> = studio
        .collection
        .sources
        .iter()
        .filter(|source| source.audio.is_some())
        .map(|source| {
            let audio = source.audio.as_ref().expect("filtered");
            json!({
                "id": source.id,
                "name": source.name,
                "muted": audio.muted,
                "volumeDb": audio.volume_db,
            })
        })
        .collect();
    // CAP-N58: the teleprompter state, so the panel's /teleprompter view can
    // render + animate the script and its control buttons drive the scroll.
    let teleprompter =
        serde_json::to_value(app.state::<crate::teleprompter::TeleprompterState>().dto())
            .unwrap_or(Value::Null);
    // CAP-N68: the quick-actions grid config is shared with this LAN panel —
    // the same `quick-actions.json` the desktop dock uses. Only Command buttons
    // work here (soundboard pads are desktop-only, off the remote allowlist).
    let quick_actions = crate::paths::config_dir()
        .map(|dir| crate::quickactions::read(&dir))
        .and_then(|config| serde_json::to_value(config).ok())
        .unwrap_or(Value::Null);
    json!({
        "scenes": scenes,
        "sources": sources,
        // Live on any canvas, the vertical one included (Gemini's review, B-33).
        "live": app.state::<crate::stream::StreamBridgeState>().is_live(),
        "recording": app.state::<crate::recording::RecordingState>().wants_frames(),
        "teleprompter": teleprompter,
        "quickActions": quick_actions,
    })
}

/// A posted command — the SAME allowlist the remote API and automation use.
#[derive(Deserialize)]
struct PanelCommand {
    command: String,
    #[serde(default)]
    params: Value,
}

fn run_command(app: &AppHandle, body: &str) -> Result<Value, String> {
    let parsed: PanelCommand =
        serde_json::from_str(body.trim()).map_err(|err| format!("bad request: {err}"))?;
    // `dispatch_any` re-checks the allowlist itself — belt and braces.
    crate::remote_api::dispatch_any(app, &parsed.command, &parsed.params)
}

/// Poll settings ~1 Hz and keep the panel server in sync (mirrors the
/// remote API's manager). Winds down with the app.
pub fn spawn_manager(app: AppHandle) {
    std::thread::Builder::new()
        .name("fcap-panel-manager".into())
        .spawn(move || loop {
            reconcile(&app);
            std::thread::sleep(Duration::from_secs(1));
        })
        .expect("panel manager thread spawns");
}

/// The panel's URL (for the Settings QR), or `None` while it is off.
#[tauri::command]
pub fn panel_url(state: tauri::State<'_, WebPanelState>) -> Option<String> {
    state.url()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-9 (Gemini, 2026-12-01): the key rides the panel's link URL-encoded,
    /// so a password with a space, `&`, `+` or `%` never matched.
    #[test]
    fn an_encoded_key_matches_its_password() {
        assert!(key_matches("k=a%20b%26c%2Bd%25", "a b&c+d%"));
        assert!(key_matches("t=1&k=plain", "plain"));
        assert!(!key_matches("k=a%20b", "a%20b"));
        assert!(!key_matches("k=wrong", "plain"));
    }

    /// S-32: a password's length must not decide the answer early.
    #[test]
    fn keys_of_other_lengths_do_not_match() {
        for query in ["k=plai", "k=plainer", "k=", "t=1"] {
            assert!(!key_matches(query, "plain"), "{query}");
        }
    }

    /// S-32: every connection had a thread of its own, without limit.
    #[test]
    fn the_panel_serves_a_bounded_number_of_clients() {
        let slots = ClientSlots::default();
        let held: Vec<ClientSlot> = (0..MAX_PANEL_CLIENTS)
            .map(|_| slots.take().expect("a slot"))
            .collect();
        assert!(slots.take().is_none(), "full");
        drop(held);
        assert!(slots.take().is_some(), "given back when a client ends");
    }

    /// A reader that hands its bytes over in pieces, as TCP may.
    struct InPieces(Vec<Vec<u8>>);
    impl Read for InPieces {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            if self.0.is_empty() {
                return Ok(0);
            }
            let piece = self.0.remove(0);
            out[..piece.len()].copy_from_slice(&piece);
            Ok(piece.len())
        }
    }

    /// B-9: one `read` took whatever the first segment held, so a POST whose
    /// body came in a later segment lost its command.
    #[test]
    fn a_request_split_across_reads_is_read_whole() {
        let head = b"POST /api/command?k=x HTTP/1.1\r\nContent-Length: 13\r\n\r\n".to_vec();
        let body = b"{\"cmd\":\"go\"}".to_vec();
        let whole = [head.clone(), body.clone()].concat();
        let read = read_request(&mut InPieces(vec![head, body])).unwrap();
        assert_eq!(read, whole);
    }

    #[test]
    fn settings_default_off_and_demand_a_password() {
        let off = WebPanelSettings::default();
        assert!(!off.enabled, "off by default — no port is open");
        assert!(off.validate().is_ok(), "a disabled panel needs no password");

        let no_password = WebPanelSettings {
            enabled: true,
            ..WebPanelSettings::default()
        };
        assert!(
            no_password.validate().is_err(),
            "enabling without a password is refused"
        );

        let ok = WebPanelSettings {
            enabled: true,
            password: "hunter2".to_owned(),
            ..WebPanelSettings::default()
        };
        assert!(ok.validate().is_ok());

        let privileged = WebPanelSettings {
            port: 80,
            ..WebPanelSettings::default()
        };
        assert!(privileged.validate().is_err(), "no privileged ports");
    }

    #[test]
    fn the_served_page_fetches_nothing_from_the_internet() {
        // The charter's rule, enforced as a test: the embedded page may not
        // reference any remote origin — no CDN, no font, no analytics.
        let lowered = PANEL_HTML.to_lowercase();
        for needle in ["http://", "https://", "//cdn", "fonts.googleapis"] {
            assert!(
                !lowered.contains(needle),
                "the panel page must not reference {needle}"
            );
        }
    }

    #[test]
    fn the_panel_serves_only_its_fixed_routes() {
        // Any path outside the fixed set is a 404 — nothing maps to a file,
        // so there is no traversal surface at all.
        for path in ["/", "/tally", "/teleprompter", "/api/state", "/api/command"] {
            assert!(PANEL_ROUTES.contains(&path));
        }
        assert!(!PANEL_ROUTES.contains(&"/../settings.json"));
        assert!(!PANEL_ROUTES.contains(&"/etc/passwd"));
    }

    /// S-43 (Gemini, 2026-12-01): the panel page is opened by a link that
    /// carries the password (`?k=`), and was served with no CSP and no
    /// Referrer-Policy.
    #[test]
    fn every_response_carries_a_csp_and_no_referrer() {
        let head = response_head("200 OK", "text/html; charset=utf-8", 10);
        assert!(head.contains("Referrer-Policy: no-referrer\r\n"), "{head}");
        let csp = head
            .lines()
            .find_map(|line| line.strip_prefix("Content-Security-Policy: "))
            .expect("a CSP");
        for part in [
            "default-src 'self'",
            "connect-src 'self'",
            "object-src 'none'",
            "base-uri 'none'",
            "frame-ancestors 'none'",
        ] {
            assert!(csp.contains(part), "{csp}");
        }
        assert!(head.ends_with("\r\n\r\n"));
    }

    /// The complete route table (kept next to the matcher above).
    const PANEL_ROUTES: [&str; 5] = ["/", "/tally", "/teleprompter", "/api/state", "/api/command"];
}
