//! # fcap-preview
//!
//! The **native preview overlay**: a topmost surface placed over the webview's
//! preview region, whose composition surface hosts the compositor's GPU preview
//! (`fcap_compositor::NativePreview`). This is what gives the "OBS feel" — the
//! composed program frame is painted on the GPU directly *above* the webview,
//! with no readback → JPEG → webview-canvas round trip.
//!
//! **Platform reality, told honestly:** implemented on **Windows** (a
//! DirectComposition visual above WebView2), **macOS** (a `CAMetalLayer` above
//! the WKWebView), and **Linux/X11** (a child window raised over the WebKitGTK
//! widget). On Linux/**Wayland** the constructor returns
//! [`PreviewError::Unsupported`] and the app keeps the cross-platform JPEG
//! `preview://` path. The unavoidable native `unsafe` (Windows COM /
//! DirectComposition, macOS AppKit / Core Animation, Linux Xlib, plus the one
//! `create_surface_unsafe`) is isolated in this crate so `fcap-compositor` and
//! the app can stay `#![forbid(unsafe_code)]`.
//!
//! Each platform's module + fields are `#[cfg(target_os = …)]`-gated, so exactly
//! one native path is compiled per OS — the others don't exist in the binary.
//!
//! ## Threading
//!
//! The overlay is created + repositioned on the **UI (main) thread**. A Send
//! [`CompositionHandle`] is handed to the **render thread** to build + present
//! the wgpu surface there. Geometry changes flow UI → render via the app.
//!
//! ## Soundness (Gemini's review, S-5)
//!
//! - [`CompositionOverlay::create`] takes a borrowed
//!   [`raw_window_handle::WindowHandle`], which safe code can only get from a
//!   live window. It took a bare `isize` and cast it to a window pointer.
//! - [`CompositionHandle`] **owns** what the surface is built on: a COM
//!   reference to the visual (Windows), a retained layer (macOS), a share of
//!   the X11 connection and child window (Linux). It held raw pointers, so a
//!   handle outliving its overlay built a surface on freed memory.
//! - Neither type claims `Sync` any more; both are `Send`, behind the app's
//!   mutexes. On Linux every Xlib call on the overlay's own connection (the UI
//!   thread's moves, the render thread's resize and present) runs under the
//!   app's overlay lock (`NativePreviewState::xlib_serialized`).

#![cfg_attr(
    not(any(target_os = "windows", target_os = "macos", target_os = "linux")),
    allow(unused_variables)
)]

use thiserror::Error;

#[cfg(target_os = "windows")]
mod win_dcomp;

#[cfg(target_os = "macos")]
mod mac_metal;

#[cfg(target_os = "linux")]
mod linux_x11;

/// A rectangle in **physical pixels**, relative to the parent window's client
/// area — the preview region the webview reserves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Error)]
pub enum PreviewError {
    #[error("the native preview overlay is not supported on this platform yet")]
    Unsupported,
    #[error("native window error: {0}")]
    Os(String),
}

/// A Send handle to the native compositor surface, for building the wgpu preview
/// surface on the render thread — a DComp visual (Windows), a `CAMetalLayer`
/// (macOS), or an X11 child window + its display (Linux). Off those it is never
/// produced. It **owns** its target (S-5): the surface it builds stays valid
/// however long the handle outlives the overlay.
#[derive(Clone)]
pub struct CompositionHandle {
    #[cfg(target_os = "windows")]
    visual: windows::Win32::Graphics::DirectComposition::IDCompositionVisual2,
    #[cfg(target_os = "macos")]
    layer: objc2::rc::Retained<objc2::runtime::AnyObject>,
    #[cfg(target_os = "linux")]
    x11: std::sync::Arc<linux_x11::X11Child>,
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    _unsupported: (),
}

impl std::fmt::Debug for CompositionHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompositionHandle").finish_non_exhaustive()
    }
}

// SAFETY: the handle owns a reference to its native target (a COM visual, a
// retained CAMetalLayer, a share of the X11 connection), so moving it to the
// render thread moves nothing that can dangle. That thread only builds the
// surface from it (wgpu's documented `CompositionVisual` / `CoreAnimationLayer`
// / `RawHandle` targets); DirectComposition objects are not tied to an
// apartment, and on Linux every Xlib call on the connection is serialized by
// the app (`NativePreviewState::xlib_serialized`). Not `Sync`: nothing shares
// one handle across threads.
unsafe impl Send for CompositionHandle {}

