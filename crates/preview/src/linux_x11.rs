//! The X11 child-window overlay that hosts the GPU preview surface **above** the
//! WebKitGTK widget — the Linux analog of the Windows DComp visual / macOS
//! CAMetalLayer.
//!
//! WebKitGTK renders into an ordinary GTK/X11 widget (not a compositor-hosted
//! surface like WebView2 / WKWebView), so a plain X11 **child window** raised
//! over it composites on top — the child-window approach that renders black on
//! Windows works here. We create the child on our **own** Xlib display
//! connection (separate from GTK's, so wgpu presents on it from the render
//! thread while GTK owns the main thread on its own connection), parented to the
//! Tauri window's X11 id (window ids are server-global, so cross-connection
//! parenting is fine), and hand wgpu the child + our display via
//! `SurfaceTargetUnsafe::RawHandle` (`RawWindowHandle::Xlib`).
//!
//! Wayland is **not** handled here (a subsurface is a separate design + needs a
//! Wayland session to verify); the app keeps the JPEG path there. X11 uses a
//! **top-left** origin like the preview `Bounds`, so no Y-flip. This is the
//! crate's Linux `unsafe`, kept small and audited — `fcap-compositor` and the
//! app stay `#![forbid(unsafe_code)]`.

use std::ffi::c_void;
use std::sync::Arc;

use x11_dl::xlib::{Display, Visual, Xlib};

use crate::{Bounds, PreviewError};

/// Our own Xlib connection and the child window on it, shared by the overlay
/// and every [`CompositionHandle`](crate::CompositionHandle) (Gemini's review,
/// S-5): the last of them to let go destroys the window and closes the
/// connection, so no surface is ever built on a closed one.
pub struct X11Child {
    /// Our loaded libX11 entry points.
    xlib: Xlib,
    /// Our **own** display connection (not GTK's).
    display: *mut Display,
    /// The child window we created over the preview region.
    child: u64,
    screen: i32,
    visual_id: u64,
}

// SAFETY: the connection is not XInitThreads-locked (see `create`), so every
// Xlib call on it (the UI thread's moves through the overlay, the render
// thread's resize and present through wgpu) runs under the app's overlay lock
// (`NativePreviewState::xlib_serialized`); the pointer itself is only read.
unsafe impl Send for X11Child {}
// SAFETY: as above.
unsafe impl Sync for X11Child {}

impl X11Child {
    /// The child window id, for wgpu's `RawWindowHandle::Xlib`.
    pub fn child(&self) -> u64 {
        self.child
    }

    /// Our Xlib `Display*`, for wgpu's `RawDisplayHandle::Xlib`.
    pub fn display_ptr(&self) -> *mut c_void {
        self.display.cast()
    }

    pub fn screen(&self) -> i32 {
        self.screen
    }

    pub fn visual_id(&self) -> u64 {
        self.visual_id
    }
}

impl Drop for X11Child {
    fn drop(&mut self) {
        // SAFETY: the last holder: display + child are live; destroy the child
        // then close our own connection (which also frees anything left on it).
        unsafe {
            (self.xlib.XDestroyWindow)(self.display, self.child);
            (self.xlib.XFlush)(self.display);
            (self.xlib.XCloseDisplay)(self.display);
        }
    }
}

/// The X11 child-window overlay: a window raised over the WebKitGTK widget,
/// showing the GPU preview, on its own Xlib connection. Lives on the UI thread.
pub struct LinuxX11Overlay {
    x11: Arc<X11Child>,
}

impl LinuxX11Overlay {
    /// Bring up the child window under `parent` (the Tauri window's X11 id),
    /// positioned at `bounds` (physical px, parent-client top-left).
    pub fn create(parent: x11_dl::xlib::Window, bounds: Bounds) -> Result<Self, PreviewError> {
        if parent == 0 {
            return Err(PreviewError::Os("null X11 parent window".into()));
        }
        let xlib = Xlib::open().map_err(|err| PreviewError::Os(format!("libX11: {err}")))?;
        // SAFETY: standard Xlib bring-up on our own connection; every returned
        // handle is null-checked before use.
        //
        // NOTE: `XInitThreads` is intentionally NOT called — invoking it
        // mid-run, after GTK has already opened its own X connection, deadlocks
        // (it must be the very first Xlib call). Our connection is separate;
        // every call on it, ours and wgpu's, is serialized by the app's overlay
        // lock instead (`NativePreviewState::xlib_serialized`, S-5).
        unsafe {
            let display = (xlib.XOpenDisplay)(std::ptr::null());
            if display.is_null() {
                return Err(PreviewError::Os("XOpenDisplay failed (no DISPLAY?)".into()));
            }
            let screen = (xlib.XDefaultScreen)(display);
            let background = (xlib.XBlackPixel)(display, screen);
            let child = (xlib.XCreateSimpleWindow)(
                display,
                parent,
                bounds.x,
                bounds.y,
                bounds.width.max(1),
                bounds.height.max(1),
                0,          // border width
                0,          // border pixel
                background, // background pixel (wgpu paints over it)
            );
            if child == 0 {
                (xlib.XCloseDisplay)(display);
                return Err(PreviewError::Os("XCreateSimpleWindow failed".into()));
            }
            (xlib.XMapWindow)(display, child);
            (xlib.XRaiseWindow)(display, child);
            (xlib.XFlush)(display);

            let visual: *mut Visual = (xlib.XDefaultVisual)(display, screen);
            let visual_id = if visual.is_null() {
                0
            } else {
                (xlib.XVisualIDFromVisual)(visual)
            };

            Ok(Self {
                x11: Arc::new(X11Child {
                    xlib,
                    display,
                    child,
                    screen,
                    visual_id,
                }),
            })
        }
    }

    /// A share of the connection and child window, for the render thread.
    pub fn x11(&self) -> Arc<X11Child> {
        Arc::clone(&self.x11)
    }

    /// Reposition the child over the preview region (UI thread). No Y-flip — X11
    /// and the preview `Bounds` are both top-left.
    pub fn set_bounds(&self, bounds: Bounds) {
        let x = &*self.x11;
        // SAFETY: display + child are live (we hold a share); the app holds the
        // overlay lock, so no present runs on the connection meanwhile.
        unsafe {
            (x.xlib.XMoveResizeWindow)(
                x.display,
                x.child,
                bounds.x,
                bounds.y,
                bounds.width.max(1),
                bounds.height.max(1),
            );
            (x.xlib.XRaiseWindow)(x.display, x.child);
            (x.xlib.XFlush)(x.display);
        }
    }

    /// Show/hide by mapping/unmapping the child (UI thread).
    pub fn set_visible(&self, visible: bool) {
        let x = &*self.x11;
        // SAFETY: display + child are live; under the app's overlay lock.
        unsafe {
            if visible {
                (x.xlib.XMapWindow)(x.display, x.child);
                (x.xlib.XRaiseWindow)(x.display, x.child);
            } else {
                (x.xlib.XUnmapWindow)(x.display, x.child);
            }
            (x.xlib.XFlush)(x.display);
        }
    }

    /// Flush pending X requests so a geometry/visibility change is applied.
    pub fn commit(&self) {
        // SAFETY: display is live; under the app's overlay lock.
        unsafe {
            (self.x11.xlib.XFlush)(self.x11.display);
        }
    }
}

impl Drop for LinuxX11Overlay {
    fn drop(&mut self) {
        // Hide the child now; the last share of `x11` destroys it and closes
        // the connection (S-5).
        self.set_visible(false);
    }
}
