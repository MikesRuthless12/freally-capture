//! The named shared-memory control block — the half of the protocol that needs
//! no D3D device, so both sides (and the tests) can exercise it directly.
//!
//! AUDITED `unsafe`: file-mapping creation/open plus the raw-pointer read and
//! write of a `#[repr(C)]` POD. Every block is small and local.

use std::ffi::c_void;

use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Memory::{
    CreateFileMappingW, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile, FILE_MAP_ALL_ACCESS,
    FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, PAGE_READWRITE,
};

use crate::protocol::ControlBlock;

/// A mapped view of one process's control block.
///
/// Owns its mapping handle and view; dropping it unmaps and closes both. The
/// producer creates one; the consumer opens the same name read-only.
pub struct ControlMapping {
    mapping: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    /// Whether the view was mapped for writing (the producer's) or read-only
    /// (the consumer's). `write` checks it (Gemini's review, S-6).
    writable: bool,
}

// The view is a plain shared page of POD; the handle is process-wide. Access is
// through the volatile read/write below, which is what makes cross-process
// sharing sound — there is no Rust-side aliasing invariant to violate.
unsafe impl Send for ControlMapping {}

impl ControlMapping {
    /// Create the control block for `name` — the producer side. A block
    /// under that name that another process made first is refused (Gemini's
    /// review, S-20): the name is predictable, and CreateFileMapping would
    /// hand back that process's object to write the game's frames into.
    pub fn create(name: &str) -> Result<Self, String> {
        let wide = HSTRING::from(name);
        // SAFETY: a fixed-size, page-backed mapping under a session-local name.
        let mapping = unsafe {
            CreateFileMappingW(
                HANDLE::default(),
                None,
                PAGE_READWRITE,
                0,
                std::mem::size_of::<ControlBlock>() as u32,
                &wide,
            )
        }
        .map_err(|err| format!("could not create the control block: {err}"))?;
        // SAFETY: read straight after the call that set it.
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            // SAFETY: closing the handle we were just given and never used.
            unsafe {
                let _ = CloseHandle(mapping);
            }
            return Err("the control block already exists: another process made it".into());
        }
        Self::map(mapping, FILE_MAP_ALL_ACCESS, true)
    }

    /// Open an existing control block read-only — the consumer side. `Ok(None)`
    /// when the game is not hooked (the common, non-error case).
    pub fn open(name: &str) -> Result<Option<Self>, String> {
        let wide = HSTRING::from(name);
        // SAFETY: opening an existing session-local mapping by name.
        let mapping = match unsafe { OpenFileMappingW(FILE_MAP_READ.0, false, &wide) } {
            Ok(handle) => handle,
            // Not hooked yet is not an error — the protocol says so explicitly.
            Err(_) => return Ok(None),
        };
        Self::map(mapping, FILE_MAP_READ, false).map(Some)
    }

    fn map(
        mapping: HANDLE,
        access: windows::Win32::System::Memory::FILE_MAP,
        writable: bool,
    ) -> Result<Self, String> {
        // SAFETY: `mapping` is a live file mapping of exactly ControlBlock size.
        let view =
            unsafe { MapViewOfFile(mapping, access, 0, 0, std::mem::size_of::<ControlBlock>()) };
        if view.Value.is_null() {
            // SAFETY: closing the handle we just created and never published.
            unsafe {
                let _ = CloseHandle(mapping);
            }
            return Err("could not map the control block".into());
        }
        Ok(Self {
            mapping,
            view,
            writable,
        })
    }

    /// Read the block. Volatile because the other process writes it without any
    /// Rust-visible synchronisation; `frame_index` ordering is what the
    /// protocol relies on, not field-level atomicity.
    pub fn read(&self) -> ControlBlock {
        // SAFETY: `view` maps exactly one ControlBlock, which is POD.
        unsafe { std::ptr::read_volatile(self.view.Value as *const ControlBlock) }
    }

    /// Overwrite the block — producer only. `false`, writing nothing, on the
    /// consumer's read-only view, where a write would be an access violation.
    pub fn write(&self, block: &ControlBlock) -> bool {
        if !self.writable {
            return false;
        }
        // SAFETY: as `read`; `writable` means this view was mapped
        // FILE_MAP_ALL_ACCESS by `create`.
        unsafe { std::ptr::write_volatile(self.view.Value as *mut ControlBlock, *block) }
        true
    }
}

impl Drop for ControlMapping {
    fn drop(&mut self) {
        // SAFETY: both were produced by MapViewOfFile / CreateFileMappingW here
        // and are unmapped/closed exactly once.
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.mapping);
        }
        self.view = MEMORY_MAPPED_VIEW_ADDRESS {
            Value: std::ptr::null_mut::<c_void>(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{control_name, API_D3D11, FLAG_PRODUCER_ALIVE};

    #[test]
    fn a_consumer_reads_what_the_producer_published() {
        let name = control_name(std::process::id());
        let producer = ControlMapping::create(&name).expect("create");

        let mut block = ControlBlock::new(API_D3D11);
        block.width = 1920;
        block.height = 1080;
        block.flags = FLAG_PRODUCER_ALIVE;
        block.frame_index = 7;
        producer.write(&block);

        let consumer = ControlMapping::open(&name)
            .expect("open")
            .expect("the producer is live");
        let seen = consumer.read();
        assert_eq!(seen, block, "the block crosses the mapping byte-for-byte");
        assert!(seen.has_frame());
    }

    /// S-6 (Gemini, 2026-12-01): `write` on the consumer's read-only view was
    /// an access violation from safe code. It is now refused, and the block is
    /// left as the producer wrote it.
    #[test]
    fn writing_through_a_read_only_view_is_refused_not_a_crash() {
        let name = control_name(std::process::id().wrapping_add(17));
        let producer = ControlMapping::create(&name).expect("create");
        let mut block = ControlBlock::new(API_D3D11);
        block.frame_index = 3;
        assert!(producer.write(&block));
        let consumer = ControlMapping::open(&name).expect("open").expect("live");
        let mut other = block;
        other.frame_index = 99;
        assert!(!consumer.write(&other), "a read-only view does not write");
        assert_eq!(consumer.read().frame_index, 3);
    }

    /// S-20 (Gemini, 2026-12-01): the block's name is predictable (the game's
    /// pid), and CreateFileMapping hands back an existing object. A block
    /// another process made first is refused, never written into.
    #[test]
    fn a_control_block_someone_else_made_first_is_refused() {
        let name = control_name(std::process::id().wrapping_add(29));
        let wide = HSTRING::from(name.as_str());
        // SAFETY: the test's own mapping, closed below.
        let squatter =
            unsafe { CreateFileMappingW(HANDLE::default(), None, PAGE_READWRITE, 0, 4096, &wide) }
                .expect("the squatter's mapping");
        let refused = ControlMapping::create(&name);
        assert!(refused.is_err(), "a squatted block is refused");
        // SAFETY: the handle made above.
        unsafe {
            let _ = CloseHandle(squatter);
        }
        assert!(ControlMapping::create(&name).is_ok(), "free again");
    }

    #[test]
    fn an_unhooked_game_is_not_an_error() {
        // The protocol is explicit: no control block means "not hooked", which
        // the app reports as a fallback, never as a failure.
        let missing = control_name(0xDEAD_BEEF);
        assert!(matches!(ControlMapping::open(&missing), Ok(None)));
    }
}
