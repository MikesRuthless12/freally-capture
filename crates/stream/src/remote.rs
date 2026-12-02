//! The WebSocket remote-control API (Phase 7, TASK-701) — the transport,
//! auth, and protocol half. The app supplies the actual command surface via
//! [`RemoteHandler`]; this module never touches the studio (or any file)
//! itself, so the API's reach is exactly the allowlist the app implements.
//!
//! **Security posture (charter):** off by default — the server only exists
//! while the user has enabled it in Settings, and stopping it closes the
//! port. Binds `127.0.0.1` unless the user explicitly opts into LAN. A
//! **password is required** to enable it, and the wire never carries it:
//! auth is a challenge–response (the client proves knowledge of
//! `sha256(password + salt)` by answering a per-connection random challenge),
//! verified with a constant-time compare. Unauthenticated connections get
//! one shot at `auth` within a short deadline, then the socket closes.
//!
//! ## Protocol (JSON text messages)
//!
//! ```text
//! server → {"op":"hello","rpcVersion":1,"challenge":"…","salt":"…"}
//! client → {"op":"auth","auth":hex(sha256(hex(sha256(password+salt))+challenge))}
//! server → {"op":"authOk"} | {"op":"authFail","error":"…"} (then close)
//! client → {"op":"request","id":"…","command":"…","params":{…}}
//! server → {"op":"response","id":"…","ok":true,"data":…} |
//!          {"op":"response","id":"…","ok":false,"error":"…"}
//! server → {"op":"event","name":"…","data":…}          (push, after auth)
//! ```

use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::Message;

/// The default port (one above obs-websocket's 4455 — side-by-side friendly).
pub const DEFAULT_REMOTE_PORT: u16 = 4456;
/// Protocol version, sent in `hello`.
pub const RPC_VERSION: u32 = 1;
/// Hard cap on an inbound message (a controller sends tiny JSON).
const MAX_MESSAGE_BYTES: usize = 64 * 1024;
/// How long an unauthenticated connection may exist.
const AUTH_DEADLINE: Duration = Duration::from_secs(10);
/// The idle read-timeout tick — how often shutdown + queued events are seen.
const TICK: Duration = Duration::from_millis(50);
/// At most this many connections at once; one more is closed at the door
/// instead of costing a thread (Gemini's review, S-9).
const MAX_CLIENTS: usize = 16;

/// Slows password guessing across every connection: each wrong answer makes
/// the next attempt, from anywhere, wait twice as long as the last (from
/// 0.5 s, capped at 30 s); a right one clears it (Gemini's review, S-9).
#[derive(Debug, Default)]
struct Throttle {
    failures: u32,
    until: Option<Instant>,
}

impl Throttle {
    fn open(&self, now: Instant) -> bool {
        self.until.map_or(true, |until| now >= until)
    }

    fn failed(&mut self, now: Instant) {
        self.failures = self.failures.saturating_add(1);
        let wait = Duration::from_millis(250)
            .saturating_mul(1u32 << self.failures.min(8))
            .min(Duration::from_secs(30));
        self.until = Some(now + wait);
    }

    fn succeeded(&mut self) {
        *self = Self::default();
    }
}

/// Holds one of the `MAX_CLIENTS` places while a connection is served.
struct Place(Arc<AtomicUsize>);

impl Drop for Place {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The app-provided command surface. Implementations validate the command
/// name against their own allowlist and must never take a file path to read —
/// "cannot read arbitrary files" is a design guarantee of the surface.
pub trait RemoteHandler: Send + Sync + 'static {
    /// Execute `command` with `params`; `Ok` data (may be `Value::Null`) or a
    /// human-readable error. Runs on the requesting client's thread.
    fn handle(&self, command: &str, params: &Value) -> Result<Value, String>;
}

/// A running remote-control server. Dropping (or [`RemoteServer::stop`])
/// shuts it down — the port closes and every client socket ends.
pub struct RemoteServer {
    shutdown: Arc<AtomicBool>,
    clients: Arc<Mutex<Vec<mpsc::Sender<String>>>>,
    port: u16,
    lan: bool,
    /// Connections being served (the accept loop holds its own handle; this
    /// one is read by the tests' cap check).
    #[cfg_attr(not(test), allow(dead_code))]
    active: Arc<AtomicUsize>,
}

