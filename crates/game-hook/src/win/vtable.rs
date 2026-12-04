//! Locating and patching the swap-chain `Present` vtable entry.
//!
//! A COM interface pointer points at a pointer to its **vtable** — an array of
//! function pointers. `IDXGISwapChain::Present` is slot 8 and `Present1`
//! (on `IDXGISwapChain1`) is slot 22. Hooking is a single pointer write in that
//! array, saving the original so every call still reaches the game's real
//! present and so unload can restore it byte-for-byte.
//!
//! Why vtable patching and not an inline trampoline: it is one aligned, atomic
//! pointer swap inside DXGI's own vtable memory, it needs no
//! executable-page allocation, and it is trivially and completely reversible —
//! the pattern least likely to read as evasion to an anti-cheat or an AV, and
//! the one OBS-lineage hooks have used for a decade.
//!
//! AUDITED `unsafe`: raw vtable reads + a `VirtualProtect`-guarded pointer
//! write. Nothing here calls into the game; it only redirects a slot.

use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, Ordering};

use windows::Win32::System::Memory::{
    VirtualProtect, VirtualQuery, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ,
    PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_PROTECTION_FLAGS, PAGE_READWRITE,
};

/// The protection a slot's page gets for the one store (Gemini's review,
/// S-20): writable, and executable only if it already was. It was always
/// PAGE_EXECUTE_READWRITE, which made DXGI's read-only vtable page writable
/// code for that moment. Modifiers (guard, no-cache) are dropped.
pub(crate) fn writable_variant(current: PAGE_PROTECTION_FLAGS) -> PAGE_PROTECTION_FLAGS {
    let executable =
        PAGE_EXECUTE.0 | PAGE_EXECUTE_READ.0 | PAGE_EXECUTE_READWRITE.0 | PAGE_EXECUTE_WRITECOPY.0;
    if current.0 & 0xFF & executable != 0 {
        PAGE_EXECUTE_READWRITE
    } else {
        PAGE_READWRITE
    }
}

/// Make `slot`'s page writable (never newly executable), run `change` on the
/// slot as an atomic pointer (game threads load it while we write: S-20), and
/// put the page's protection back.
///
/// # Safety
/// `slot` must address a live, pointer-aligned vtable entry.
unsafe fn with_slot_writable<T>(
    slot: *mut *mut c_void,
    change: impl FnOnce(&AtomicPtr<c_void>) -> T,
) -> Result<T, String> {
    let size = std::mem::size_of::<*mut c_void>();
    let mut info = MEMORY_BASIC_INFORMATION::default();
    // SAFETY: `info` is ours, sized as declared.
    if unsafe {
        VirtualQuery(
            Some(slot as *const c_void),
            &mut info,
            std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
        )
    } == 0
    {
        return Err("could not read the vtable slot's protection".into());
    }
    let mut old = PAGE_PROTECTION_FLAGS(0);
    // SAFETY: one pointer-sized range inside the live vtable (the caller's).
    unsafe {
        VirtualProtect(
            slot as *const c_void,
            size,
            writable_variant(info.Protect),
            &mut old,
        )
    }
    .map_err(|err| format!("could not unprotect the vtable slot: {err}"))?;
    // SAFETY: the slot is live and pointer-aligned (the caller's contract),
    // and from here on it is only ever changed atomically.
    let value = change(unsafe { AtomicPtr::from_ptr(slot) });
    let mut discard = PAGE_PROTECTION_FLAGS(0);
    // SAFETY: as above; the protection the page had.
    let _ = unsafe { VirtualProtect(slot as *const c_void, size, old, &mut discard) };
    Ok(value)
}

/// The `IDXGISwapChain::Present` vtable index (IUnknown 0-2, IDXGIObject 3-6,
/// IDXGIDeviceSubObject 7, then Present at 8).
pub const PRESENT_INDEX: usize = 8;
/// `IDXGISwapChain1::Present1` — the base 18 IDXGISwapChain entries then
/// GetDesc1/GetFullscreenDesc/GetHwnd/GetCoreWindow, Present1 at 22.
pub const PRESENT1_INDEX: usize = 22;

/// A single saved-and-replaced vtable slot; restores itself on drop.
pub struct VtableHook {
    slot: *mut *mut c_void,
    original: *mut c_void,
}

// The pointers address DXGI's own vtable, valid for the process lifetime while
// a swapchain exists; the hook is installed and removed from one thread.
unsafe impl Send for VtableHook {}

impl VtableHook {
    /// Read the vtable of the COM object `interface_ptr` points at, and replace
    /// entry `index` with `replacement`, returning a hook that restores the
    /// original when dropped. `original()` gives the real function to call
    /// through.
    ///
    /// # Safety
    /// `interface_ptr` must be a live COM interface pointer whose vtable has at
    /// least `index + 1` entries (true for any IDXGISwapChain/…1). `replacement`
    /// must be ABI-compatible with the entry it replaces.
    pub unsafe fn install(
        interface_ptr: *mut c_void,
        index: usize,
        replacement: *mut c_void,
    ) -> Result<Self, String> {
        // *interface_ptr is the vtable pointer; *that is the function array.
        let vtable = *(interface_ptr as *mut *mut *mut c_void);
        let slot = vtable.add(index);
        // One atomic swap: a render thread reading the slot meanwhile sees the
        // old function or ours, never half of one (S-20). The page is writable
        // only for the swap.
        let original = with_slot_writable(slot, |word| word.swap(replacement, Ordering::SeqCst))?;
        Ok(Self { slot, original })
    }

