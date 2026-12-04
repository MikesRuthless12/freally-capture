//! Optional **CEF (Chromium Embedded Framework)** runtime for Browser Sources
//! (Phase 8, TASK-702b/Task-18) — fetched on demand, **never bundled**.
//!
//! CEF is a ~100 MB Chromium runtime with its own (BSD) license and patent
//! surface, so — exactly like the ffmpeg wire-codec component — it is downloaded
//! only on an explicit click, **verified before anything is unpacked**, cached
//! per-user, and clearly labeled.
//!
//! The integrity story is honest for a runtime whose hash we can't embed at
//! build time: we do **not** hardcode a checksum. Instead [`resolve_build`]
//! fetches the official CEF build index over HTTPS
//! (`cef-builds.spotifycdn.com/index.json`), picks the newest stable
//! `minimal` distribution for this OS **within the pinned CEF line**
//! ([`PINNED_CEF_MAJOR`]), and takes that entry's authoritative **SHA-1**
//! straight from the index. The download is then verified against it before
//! extraction — the same trusted source vouches for both the file and its
//! hash. A mismatch refuses the install.
//!
//! Hardened after Gemini's review (S-17): HTTPS only and no redirect followed
//! ([`agent`]); the index, the download and the unpacked archive each capped;
//! the index's file name taken only as one plain `cef_binary_…_minimal.tar.bz2`
//! name; the archive unpacked entry by entry ([`extract_entries`]). Not done:
//! pinning a SHA-256. The index publishes SHA-1 only, and pinning one build's
//! digest would freeze the runtime at that build, giving up the in-line
//! Chromium security updates the pin to a major exists for; TLS to the CDN is
//! the trust root either way.
//!
//! This module ships the **download + verify + extract** half. The browser
//! source that *renders* through the extracted runtime is the named follow-on
//! milestone (it needs the CEF host process + the compositor tap); the runtime
//! path is exposed via [`installed`] for it.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use thiserror::Error;

const INDEX_URL: &str = "https://cef-builds.spotifycdn.com/index.json";
const FILE_BASE: &str = "https://cef-builds.spotifycdn.com/";

/// The most the build index may be read (about 11 MB today). Gemini's review,
/// S-17: it was read with no limit.
const MAX_INDEX_BYTES: u64 = 64 * 1024 * 1024;
/// The most one runtime download may be, whatever the index declares (a
/// `minimal` archive is about 170 MB).
const MAX_DOWNLOAD_BYTES: u64 = 1024 * 1024 * 1024;
/// The most a runtime archive may unpack to, every entry together.
const MAX_UNPACKED_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// The HTTP agent for the index and the archive (S-17): HTTPS only, and no
/// redirect followed at all: the CDN serves both directly (checked
/// 2026-12-04), so a redirect is never the CDN's own answer.
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(60))
        .https_only(true)
        .redirects(0)
        .build()
}

/// GET `url` with [`agent`], refusing anything but a 200.
fn get(url: &str) -> Result<ureq::Response, CefError> {
    let response = agent()
        .get(url)
        .call()
        .map_err(|err| CefError::Http(err.to_string()))?;
    if response.status() != 200 {
        return Err(CefError::Http(format!(
            "the CEF CDN answered {} for {url}",
            response.status()
        )));
    }
    Ok(response)
}

/// The CEF line the **browser host** is built against.
///
/// CEF has no ABI stability *across majors* (`design/browser-host-protocol.md`),
/// and the host refuses a runtime it was not built against with exit code 3. So
/// the fetcher must never hand it whatever `index.json` calls latest: that would
/// spend a ~100 MB download to arrive at a Browser source that dead-ends.
///
/// Pinning the **major**, not an exact build, is deliberate — Chromium security
/// patches inside the line are still picked up automatically (the newest stable
/// `minimal` *within* this major wins), which matters for a browser engine.
///
/// **Bump this together with the host's CI build — they are one unit.**
pub const PINNED_CEF_MAJOR: u32 = 151;

/// The CEF CDN platform key for this build target (`None` if CEF publishes no
/// build for it — said honestly).
pub fn platform_key() -> Option<&'static str> {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        Some("windows64")
    }
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    {
        Some("windowsarm64")
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        Some("linux64")
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        Some("linuxarm64")
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Some("macosarm64")
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        Some("macosx64")
    }
    #[cfg(not(any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
    )))]
    {
        None
    }
}