impl RemoteServer {
    /// Bind + start serving. `port` 0 binds an ephemeral port (tests);
    /// `lan` false binds loopback only. Fails without a non-empty password.
    pub fn start(
        port: u16,
        lan: bool,
        password: &str,
        handler: Arc<dyn RemoteHandler>,
    ) -> Result<Self, String> {
        if password.trim().is_empty() {
            return Err("the remote API requires a password — set one in Settings".into());
        }
        let host = if lan { "0.0.0.0" } else { "127.0.0.1" };
        let listener = TcpListener::bind((host, port))
            .map_err(|err| format!("could not bind {host}:{port}: {err}"))?;
        let port = listener
            .local_addr()
            .map_err(|err| format!("no local addr: {err}"))?
            .port();
        listener
            .set_nonblocking(true)
            .map_err(|err| format!("nonblocking listener: {err}"))?;

        let shutdown = Arc::new(AtomicBool::new(false));
        let clients: Arc<Mutex<Vec<mpsc::Sender<String>>>> = Arc::new(Mutex::new(Vec::new()));
        let active = Arc::new(AtomicUsize::new(0));
        let throttle = Arc::new(Mutex::new(Throttle::default()));
        let password = password.to_owned();
        {
            let shutdown = Arc::clone(&shutdown);
            let clients = Arc::clone(&clients);
            let active = Arc::clone(&active);
            thread::Builder::new()
                .name("fcap-remote-accept".into())
                .spawn(move || {
                    while !shutdown.load(Ordering::Relaxed) {
                        match listener.accept() {
                            Ok((stream, _addr)) => {
                                if active.load(Ordering::SeqCst) >= MAX_CLIENTS {
                                    continue; // dropped here: closed at the door
                                }
                                active.fetch_add(1, Ordering::SeqCst);
                                let place = Place(Arc::clone(&active));
                                let shutdown = Arc::clone(&shutdown);
                                let clients = Arc::clone(&clients);
                                let handler = Arc::clone(&handler);
                                let throttle = Arc::clone(&throttle);
                                let password = password.clone();
                                let spawned = thread::Builder::new()
                                    .name("fcap-remote-client".into())
                                    .spawn(move || {
                                        let _place = place;
                                        serve_client(
                                            stream, &password, handler, clients, shutdown,
                                            &throttle,
                                        )
                                    });
                                if let Err(err) = spawned {
                                    eprintln!("remote: client thread spawn failed: {err}");
                                }
                            }
                            Err(err) if err.kind() == ErrorKind::WouldBlock => {
                                thread::sleep(Duration::from_millis(100));
                            }
                            Err(err) => {
                                eprintln!("remote: accept error: {err}");
                                thread::sleep(Duration::from_millis(250));
                            }
                        }
                    }
                    // The listener drops here — the port is closed.
                })
                .map_err(|err| format!("accept thread: {err}"))?;
        }
        Ok(Self {
            shutdown,
            clients,
            port,
            lan,
            active,
        })
    }

    /// The bound port (resolves an ephemeral bind).
    pub fn port(&self) -> u16 {
        self.port
    }

    #[cfg(test)]
    fn active(&self) -> usize {
        self.active.load(Ordering::SeqCst)
    }

    /// Whether the server accepts LAN connections (vs loopback only).
    pub fn lan(&self) -> bool {
        self.lan
    }

    /// Push an event to every authenticated client (drops dead ones).
    pub fn publish_event(&self, name: &str, data: Value) {
        let text = json!({ "op": "event", "name": name, "data": data }).to_string();
        let mut clients = lock(&self.clients);
        clients.retain(|sender| sender.send(text.clone()).is_ok());
    }

    /// Stop serving: the port closes and every client connection ends.
    pub fn stop(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
        lock(&self.clients).clear();
    }
}

impl Drop for RemoteServer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// What a client may send.
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum ClientMsg {
    Auth {
        auth: String,
    },
    Request {
        id: String,
        command: String,
        #[serde(default)]
        params: Value,
    },
}

