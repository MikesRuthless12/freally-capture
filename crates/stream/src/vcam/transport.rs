//! CAP-N76 — the app→camera frame transport.
//!
//! A registered OS virtual-camera source (Windows Frame Server, a macOS CMIO
//! extension, a Linux v4l2 reader) runs in a *different* process than this app,
//! so composed program frames reach it through a named shared-memory buffer:
//! this app is the single writer, the source the single reader.
//!
//! The buffer is one **double slot** — two frame regions plus a header whose
//! `sequence` counter names the slot most recently completed. The writer fills
//! the *other* slot and then publishes it by bumping `sequence`; the reader
//! always reads the slot `sequence` points at. A reader that is mid-copy when
//! the writer publishes simply gets the previous frame that tick — never a torn
//! one — which is exactly the latest-wins contract the rest of the pipeline
//! already uses. No locks on the frame path: a camera must never stall the
//! compositor.
//!
//! This module is the app-side writer and the format contract. It is fully
//! testable in-process (write a frame, read it back), independent of whether a
//! real OS source is registered.

use std::sync::atomic::{fence, Ordering};

/// The transport header, fixed 32 bytes, little-endian `#[repr(C)]`.
///
/// The layout is asserted by the tests — two processes, two compiler
/// invocations, one contract.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameHeader {
    /// `FVC1` — bump on any layout change.
    pub magic: [u8; 4],
    pub version: u32,
    pub width: u32,
    pub height: u32,
    /// Frames are tightly packed RGBA: `width * height * 4` bytes per slot.
    pub bytes_per_slot: u32,
    /// The slot (0 or 1) the reader should read — the last one fully written.
    pub ready_slot: u32,
    /// A seqlock: odd while the app writes a frame (pixels and header), even
    /// once it is whole, +2 per frame. The reader's liveness + newest-frame
    /// signal, and its check that what it copied was not being rewritten.
    pub sequence: u32,
    /// Bit 0: the writer (this app) is streaming.
    pub flags: u32,
}

/// `FrameHeader::magic`.
pub const MAGIC: [u8; 4] = *b"FVC1";
/// Protocol version. 2: `sequence` became a seqlock (Gemini's review, B-32);
/// a version-1 reader would take an odd sequence for a new frame.
pub const VERSION: u32 = 2;
/// Bit 0 of [`FrameHeader::flags`]: the app is actively pushing frames.
pub const FLAG_STREAMING: u32 = 1 << 0;
/// The two slots the writer alternates between.
pub const SLOTS: u32 = 2;

impl FrameHeader {
    /// A header for a `width`×`height` RGBA stream, nothing published yet.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            magic: MAGIC,
            version: VERSION,
            width,
            height,
            bytes_per_slot: width.saturating_mul(height).saturating_mul(4),
            ready_slot: 0,
            sequence: 0,
            flags: 0,
        }
    }

    /// Does the reader understand this header?
    pub fn is_compatible(&self) -> bool {
        self.magic == MAGIC && self.version == VERSION
    }

    /// Total shared-memory size: the header plus both slots.
    pub fn total_bytes(&self) -> usize {
        std::mem::size_of::<FrameHeader>() + (self.bytes_per_slot as usize) * (SLOTS as usize)
    }

    /// Byte offset of slot `slot` (0 or 1) within the shared region.
    pub fn slot_offset(&self, slot: u32) -> usize {
        std::mem::size_of::<FrameHeader>()
            + (self.bytes_per_slot as usize) * (slot as usize % SLOTS as usize)
    }
}

/// The name the OS source opens to find this app's frames.
pub fn transport_name(pid: u32) -> String {
    format!("Local\\freally-vcam-{pid}")
}

/// The registered source's COM class id, as a `u128` so this crate stays free
/// of the `windows` types. Both halves build their `GUID` from this one value:
/// the app hands it to `MFCreateVirtualCamera`, the source DLL registers under
/// it. They ship as separate artifacts on separate cadences, so a one-sided
/// edit would otherwise produce a camera that registers but never finds frames.
pub const VCAM_SOURCE_CLSID_U128: u128 = 0x0f8e_2a11_9c4d_4b7e_a1c2_3d4e_5f60_7182;

