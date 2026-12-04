//! Anonymous Twitch chat over IRC — **no credentials, ever** (the hard
//! rule): Twitch's chat servers accept the well-known `justinfan<digits>`
//! guest nick read-only, exactly what a logged-out twitch.tv visitor gets.
//! Over TLS (:6697): the feed is public, but in plain text anyone on the
//! path could write lines into an overlay shown on stream. Reconnects
//! with backoff; PINGs answered; unknown lines skipped, never panicked on.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use super::{interruptible_sleep, ChatSink};

const HOST: &str = "irc.chat.twitch.tv";
/// Twitch's TLS IRC port. Chat came over plain :6667, where anyone on the
/// path could inject lines into an on-stream overlay (Gemini's review, S-37).
const PORT: u16 = 6697;

pub(crate) fn run(channel: &str, sink: &ChatSink, stop: &AtomicBool) {
    // A Twitch login is `[a-z0-9_]{1,25}` — pin the channel to that charset
    // before it enters the IRC handshake so a hand-edited/imported scene
    // collection can never inject `\r\n`-separated extra IRC commands onto
    // the anonymous session.
    let channel = sanitize_channel(channel);
    if channel.is_empty() {
        eprintln!("chat overlay (twitch): invalid channel name — ingest disabled");
        return;
    }
    let mut backoff = Duration::from_secs(1);
    while !stop.load(Ordering::Relaxed) {
        match session(&channel, sink, stop) {
            Ok(()) => return,
            Err(err) => {
                eprintln!("chat overlay (twitch): {err} — retrying in {backoff:?}");
                interruptible_sleep(backoff, stop);
                backoff = (backoff * 2).min(Duration::from_secs(60));
            }
        }
    }
}

fn session(channel: &str, sink: &ChatSink, stop: &AtomicBool) -> Result<(), String> {
    // A connect with a deadline: a plain connect could hang for minutes on
    // a dead route before the retry loop got its turn (S-37).
    let addr = (HOST, PORT)
        .to_socket_addrs()
        .map_err(|err| format!("resolve {HOST} failed: {err}"))?
        .next()
        .ok_or_else(|| format!("{HOST} has no address"))?;
    let tcp = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
        .map_err(|err| format!("connect {HOST} failed: {err}"))?;
    tcp.set_write_timeout(Some(Duration::from_secs(10)))
        .map_err(|err| err.to_string())?;
    tcp.set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|err| err.to_string())?;
    let server = rustls::pki_types::ServerName::try_from(HOST).map_err(|err| err.to_string())?;
    let conn = rustls::ClientConnection::new(tls_config(), server)
        .map_err(|err| format!("TLS setup failed: {err}"))?;
    // One stream reads and writes: a TLS session cannot be split across a
    // cloned socket, so the PONG goes out through it too.
    let mut stream = rustls::StreamOwned::new(conn, tcp);
    // The anonymous guest nick. The digits vary so parallel overlays never
    // collide on one: overlays in one app shared one (the process id alone),
    // and a counter now sets each session apart (S-37).
    static SESSIONS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = SESSIONS.fetch_add(1, Ordering::Relaxed);
    let nick = format!(
        "justinfan{}",
        10_000 + (std::process::id().wrapping_mul(31).wrapping_add(n) % 80_000)
    );
    stream
        .write_all(format!("NICK {nick}\r\nJOIN #{channel}\r\n").as_bytes())
        .map_err(|err| format!("IRC handshake failed: {err}"))?;

    let mut chunk = [0u8; 4096];
    // Read RAW BYTES into a persistent buffer: a read timeout mid-line must
    // keep the partial bytes (read_line into a fresh String would drop them
    // — and a timeout that split a multi-byte char would tear the session
    // down on invalid UTF-8). We only consume up to a real `\n`; incomplete
    // bytes ride to the next read, and each complete line is UTF-8-lossy'd.
    let mut buffer: Vec<u8> = Vec::with_capacity(4096);
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        match stream.read(&mut chunk) {
            Ok(0) => return Err("the IRC server closed the connection".to_string()),
            Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            Err(err)
                if err.kind() == std::io::ErrorKind::WouldBlock
                    || err.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue; // read timeout — the partial line stays in `buffer`
            }
            Err(err) => return Err(format!("IRC read failed: {err}")),
        }
        // Every complete `\n`-terminated line the buffer now holds.
        for line in take_lines(&mut buffer)? {
            if line.starts_with("PING") {
                let _ = stream.write_all(b"PONG :tmi.twitch.tv\r\n");
                continue;
            }
            if let Some((user, text)) = parse_privmsg(&line) {
                sink.push("twitch", user, text);
            }
        }
    }
}

/// The TLS client setup: the bundled Mozilla roots (the same webpki-roots
/// ureq trusts for every download), ring's crypto. Made once.
fn tls_config() -> Arc<rustls::ClientConfig> {
    static CONFIG: OnceLock<Arc<rustls::ClientConfig>> = OnceLock::new();
    Arc::clone(CONFIG.get_or_init(|| {
        let roots = rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        // rustls 0.23.48 deprecates ring's provider because ring has no
        // post-quantum key exchange. Kept on purpose: this connection only
        // reads a channel's public chat (no secret to protect from future
        // decryption), and ring keeps the build free of C toolchains (aws-lc).
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        Arc::new(
            rustls::ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("ring supports the default TLS versions")
                .with_root_certificates(roots)
                .with_no_client_auth(),
        )
    }))
}

