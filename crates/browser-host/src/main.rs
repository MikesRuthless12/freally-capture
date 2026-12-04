//! CAP-N77 — the **freally-browser-host** executable: a thin entry into the
//! library (`lib.rs`), where the protocol, the URL gates and the CEF backend
//! live. On Windows the CEF build runs through CEF's sandbox bootstrap instead
//! (`RunConsoleMain` in the library's DLL); this executable then refuses.

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(browser_host::exe_main())
}
