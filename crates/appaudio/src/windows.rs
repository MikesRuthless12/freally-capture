//! Windows per-application audio capture (WASAPI **process loopback**).
//!
//! Two things live here, and only here (so `fcap-audio` stays
//! `#![forbid(unsafe_code)]`):
//!
//! 1. [`list_audio_apps`] — enumerate the render **audio sessions** on the
//!    default playback device and resolve each to a `(pid, name, exe)`. This is
//!    what the picker shows: the apps actually making sound right now.
//! 2. [`ProcessCapture`] — start a WASAPI capture bound to one process tree via
//!    `ActivateAudioInterfaceAsync` on the `VAD\Process_Loopback` virtual device
//!    with `PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE`. The device
//!    format is fixed by us (there is no `GetMixFormat` for the virtual device):
//!    interleaved **stereo f32 @ 48 kHz**, exactly the mixer's internal clock.
//!
//! Requires Windows 10 build 2004 (19041) or newer; on older builds
//! `ActivateAudioInterfaceAsync` fails and we surface it as a `Backend` error
//! the UI turns into the honest guidance.

#![allow(unsafe_code)]

use std::borrow::Cow;
use std::mem::size_of;
use std::slice;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;

use windows::core::{implement, Interface, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_NOT_FOUND, HANDLE, MAX_PATH, RPC_E_CHANGED_MODE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::Media::Audio::{
    eConsole, eRender, ActivateAudioInterfaceAsync, AudioSessionStateActive,
    IActivateAudioInterfaceAsyncOperation, IActivateAudioInterfaceCompletionHandler,
    IActivateAudioInterfaceCompletionHandler_Impl, IAudioCaptureClient, IAudioClient,
    IAudioSessionControl2, IAudioSessionEnumerator, IAudioSessionManager2, IMMDeviceEnumerator,
    MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_LOOPBACK, AUDIOCLIENT_ACTIVATION_PARAMS,
    AUDIOCLIENT_ACTIVATION_PARAMS_0, AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
    AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS, PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
    VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, WAVEFORMATEX,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, BLOB, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    CreateEventW, OpenProcess, QueryFullProcessImageNameW, SetEvent, WaitForSingleObject,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::Variant::VT_BLOB;

use crate::{AppAudioError, AudioApp};

const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: u16 = 2;
/// `WAVE_FORMAT_IEEE_FLOAT` — 32-bit float PCM tag (not surfaced by the
/// `windows` feature set we enable, so named locally).
const WAVE_FORMAT_IEEE_FLOAT: u16 = 0x0003;

fn backend<E: std::fmt::Display>(e: E) -> AppAudioError {
    AppAudioError::Backend(e.to_string())
}

/// A `HANDLE` wrapper that is `Send` so the auto-reset wake event can move onto
/// the capture thread. Sound here: the handle is only ever waited-on/signalled,
/// and its lifetime is bounded by the `ProcessCapture` that owns it.
#[derive(Clone, Copy)]
struct SendHandle(HANDLE);
// SAFETY: a Win32 event HANDLE is just a kernel object id; signalling/waiting it
// from another thread is the documented, thread-safe use.
unsafe impl Send for SendHandle {}

/// A layout-compatible stand-in for the C `PROPVARIANT` used solely to hand a
/// `VT_BLOB` (the process-loopback activation params) to
/// `ActivateAudioInterfaceAsync`. `windows_core::PROPVARIANT` is opaque and
/// exposes no blob constructor, so we build the exact C layout and cast the
/// pointer — the FFI only reads it as a raw `*const PROPVARIANT`.
#[repr(C)]
struct PropVariantBlob {
    vt: u16,
    _w1: u16,
    _w2: u16,
    _w3: u16,
    blob: BLOB,
}

/// RAII COM apartment for the calling thread (MTA). Uninitializes on drop,
/// unless the thread was already in another apartment.
struct ComGuard {
    /// This guard's CoInitializeEx succeeded and must be balanced.
    owned: bool,
}
impl ComGuard {
    fn new() -> Result<Self, AppAudioError> {
        // SAFETY: paired with CoUninitialize in Drop when it succeeds.
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        // A thread already in a single-threaded apartment (a pooled thread
        // another COM user left STA) refuses the change. WASAPI works there
        // too, so its apartment is used as it is, and not torn down here
        // (Gemini's review, B-30: the whole call failed).
        if hr == RPC_E_CHANGED_MODE {
            return Ok(ComGuard { owned: false });
        }
        hr.ok().map_err(backend)?;
        Ok(ComGuard { owned: true })
    }
}
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.owned {
            // SAFETY: balances the CoInitializeEx in `new`.
            unsafe { CoUninitialize() };
        }
    }
}