/// Keep only a valid Twitch login's characters (`[a-z0-9_]`, ≤25) so the
/// channel can never carry IRC control bytes into the handshake.
fn sanitize_channel(channel: &str) -> String {
    channel
        .trim()
        .trim_start_matches('#')
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(25)
        .collect()
}

/// `:nick!nick@nick.tmi.twitch.tv PRIVMSG #chan :message` → (nick, message).
fn parse_privmsg(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_end();
    let rest = line.strip_prefix(':')?;
    let bang = rest.find('!')?;
    let user = &rest[..bang];
    let privmsg_at = rest.find(" PRIVMSG ")?;
    let after = &rest[privmsg_at + " PRIVMSG ".len()..];
    let colon = after.find(" :")?;
    Some((user, &after[colon + 2..]))
}

/// Every complete `\n`-ended line in `buffer`, taken out of it; a partial
/// line stays for the next read. An error, so the session reconnects, once
/// what is left has grown past `MAX_LINE` with no end: a server that never
/// ended a line grew the buffer without limit (Gemini's review, S-37).
fn take_lines(buffer: &mut Vec<u8>) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    while let Some(at) = buffer.iter().position(|byte| *byte == b'\n') {
        let raw: Vec<u8> = buffer.drain(..=at).collect();
        lines.push(String::from_utf8_lossy(&raw).into_owned());
    }
    if buffer.len() > MAX_LINE {
        return Err(format!("the IRC server sent a line over {MAX_LINE} bytes"));
    }
    Ok(lines)
}

/// The longest IRC line kept waiting for its end.
const MAX_LINE: usize = 16 * 1024;

#[cfg(test)]
mod tests {
    use super::*;

    /// S-37 (Gemini, 2026-12-01): a server that never sent a line end
    /// grew the read buffer without limit.
    /// S-37: the TLS client is set up with the bundled roots.
    #[test]
    fn the_tls_setup_has_its_roots() {
        let config = tls_config();
        assert!(Arc::ptr_eq(&config, &tls_config()), "made once");
        assert!(!webpki_roots::TLS_SERVER_ROOTS.is_empty());
    }

    /// S-37: a real TLS handshake with Twitch's chat server, read up to its
    /// welcome. Network, so ignored by default: run by hand with
    /// `cargo test -p fcap-sources -- --ignored twitch_speaks_tls`. Sends a
    /// guest nick only and joins no channel.
    #[test]
    #[ignore]
    fn twitch_speaks_tls() {
        let addr = (HOST, PORT).to_socket_addrs().unwrap().next().unwrap();
        let tcp = TcpStream::connect_timeout(&addr, Duration::from_secs(10)).unwrap();
        tcp.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let server = rustls::pki_types::ServerName::try_from(HOST).unwrap();
        let conn = rustls::ClientConnection::new(tls_config(), server).unwrap();
        let mut stream = rustls::StreamOwned::new(conn, tcp);
        stream.write_all(b"NICK justinfan54321\r\n").unwrap();
        let mut seen = Vec::new();
        let mut chunk = [0u8; 4096];
        while !String::from_utf8_lossy(&seen).contains(" 001 ") {
            let n = stream.read(&mut chunk).expect("a reply over TLS");
            assert!(n > 0, "closed: {}", String::from_utf8_lossy(&seen));
            seen.extend_from_slice(&chunk[..n]);
        }
    }

    #[test]
    fn a_line_without_an_end_is_not_kept_forever() {
        let mut buffer = b"PING :a\r\n:x PRIVMSG #c :hi\r\npartial".to_vec();
        let lines = take_lines(&mut buffer).expect("lines");
        assert_eq!(lines.len(), 2);
        assert_eq!(buffer, b"partial");

        let mut endless = vec![b'z'; MAX_LINE + 1];
        assert!(take_lines(&mut endless).is_err());
    }

    #[test]
    fn channel_names_pin_to_the_login_charset() {
        assert_eq!(sanitize_channel("#MikeCam_1"), "mikecam_1");
        // CRLF-injection attempt: everything but the login charset drops, so
        // the `\r\nJOIN` payload can never reach the handshake.
        assert_eq!(sanitize_channel("foo\r\nJOIN #victim"), "foojoinvictim");
        assert_eq!(sanitize_channel("  \r\n  "), "");
        assert!(!sanitize_channel("anychannel").contains(['\r', '\n', ' ']));
    }

    #[test]
    fn privmsg_lines_parse_and_noise_skips() {
        let (user, text) =
            parse_privmsg(":somefan!somefan@somefan.tmi.twitch.tv PRIVMSG #mike :hello world!\r\n")
                .expect("parses");
        assert_eq!(user, "somefan");
        assert_eq!(text, "hello world!");

        assert!(parse_privmsg("PING :tmi.twitch.tv").is_none());
        assert!(parse_privmsg(":tmi.twitch.tv 001 justinfan :Welcome").is_none());
        assert!(parse_privmsg("garbage").is_none());
    }
}