impl CompositionHandle {
    /// Build the wgpu preview surface on the native surface, using the
    /// compositor's own `wgpu::Instance` (so it validates against the same
    /// adapter). The one place the unsafe surface target lives — `fcap-compositor`
    /// and the app both `#![forbid(unsafe_code)]`.
    pub fn create_surface(
        &self,
        instance: &wgpu::Instance,
    ) -> Result<wgpu::Surface<'static>, PreviewError> {
        #[cfg(target_os = "windows")]
        {
            use windows::core::Interface;
            let target = wgpu::SurfaceTargetUnsafe::CompositionVisual(self.visual.as_raw());
            // SAFETY: the handle holds its own COM reference to the visual, so
            // it is live for the call; wgpu takes its own reference.
            unsafe { instance.create_surface_unsafe(target) }
                .map_err(|err| PreviewError::Os(format!("composition surface: {err}")))
        }
        #[cfg(target_os = "macos")]
        {
            let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(
                objc2::rc::Retained::as_ptr(&self.layer) as *mut core::ffi::c_void,
            );
            // SAFETY: the handle retains the CAMetalLayer, so it is live for the
            // call; wgpu retains it too.
            unsafe { instance.create_surface_unsafe(target) }
                .map_err(|err| PreviewError::Os(format!("core animation surface: {err}")))
        }
        #[cfg(target_os = "linux")]
        {
            let mut window =
                raw_window_handle::XlibWindowHandle::new(self.x11.child() as core::ffi::c_ulong);
            window.visual_id = self.x11.visual_id() as core::ffi::c_ulong;
            let raw_window_handle = raw_window_handle::RawWindowHandle::Xlib(window);
            let raw_display_handle = raw_window_handle::RawDisplayHandle::Xlib(
                raw_window_handle::XlibDisplayHandle::new(
                    core::ptr::NonNull::new(self.x11.display_ptr()),
                    self.x11.screen(),
                ),
            );
            let target = wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle,
                raw_window_handle,
            };
            // SAFETY: the handle shares ownership of the connection and child
            // window, so both are live for the call and every surface built.
            unsafe { instance.create_surface_unsafe(target) }
                .map_err(|err| PreviewError::Os(format!("x11 surface: {err}")))
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            let _ = instance;
            Err(PreviewError::Unsupported)
        }
    }
}

/// The native preview overlay: a topmost DirectComposition visual over WebView2
/// on Windows, a `CAMetalLayer` over the WKWebView on macOS, or an X11 child
/// window over the WebKitGTK widget on Linux — either way showing the GPU
/// preview above the webview. Dropping it tears the overlay down. On Wayland
/// [`CompositionOverlay::create`] returns [`PreviewError::Unsupported`].
pub struct CompositionOverlay {
    #[cfg(target_os = "windows")]
    inner: win_dcomp::WinDCompOverlay,
    #[cfg(target_os = "macos")]
    inner: mac_metal::MacMetalOverlay,
    #[cfg(target_os = "linux")]
    inner: linux_x11::LinuxX11Overlay,
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    _unsupported: (),
}

// SAFETY: the overlay owns its native objects (DirectComposition COM, not tied
// to an apartment; a retained CAMetalLayer and NSWindow; a share of its own X11
// connection). The app keeps it in a Mutex, so one thread at a time calls it:
// the UI thread's moves, or the render thread's post-build commit. Not `Sync`.
unsafe impl Send for CompositionOverlay {}

impl CompositionOverlay {
    /// Bring up the overlay on `parent` — the Tauri main window's handle, borrowed
    /// from the live window (a Win32 `HWND`, an AppKit `NSView`, an X11 window)
    /// — with the surface positioned at `bounds`. Errors with
    /// [`PreviewError::Unsupported`] for any other kind of window (Wayland) or
    /// platform.
    pub fn create(
        parent: raw_window_handle::WindowHandle<'_>,
        bounds: Bounds,
    ) -> Result<Self, PreviewError> {
        use raw_window_handle::RawWindowHandle;
        #[cfg(target_os = "windows")]
        {
            let RawWindowHandle::Win32(win32) = parent.as_raw() else {
                return Err(PreviewError::Unsupported);
            };
            Ok(Self {
                inner: win_dcomp::WinDCompOverlay::create(win32.hwnd.get(), bounds)?,
            })
        }
        #[cfg(target_os = "macos")]
        {
            let RawWindowHandle::AppKit(appkit) = parent.as_raw() else {
                return Err(PreviewError::Unsupported);
            };
            Ok(Self {
                inner: mac_metal::MacMetalOverlay::create(appkit.ns_view, bounds)?,
            })
        }
        #[cfg(target_os = "linux")]
        {
            let RawWindowHandle::Xlib(xlib) = parent.as_raw() else {
                return Err(PreviewError::Unsupported);
            };
            Ok(Self {
                inner: linux_x11::LinuxX11Overlay::create(xlib.window, bounds)?,
            })
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            let _ = (parent, bounds);
            Err(PreviewError::Unsupported)
        }
    }