/// Resolve a pid to its executable file name (e.g. `chrome.exe`), best-effort.
fn exe_for_pid(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    // SAFETY: OpenProcess/QueryFullProcessImageNameW with a stack buffer; the
    // handle is closed on every path.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; MAX_PATH as usize];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        if ok.is_err() || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        full.rsplit(['\\', '/']).next().map(|s| s.to_string())
    }
}

/// Enumerate the active render sessions on the default playback device and map
/// each to an [`AudioApp`]. Sessions with no pid (the system session) or an
/// unresolvable process are skipped; duplicates by pid are collapsed.
pub fn list_audio_apps() -> Result<Vec<AudioApp>, AppAudioError> {
    let _com = ComGuard::new()?;
    // SAFETY: a straight-line COM call chain; every interface is released by
    // the `windows` RAII wrappers when it drops.
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(backend)?;
        let device = match enumerator.GetDefaultAudioEndpoint(eRender, eConsole) {
            Ok(device) => device,
            // No audio output at all (a server, a VM with no sound device):
            // nothing can be playing, so no app is listed. It failed the
            // whole listing (found on GitHub's Windows runners, 2026-12-04).
            Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => return Ok(Vec::new()),
            Err(e) => return Err(backend(e)),
        };
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None).map_err(backend)?;
        let sessions: IAudioSessionEnumerator = manager.GetSessionEnumerator().map_err(backend)?;
        let count = sessions.GetCount().map_err(backend)?;

        let mut out: Vec<AudioApp> = Vec::new();
        for i in 0..count {
            let Ok(control) = sessions.GetSession(i) else {
                continue;
            };
            let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
                continue;
            };
            // Skip the system-sounds session and anything not currently active.
            // NB: IsSystemSoundsSession returns a bare HRESULT — S_OK (0) means
            // "is the system-sounds session", S_FALSE (1) means "is not". Using
            // .is_ok() (>= 0) would be true for BOTH and skip every session, so
            // compare S_OK explicitly.
            if control2.IsSystemSoundsSession().0 == 0 {
                continue;
            }
            if control2.GetState().unwrap_or(AudioSessionStateActive) != AudioSessionStateActive {
                continue;
            }
            let pid = control2.GetProcessId().unwrap_or(0);
            if pid == 0 || out.iter().any(|a| a.pid == pid) {
                continue;
            }
            let exe = exe_for_pid(pid).unwrap_or_else(|| format!("pid {pid}"));
            let name = exe.strip_suffix(".exe").unwrap_or(&exe).to_string();
            out.push(AudioApp { pid, name, exe });
        }
        out.sort_by_key(|a| a.name.to_lowercase());
        Ok(out)
    }
}

/// An event shared by the activation's completion handler and the thread
/// waiting on it (Gemini's review, S-21), closed when the last of them lets go.
/// The handle was raw in both: on a timeout it was left open for good, since
/// closing it could let a late signal reach whatever reused the value.
#[derive(Clone)]
struct SharedEvent(Arc<OwnedEvent>);

struct OwnedEvent(HANDLE);

// SAFETY: an event handle may be signalled and waited on from any thread.
unsafe impl Send for OwnedEvent {}
// SAFETY: as above; the handle is only ever read.
unsafe impl Sync for OwnedEvent {}