#[derive(Debug, Error)]
pub enum CefError {
    #[error("CEF publishes no browser-source runtime for this platform")]
    Unsupported,
    #[error(
        "the CEF build index has no stable {0}.x runtime for this platform. The Browser Runtime is pinned to the CEF line its host was built against, so a newer line cannot be substituted — update the app, or retry later."
    )]
    PinnedUnavailable(u32),
    #[error("could not reach the CEF build index / download: {0}")]
    Http(String),
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error(
        "the downloaded CEF runtime does not match the index checksum — refusing to install it \
         (expected {expected}, got {got}). Retry later."
    )]
    HashMismatch { expected: String, got: String },
    #[error("could not unpack the CEF archive: {0}")]
    Archive(String),
    #[error("the download was cancelled")]
    Cancelled,
}

// --- the slice of the CDN index.json we read (unknown fields ignored) ---------

#[derive(Debug, Deserialize)]
struct Index(HashMap<String, PlatformEntry>);

#[derive(Debug, Deserialize)]
struct PlatformEntry {
    #[serde(default)]
    versions: Vec<VersionEntry>,
}

#[derive(Debug, Deserialize)]
struct VersionEntry {
    #[serde(default)]
    cef_version: String,
    #[serde(default)]
    channel: String,
    #[serde(default)]
    files: Vec<FileEntry>,
}

#[derive(Debug, Deserialize)]
struct FileEntry {
    #[serde(default)]
    name: String,
    #[serde(default)]
    sha1: String,
    #[serde(default)]
    size: u64,
    #[serde(default, rename = "type")]
    kind: String,
}

/// The resolved build to fetch — the newest stable `minimal` for this OS, with
/// the CDN's authoritative SHA-1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefBuild {
    pub cef_version: String,
    pub name: String,
    pub url: String,
    pub sha1: String,
    pub size_bytes: u64,
}

/// Fetch the CEF build index and resolve the newest stable `minimal` build for
/// this platform **in the pinned CEF line** (with its authoritative SHA-1).
/// Blocking — run off the UI thread.
pub fn resolve_build() -> Result<CefBuild, CefError> {
    let key = platform_key().ok_or(CefError::Unsupported)?;
    let reader = get(INDEX_URL)?.into_reader().take(MAX_INDEX_BYTES);
    let index: Index = serde_json::from_reader(BufReader::new(reader))
        .map_err(|err| CefError::Http(format!("could not parse the CEF index: {err}")))?;
    pick_build(&index, key, PINNED_CEF_MAJOR).ok_or(CefError::PinnedUnavailable(PINNED_CEF_MAJOR))
}

/// Pure selection: newest **stable** version (by Chromium version) **in the
/// `major` CEF line** whose files include a `minimal` entry with a non-empty
/// sha1. `major` is a parameter rather than the constant so the selection is
/// testable without the network — [`resolve_build`] passes [`PINNED_CEF_MAJOR`].
fn pick_build(index: &Index, key: &str, major: u32) -> Option<CefBuild> {
    let platform = index.0.get(key)?;
    let best = platform
        .versions
        .iter()
        .filter(|v| v.channel.eq_ignore_ascii_case("stable"))
        // The ABI gate: a different major would be refused by the host.
        .filter(|v| cef_major(&v.cef_version) == Some(major))
        .filter(|v| v.files.iter().any(is_usable_minimal))
        .max_by_key(|v| chromium_ord(&v.cef_version))?;
    let file = best.files.iter().find(|f| is_usable_minimal(f))?;
    Some(CefBuild {
        cef_version: best.cef_version.clone(),
        name: file.name.clone(),
        url: format!("{FILE_BASE}{}", urlencode_name(&file.name)),
        sha1: file.sha1.clone(),
        size_bytes: file.size,
    })
}

/// The CEF major — the leading integer of a `cef_version` — which tracks the
/// Chromium major and is CEF's ABI boundary.
fn cef_major(cef_version: &str) -> Option<u32> {
    cef_version
        .split('.')
        .next()?
        .trim_matches(|c: char| !c.is_ascii_digit())
        .parse()
        .ok()
}