    /// A Send handle for the render thread to build the wgpu surface.
    pub fn handle(&self) -> CompositionHandle {
        #[cfg(target_os = "windows")]
        {
            CompositionHandle {
                visual: self.inner.visual(),
            }
        }
        #[cfg(target_os = "macos")]
        {
            CompositionHandle {
                layer: self.inner.layer(),
            }
        }
        #[cfg(target_os = "linux")]
        {
            CompositionHandle {
                x11: self.inner.x11(),
            }
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            unreachable!("CompositionOverlay never constructs off Windows/macOS/Linux")
        }
    }

    /// Reposition the surface over the preview region (UI thread).
    pub fn set_bounds(&self, bounds: Bounds) {
        #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
        self.inner.set_bounds(bounds);
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        let _ = bounds;
    }

    /// Show or hide the overlay (UI thread) — hidden while a modal dialog needs
    /// to cover the preview region.
    pub fn set_visible(&self, visible: bool) {
        #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
        self.inner.set_visible(visible);
        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        let _ = visible;
    }

    /// Commit the composition tree — call once after the surface is created so
    /// the new content is composited (else it may stay blank until the next
    /// geometry change).
    pub fn commit(&self) {
        #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
        self.inner.commit();
    }
}

/// This crate's version (inherited from the workspace).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;
    use raw_window_handle::{RawWindowHandle, WindowHandle, XlibWindowHandle};

    /// A hidden top-level window to host an overlay in a test, destroyed on drop.
    struct TestWindow(windows::Win32::Foundation::HWND);

    impl TestWindow {
        fn new() -> Self {
            use windows::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW,
            };
            // SAFETY: a plain hidden window of the system STATIC class.
            let hwnd = unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    windows::core::w!("STATIC"),
                    windows::core::w!("fcap-preview test"),
                    WS_OVERLAPPEDWINDOW,
                    0,
                    0,
                    64,
                    64,
                    None,
                    None,
                    None,
                    None,
                )
            }
            .expect("a test window");
            Self(hwnd)
        }

        fn handle(&self) -> WindowHandle<'_> {
            let raw = raw_window_handle::Win32WindowHandle::new(
                std::num::NonZeroIsize::new(self.0 .0 as isize).expect("a window"),
            );
            // SAFETY: the window lives as long as `self`, which the handle borrows.
            unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(raw)) }
        }
    }

    impl Drop for TestWindow {
        fn drop(&mut self) {
            // SAFETY: the window this test made.
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(self.0);
            }
        }
    }

    /// S-5 (Gemini, 2026-12-01): the handle held the visual's raw pointer, so
    /// once the overlay dropped, building a surface from it read freed memory.
    /// It now owns a reference: the visual is still alive after the overlay.
    #[test]
    fn a_handle_keeps_its_visual_alive_after_the_overlay_drops() {
        let window = TestWindow::new();
        let overlay = CompositionOverlay::create(window.handle(), Bounds::default())
            .expect("a DirectComposition overlay");
        let handle = overlay.handle();
        drop(overlay);
        // SAFETY: a call on the handle's own reference to the visual.
        assert!(unsafe { handle.visual.SetOffsetX2(0.0) }.is_ok());
    }

    /// S-5: only a window of this platform's kind is taken.
    #[test]
    fn a_window_of_another_kind_is_refused() {
        let raw = XlibWindowHandle::new(42);
        // SAFETY: never dereferenced: refused before any use.
        let foreign = unsafe { WindowHandle::borrow_raw(RawWindowHandle::Xlib(raw)) };
        assert!(matches!(
            CompositionOverlay::create(foreign, Bounds::default()),
            Err(PreviewError::Unsupported)
        ));
    }
}
