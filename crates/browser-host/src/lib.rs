//! CAP-N77 — the **freally-browser-host** (protocol v1), as a library: the
//! thin executable (`main.rs`) and, on Windows, the DLL CEF's sandbox
//! bootstrap loads (`RunConsoleMain`) both run [`host_main`].
//!
//! ⛔ **The renderer is never run without its sandbox** (Gemini's review,
//! S-18). This host loads arbitrary web pages, so a renderer compromise must
//! be contained. Windows: CEF 138+ ships no `cef_sandbox.lib`; the sandbox comes
//! from CEF's `bootstrapc.exe`, renamed `freally-browser-host.exe`, which loads
//! `freally-browser-host.dll` (this library) and hands it the sandbox. The bare
//! executable refuses to run the CEF backend, and the DLL refuses a null
//! sandbox. Linux: the SUID `chrome-sandbox` helper or unprivileged user
//! namespaces, checked first; without either, the host refuses. macOS: the
//! Seatbelt sandbox needs helper bundles this component does not build yet, so
//! the host refuses there. A refusal exits 3, which the app reports as the
//! Browser Runtime being unavailable.
//!
//! Renders `--url` offscreen via the CEF runtime at `--cef` and streams the
//! `FBH1` header + fixed-size RGBA frames on stdout; the app side
//! (`fcap_sources::browser`) pumps them like any decode pipe. The normative
//! contract lives in `design/browser-host-protocol.md`.
//!
//! **This workspace build is the skeleton:** the real CEF OSR backend is
//! compiled ONLY by the CI component build (`--features cef`, linked against
//! the pinned CEF SDK per OS) and published as a release asset the component
//! installer fetches. Built without the feature, the host validates its
//! arguments and exits **3** with an honest one-line reason — exactly what
//! the protocol reserves for "CEF runtime missing/incompatible".

use std::ffi::c_void;

/// The parsed invocation (protocol v1's argument surface).
#[derive(Debug, PartialEq)]
struct Args {
    url: String,
    width: u32,
    height: u32,
    fps: u32,
    transparent: bool,
    cef: String,
}

/// The protocol's scheme allowlist, and **the only** gate for any URL this host
/// loads — the one from argv *and* every navigation the page then asks for.
///
/// Checking argv alone would be a hole: a page served over http can redirect
/// (302, `location.href`, `window.open`, a frame) to `file://` and read local
/// files, or to `javascript:`/`data:` to run script the operator never chose.
/// The initial URL being safe says nothing about where the page goes next.
///
/// **The CEF backend MUST call this from its navigation handler** (`OnBeforeBrowse`
/// and the resource-request path) and refuse anything it rejects — see
/// `design/browser-host-protocol.md`. Keeping one function means the argv rule
/// and the redirect rule can never drift apart.
///
/// Fails closed: schemes are case-insensitive (RFC 3986), and anything that is
/// not plainly http/https is refused — `file://` and its UNC forms (which would
/// stat a network path, the CAP-M16 rule), `javascript:`, `data:`, `blob:`,
/// `about:`, `chrome:`, and any scheme invented later. Local files already play
/// through the Media/Image sources.
pub fn is_allowed_url(url: &str) -> bool {
    let url = url.trim().to_ascii_lowercase();
    url.starts_with("http://") || url.starts_with("https://")
}

/// Whether a page may load a **subresource** (an image, a script, a fetch, a
/// socket) from `url`, or be redirected there (Gemini's review, S-3). Only the
/// top-level navigation was gated before, so a page could load or redirect to
/// `file://` — on Windows a UNC path sends the user's NTLM hash to its host.
///
/// The web's own schemes only: http(s), ws(s), inline `data:`, and `blob:`
/// URLs of an http(s) origin. Anything else (`file:`, a bare UNC path,
/// `javascript:`, `ftp:`, `chrome:`, a `blob:` of no web origin) is refused.
pub fn is_allowed_subresource_url(url: &str) -> bool {
    let url = url.trim().to_ascii_lowercase();
    if let Some(inner) = url.strip_prefix("blob:") {
        return is_allowed_url(inner);
    }
    is_allowed_url(&url)
        || url.starts_with("ws://")
        || url.starts_with("wss://")
        || url.starts_with("data:")
}