/// Where the app records its pid so the out-of-process source can find the
/// transport (per-user; `HKEY_CURRENT_USER`). The other half of the same
/// contract as [`transport_name`] — the source reads this pid, then opens that
/// name.
pub const PID_KEY: &str = r"Software\Freally\Capture\VirtualCamera";

/// The `REG_DWORD` value under [`PID_KEY`] holding the app's pid.
pub const PID_VALUE: &str = "pid";

/// The header's `sequence` field, at byte 24: the one word both processes
/// race on, so the OS halves load and store it atomically.
pub const SEQUENCE_OFFSET: usize = 24;

/// Where the writer publishes (Gemini's review, S-19). The real region is
/// shared with another process that reads it at any moment, so the OS half
/// reaches it only through a raw pointer, never as a `&mut [u8]` (which would
/// promise the compiler an exclusivity that is not there), and stores the
/// sequence word atomically. A `Vec<u8>` or `&mut [u8]` stands in for it in
/// tests. This crate stays free of `unsafe`: the pointer work is the OS
/// crates' (`fcap-vcam-win`).
pub trait WriteRegion {
    /// The region's length in bytes.
    fn len(&self) -> usize;
    /// Whether the region is empty (never, for a real one).
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Copy `bytes` into the region at `offset`. The writer only asks for a
    /// range inside [`Self::len`].
    fn write_at(&mut self, offset: usize, bytes: &[u8]);
    /// Store the little-endian sequence word at [`SEQUENCE_OFFSET`], with
    /// release ordering: everything written before it is visible with it.
    fn store_sequence(&mut self, sequence: u32);
    /// Whether the sequence word can be stored atomically (its address is
    /// aligned for a `u32`). A region where it cannot is refused.
    fn sequence_is_atomic(&self) -> bool {
        true
    }
}

impl WriteRegion for [u8] {
    fn len(&self) -> usize {
        <[u8]>::len(self)
    }
    fn write_at(&mut self, offset: usize, bytes: &[u8]) {
        self[offset..offset + bytes.len()].copy_from_slice(bytes);
    }
    fn store_sequence(&mut self, sequence: u32) {
        self.write_at(SEQUENCE_OFFSET, &sequence.to_le_bytes());
    }
}

impl WriteRegion for Vec<u8> {
    fn len(&self) -> usize {
        <[u8]>::len(self)
    }
    fn write_at(&mut self, offset: usize, bytes: &[u8]) {
        self.as_mut_slice().write_at(offset, bytes);
    }
    fn store_sequence(&mut self, sequence: u32) {
        self.as_mut_slice().store_sequence(sequence);
    }
}

impl<R: WriteRegion + ?Sized> WriteRegion for &mut R {
    fn len(&self) -> usize {
        (**self).len()
    }
    fn write_at(&mut self, offset: usize, bytes: &[u8]) {
        (**self).write_at(offset, bytes);
    }
    fn store_sequence(&mut self, sequence: u32) {
        (**self).store_sequence(sequence);
    }
    fn sequence_is_atomic(&self) -> bool {
        (**self).sequence_is_atomic()
    }
}

/// Where the reader reads (S-19): the other half of [`WriteRegion`]. The OS
/// half copies out through a raw pointer and loads the sequence atomically;
/// over a `&[u8]`, the compiler may take the sequence read after a copy for
/// the one before it, and the seqlock would pass a torn frame.
pub trait ReadRegion {
    /// The region's length in bytes.
    fn len(&self) -> usize;
    /// Whether the region is empty.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Copy `out.len()` bytes from `offset` into `out`. The reader only asks
    /// for a range inside [`Self::len`].
    fn read_at(&self, offset: usize, out: &mut [u8]);
    /// Load the little-endian sequence word at [`SEQUENCE_OFFSET`], with
    /// acquire ordering. `None` when it cannot be loaded atomically.
    fn load_sequence(&self) -> Option<u32>;
}

