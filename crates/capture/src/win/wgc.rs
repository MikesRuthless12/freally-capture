//! Per-window capture via Windows.Graphics.Capture (Windows 10 1903+).
//!
//! A free-threaded frame pool delivers frames on WinRT worker threads; the
//! `FrameArrived` handler copies each surface through a CPU staging texture
//! and publishes BGRA [`Frame`]s. The spawning thread just parks until the
//! stop flag (or the window closing) ends the session.
//!
//! AUDITED `unsafe`: WinRT interop (item creation, Direct3D device bridging,
//! surface → texture access) and the mapped-staging read; see `win/mod.rs`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use windows::core::Interface;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_BOX, D3D11_CPU_ACCESS_READ,
    D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::IsWindow;

use super::pointer::{self, CursorKey, CursorTracker, KeyGhost};
use crate::cursorfx::{self, CursorFxConfig, FxState};
use crate::{CaptureError, Frame, FrameSender, PixelFormat};

/// Keep-alive tick: cursor pump cadence + how often the HWND is re-validated.
const CURSOR_TICK: Duration = Duration::from_millis(16);

/// Cursor-drawing state shared by the FrameArrived handler (WinRT worker
/// threads) and the keep-alive pump. WGC only composites the cursor into
/// captures of the *focused* window, so we draw it ourselves on every frame —
/// and synthesize frames from `base` when the cursor moves over a window
/// whose content is static (see `win/pointer.rs`).
struct CursorShared {
    /// The last frame as delivered by WGC, *without* the cursor.
    base: Option<Frame>,
    tracker: CursorTracker,
    /// What the last emitted frame drew — unchanged ⇒ nothing to synthesize.
    last_drawn: CursorKey,
    /// This session's capture id — the cursor-effects registry key (CAP-N19).
    capture_id: String,
    /// Cursor-effects ripple/badge state (CAP-N19).
    fx: FxState,
    /// Keystroke-badge label cache (CAP-N19).
    ghost: KeyGhost,
}

impl CursorShared {
    /// Decorate one outgoing frame: blend the cursor, draw the enabled
    /// effects on top, and record `key` as drawn (the synthesis gate).
    /// `config` must be the same lookup the tick ran with, or a live retune
    /// could tick one config and draw another.
    fn decorate(
        &mut self,
        frame: &mut Frame,
        key: CursorKey,
        config: Option<&CursorFxConfig>,
        now: Instant,
    ) {
        if key.over {
            self.tracker.blend(frame, key);
        }
        if let Some(config) = config {
            pointer::fx_draw(
                frame,
                &self.fx,
                &mut self.ghost,
                config,
                key.x,
                key.y,
                key.over,
                now,
            );
        }
        self.last_drawn = key;
    }
}

/// Everything the FrameArrived handler needs, serialized behind one lock
/// (WinRT may deliver callbacks from multiple worker threads).
struct CopyContext {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    winrt_device: IDirect3DDevice,
    staging: Option<(u32, u32, ID3D11Texture2D)>,
    pool_size: SizeInt32,
}

// SAFETY: windows-rs interfaces deliberately don't implement Send. These
// D3D11 objects are free-threaded (the device is created *without*
// D3D11_CREATE_DEVICE_SINGLETHREADED, and the WinRT device wrapper is agile);
// the immediate context — the only non-concurrent-safe piece — is only ever
// touched behind the enclosing `Mutex`, one thread at a time.
unsafe impl Send for CopyContext {}

pub(crate) fn run(hwnd_raw: isize, capture_id: String, sender: FrameSender, stop: Arc<AtomicBool>) {
    match run_inner(hwnd_raw, capture_id, &sender, &stop) {
        Ok(()) => sender.close(None),
        Err(err) => sender.close(Some(err)),
    }
}