/// Hand-rolled parsing — the protocol is tiny and the host takes no deps.
fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut url = None;
    let mut width = None;
    let mut height = None;
    let mut fps = None;
    let mut transparent = false;
    let mut cef = None;
    let mut iter = argv.iter();
    while let Some(flag) = iter.next() {
        let mut value = |name: &str| -> Result<String, String> {
            iter.next()
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match flag.as_str() {
            "--url" => url = Some(value("--url")?),
            "--width" => width = Some(value("--width")?),
            "--height" => height = Some(value("--height")?),
            "--fps" => fps = Some(value("--fps")?),
            "--cef" => cef = Some(value("--cef")?),
            "--transparent" => transparent = true,
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    let parse_u32 = |name: &str, text: Option<String>, min: u32, max: u32| -> Result<u32, String> {
        let text = text.ok_or_else(|| format!("{name} is required"))?;
        let n: u32 = text
            .parse()
            .map_err(|_| format!("{name} must be a number, got {text:?}"))?;
        // max-then-min: u32::clamp panics when min > max, and honest bounds
        // beat a panic in a helper the app supervises.
        Ok(n.max(min).min(max))
    };
    let url = url.ok_or("--url is required")?.trim().to_string();
    if !is_allowed_url(&url) {
        return Err("--url must be http:// or https:// (protocol v1)".into());
    }
    Ok(Args {
        url,
        width: parse_u32("--width", width, 64, 3840)?,
        height: parse_u32("--height", height, 64, 2160)?,
        fps: parse_u32("--fps", fps, 1, 60)?,
        transparent,
        cef: cef.ok_or("--cef is required")?,
    })
}

/// The executable's entry (`main.rs`). With the CEF backend on Windows it
/// refuses: there the host runs only through CEF's sandbox bootstrap, never
/// as a bare executable (S-18).
pub fn exe_main() -> u8 {
    #[cfg(all(windows, feature = "cef"))]
    {
        eprintln!(
            "freally-browser-host: this build runs only through CEF's sandbox bootstrap \
             (bootstrapc.exe as freally-browser-host.exe, beside freally-browser-host.dll)"
        );
        3
    }
    #[cfg(not(all(windows, feature = "cef")))]
    {
        host_main(std::ptr::null_mut())
    }
}

/// The entry CEF's console bootstrap (`bootstrapc.exe`) calls in this DLL,
/// with the sandbox it set up (S-18). CEF reads the process's own command
/// line, and so does [`host_main`]; `argc`/`argv` are not needed.
///
/// # Safety
/// Called once by the bootstrap, on its main thread, with its own pointers.
#[cfg(all(windows, feature = "cef"))]
#[no_mangle]
pub unsafe extern "C" fn RunConsoleMain(
    _argc: std::os::raw::c_int,
    _argv: *mut *mut std::os::raw::c_char,
    sandbox_info: *mut c_void,
    _version_info: *mut c_void,
) -> std::os::raw::c_int {
    if sandbox_info.is_null() {
        eprintln!("freally-browser-host: the bootstrap gave no sandbox; refusing to render");
        return 3;
    }
    std::os::raw::c_int::from(host_main(sandbox_info))
}

/// The host: CEF's own subprocesses dispatch first, then the main browser
/// process parses its arguments and renders. `sandbox` is the bootstrap's
/// sandbox on Windows, null elsewhere. Returns the process exit code.
fn host_main(sandbox: *mut c_void) -> u8 {
    #[cfg(all(target_os = "macos", feature = "cef"))]
    {
        let _ = sandbox;
        eprintln!(
            "freally-browser-host: the renderer sandbox is not built for macOS yet, and \
             this host never renders without it"
        );
        return 3;
    }
    // CEF relaunches this exe for its own subprocesses (GPU, renderer, utility)
    // with `--type=` args our parser doesn't understand. cef_execute_process
    // must run BEFORE we parse, so a subprocess exits here without ever reaching
    // the argument check. Returns None only in the main browser process.
    #[cfg(feature = "cef")]
    if let Some(code) = cef_backend::run_subprocess_if_any(sandbox) {
        return code;
    }
    #[cfg(not(feature = "cef"))]
    let _ = sandbox;

    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&argv) {
        Ok(args) => args,
        Err(err) => {
            eprintln!("freally-browser-host: {err}");
            return 2;
        }
    };

    // Exactly one of these two blocks survives cfg-stripping, so whichever
    // remains is main's tail expression.
    #[cfg(feature = "cef")]
    {
        cef_backend::run(args, sandbox)
    }
    #[cfg(not(feature = "cef"))]
    {
        // The skeleton build has no renderer — exit 3 per the protocol so
        // the app reports "component missing/incompatible", never a hang.
        let _ = args;
        eprintln!(
            "freally-browser-host: built without the CEF backend — install the \
             Browser Runtime component build (this binary is the workspace skeleton)"
        );
        3
    }
}

/// `bgra` (CEF's paint order) as RGBA, the protocol's order, into `out`
/// (reused frame to frame). The paints went out as CEF gave them, red and
/// blue swapped (Gemini's review, B-7).
#[cfg_attr(not(feature = "cef"), allow(dead_code))]
fn bgra_to_rgba(bgra: &[u8], out: &mut Vec<u8>) {
    out.clear();
    out.extend_from_slice(bgra);
    for px in out.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
}

// The real OSR renderer, compiled only under `--features cef` against the pinned
// CEF SDK (linked by build.rs). Skeleton and real build share `main` + argument
// parsing byte-for-byte; only this module differs.
#[cfg(feature = "cef")]
#[path = "cef_backend.rs"]
mod cef_backend;

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|s| s.to_string()).collect()
    }

    /// S-18 (Gemini, 2026-12-01): the renderer ran unsandboxed whenever the
    /// SDK had no cef_sandbox.lib, which since CEF 138 is always. With the
    /// CEF backend on Windows, the bare executable refuses, and so does the
    /// bootstrap entry when it is handed no sandbox.
    #[cfg(all(windows, feature = "cef"))]
    #[test]
    fn the_cef_host_never_runs_without_the_bootstrap_sandbox() {
        assert_eq!(exe_main(), 3);
        // SAFETY: a null sandbox is refused before any pointer is read.
        let code = unsafe {
            RunConsoleMain(
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(code, 3);
    }

    /// S-3 (Gemini, 2026-12-01): only the top-level navigation was gated, so
    /// a page could load `file://` subresources or redirect to them (on
    /// Windows a UNC path sends the user's NTLM hash to that host). Every
    /// resource load and redirect is now gated by this rule.
    #[test]
    fn a_subresource_may_load_from_the_web_and_nowhere_else() {
        for ok in [
            "http://example.com/a.png",
            "HTTPS://example.com/app.js",
            "ws://127.0.0.1:4455/",
            "wss://example.com/socket",
            "data:image/png;base64,AAAA",
            "blob:https://example.com/0f8e2a11-9c4d",
        ] {
            assert!(is_allowed_subresource_url(ok), "{ok}");
        }
        for refused in [
            "file:///C:/Users/me/secrets.txt",
            "file://attacker.example/share/x.png",
            r"\\attacker.example\share\x.png",
            "javascript:alert(1)",
            "ftp://example.com/x",
            "chrome://settings",
            "blob:file:///x",
            "blob:null/0f8e",
            "",
        ] {
            assert!(!is_allowed_subresource_url(refused), "{refused}");
        }
    }

    /// B-7 (Gemini, 2026-12-01): CEF paints BGRA and the protocol (and the
    /// app reading it) is RGBA; the paints went out as they came, red and
    /// blue swapped.
    #[test]
    fn a_bgra_paint_goes_out_as_rgba() {
        let mut out = Vec::new();
        bgra_to_rgba(&[1, 2, 3, 4, 10, 20, 30, 40], &mut out);
        assert_eq!(out, [3, 2, 1, 4, 30, 20, 10, 40]);
    }

    #[test]
    fn parses_a_full_invocation() {
        let args = parse_args(&argv(&[
            "--url",
            "https://example.com/overlay",
            "--width",
            "1280",
            "--height",
            "720",
            "--fps",
            "30",
            "--transparent",
            "--cef",
            "/cache/cef/current/dist",
        ]))
        .expect("valid");
        assert_eq!(
            args,
            Args {
                url: "https://example.com/overlay".into(),
                width: 1280,
                height: 720,
                fps: 30,
                transparent: true,
                cef: "/cache/cef/current/dist".into(),
            }
        );
    }

    #[test]
    fn refuses_non_http_urls_missing_args_and_clamps() {
        assert!(parse_args(&argv(&["--url", "file:///x", "--cef", "d"])).is_err());
        assert!(
            parse_args(&argv(&["--url", "https://x"])).is_err(),
            "--cef required"
        );
        assert!(parse_args(&argv(&["--bogus"])).is_err());
        let args = parse_args(&argv(&[
            "--url",
            "https://x",
            "--width",
            "999999",
            "--height",
            "1",
            "--fps",
            "0",
            "--cef",
            "d",
        ]))
        .expect("clamped, not rejected");
        assert_eq!((args.width, args.height, args.fps), (3840, 64, 1));
    }

    #[test]
    fn the_allowlist_gates_redirect_targets_not_just_argv() {
        assert!(is_allowed_url("https://example.com/overlay"));
        assert!(is_allowed_url("http://localhost:8080/x"));
        assert!(
            is_allowed_url("  HTTPS://Example.com  "),
            "case + surrounding space"
        );

        // Everything a redirected page could reach for. Each of these is a
        // realistic 302 / location.href target, not a theoretical scheme.
        for hostile in [
            "file:///C:/Windows/win.ini",
            "file:///etc/passwd",
            r"file://\server\share\x.html",
            "javascript:fetch('/steal')",
            "data:text/html,<script>alert(1)</script>",
            "blob:https://example.com/9b1d",
            "about:blank",
            "chrome://settings",
            "devtools://devtools/bundled/inspector.html",
            "ftp://example.com/x",
            "",
            "   ",
            "//example.com/protocol-relative",
            "ht\ttp://example.com",
        ] {
            assert!(!is_allowed_url(hostile), "must fail closed for {hostile:?}");
        }
    }
}
