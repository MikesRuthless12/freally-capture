//! Open the app's shared transport region (read-only) from inside the Frame
//! Server host process.
//!
//! AUDITED `unsafe`: `OpenFileMapping` / `MapViewOfFile` + a bounded read of a
//! shared page.

use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Memory::{
    MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS,
};

use std::sync::atomic::{AtomicU32, Ordering};

use fcap_stream::vcam::transport::{transport_name, ReadRegion, SEQUENCE_OFFSET};

/// A read-only view of the app's shared frame region.
pub struct SharedRegion {
    mapping: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    len: usize,
}

// The view is a read-only shared page; the handle is process-wide.
unsafe impl Send for SharedRegion {}
unsafe impl Sync for SharedRegion {}

impl SharedRegion {
    /// Open the region the app with `pid` created, mapping `len` bytes. `Ok(None)`
    /// when the app is not running the camera (the common, non-error case).
    pub fn open(pid: u32, len: usize) -> Result<Option<Self>, String> {
        let wide = HSTRING::from(transport_name(pid));
        // SAFETY: opening an existing session-local mapping by name, read-only.
        let mapping = match unsafe { OpenFileMappingW(FILE_MAP_READ.0, false, &wide) } {
            Ok(handle) => handle,
            Err(_) => return Ok(None), // app not streaming — not an error
        };
        // SAFETY: `mapping` is a live mapping of at least `len` bytes.
        let view = unsafe { MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, len) };
        if view.Value.is_null() {
            // SAFETY: closing the handle we just opened and never published.
            unsafe {
                let _ = CloseHandle(mapping);
            }
            return Err("could not map the app's frame region".into());
        }
        Ok(Some(Self { mapping, view, len }))
    }
}

/// The app's region as the reader's (Gemini's review, S-19): reached only
/// through the raw view pointer, never as a `&[u8]`. The app rewrites it at
/// any moment, and over a slice the compiler may take the seqlock's second
/// sequence read for its first. The sequence word is loaded atomically.
impl ReadRegion for SharedRegion {
    fn len(&self) -> usize {
        self.len
    }

    fn read_at(&self, offset: usize, out: &mut [u8]) {
        let end = offset
            .checked_add(out.len())
            .expect("a range in the region");
        assert!(end <= self.len, "a read past the app's frame region");
        // SAFETY: `offset..end` is inside the `len` mapped bytes (asserted);
        // `out` is this process's own memory, never the view.
        unsafe {
            std::ptr::copy_nonoverlapping(
                (self.view.Value as *const u8).add(offset),
                out.as_mut_ptr(),
                out.len(),
            );
        }
    }

    fn load_sequence(&self) -> Option<u32> {
        if self.len < SEQUENCE_OFFSET + 4 {
            return None;
        }
        let word = (self.view.Value as *mut u8).wrapping_add(SEQUENCE_OFFSET);
        if !(word as usize).is_multiple_of(std::mem::align_of::<AtomicU32>()) {
            return None;
        }
        // SAFETY: inside the mapped bytes (checked), aligned (checked), and
        // only ever accessed atomically by both processes.
        let word = unsafe { AtomicU32::from_ptr(word.cast::<u32>()) };
        Some(u32::from_le(word.load(Ordering::Acquire)))
    }
}

impl Drop for SharedRegion {
    fn drop(&mut self) {
        // SAFETY: both came from MapViewOfFile / OpenFileMappingW here.
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.mapping);
        }
    }
}