impl ReadRegion for [u8] {
    fn len(&self) -> usize {
        <[u8]>::len(self)
    }
    fn read_at(&self, offset: usize, out: &mut [u8]) {
        out.copy_from_slice(&self[offset..offset + out.len()]);
    }
    fn load_sequence(&self) -> Option<u32> {
        let bytes = self.get(SEQUENCE_OFFSET..SEQUENCE_OFFSET + 4)?;
        Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }
}

impl ReadRegion for Vec<u8> {
    fn len(&self) -> usize {
        <[u8]>::len(self)
    }
    fn read_at(&self, offset: usize, out: &mut [u8]) {
        self.as_slice().read_at(offset, out);
    }
    fn load_sequence(&self) -> Option<u32> {
        self.as_slice().load_sequence()
    }
}

/// The double-buffered writer state, backed by a [`WriteRegion`] (a real
/// shared mapping in production; a `Vec` in tests). Kept generic over the
/// backing store so the publish logic is exercised without an OS mapping.
pub struct FrameWriter<B: WriteRegion> {
    buffer: B,
    width: u32,
    height: u32,
    bytes_per_slot: usize,
    /// The slot the NEXT frame is written into (the reader reads the other).
    write_slot: u32,
    sequence: u32,
}

impl<B: WriteRegion> FrameWriter<B> {
    /// Wrap `buffer` (which must be at least `header.total_bytes()`, with a
    /// sequence word it can store atomically) and stamp its header. Returns
    /// `None` if the buffer is too small or its sequence cannot be atomic.
    pub fn new(mut buffer: B, width: u32, height: u32) -> Option<Self> {
        let header = FrameHeader::new(width, height);
        if buffer.len() < header.total_bytes() || !buffer.sequence_is_atomic() {
            return None;
        }
        write_header(&mut buffer, &header);
        Some(Self {
            buffer,
            width,
            height,
            bytes_per_slot: header.bytes_per_slot as usize,
            write_slot: 0,
            sequence: 0,
        })
    }

    /// Publish one RGBA frame. `rgba` must be exactly `width*height*4` bytes and
    /// match the writer's geometry; a mismatch is rejected rather than writing a
    /// wrongly-sized slot the reader would misread.
    pub fn publish(&mut self, rgba: &[u8], width: u32, height: u32) -> Result<(), String> {
        if width != self.width || height != self.height {
            return Err(format!(
                "virtual camera frame is {width}x{height}, expected {}x{}",
                self.width, self.height
            ));
        }
        if rgba.len() != self.bytes_per_slot {
            return Err(format!(
                "virtual camera frame is {} bytes, expected {}",
                rgba.len(),
                self.bytes_per_slot
            ));
        }
        let slot = self.write_slot;
        let offset = FrameHeader::new(self.width, self.height).slot_offset(slot);
        let writing = self.begin_write();
        self.buffer.write_at(offset, rgba);

        // Publish: point the reader at the slot we just filled, then flip so
        // the NEXT frame lands in the other slot (never the one the reader was
        // just handed).
        self.write_slot = (slot + 1) % SLOTS;
        let mut header = FrameHeader::new(self.width, self.height);
        header.ready_slot = slot;
        header.sequence = writing;
        header.flags = FLAG_STREAMING;
        write_header(&mut self.buffer, &header);
        self.end_write(writing);
        Ok(())
    }

    /// Mark a write begun: the sequence goes odd before any byte changes.
    fn begin_write(&mut self) -> u32 {
        let writing = self.sequence.wrapping_add(1);
        self.buffer.store_sequence(writing);
        fence(Ordering::Release);
        writing
    }

    /// Mark the write whole: even again, after every byte of it.
    fn end_write(&mut self, writing: u32) {
        self.sequence = writing.wrapping_add(1);
        // A release store: every byte of the frame is visible with it.
        self.buffer.store_sequence(self.sequence);
    }