fn run_inner(
    hwnd_raw: isize,
    capture_id: String,
    sender: &FrameSender,
    stop: &AtomicBool,
) -> Result<(), CaptureError> {
    // SAFETY: WinRT init for this thread; S_FALSE/RPC_E_CHANGED_MODE just
    // mean "already initialized", which is fine.
    let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };

    if !GraphicsCaptureSession::IsSupported().unwrap_or(false) {
        return Err(CaptureError::Unsupported(
            "window capture needs Windows 10 1903 or newer".into(),
        ));
    }

    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()
        .map_err(|err| CaptureError::Backend(format!("capture interop: {err}")))?;
    // SAFETY: CreateForWindow validates the HWND; a dead window errors here.
    let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(hwnd) }
        .map_err(|_| CaptureError::NotFound("the window can no longer be captured".into()))?;

    let (device, context) = super::create_d3d_device(None)?;
    let dxgi_device: IDXGIDevice = device
        .cast()
        .map_err(|err| CaptureError::Backend(format!("IDXGIDevice: {err}")))?;
    // SAFETY: standard WinRT interop over a valid DXGI device.
    let inspectable = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi_device) }
        .map_err(|err| CaptureError::Backend(format!("WinRT D3D device: {err}")))?;
    let winrt_device: IDirect3DDevice = inspectable
        .cast()
        .map_err(|err| CaptureError::Backend(format!("IDirect3DDevice: {err}")))?;

    let size = item
        .Size()
        .map_err(|err| CaptureError::Backend(format!("item size: {err}")))?;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
        &winrt_device,
        DirectXPixelFormat::B8G8R8A8UIntNormalized,
        2,
        size,
    )
    .map_err(|err| CaptureError::Backend(format!("frame pool: {err}")))?;

    let closed = Arc::new(AtomicBool::new(false));
    let closed_handler = Arc::clone(&closed);
    item.Closed(&TypedEventHandler::new(move |_, _| {
        closed_handler.store(true, Ordering::Relaxed);
        Ok(())
    }))
    .map_err(|err| CaptureError::Backend(format!("Closed handler: {err}")))?;

    let copy_ctx = Arc::new(Mutex::new(CopyContext {
        device,
        context,
        winrt_device,
        staging: None,
        pool_size: size,
    }));
    let cursor_shared = Arc::new(Mutex::new(CursorShared {
        base: None,
        tracker: CursorTracker::new(),
        last_drawn: CursorKey::AWAY,
        capture_id,
        fx: FxState::new(),
        ghost: KeyGhost::new(),
    }));
    let handler_ctx = Arc::clone(&copy_ctx);
    let handler_cursor = Arc::clone(&cursor_shared);
    let handler_sender = sender.clone();
    pool.FrameArrived(&TypedEventHandler::new(
        move |pool: &Option<Direct3D11CaptureFramePool>, _| {
            let Some(pool) = pool.as_ref() else {
                return Ok(());
            };
            if let Err(err) = on_frame(
                pool,
                &handler_ctx,
                &handler_cursor,
                hwnd_raw,
                &handler_sender,
            ) {
                handler_sender.close(Some(err));
            }
            Ok(())
        },
    ))
    .map_err(|err| CaptureError::Backend(format!("FrameArrived handler: {err}")))?;

    let session = pool
        .CreateCaptureSession(&item)
        .map_err(|err| CaptureError::Backend(format!("capture session: {err}")))?;
    // Hide the OS "yellow capture border" (best-effort; older Windows rejects it).
    let _ = session.SetIsBorderRequired(false);
    // We draw the cursor ourselves (WGC only composites it for the *focused*
    // window — see win/pointer.rs). Best-effort: a failure just risks a
    // doubled cursor while the captured window is focused.
    let _ = session.SetIsCursorCaptureEnabled(false);
    session
        .StartCapture()
        .map_err(|err| CaptureError::Backend(format!("StartCapture: {err}")))?;

    // Frames now flow on WinRT worker threads; park here until told to stop,
    // the window closes, or the consumer goes away. WGC's `Closed` event never
    // fires for some elevated / tray-hiding apps (issue #6), so also poll the
    // HWND itself — a dead window must end the session with an error, or the
    // source would sit "live" on a frozen frame and auto-recover never arms.
    // Each tick also pumps the cursor: WGC sends nothing for a cursor gliding
    // over a static window, so cursor-only changes synthesize a frame here.
    let mut window_died = false;
    while !stop.load(Ordering::Relaxed) && !closed.load(Ordering::Relaxed) && sender.is_open() {
        // SAFETY: IsWindow only validates the handle value.
        if !unsafe { IsWindow(hwnd) }.as_bool() {
            window_died = true;
            break;
        }
        pump_cursor(&cursor_shared, hwnd_raw, sender);
        std::thread::sleep(CURSOR_TICK);
    }

    let _ = session.Close();
    let _ = pool.Close();
    if window_died {
        return Err(CaptureError::NotFound("the captured window closed".into()));
    }
    Ok(())
}

/// Emit a synthesized frame when the drawn-cursor state changed but no new
/// WGC frame arrived (the cursor moving over a static, unfocused window) —
/// or while any cursor effect animates (CAP-N19): a click ripple must keep
/// growing over a window whose content never repaints.
fn pump_cursor(cursor: &Mutex<CursorShared>, hwnd_raw: isize, sender: &FrameSender) {
    let mut guard = cursor.lock().expect("wgc cursor state poisoned");
    let state = &mut *guard;
    let Some(base) = state.base.as_ref() else {
        return; // no frame yet to draw onto
    };
    let key = CursorTracker::sample(hwnd_raw, base.width, base.height);
    let config = cursorfx::cursor_fx_for(&state.capture_id);
    let now = Instant::now();
    let fx_dirty = pointer::fx_tick(&mut state.fx, config.as_ref(), key.x, key.y, key.over, now);
    if key == state.last_drawn && !fx_dirty {
        return;
    }
    let mut frame = base.clone();
    frame.captured_at = now;
    state.decorate(&mut frame, key, config.as_ref(), now);
    drop(guard);
    sender.send(frame);
}