fn is_usable_minimal(f: &FileEntry) -> bool {
    f.kind.eq_ignore_ascii_case("minimal") && f.sha1.len() == 40 && plain_archive_name(&f.name)
}

/// One plain CEF `minimal` archive name, as the CDN names them (S-17: the
/// index's `name` went into the download URL unchecked): `cef_binary_…`
/// ending `_minimal.tar.bz2`, of letters, digits and `. _ + -` only, so it
/// can be no path, no query and no other file.
fn plain_archive_name(name: &str) -> bool {
    name.starts_with("cef_binary_")
        && name.ends_with("_minimal.tar.bz2")
        && !name.contains("..")
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
}

/// Order key from the embedded `chromium-X.Y.Z.W` in a `cef_version` string.
fn chromium_ord(cef_version: &str) -> (u32, u32, u32, u32) {
    let Some(rest) = cef_version.split("chromium-").nth(1) else {
        return (0, 0, 0, 0);
    };
    let mut parts = rest.split('.').map(|p| {
        p.trim_matches(|c: char| !c.is_ascii_digit())
            .parse()
            .unwrap_or(0)
    });
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

/// The CDN encodes `+` in the file name as `%2B` in the URL path.
fn urlencode_name(name: &str) -> String {
    name.replace('+', "%2B")
}

// --- install / status / remove ------------------------------------------------

/// A ready, verified CEF runtime install.
#[derive(Debug, Clone)]
pub struct CefRuntime {
    /// The extracted CEF distribution directory (contains `Release/`, `Resources/`).
    pub runtime_dir: PathBuf,
    pub cef_version: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Marker {
    sha1: String,
    name: String,
    cef_version: String,
    /// The extracted top-level dir name (e.g. `cef_binary_..._minimal`).
    dir: String,
}

fn cache_root() -> Option<PathBuf> {
    directories::ProjectDirs::from("com", "Freally", "Freally Capture")
        .map(|dirs| dirs.cache_dir().join("cef"))
}

/// The installed-and-verified CEF runtime, if any (reads the marker; no process).
pub fn installed() -> Option<CefRuntime> {
    installed_in(&cache_root()?.join("current"))
}

/// The runtime installed in `root` (the cache's `current`), if any.
fn installed_in(root: &std::path::Path) -> Option<CefRuntime> {
    let marker: Marker =
        serde_json::from_str(&fs::read_to_string(root.join("verified.json")).ok()?).ok()?;
    let runtime_dir = root.join(&marker.dir);
    if !runtime_dir.is_dir() {
        return None;
    }
    // A runtime of another CEF major is not this build's: its API hash fails
    // at launch, and Install must replace it rather than report it done
    // (Gemini's review, B-12).
    if cef_major(&marker.cef_version) != Some(PINNED_CEF_MAJOR) {
        return None;
    }
    Some(CefRuntime {
        runtime_dir,
        cef_version: marker.cef_version,
    })
}

/// Delete the installed runtime (the panel's Remove action).
pub fn remove() -> std::io::Result<()> {
    if let Some(root) = cache_root() {
        if root.exists() {
            fs::remove_dir_all(root)?;
        }
    }
    Ok(())
}

/// Where a fetch currently is (mirrors the ffmpeg component's phases).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchPhase {
    Downloading,
    Verifying,
    Extracting,
}

#[derive(Debug, Clone, Copy)]
pub struct FetchProgress {
    pub phase: FetchPhase,
    pub received: u64,
    pub total: Option<u64>,
    pub bytes_per_sec: u64,
}

/// Download `build`, verify its SHA-1, and extract it. Blocking — run on a
/// worker thread. `cancel` aborts between chunks (the partial file is removed).
pub fn install(
    build: &CefBuild,
    mut progress: impl FnMut(FetchProgress),
    cancel: &AtomicBool,
) -> Result<CefRuntime, CefError> {
    // Already installed → reuse it; never re-download (idempotent, like ffmpeg).
    // A runtime of another CEF major does not count, so it is replaced below.
    if let Some(ready) = installed() {
        return Ok(ready);
    }
    let root = cache_root()
        .ok_or_else(|| CefError::Http("no per-user cache directory could be resolved".into()))?;
    let current = root.join("current");
    // A fresh install replaces any prior runtime.
    if current.exists() {
        fs::remove_dir_all(&current)?;
    }
    fs::create_dir_all(&current)?;
    let partial = root.join("download.partial");

    let result = download_and_verify(build, &partial, &mut progress, cancel);
    if result.is_err() {
        let _ = fs::remove_file(&partial);
        result?;
    }

    progress(FetchProgress {
        phase: FetchPhase::Extracting,
        received: build.size_bytes,
        total: Some(build.size_bytes),
        bytes_per_sec: 0,
    });
    let extracted = extract_tar_bz2(&partial, &current);
    let _ = fs::remove_file(&partial);
    extracted?;

    // The archive's single top-level dir is the runtime dir.
    let dir = top_level_dir(&current)?;
    let marker = Marker {
        sha1: build.sha1.clone(),
        name: build.name.clone(),
        cef_version: build.cef_version.clone(),
        dir: dir.clone(),
    };
    fs::write(
        current.join("verified.json"),
        serde_json::to_string_pretty(&marker).expect("marker serializes"),
    )?;
    tracing::info!(version = %build.cef_version, "CEF runtime installed + verified");
    Ok(CefRuntime {
        runtime_dir: current.join(dir),
        cef_version: build.cef_version.clone(),
    })
}

fn download_and_verify(
    build: &CefBuild,
    partial: &Path,
    progress: &mut impl FnMut(FetchProgress),
    cancel: &AtomicBool,
) -> Result<(), CefError> {
    let response = get(&build.url)?;
    let total = response
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
        .or(Some(build.size_bytes));
    let mut reader = response.into_reader();
    // No more than the index declared (S-17: there was no cap at all).
    let limit = match build.size_bytes {
        0 => MAX_DOWNLOAD_BYTES,
        declared => declared.min(MAX_DOWNLOAD_BYTES),
    };

    let mut out = File::create(partial)?;
    let mut hasher = Sha1::new();
    let started = Instant::now();
    let mut last_emit = Instant::now() - Duration::from_secs(1);
    let received = copy_capped(
        &mut reader,
        &mut out,
        &mut hasher,
        limit,
        cancel,
        &mut |received| {
            if last_emit.elapsed() >= Duration::from_millis(100) {
                let elapsed = started.elapsed().as_secs_f64().max(0.001);
                progress(FetchProgress {
                    phase: FetchPhase::Downloading,
                    received,
                    total,
                    bytes_per_sec: (received as f64 / elapsed) as u64,
                });
                last_emit = Instant::now();
            }
        },
    )?;
    out.sync_all()?;
    drop(out);

    progress(FetchProgress {
        phase: FetchPhase::Verifying,
        received,
        total,
        bytes_per_sec: 0,
    });
    let got = hex(&hasher.finalize());
    if !got.eq_ignore_ascii_case(&build.sha1) {
        return Err(CefError::HashMismatch {
            expected: build.sha1.clone(),
            got,
        });
    }
    Ok(())
}

/// Copy `reader` into `out`, hashing it, until it ends or `cancel` is set;
/// past `limit` bytes it stops with an error. Reports the bytes so far to
/// `received`. Returns how many it copied.
fn copy_capped(
    reader: &mut impl Read,
    out: &mut impl Write,
    hasher: &mut Sha1,
    limit: u64,
    cancel: &AtomicBool,
    received_so_far: &mut dyn FnMut(u64),
) -> Result<u64, CefError> {
    let mut received = 0u64;
    let mut buffer = vec![0u8; 256 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(CefError::Cancelled);
        }
        let read = reader
            .read(&mut buffer)
            .map_err(|err| CefError::Http(err.to_string()))?;
        if read == 0 {
            return Ok(received);
        }
        received += read as u64;
        if received > limit {
            return Err(CefError::Http(format!(
                "the CEF download is larger than the {limit} bytes the index declared"
            )));
        }
        hasher.update(&buffer[..read]);
        out.write_all(&buffer[..read])?;
        received_so_far(received);
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Extract a `.tar.bz2` into `target_dir`. `MultiBzDecoder` handles CEF's
/// multi-stream bzip2 (concatenated streams — a single-stream decoder would stop
/// after the first and truncate the tar). The archive was SHA-1-verified, and
/// [`extract_entries`] checks every entry besides.
fn extract_tar_bz2(archive: &Path, target_dir: &Path) -> Result<(), CefError> {
    let file = File::open(archive)?;
    let decoder = bzip2::read::MultiBzDecoder::new(BufReader::new(file));
    extract_entries(tar::Archive::new(decoder), target_dir, MAX_UNPACKED_BYTES)
}

/// Unpack `archive` into `target_dir` entry by entry (Gemini's review, S-17:
/// `tar::unpack` took the whole archive as it came). Every entry must sit
/// under one top-level `cef_binary*` folder with plain path parts; only
/// files, folders and symlinks that stay inside that folder are taken (no
/// hard links, devices or pipes); and all of it together stays under `cap`
/// bytes.
fn extract_entries<R: Read>(
    mut archive: tar::Archive<R>,
    target_dir: &Path,
    cap: u64,
) -> Result<(), CefError> {
    use std::path::Component;
    let refuse = |why: String| CefError::Archive(why);
    let mut top: Option<std::ffi::OsString> = None;
    let mut unpacked = 0u64;
    for entry in archive.entries().map_err(|err| refuse(err.to_string()))? {
        let mut entry = entry.map_err(|err| refuse(err.to_string()))?;
        let path = entry
            .path()
            .map_err(|err| refuse(err.to_string()))?
            .into_owned();
        if !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            return Err(refuse(format!(
                "an entry with an unsafe path: {}",
                path.display()
            )));
        }
        let first = path
            .components()
            .next()
            .map(|part| part.as_os_str().to_owned())
            .ok_or_else(|| refuse("an entry with an empty path".into()))?;
        if !first.to_string_lossy().starts_with("cef_binary") {
            return Err(refuse(format!(
                "an entry outside the runtime: {}",
                path.display()
            )));
        }
        if top.get_or_insert_with(|| first.clone()) != &first {
            return Err(refuse("more than one top-level folder".into()));
        }
        match entry.header().entry_type() {
            tar::EntryType::Regular | tar::EntryType::Directory => {}
            tar::EntryType::Symlink => {
                let target = entry
                    .link_name()
                    .map_err(|err| refuse(err.to_string()))?
                    .ok_or_else(|| refuse("a symlink with no target".into()))?;
                if !link_stays_inside(&path, &target) {
                    return Err(refuse(format!(
                        "a symlink leaving the runtime: {} -> {}",
                        path.display(),
                        target.display()
                    )));
                }
            }
            other => {
                return Err(refuse(format!(
                    "an entry of a kind not taken ({other:?}): {}",
                    path.display()
                )))
            }
        }
        unpacked = unpacked.saturating_add(entry.header().size().unwrap_or(u64::MAX));
        if unpacked > cap {
            return Err(refuse(format!(
                "the archive unpacks to more than {cap} bytes"
            )));
        }
        if !entry
            .unpack_in(target_dir)
            .map_err(|err| refuse(err.to_string()))?
        {
            return Err(refuse(format!(
                "an entry outside the folder: {}",
                path.display()
            )));
        }
    }
    Ok(())
}

/// Whether a symlink at `entry` pointing at `target` stays inside the top-level
/// folder `entry` starts with: a relative target whose `..`s never climb out.
fn link_stays_inside(entry: &Path, target: &Path) -> bool {
    use std::path::Component;
    let mut stack: Vec<&std::ffi::OsStr> = match entry.parent() {
        Some(parent) => parent.iter().collect(),
        None => return false,
    };
    for part in target.components() {
        match part {
            Component::Normal(name) => stack.push(name),
            Component::CurDir => {}
            Component::ParentDir => {
                stack.pop();
                if stack.is_empty() {
                    return false;
                }
            }
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    !stack.is_empty()
}

/// The single top-level directory the CEF archive unpacked into.
fn top_level_dir(dir: &Path) -> Result<String, CefError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                if name.starts_with("cef_binary") {
                    return Ok(name.to_string());
                }
            }
        }
    }
    Err(CefError::Archive(
        "the CEF archive had no cef_binary_* directory".into(),
    ))
}