    /// Clear the streaming flag — the reader shows no signal, not a stale frame.
    pub fn mark_stopped(&mut self) {
        let writing = self.begin_write();
        let mut header = FrameHeader::new(self.width, self.height);
        header.ready_slot = self.write_slot.wrapping_sub(1) % SLOTS;
        header.sequence = writing;
        header.flags = 0;
        write_header(&mut self.buffer, &header);
        self.end_write(writing);
    }
}

/// Write every header field but the sequence, which only
/// [`WriteRegion::store_sequence`] touches (S-19: never a plain write of the
/// word the reader loads atomically).
fn write_header<B: WriteRegion + ?Sized>(buf: &mut B, header: &FrameHeader) {
    let bytes = header_bytes(header);
    buf.write_at(0, &bytes[..SEQUENCE_OFFSET]);
    buf.write_at(SEQUENCE_OFFSET + 4, &bytes[SEQUENCE_OFFSET + 4..]);
    buf.store_sequence(header.sequence);
}

/// The header as its little-endian byte image (hand-serialised so the transport
/// stays dependency-free and endian-explicit across processes).
pub fn header_bytes(h: &FrameHeader) -> [u8; 32] {
    let mut out = [0u8; 32];
    out[0..4].copy_from_slice(&h.magic);
    out[4..8].copy_from_slice(&h.version.to_le_bytes());
    out[8..12].copy_from_slice(&h.width.to_le_bytes());
    out[12..16].copy_from_slice(&h.height.to_le_bytes());
    out[16..20].copy_from_slice(&h.bytes_per_slot.to_le_bytes());
    out[20..24].copy_from_slice(&h.ready_slot.to_le_bytes());
    out[24..28].copy_from_slice(&h.sequence.to_le_bytes());
    out[28..32].copy_from_slice(&h.flags.to_le_bytes());
    out
}

/// Parse a header from the head of a shared region — the reader's entry point.
pub fn read_header(buf: &[u8]) -> Option<FrameHeader> {
    if buf.len() < 32 {
        return None;
    }
    let u32at = |i: usize| u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
    let header = FrameHeader {
        magic: [buf[0], buf[1], buf[2], buf[3]],
        version: u32at(4),
        width: u32at(8),
        height: u32at(12),
        bytes_per_slot: u32at(16),
        ready_slot: u32at(20),
        sequence: u32at(24),
        flags: u32at(28),
    };
    header.is_compatible().then_some(header)
}

/// How many times a reader tries for a whole frame before giving up on this
/// tick. A write takes a few milliseconds of a frame's ~33, so a collision is
/// rare and over after a wait or two.
const READ_ATTEMPTS: u32 = 8;

/// The newest published frame, copied out whole: its header and its RGBA.
/// `None` when the region is not this protocol's, the app is not streaming,
/// or no whole frame could be read.
///
/// A seqlock read (Gemini's review, B-32): the copy counts only if the
/// sequence was even (no write under way) before it and unchanged after it.
/// Otherwise the app was writing, and the copy may be torn: wait, try again.
pub fn read_streaming_frame<R: ReadRegion + ?Sized>(region: &R) -> Option<(FrameHeader, Vec<u8>)> {
    for attempt in 0..READ_ATTEMPTS {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let before = region.load_sequence()?;
        if before % 2 == 1 {
            continue;
        }
        let header = read_region_header(region)?;
        if header.flags & FLAG_STREAMING == 0 {
            return None;
        }
        let offset = header.slot_offset(header.ready_slot);
        let end = offset.checked_add(header.bytes_per_slot as usize)?;
        if end > region.len() {
            return None;
        }
        let mut rgba = vec![0u8; end - offset];
        region.read_at(offset, &mut rgba);
        fence(Ordering::Acquire);
        if region.load_sequence()? == before && header.sequence == before {
            return Some((header, rgba));
        }
    }
    None
}