    /// The real function pointer that was in the slot before hooking — the hook
    /// calls through this so the game presents normally.
    pub fn original(&self) -> *mut c_void {
        self.original
    }

    /// Put the original back, but **only if the slot still holds `ours`**.
    ///
    /// A blind restore is wrong when another overlay (Steam, Discord, RTSS,
    /// MSI Afterburner) hooked the same slot *after* we did: writing our saved
    /// pointer back would silently unhook them and send presents to a function
    /// they no longer own. If the slot has moved on, the honest thing is to
    /// leave it alone and stay chained — our hook still forwards.
    ///
    /// Returns whether the restore happened.
    ///
    /// # Safety
    /// `slot` must still address a live vtable — true while the swap chain
    /// whose vtable this is exists, i.e. for the process lifetime in practice.
    pub unsafe fn restore_if_ours(&self, ours: *mut c_void) -> bool {
        // SAFETY: the slot is live (the caller's contract).
        unsafe {
            with_slot_writable(self.slot, |word| {
                word.compare_exchange(ours, self.original, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
            })
        }
        .unwrap_or(false)
    }
}

impl Drop for VtableHook {
    fn drop(&mut self) {
        // Put the original pointer back so unload leaves DXGI byte-for-byte as
        // it was — no lingering redirect after the capture app detaches.
        // SAFETY: `slot` and `original` came from `install`; same lifetime.
        let _ = unsafe {
            with_slot_writable(self.slot, |word| {
                word.store(self.original, Ordering::SeqCst)
            })
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A fake COM object: [vtable ptr] -> [fn0, fn1, ... fn8]. Enough to prove
    // install() rewrites the right slot and Drop restores it, with no DXGI.
    extern "system" fn original_fn() -> u32 {
        1
    }
    extern "system" fn replacement_fn() -> u32 {
        2
    }

    #[test]
    fn install_replaces_the_slot_and_drop_restores_it() {
        let mut vtable: Vec<*mut c_void> = (0..=PRESENT_INDEX)
            .map(|_| original_fn as *mut c_void)
            .collect();
        let vtable_ptr = vtable.as_mut_ptr();
        // The "interface pointer": a pointer to the vtable pointer.
        let mut vtable_ptr_holder = vtable_ptr;
        let interface_ptr = &mut vtable_ptr_holder as *mut _ as *mut c_void;

        let saved = original_fn as *mut c_void;
        {
            // SAFETY: the fake vtable has PRESENT_INDEX+1 entries and both fns
            // share the ABI.
            let hook = unsafe {
                VtableHook::install(interface_ptr, PRESENT_INDEX, replacement_fn as *mut c_void)
            }
            .expect("install");
            assert_eq!(hook.original(), saved, "the real fn is handed back");
            assert_eq!(
                vtable[PRESENT_INDEX], replacement_fn as *mut c_void,
                "the slot now points at the hook"
            );
        }
        // Drop ran: the slot is the original again.
        assert_eq!(
            vtable[PRESENT_INDEX], saved,
            "unload restores DXGI byte-for-byte"
        );
    }

    /// S-20 (Gemini, 2026-12-01): the slot's page was made
    /// PAGE_EXECUTE_READWRITE for the write, turning DXGI's read-only vtable
    /// into writable code. It is made writable only: executable only if it
    /// already was.
    #[test]
    fn the_slot_is_made_writable_but_never_executable_if_it_was_not() {
        use windows::Win32::System::Memory::{
            PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_GUARD, PAGE_READONLY, PAGE_READWRITE,
            PAGE_WRITECOPY,
        };
        assert_eq!(writable_variant(PAGE_READONLY), PAGE_READWRITE);
        assert_eq!(writable_variant(PAGE_READWRITE), PAGE_READWRITE);
        assert_eq!(writable_variant(PAGE_WRITECOPY), PAGE_READWRITE);
        assert_eq!(writable_variant(PAGE_READONLY | PAGE_GUARD), PAGE_READWRITE);
        assert_eq!(writable_variant(PAGE_EXECUTE_READ), PAGE_EXECUTE_READWRITE);
    }

    /// S-20: the restore is a compare-and-swap: a slot another overlay hooked
    /// after us is left alone.
    #[test]
    fn a_slot_another_overlay_took_after_us_is_left_alone() {
        extern "system" fn overlay_fn() -> u32 {
            3
        }
        let mut vtable: Vec<*mut c_void> = (0..=PRESENT_INDEX)
            .map(|_| original_fn as *mut c_void)
            .collect();
        let mut holder = vtable.as_mut_ptr();
        let interface_ptr = &mut holder as *mut _ as *mut c_void;
        // SAFETY: as above.
        let hook = unsafe {
            VtableHook::install(interface_ptr, PRESENT_INDEX, replacement_fn as *mut c_void)
        }
        .expect("install");
        vtable[PRESENT_INDEX] = overlay_fn as *mut c_void;
        // SAFETY: the fake vtable is alive.
        assert!(!unsafe { hook.restore_if_ours(replacement_fn as *mut c_void) });
        assert_eq!(vtable[PRESENT_INDEX], overlay_fn as *mut c_void);
        vtable[PRESENT_INDEX] = replacement_fn as *mut c_void;
        // SAFETY: as above.
        assert!(unsafe { hook.restore_if_ours(replacement_fn as *mut c_void) });
        assert_eq!(vtable[PRESENT_INDEX], original_fn as *mut c_void);
    }
}