fn on_frame(
    pool: &Direct3D11CaptureFramePool,
    ctx: &Mutex<CopyContext>,
    cursor: &Mutex<CursorShared>,
    hwnd_raw: isize,
    sender: &FrameSender,
) -> Result<(), CaptureError> {
    let Ok(frame) = pool.TryGetNextFrame() else {
        return Ok(()); // spurious wakeup
    };
    let content = frame
        .ContentSize()
        .map_err(|err| CaptureError::Backend(format!("content size: {err}")))?;
    let surface = frame
        .Surface()
        .map_err(|err| CaptureError::Backend(format!("frame surface: {err}")))?;
    let access: IDirect3DDxgiInterfaceAccess = surface
        .cast()
        .map_err(|err| CaptureError::Backend(format!("surface access: {err}")))?;
    // SAFETY: the interop access yields the surface's backing texture.
    let texture: ID3D11Texture2D = unsafe { access.GetInterface() }
        .map_err(|err| CaptureError::Backend(format!("surface texture: {err}")))?;

    let mut ctx = ctx.lock().expect("wgc copy context poisoned");

    let mut desc = D3D11_TEXTURE2D_DESC::default();
    // SAFETY: GetDesc writes the local out-param.
    unsafe { texture.GetDesc(&mut desc) };
    // The pool texture is pool-sized; only ContentSize holds real pixels.
    let width = (content.Width.max(1) as u32).min(desc.Width);
    let height = (content.Height.max(1) as u32).min(desc.Height);

    ensure_staging(&mut ctx, width, height)?;
    let CopyContext {
        context, staging, ..
    } = &mut *ctx;
    let staging_tex = &staging.as_ref().expect("staging just ensured").2;

    let src_box = D3D11_BOX {
        left: 0,
        top: 0,
        front: 0,
        right: width,
        bottom: height,
        back: 1,
    };
    // SAFETY: same-device resources; the box is clamped to both textures.
    unsafe {
        context.CopySubresourceRegion(staging_tex, 0, 0, 0, 0, &texture, 0, Some(&src_box));
    }

    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    // SAFETY: staging is CPU-readable; pointer valid until Unmap.
    unsafe {
        context
            .Map(staging_tex, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
            .map_err(|err| CaptureError::Backend(format!("Map staging: {err}")))?;
    }
    let stride = mapped.RowPitch;
    let data = {
        // Unmapped at the end of this block, panic or not (S-7).
        let _unmap = super::UnmapOnDrop {
            context,
            texture: staging_tex,
        };
        let len = super::mapped_len(mapped.pData, stride, width, height, 4)?;
        // SAFETY: `mapped_len` checked the pointer is non-null, each row holds
        // a full row of pixels and the length does not overflow.
        unsafe { std::slice::from_raw_parts(mapped.pData as *const u8, len) }.to_vec()
    };

    let mut frame = Frame {
        width,
        height,
        stride,
        format: PixelFormat::Bgra8,
        data,
        captured_at: Instant::now(),
    };
    {
        // Keep the pristine image for cursor-only synthesis, then draw the
        // cursor (and any cursor effects, CAP-N19) into the outgoing copy.
        let mut guard = cursor.lock().expect("wgc cursor state poisoned");
        let state = &mut *guard;
        let key = CursorTracker::sample(hwnd_raw, width, height);
        state.base = Some(frame.clone());
        let config = cursorfx::cursor_fx_for(&state.capture_id);
        let now = Instant::now();
        let _ = pointer::fx_tick(&mut state.fx, config.as_ref(), key.x, key.y, key.over, now);
        state.decorate(&mut frame, key, config.as_ref(), now);
    }
    sender.send(frame);

    // Track window resizes: recreate the pool at the new content size so the
    // next frames aren't cropped or letterboxed.
    if content.Width > 0
        && content.Height > 0
        && (content.Width != ctx.pool_size.Width || content.Height != ctx.pool_size.Height)
    {
        pool.Recreate(
            &ctx.winrt_device,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2,
            content,
        )
        .map_err(|err| CaptureError::Backend(format!("pool recreate: {err}")))?;
        ctx.pool_size = content;
        ctx.staging = None;
    }
    Ok(())
}

fn ensure_staging(ctx: &mut CopyContext, width: u32, height: u32) -> Result<(), CaptureError> {
    if matches!(&ctx.staging, Some((w, h, _)) if *w == width && *h == height) {
        return Ok(());
    }
    let desc = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_STAGING,
        BindFlags: 0,
        CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
        MiscFlags: 0,
    };
    let mut texture: Option<ID3D11Texture2D> = None;
    // SAFETY: desc fully initialized; out-param is a local.
    unsafe { ctx.device.CreateTexture2D(&desc, None, Some(&mut texture)) }
        .map_err(|err| CaptureError::Backend(format!("staging texture: {err}")))?;
    let texture = texture.ok_or_else(|| CaptureError::Backend("staging texture missing".into()))?;
    ctx.staging = Some((width, height, texture));
    Ok(())
}