/// One client connection, on its own thread: hello → auth gate → serve
/// requests + forward pushed events until close/shutdown.
fn serve_client(
    stream: TcpStream,
    password: &str,
    handler: Arc<dyn RemoteHandler>,
    clients: Arc<Mutex<Vec<mpsc::Sender<String>>>>,
    shutdown: Arc<AtomicBool>,
    throttle: &Mutex<Throttle>,
) {
    // On Windows an accepted socket inherits the listener's non-blocking mode,
    // and a non-blocking read ignores the timeouts below: the handshake failed
    // at once whenever the client's upgrade bytes were not already waiting.
    if stream.set_nonblocking(false).is_err() {
        return;
    }
    let _ = stream.set_nodelay(true);
    // The handshake needs a GENEROUS read timeout, not the 20 Hz poll tick:
    // `accept_with_config` does not retry on WouldBlock/TimedOut (it returns
    // Interrupted, which we'd treat as "not a WebSocket" and drop). The old
    // 50 ms tick dropped any client whose HTTP upgrade bytes arrived a few ms
    // late — i.e. every LAN / Wi-Fi controller, the whole point of the `lan`
    // mode. `AUTH_DEADLINE` (10 s) is far longer than any real RTT yet still
    // bounds a peer that opens the socket and never sends.
    let _ = stream.set_read_timeout(Some(AUTH_DEADLINE));
    let _ = stream.set_write_timeout(Some(AUTH_DEADLINE));
    let config = WebSocketConfig {
        max_message_size: Some(MAX_MESSAGE_BYTES),
        max_frame_size: Some(MAX_MESSAGE_BYTES),
        ..Default::default()
    };
    // A web page in the user's browser can open a socket to 127.0.0.1 and
    // would send its Origin; a controller (a Stream Deck plugin, a script)
    // sends none. So a handshake that names an Origin is refused before
    // anything else is said (Gemini's review, S-9). The error type is
    // tungstenite's `ErrorResponse`, fixed by its callback signature.
    #[allow(clippy::result_large_err)]
    let refuse_browsers =
        |request: &tungstenite::handshake::server::Request,
         response: tungstenite::handshake::server::Response| {
            if request.headers().contains_key("origin") {
                let mut refused = tungstenite::handshake::server::ErrorResponse::new(Some(
                    "browser pages may not use the remote API".to_string(),
                ));
                *refused.status_mut() = tungstenite::http::StatusCode::FORBIDDEN;
                return Err(refused);
            }
            Ok(response)
        };
    let Ok(mut ws) = tungstenite::accept_hdr_with_config(stream, refuse_browsers, Some(config))
    else {
        return; // not a WebSocket handshake, or a browser's — drop it
    };
    // NOW switch to the short poll timeout for the serve loop, so the loop
    // wakes ~20×/s to see shutdown + drain queued events.
    if ws.get_ref().set_read_timeout(Some(TICK)).is_err() {
        return;
    }

    // Per-connection random challenge + salt (UUID v4 = OS-seeded entropy).
    let challenge = uuid::Uuid::new_v4().to_string();
    let salt = uuid::Uuid::new_v4().to_string();
    let hello = json!({
        "op": "hello",
        "rpcVersion": RPC_VERSION,
        "challenge": challenge,
        "salt": salt,
    });
    if ws.send(Message::Text(hello.to_string())).is_err() {
        return;
    }
    let expected = auth_response(&auth_secret(password, &salt), &challenge);

    let connected_at = Instant::now();
    let mut events: Option<mpsc::Receiver<String>> = None;

    loop {
        if shutdown.load(Ordering::Relaxed) {
            let _ = ws.close(None);
            return;
        }
        if events.is_none() && connected_at.elapsed() > AUTH_DEADLINE {
            let _ = ws.close(None); // never authenticated — done waiting
            return;
        }
        match ws.read() {
            Ok(Message::Text(text)) => {
                let msg: ClientMsg = match serde_json::from_str(&text) {
                    Ok(msg) => msg,
                    Err(_) => {
                        let _ = ws.send(Message::Text(
                            json!({"op":"authFail","error":"unrecognized message"}).to_string(),
                        ));
                        let _ = ws.close(None);
                        return;
                    }
                };
                match msg {
                    ClientMsg::Auth { auth } => {
                        if events.is_some() {
                            continue; // already authenticated — ignore
                        }
                        // Judged and recorded under one lock, so two guesses
                        // racing on two connections cannot both slip through.
                        let accepted = {
                            let mut throttle = lock(throttle);
                            let now = Instant::now();
                            if !throttle.open(now) {
                                None
                            } else if verify_digest(&expected, &auth) {
                                throttle.succeeded();
                                Some(true)
                            } else {
                                throttle.failed(now);
                                Some(false)
                            }
                        };
                        let Some(accepted) = accepted else {
                            let _ = ws.send(Message::Text(
                                json!({"op":"authFail","error":"too many failed attempts — try again in a moment"})
                                    .to_string(),
                            ));
                            let _ = ws.close(None);
                            return;
                        };
                        if accepted {
                            let (tx, rx) = mpsc::channel();
                            lock(&clients).push(tx);
                            events = Some(rx);
                            if ws
                                .send(Message::Text(json!({"op":"authOk"}).to_string()))
                                .is_err()
                            {
                                return;
                            }
                        } else {
                            let _ = ws.send(Message::Text(
                                json!({"op":"authFail","error":"authentication failed"})
                                    .to_string(),
                            ));
                            let _ = ws.close(None);
                            return;
                        }
                    }
                    ClientMsg::Request {
                        id,
                        command,
                        params,
                    } => {
                        if events.is_none() {
                            // One strike: a request before auth closes the door.
                            let _ = ws.send(Message::Text(
                                json!({"op":"authFail","error":"not authenticated"}).to_string(),
                            ));
                            let _ = ws.close(None);
                            return;
                        }
                        let reply = match handler.handle(&command, &params) {
                            Ok(data) => json!({"op":"response","id":id,"ok":true,"data":data}),
                            Err(error) => {
                                json!({"op":"response","id":id,"ok":false,"error":error})
                            }
                        };
                        if ws.send(Message::Text(reply.to_string())).is_err() {
                            return;
                        }
                    }
                }
            }
            Ok(Message::Ping(_) | Message::Pong(_) | Message::Binary(_) | Message::Frame(_)) => {}
            Ok(Message::Close(_)) => return,
            Err(tungstenite::Error::Io(err))
                if err.kind() == ErrorKind::WouldBlock || err.kind() == ErrorKind::TimedOut =>
            {
                // Idle tick: forward any pushed events to this client.
                if let Some(rx) = &events {
                    while let Ok(text) = rx.try_recv() {
                        if ws.send(Message::Text(text)).is_err() {
                            return;
                        }
                    }
                }
            }
            Err(_) => return,
        }
    }
}