/// The header at the head of `region`, copied out (S-19). `None` when the
/// region is shorter than a header, or not this protocol's.
pub fn read_region_header<R: ReadRegion + ?Sized>(region: &R) -> Option<FrameHeader> {
    let mut bytes = [0u8; 32];
    if region.len() < bytes.len() {
        return None;
    }
    region.read_at(0, &mut bytes);
    read_header(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-32 (Gemini, 2026-12-01): header and pixels crossed processes as
    /// plain copies, so the frame server could copy a slot (or a header) while
    /// the app was rewriting it and serve a torn frame. A frame being written
    /// (an odd sequence) is not read.
    #[test]
    fn a_frame_being_written_is_not_read() {
        let (w, h) = (2u32, 1u32);
        let mut backing = vec![0u8; FrameHeader::new(w, h).total_bytes()];
        FrameWriter::new(&mut backing[..], w, h)
            .unwrap()
            .publish(&[7u8; 8], w, h)
            .unwrap();
        let (header, rgba) = read_streaming_frame(&backing).expect("a whole frame");
        assert_eq!(rgba, vec![7u8; 8]);
        assert_eq!(header.sequence % 2, 0, "even between frames");
        // The writer has begun the next frame: the sequence is odd.
        backing[24..28].copy_from_slice(&header.sequence.wrapping_add(1).to_le_bytes());
        assert!(read_streaming_frame(&backing).is_none());
    }

    #[test]
    fn the_header_layout_is_the_contract() {
        assert_eq!(std::mem::size_of::<FrameHeader>(), 32);
        // The hand-serialised image must match the struct size exactly.
        let h = FrameHeader::new(1920, 1080);
        assert_eq!(header_bytes(&h).len(), std::mem::size_of::<FrameHeader>());
    }

    #[test]
    fn a_published_frame_reads_back_from_the_ready_slot() {
        let (w, h) = (4u32, 2u32);
        let header = FrameHeader::new(w, h);
        let buffer = vec![0u8; header.total_bytes()];
        let mut writer = FrameWriter::new(buffer, w, h).expect("fits");

        let frame: Vec<u8> = (0..(w * h * 4) as u8).collect();
        writer.publish(&frame, w, h).expect("published");

        // Read it back exactly as the OS source would: parse the header, then
        // read the slot it points at.
        let buf: &[u8] = &writer.buffer;
        let hdr = read_header(buf).expect("compatible header");
        // A seqlock: +2 a frame, even once it is whole (B-32).
        assert_eq!(hdr.sequence, 2);
        assert_eq!(hdr.flags & FLAG_STREAMING, FLAG_STREAMING);
        let off = hdr.slot_offset(hdr.ready_slot);
        assert_eq!(&buf[off..off + (w * h * 4) as usize], &frame[..]);
    }

    #[test]
    fn consecutive_frames_alternate_slots_so_a_reader_never_sees_a_torn_write() {
        let (w, h) = (2u32, 2u32);
        let header = FrameHeader::new(w, h);
        let mut writer = FrameWriter::new(vec![0u8; header.total_bytes()], w, h).unwrap();

        let a: Vec<u8> = vec![0xAAu8; (w * h * 4) as usize];
        let b: Vec<u8> = vec![0xBBu8; (w * h * 4) as usize];
        writer.publish(&a, w, h).unwrap();
        let slot_a = read_header(&writer.buffer).unwrap().ready_slot;
        writer.publish(&b, w, h).unwrap();
        let slot_b = read_header(&writer.buffer).unwrap().ready_slot;

        assert_ne!(
            slot_a, slot_b,
            "the newest frame never lands in the slot just handed out"
        );
        // Frame A's bytes are still intact in its slot while B is being read.
        let off_a = header.slot_offset(slot_a);
        let buf: &[u8] = &writer.buffer;
        assert!(buf[off_a..off_a + 4].iter().all(|&x| x == 0xAA));
    }

    #[test]
    fn a_wrongly_sized_frame_is_rejected_not_written() {
        let (w, h) = (2u32, 2u32);
        let header = FrameHeader::new(w, h);
        let mut writer = FrameWriter::new(vec![0u8; header.total_bytes()], w, h).unwrap();

        assert!(writer.publish(&[0u8; 3], w, h).is_err(), "too few bytes");
        assert!(writer.publish(&[0u8; 16], 4, 1).is_err(), "wrong geometry");
        // A rejected publish must not have advanced the sequence.
        assert_eq!(read_header(&writer.buffer).unwrap().sequence, 0);
    }

    #[test]
    fn stop_clears_the_streaming_flag() {
        let (w, h) = (2u32, 2u32);
        let header = FrameHeader::new(w, h);
        let mut writer = FrameWriter::new(vec![0u8; header.total_bytes()], w, h).unwrap();
        writer
            .publish(&vec![1u8; (w * h * 4) as usize], w, h)
            .unwrap();
        writer.mark_stopped();
        let hdr = read_header(&writer.buffer).unwrap();
        assert_eq!(
            hdr.flags & FLAG_STREAMING,
            0,
            "reader sees no signal, not a stale frame"
        );
    }

    #[test]
    fn names_are_per_process() {
        assert_eq!(transport_name(7), r"Local\freally-vcam-7");
        assert_ne!(transport_name(1), transport_name(2));
    }

    #[test]
    fn a_buffer_too_small_is_refused() {
        let tiny: Vec<u8> = vec![0u8; 8];
        assert!(FrameWriter::new(tiny, 1920, 1080).is_none());
    }

    /// A region as the OS halves see it (S-19): bytes reached only through
    /// the trait, and a record of how the sequence word was touched.
    struct Probe {
        bytes: Vec<u8>,
        atomic: bool,
        sequence_stores: Vec<u32>,
        plain_writes_over_sequence: usize,
    }

    impl WriteRegion for Probe {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn write_at(&mut self, offset: usize, bytes: &[u8]) {
            if offset < SEQUENCE_OFFSET + 4 && offset + bytes.len() > SEQUENCE_OFFSET {
                self.plain_writes_over_sequence += 1;
            }
            self.bytes.write_at(offset, bytes);
        }
        fn store_sequence(&mut self, sequence: u32) {
            self.sequence_stores.push(sequence);
            self.bytes.store_sequence(sequence);
        }
        fn sequence_is_atomic(&self) -> bool {
            self.atomic
        }
    }

    fn probe(w: u32, h: u32, atomic: bool) -> Probe {
        Probe {
            bytes: vec![0u8; FrameHeader::new(w, h).total_bytes()],
            atomic,
            sequence_stores: Vec::new(),
            plain_writes_over_sequence: 0,
        }
    }

    /// S-19 (Gemini, 2026-12-01): the sequence word, which the other process
    /// loads at any moment, is only ever stored through `store_sequence`
    /// (atomic in the OS half), never by a plain copy of the header.
    #[test]
    fn the_sequence_word_is_only_ever_stored_never_copied_over() {
        let (w, h) = (2u32, 2u32);
        let mut writer = FrameWriter::new(probe(w, h, true), w, h).unwrap();
        writer.publish(&[7u8; 16], w, h).unwrap();
        writer.mark_stopped();
        assert_eq!(writer.buffer.plain_writes_over_sequence, 0);
        assert_eq!(writer.buffer.sequence_stores, [0, 1, 1, 2, 3, 3, 4]);
    }

    /// S-19: a region whose sequence word cannot be atomic is refused.
    #[test]
    fn a_region_whose_sequence_cannot_be_atomic_is_refused() {
        assert!(FrameWriter::new(probe(2, 2, false), 2, 2).is_none());
    }

    /// S-19: the reader takes the sequence and the bytes through the region's
    /// own methods, and gets the frame the writer published.
    #[test]
    fn the_reader_reads_through_the_region_and_gets_the_frame() {
        let (w, h) = (2u32, 2u32);
        let mut writer = FrameWriter::new(probe(w, h, true), w, h).unwrap();
        let frame: Vec<u8> = (0..16).collect();
        writer.publish(&frame, w, h).unwrap();
        let bytes: &[u8] = &writer.buffer.bytes;
        let (header, rgba) = read_streaming_frame(bytes).expect("whole");
        assert_eq!(rgba, frame);
        assert_eq!(read_region_header(bytes), Some(header));
        assert_eq!(read_region_header(&bytes[..31]), None);
    }
}