impl Drop for OwnedEvent {
    fn drop(&mut self) {
        // SAFETY: created by `SharedEvent::new`, closed once, by the last holder.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

impl SharedEvent {
    fn new() -> Result<Self, AppAudioError> {
        // SAFETY: an auto-reset, unsignalled, unnamed event.
        let handle =
            unsafe { CreateEventW(None, false, false, PCWSTR::null()) }.map_err(backend)?;
        Ok(Self(Arc::new(OwnedEvent(handle))))
    }

    fn handle(&self) -> HANDLE {
        self.0 .0
    }
}

/// `count` f32 samples at `data`, as WASAPI handed them (S-21): read in place
/// when the pointer is aligned for an f32, copied out unaligned when not. It
/// was taken as `&[f32]` unchecked, undefined behaviour on an odd address.
///
/// # Safety
///
/// `data` must point at `count * 4` readable bytes, unchanged for the borrow.
unsafe fn samples_at<'a>(data: *const u8, count: usize) -> Cow<'a, [f32]> {
    let floats = data.cast::<f32>();
    if floats.is_aligned() {
        // SAFETY: aligned (checked), `count` floats readable (the caller's).
        Cow::Borrowed(unsafe { slice::from_raw_parts(floats, count) })
    } else {
        // SAFETY: each read is inside the caller's `count * 4` bytes.
        Cow::Owned(
            (0..count)
                .map(|i| unsafe { floats.add(i).read_unaligned() })
                .collect(),
        )
    }
}

/// How long the capture thread sleeps on its event before it looks at `stop`
/// again, whatever WASAPI or the target process does (S-21: it waited for
/// ever).
const WAKE_POLL_MS: u32 = 250;

/// The completion handler `ActivateAudioInterfaceAsync` calls back on. It only
/// signals an event; the caller then reads the result synchronously.
#[implement(IActivateAudioInterfaceCompletionHandler)]
struct ActivateHandler {
    done: SharedEvent,
}

impl IActivateAudioInterfaceCompletionHandler_Impl for ActivateHandler_Impl {
    fn ActivateCompleted(
        &self,
        _op: Option<&IActivateAudioInterfaceAsyncOperation>,
    ) -> windows::core::Result<()> {
        // SAFETY: the handler holds its share of the event, so it is open.
        unsafe {
            let _ = SetEvent(self.done.handle());
        }
        Ok(())
    }
}

/// A running per-app capture. Dropping it stops the WASAPI stream and joins the
/// capture thread.
pub struct ProcessCapture {
    stop: Arc<AtomicBool>,
    wake: HANDLE,
    thread: Option<JoinHandle<()>>,
}

impl ProcessCapture {
    pub fn start(
        pid: u32,
        mut on_frames: impl FnMut(&[f32], u32, u16) + Send + 'static,
    ) -> Result<Self, AppAudioError> {
        let stop = Arc::new(AtomicBool::new(false));
        // An auto-reset event the capture thread waits on; SetEvent both from
        // WASAPI (buffer ready) and from `stop()` (to wake the wait promptly).
        // SAFETY: CreateEventW with defaults; closed when the thread exits.
        let wake = unsafe { CreateEventW(None, false, false, PCWSTR::null()).map_err(backend)? };
        let stop_thread = stop.clone();
        let wake_send = SendHandle(wake);
        // The thread reports once: the stream started, or why it could not.
        let (started_tx, started_rx) = std::sync::mpsc::sync_channel(1);
        let thread = match std::thread::Builder::new()
            .name(format!("appaudio-{pid}"))
            .spawn(move || {
                // Bind the whole SendHandle first so the closure captures it
                // (Send), not the bare HANDLE field (Rust 2021 disjoint capture).
                let wake = wake_send;
                let ran = capture_loop(pid, wake.0, &stop_thread, &mut on_frames, &started_tx);
                if let Err(e) = ran {
                    // Before the start this is start()'s answer; after it, a log.
                    if started_tx.try_send(Err(e.clone())).is_err() {
                        tracing_warn(&e);
                    }
                }
            }) {
            Ok(thread) => thread,
            // The thread never started, so nothing will close `wake` — do it here.
            Err(err) => {
                // SAFETY: the capture thread never spawned, so `wake` is unshared.
                unsafe {
                    let _ = CloseHandle(wake);
                }
                return Err(backend(err));
            }
        };
        let capture = Self {
            stop,
            wake,
            thread: Some(thread),
        };
        // start() answers only once the stream has started: an activation
        // that failed returned Ok, and the source sat silent with the error
        // only in a log (Gemini's review, B-30). Dropping `capture` on an
        // error stops and joins the thread that already ended.
        match started_rx.recv() {
            Ok(Ok(())) => Ok(capture),
            Ok(Err(err)) => Err(err),
            Err(_) => Err(AppAudioError::Backend(
                "the capture thread ended without starting".into(),
            )),
        }
    }
}

/// How long process-loopback activation may take before it counts as failed.
const ACTIVATION_TIMEOUT_MS: u32 = 5_000;

fn tracing_warn(e: &AppAudioError) {
    // fcap-appaudio has no tracing dep; a plain eprintln keeps the failure
    // visible in logs without pulling a logging crate into the unsafe island.
    eprintln!("fcap-appaudio: capture ended: {e}");
}

impl Drop for ProcessCapture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // SAFETY: wake the capture thread's wait so it observes `stop`.
        unsafe {
            let _ = SetEvent(self.wake);
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        // SAFETY: the thread has exited; the event handle is ours to close.
        unsafe {
            let _ = CloseHandle(self.wake);
        }
    }
}

/// The whole WASAPI process-loopback lifecycle on the capture thread.
fn capture_loop(
    pid: u32,
    wake: HANDLE,
    stop: &AtomicBool,
    on_frames: &mut (impl FnMut(&[f32], u32, u16) + Send),
    started: &std::sync::mpsc::SyncSender<Result<(), AppAudioError>>,
) -> Result<(), AppAudioError> {
    let _com = ComGuard::new()?;

    // The activation params blob: capture this process tree's render audio.
    let mut params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };

    // Wrap the blob in a PROPVARIANT (VT_BLOB) for ActivateAudioInterfaceAsync.
    // `pv` and `params` must both outlive the synchronous activation below.
    let pv = PropVariantBlob {
        vt: VT_BLOB.0,
        _w1: 0,
        _w2: 0,
        _w3: 0,
        blob: BLOB {
            cbSize: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
            pBlobData: &mut params as *mut _ as *mut u8,
        },
    };

    // The handler and this thread each hold the event; it closes with the last.
    let done = SharedEvent::new()?;
    let handler: IActivateAudioInterfaceCompletionHandler =
        ActivateHandler { done: done.clone() }.into();

    // SAFETY: ActivateAudioInterfaceAsync with the process-loopback virtual
    // device id; we wait on `done`, then read the result. The `pv` pointer is a
    // layout-correct C PROPVARIANT the FFI only reads as a raw pointer.
    let audio_client: IAudioClient = unsafe {
        let op = match ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&pv as *const PropVariantBlob as *const windows_core::PROPVARIANT),
            &handler,
        ) {
            Ok(op) => op,
            Err(err) => return Err(backend(err)),
        };
        // Bounded, so start() is never stuck behind it. On a timeout the
        // handler still holds the event, open, until it lets go.
        if WaitForSingleObject(done.handle(), ACTIVATION_TIMEOUT_MS) == WAIT_TIMEOUT {
            return Err(AppAudioError::Backend(
                "process loopback activation timed out".into(),
            ));
        }

        let mut hr = windows::core::HRESULT(0);
        let mut activated: Option<windows::core::IUnknown> = None;
        op.GetActivateResult(&mut hr, &mut activated)
            .map_err(backend)?;
        hr.ok().map_err(backend)?;
        activated
            .ok_or_else(|| AppAudioError::Backend("process loopback returned no interface".into()))?
            .cast()
            .map_err(backend)?
    };

    // We choose the format (there is no mix format for the virtual device).
    let format = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_IEEE_FLOAT,
        nChannels: CHANNELS,
        nSamplesPerSec: SAMPLE_RATE,
        nAvgBytesPerSec: SAMPLE_RATE * CHANNELS as u32 * 4,
        nBlockAlign: CHANNELS * 4,
        wBitsPerSample: 32,
        cbSize: 0,
    };

    // SAFETY: a standard event-driven loopback capture init on `audio_client`.
    unsafe {
        audio_client
            .Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                2_000_000, // 200 ms buffer, in 100-ns units
                0,
                &format,
                None,
            )
            .map_err(backend)?;
        audio_client.SetEventHandle(wake).map_err(backend)?;
        let capture: IAudioCaptureClient = audio_client.GetService().map_err(backend)?;
        audio_client.Start().map_err(backend)?;
        let _ = started.send(Ok(()));

        let frame_floats = CHANNELS as usize;
        while !stop.load(Ordering::SeqCst) {
            let woke = WaitForSingleObject(wake, WAKE_POLL_MS);
            if woke == WAIT_TIMEOUT {
                continue;
            }
            if woke != WAIT_OBJECT_0 {
                break;
            }
            if stop.load(Ordering::SeqCst) {
                break;
            }
            loop {
                let mut data: *mut u8 = std::ptr::null_mut();
                let mut frames: u32 = 0;
                let mut flags: u32 = 0;
                if capture
                    .GetBuffer(&mut data, &mut frames, &mut flags, None, None)
                    .is_err()
                    || frames == 0
                {
                    break;
                }
                if flags & (AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) == 0 && !data.is_null() {
                    let samples = samples_at(data, frames as usize * frame_floats);
                    on_frames(&samples, SAMPLE_RATE, CHANNELS);
                }
                let _ = capture.ReleaseBuffer(frames);
            }
        }
        let _ = audio_client.Stop();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::COINIT_APARTMENTTHREADED;

    /// B-30 (Gemini, 2026-12-01): on a thread already in a single-threaded
    /// apartment (a pooled thread another COM user left STA), COM init failed
    /// with RPC_E_CHANGED_MODE and so did the whole call.
    #[test]
    fn an_sta_thread_can_list_audio_apps() {
        std::thread::spawn(|| {
            // SAFETY: balanced by the CoUninitialize below, on this thread.
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap() };
            let listed = list_audio_apps();
            // SAFETY: balances the CoInitializeEx above.
            unsafe { CoUninitialize() };
            assert!(listed.is_ok(), "{listed:?}");
        })
        .join()
        .unwrap();
    }

    /// S-21 (Gemini, 2026-12-01): WASAPI's buffer was taken as `&[f32]` with
    /// no check that it is 4-byte aligned (undefined behaviour if not). An
    /// aligned buffer is read in place; any other is copied out byte-wise.
    #[test]
    fn samples_are_read_right_whether_the_buffer_is_aligned_or_not() {
        let values = [0.5f32, -0.25, 1.0, -1.0];
        let mut bytes = vec![0u8; 4 * values.len() + 1];
        for (i, v) in values.iter().enumerate() {
            bytes[1 + i * 4..1 + i * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
        // SAFETY: 16 readable bytes from offset 1, this test's own.
        let odd = unsafe { samples_at(bytes.as_ptr().add(1), values.len()) };
        assert_eq!(&*odd, &values);
        let aligned: Vec<f32> = values.to_vec();
        // SAFETY: the Vec's own floats.
        let even = unsafe { samples_at(aligned.as_ptr().cast::<u8>(), values.len()) };
        assert!(
            matches!(even, std::borrow::Cow::Borrowed(_)),
            "read in place"
        );
        assert_eq!(&*even, &values);
    }

    /// S-21: the activation's event belongs to the handler and the waiter
    /// together, and is closed when the last of them lets go: never left
    /// open on a timeout, never closed under a late signal.
    #[test]
    fn the_activation_event_lives_until_its_last_holder_lets_go() {
        let event = SharedEvent::new().expect("an event");
        let other = event.clone();
        assert_eq!(Arc::strong_count(&event.0), 2);
        drop(event);
        // SAFETY: the event is still open: `other` holds it.
        assert!(unsafe { SetEvent(other.handle()) }.is_ok());
    }

    /// B-30: start() returned Ok before the capture was even activated, so a
    /// failure (access denied, an old Windows, a process that cannot be
    /// captured) only reached a log line and the source stayed silent with no
    /// error shown. Pid 0 (the idle process) cannot be captured.
    #[test]
    fn a_capture_that_cannot_start_fails_at_start() {
        let started = ProcessCapture::start(0, |_, _, _| {});
        assert!(
            started.is_err(),
            "a capture that cannot start reported started"
        );
    }
}