#[cfg(test)]
mod s17_tests {
    use super::*;

    const GOOD: &str =
        "cef_binary_151.3.24+g2384915+chromium-151.0.7922.174_windows64_minimal.tar.bz2";

    /// S-17 (Gemini, 2026-12-01): the index's `name` went into the download
    /// URL unchecked. Only one plain `cef_binary_…_minimal.tar.bz2` name is taken.
    #[test]
    fn a_file_name_from_the_index_is_one_plain_minimal_archive_name() {
        assert!(plain_archive_name(GOOD));
        for bad in [
            "",
            "../cef_binary_x_minimal.tar.bz2",
            "cef_binary_x/../../y_minimal.tar.bz2",
            "cef_binary_x\\y_minimal.tar.bz2",
            "evil_minimal.tar.bz2",
            "cef_binary_x_minimal.tar.bz2?x=1",
            "cef_binary_x_minimal.tar.xz",
        ] {
            assert!(!plain_archive_name(bad), "{bad:?}");
        }
    }

    fn archive(build: impl FnOnce(&mut tar::Builder<Vec<u8>>)) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        build(&mut builder);
        builder.into_inner().unwrap()
    }

    fn file(builder: &mut tar::Builder<Vec<u8>>, path: &str, bytes: &[u8]) {
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_entry_type(tar::EntryType::Regular);
        header.set_mode(0o644);
        builder.append_data(&mut header, path, bytes).unwrap();
    }

    fn link(builder: &mut tar::Builder<Vec<u8>>, kind: tar::EntryType, path: &str, target: &str) {
        let mut header = tar::Header::new_gnu();
        header.set_size(0);
        header.set_entry_type(kind);
        header.set_mode(0o777);
        builder.append_link(&mut header, path, target).unwrap();
    }

    fn unpack(bytes: Vec<u8>, cap: u64) -> Result<(), CefError> {
        let dir = std::env::temp_dir().join(format!(
            "fcap-cef-s17-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let result = extract_entries(tar::Archive::new(std::io::Cursor::new(bytes)), &dir, cap);
        let _ = std::fs::remove_dir_all(&dir);
        result
    }

    /// S-17: the archive was unpacked whole by `tar::unpack`, which takes
    /// links, devices and any top-level path. Each entry is now checked.
    #[test]
    fn a_runtime_archive_is_unpacked_entry_by_entry_and_unsafe_ones_refused() {
        let good = archive(|b| {
            file(b, "cef_binary_x/Release/libcef.dll", b"dll");
            file(b, "cef_binary_x/Resources/icudtl.dat", b"icu");
        });
        assert!(unpack(good, 1 << 20).is_ok());
        // A link inside the runtime (macOS's framework has them) is taken;
        // checked here rather than unpacked, as Windows needs a privilege to
        // make one.
        let inside = Path::new("cef_binary_x/Frameworks/Versions/Current");
        assert!(link_stays_inside(inside, Path::new("A")));
        assert!(link_stays_inside(inside, Path::new("../Versions/A")));
        assert!(!link_stays_inside(inside, Path::new("../../../../outside")));
        assert!(!link_stays_inside(inside, Path::new("/etc/passwd")));

        let outside = archive(|b| file(b, "other_dir/x", b"x"));
        assert!(
            unpack(outside, 1 << 20).is_err(),
            "outside the cef_binary dir"
        );

        let escaping = archive(|b| {
            link(
                b,
                tar::EntryType::Symlink,
                "cef_binary_x/out",
                "../../../etc",
            );
        });
        assert!(
            unpack(escaping, 1 << 20).is_err(),
            "a symlink leaving the runtime"
        );

        let absolute = archive(|b| {
            link(
                b,
                tar::EntryType::Symlink,
                "cef_binary_x/abs",
                "/etc/passwd",
            );
        });
        assert!(unpack(absolute, 1 << 20).is_err(), "an absolute symlink");

        let hard = archive(|b| {
            file(b, "cef_binary_x/a", b"a");
            link(b, tar::EntryType::Link, "cef_binary_x/b", "cef_binary_x/a");
        });
        assert!(unpack(hard, 1 << 20).is_err(), "a hard link");

        let big = archive(|b| file(b, "cef_binary_x/big", &[0u8; 4096]));
        assert!(unpack(big, 1024).is_err(), "past the size cap");
    }

    /// S-17: the download had no byte cap. It stops past the size the index
    /// declared.
    #[test]
    fn a_download_stops_past_its_declared_size() {
        let mut out = Vec::new();
        let mut hasher = Sha1::new();
        let ok = copy_capped(
            &mut &[7u8; 100][..],
            &mut out,
            &mut hasher,
            100,
            &AtomicBool::new(false),
            &mut |_| {},
        );
        assert_eq!(ok.unwrap(), 100);
        let mut out = Vec::new();
        let over = copy_capped(
            &mut &[7u8; 101][..],
            &mut out,
            &mut hasher,
            100,
            &AtomicBool::new(false),
            &mut |_| {},
        );
        assert!(over.is_err());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-12 (Gemini, 2026-12-01): a runtime from before an app update that
    /// moved PINNED_CEF_MAJOR counted as installed, so it was loaded (and
    /// failed its API hash) and Install said it was done without upgrading.
    #[test]
    fn only_the_pinned_major_counts_as_installed() {
        let root = std::env::temp_dir().join(format!("fcap-test-cef-{}", std::process::id()));
        std::fs::create_dir_all(root.join("cef_binary_x")).unwrap();
        let marker = |major: u32| {
            let marker = Marker {
                sha1: String::new(),
                name: String::new(),
                cef_version: format!("{major}.1.2+g0+chromium-{major}.0.0.0"),
                dir: "cef_binary_x".into(),
            };
            std::fs::write(
                root.join("verified.json"),
                serde_json::to_string(&marker).unwrap(),
            )
            .unwrap();
        };
        marker(PINNED_CEF_MAJOR - 1);
        assert!(
            installed_in(&root).is_none(),
            "an older major is not installed"
        );
        marker(PINNED_CEF_MAJOR);
        assert!(installed_in(&root).is_some());
    }

    #[test]
    fn platform_key_is_a_known_cdn_key_or_none() {
        // Whatever this build target is, the key (if any) is one the CDN uses.
        if let Some(key) = platform_key() {
            assert!(matches!(
                key,
                "windows64" | "windowsarm64" | "linux64" | "linuxarm64" | "macosarm64" | "macosx64"
            ));
        }
    }

    #[test]
    fn chromium_ord_parses_and_orders() {
        let a = chromium_ord("119.4.7+g55e15c8+chromium-119.0.6045.124");
        let b = chromium_ord("120.1.0+gabcdef0+chromium-120.0.6099.109");
        assert_eq!(a, (119, 0, 6045, 124));
        assert!(b > a, "newer chromium sorts higher");
        assert_eq!(chromium_ord("no-chromium-here"), (0, 0, 0, 0));
    }

    #[test]
    fn urlencode_encodes_plus() {
        assert_eq!(
            urlencode_name("cef_binary_1+2+chromium.tar.bz2"),
            "cef_binary_1%2B2%2Bchromium.tar.bz2"
        );
    }

    #[test]
    fn pick_build_takes_newest_stable_minimal_with_a_real_sha1() {
        let json = r#"{
          "windows64": { "versions": [
            { "cef_version": "118.0.0+gaaaa+chromium-118.0.5993.88", "channel": "stable",
              "files": [ {"name":"cef_binary_118_old_minimal.tar.bz2","sha1":"1111111111111111111111111111111111111111","size":100,"type":"minimal"} ] },
            { "cef_version": "120.0.0+gbbbb+chromium-120.0.6099.109", "channel": "stable",
              "files": [
                {"name":"cef_binary_120_new_standard.tar.bz2","sha1":"2222222222222222222222222222222222222222","size":200,"type":"standard"},
                {"name":"cef_binary_120+new_minimal.tar.bz2","sha1":"3333333333333333333333333333333333333333","size":150,"type":"minimal"}
              ] },
            { "cef_version": "121.0.0+gcccc+chromium-121.0.6167.85", "channel": "beta",
              "files": [ {"name":"cef_binary_121_beta_minimal.tar.bz2","sha1":"4444444444444444444444444444444444444444","size":150,"type":"minimal"} ] }
          ] }
        }"#;
        let index: Index = serde_json::from_str(json).unwrap();
        let build = pick_build(&index, "windows64", 120).expect("resolves a build");
        // Newest STABLE (120, not the 121 beta), the minimal file, sha1 intact,
        // and the URL has the + encoded.
        assert_eq!(build.cef_version, "120.0.0+gbbbb+chromium-120.0.6099.109");
        assert_eq!(build.sha1, "3333333333333333333333333333333333333333");
        assert_eq!(build.size_bytes, 150);
        assert_eq!(
            build.url,
            format!("{FILE_BASE}cef_binary_120%2Bnew_minimal.tar.bz2")
        );

        // The pin is the ABI gate: the OLDER line still resolves to its own
        // newest build, and a line the index has no stable build for resolves
        // to nothing rather than silently falling back to a newer runtime the
        // host would refuse with exit 3.
        let older = pick_build(&index, "windows64", 118).expect("the pinned older line");
        assert_eq!(older.cef_version, "118.0.0+gaaaa+chromium-118.0.5993.88");
        assert!(
            pick_build(&index, "windows64", 121).is_none(),
            "121 is beta-only here — never substitute another major"
        );
        assert!(
            pick_build(&index, "windows64", 999).is_none(),
            "absent line"
        );
    }

    #[test]
    fn cef_major_reads_the_abi_line() {
        assert_eq!(
            cef_major("151.0.5+gd0f4e1a+chromium-151.0.7204.97"),
            Some(151)
        );
        assert_eq!(cef_major("99.2.9+gf426765+chromium-99.0.4844.51"), Some(99));
        assert_eq!(cef_major(""), None);
        assert_eq!(cef_major("nonsense"), None);
    }

    #[test]
    fn pick_build_is_none_for_unknown_platform() {
        let index: Index = serde_json::from_str(r#"{"windows64":{"versions":[]}}"#).unwrap();
        assert!(pick_build(&index, "solaris", PINNED_CEF_MAJOR).is_none());
    }

    /// The real thing (network + ~100 MB): resolve the newest stable build from
    /// the CEF index, download it, SHA-1-verify, extract, and confirm the runnable
    /// runtime files + idempotency. On demand:
    /// `cargo test -p fcap-encode --release -- --ignored --nocapture cef_end_to_end_download`
    #[test]
    #[ignore = "network + ~100 MB download — run on demand"]
    fn cef_end_to_end_download() {
        // Start clean so we exercise a real download, not a cached short-circuit.
        let _ = remove();
        let build = resolve_build().expect("resolve a build from the CEF index");
        eprintln!(
            "resolved CEF {} ({} MB): {}",
            build.cef_version,
            build.size_bytes / 1_000_000,
            build.url
        );
        assert_eq!(build.sha1.len(), 40, "index carries a real sha1");

        let cancel = AtomicBool::new(false);
        let mut last = 0u64;
        let ready = install(
            &build,
            |p| {
                if p.received.saturating_sub(last) > 20_000_000 {
                    last = p.received;
                    eprintln!(
                        "  {:?}: {} MB ({} MB/s)",
                        p.phase,
                        p.received / 1_000_000,
                        p.bytes_per_sec / 1_000_000
                    );
                }
            },
            &cancel,
        )
        .expect("CEF install succeeds (download + sha1 verify + extract)");

        eprintln!(
            "installed CEF {} at {}",
            ready.cef_version,
            ready.runtime_dir.display()
        );
        assert!(ready.runtime_dir.is_dir());
        // The minimal distribution must carry the runnable Release binaries.
        let release = ready.runtime_dir.join("Release");
        assert!(release.is_dir(), "Release/ present");
        // Windows/Linux ship a top-level Resources/; macOS keeps resources INSIDE
        // the "Chromium Embedded Framework.framework" bundle under Release/, so it
        // has no top-level Resources/ dir.
        #[cfg(not(target_os = "macos"))]
        assert!(ready.runtime_dir.join("Resources").is_dir(), "Resources/");
        // libcef.dll (win) / libcef.so (linux) / the framework bundle (macOS).
        let has_libcef = fs::read_dir(&release).unwrap().flatten().any(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n.contains("libcef") || n.contains("chromium embedded framework")
        });
        assert!(has_libcef, "CEF runtime present in Release/");
        assert!(installed().is_some(), "marker round-trips");

        // Idempotent: a second install returns the SAME runtime, never
        // re-downloading (the progress closure must never fire).
        let again = install(
            &build,
            |_| panic!("must not re-download an already-installed runtime"),
            &AtomicBool::new(false),
        )
        .expect("idempotent install");
        assert_eq!(again.runtime_dir, ready.runtime_dir);
    }
}