/// The stored proof of the password: `hex(sha256(password + salt))`. The
/// client computes the same from what the user typed — the password itself
/// never crosses the wire.
pub fn auth_secret(password: &str, salt: &str) -> String {
    hex(&Sha256::digest(format!("{password}{salt}").as_bytes()))
}

/// The handshake answer: `hex(sha256(secret + challenge))`.
pub fn auth_response(secret: &str, challenge: &str) -> String {
    hex(&Sha256::digest(format!("{secret}{challenge}").as_bytes()))
}

/// Constant-time digest compare (both sides are fixed-width hex).
fn verify_digest(expected: &str, presented: &str) -> bool {
    let (a, b) = (expected.as_bytes(), presented.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct EchoHandler;
    impl RemoteHandler for EchoHandler {
        fn handle(&self, command: &str, params: &Value) -> Result<Value, String> {
            match command {
                "echo" => Ok(params.clone()),
                other => Err(format!("unknown command: {other}")),
            }
        }
    }

    fn connect(
        port: u16,
    ) -> tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>> {
        let (ws, _) =
            tungstenite::connect(format!("ws://127.0.0.1:{port}")).expect("client connects");
        ws
    }

    fn read_json(
        ws: &mut tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<TcpStream>>,
    ) -> Value {
        loop {
            match ws.read().expect("read") {
                Message::Text(text) => return serde_json::from_str(&text).expect("json"),
                _ => continue,
            }
        }
    }

    #[test]
    fn auth_math_round_trips_and_rejects_wrong_passwords() {
        let secret = auth_secret("hunter2", "salt-1");
        let answer = auth_response(&secret, "challenge-1");
        assert_eq!(
            answer,
            auth_response(&auth_secret("hunter2", "salt-1"), "challenge-1")
        );
        assert_ne!(
            answer,
            auth_response(&auth_secret("hunter3", "salt-1"), "challenge-1")
        );
        assert_ne!(
            answer,
            auth_response(&auth_secret("hunter2", "salt-2"), "challenge-1")
        );
        assert!(verify_digest(&answer, &answer.clone()));
        assert!(!verify_digest(&answer, "deadbeef"));
    }

    #[test]
    fn an_empty_password_refuses_to_start() {
        assert!(RemoteServer::start(0, false, "  ", Arc::new(EchoHandler)).is_err());
    }

    #[test]
    fn full_session_auth_request_event_and_port_close() {
        let server =
            RemoteServer::start(0, false, "pw", Arc::new(EchoHandler)).expect("server starts");
        let port = server.port();

        // Wrong password: authFail and the connection ends.
        {
            let mut ws = connect(port);
            let hello = read_json(&mut ws);
            assert_eq!(hello["op"], "hello");
            let bad = auth_response(
                &auth_secret("wrong", hello["salt"].as_str().unwrap()),
                hello["challenge"].as_str().unwrap(),
            );
            ws.send(Message::Text(json!({"op":"auth","auth":bad}).to_string()))
                .unwrap();
            assert_eq!(read_json(&mut ws)["op"], "authFail");
        }

        // A wrong password makes the next attempt wait (the throttle, S-9).
        thread::sleep(Duration::from_millis(600));

        // Right password: authOk → request → response → pushed event.
        let mut ws = connect(port);
        let hello = read_json(&mut ws);
        let good = auth_response(
            &auth_secret("pw", hello["salt"].as_str().unwrap()),
            hello["challenge"].as_str().unwrap(),
        );
        ws.send(Message::Text(json!({"op":"auth","auth":good}).to_string()))
            .unwrap();
        assert_eq!(read_json(&mut ws)["op"], "authOk");

        ws.send(Message::Text(
            json!({"op":"request","id":"1","command":"echo","params":{"x":7}}).to_string(),
        ))
        .unwrap();
        let response = read_json(&mut ws);
        assert_eq!(response["op"], "response");
        assert_eq!(response["ok"], true);
        assert_eq!(response["data"]["x"], 7);

        ws.send(Message::Text(
            json!({"op":"request","id":"2","command":"nope"}).to_string(),
        ))
        .unwrap();
        let failed = read_json(&mut ws);
        assert_eq!(failed["ok"], false);

        server.publish_event("state", json!({"recording": true}));
        let event = read_json(&mut ws);
        assert_eq!(event["op"], "event");
        assert_eq!(event["name"], "state");
        assert_eq!(event["data"]["recording"], true);

        // Stop → the port actually closes (disabled = closed, the charter).
        server.stop();
        let deadline = Instant::now() + Duration::from_secs(3);
        while TcpStream::connect(("127.0.0.1", port)).is_ok() {
            assert!(Instant::now() < deadline, "the port stayed open after stop");
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// S-9 (Gemini, 2026-12-01): a web page in the user's browser can open a
    /// socket to 127.0.0.1, so a handshake that carries a browser's Origin is
    /// refused. Controllers (Stream Deck plugins, scripts) send none.
    #[test]
    fn a_browser_page_cannot_open_the_socket() {
        use tungstenite::client::IntoClientRequest;
        let server =
            RemoteServer::start(0, false, "pw", Arc::new(EchoHandler)).expect("server starts");
        let mut request = format!("ws://127.0.0.1:{}", server.port())
            .into_client_request()
            .unwrap();
        request
            .headers_mut()
            .insert("Origin", "https://evil.example".parse().unwrap());
        assert!(tungstenite::connect(request).is_err(), "refused");
        let mut ws = connect(server.port());
        assert_eq!(
            read_json(&mut ws)["op"],
            "hello",
            "a controller still connects"
        );
    }

    /// S-9: a wrong password makes the next attempt from anywhere wait, longer
    /// each time, so the password cannot be tried at wire speed.
    #[test]
    fn wrong_passwords_slow_every_next_attempt() {
        let start = Instant::now();
        let mut throttle = Throttle::default();
        assert!(throttle.open(start));
        throttle.failed(start);
        assert!(!throttle.open(start + Duration::from_millis(100)));
        assert!(throttle.open(start + Duration::from_millis(600)));
        throttle.failed(start);
        throttle.failed(start);
        assert!(!throttle.open(start + Duration::from_millis(1500)));
        for _ in 0..20 {
            throttle.failed(start);
        }
        assert!(
            throttle.open(start + Duration::from_secs(31)),
            "capped at 30 s"
        );
        throttle.succeeded();
        assert!(throttle.open(start));
    }

    /// S-9: at most MAX_CLIENTS connections at once; one more is closed at the
    /// door instead of costing a thread.
    #[test]
    fn connections_past_the_cap_are_turned_away() {
        use std::io::Read;
        let server =
            RemoteServer::start(0, false, "pw", Arc::new(EchoHandler)).expect("server starts");
        let port = server.port();
        let _held: Vec<TcpStream> = (0..MAX_CLIENTS)
            .map(|_| TcpStream::connect(("127.0.0.1", port)).unwrap())
            .collect();
        let deadline = Instant::now() + Duration::from_secs(5);
        while server.active() < MAX_CLIENTS && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(server.active(), MAX_CLIENTS);
        let mut extra = TcpStream::connect(("127.0.0.1", port)).unwrap();
        extra
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut byte = [0u8; 1];
        assert_eq!(
            extra.read(&mut byte).unwrap_or(0),
            0,
            "closed without a handshake"
        );
    }

    #[test]
    fn a_request_before_auth_is_refused_and_closed() {
        let server =
            RemoteServer::start(0, false, "pw", Arc::new(EchoHandler)).expect("server starts");
        let mut ws = connect(server.port());
        let _hello = read_json(&mut ws);
        ws.send(Message::Text(
            json!({"op":"request","id":"1","command":"echo"}).to_string(),
        ))
        .unwrap();
        assert_eq!(read_json(&mut ws)["op"], "authFail");
    }
}
