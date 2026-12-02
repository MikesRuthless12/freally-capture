//! Cutting one video frame out of a capture buffer: the Linux PipeWire path
//! hands each frame over in a buffer whose chunk says where the frame starts,
//! how much of it is valid and how far apart its rows are. Kept apart from
//! the PipeWire code so it is tested on every platform.

/// The `width`×`height` 4-byte-pixel frame in `bytes`, as its row stride and
/// its bytes, or `None` when the buffer does not hold a whole frame.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn cut_frame(
    bytes: &[u8],
    offset: u32,
    size: u32,
    stride: i32,
    width: u32,
    height: u32,
    opaque_alpha: bool,
) -> Option<(u32, Vec<u8>)> {
    if width == 0 || height == 0 {
        return None;
    }
    let row = width.checked_mul(4)?;
    let stride = if stride > 0 { stride as u32 } else { row };
    if stride < row {
        return None;
    }
    // Only the chunk's valid bytes, from its offset: both were ignored, so a
    // frame not at the buffer's start was read from the wrong place, and a
    // short or empty chunk past its valid data (Gemini's review, B-28).
    let start = usize::try_from(offset).ok()?;
    let end = start.checked_add(usize::try_from(size).ok()?)?;
    let valid = bytes.get(start..end)?;
    let needed = (stride as usize).checked_mul(height as usize)?;
    let mut out = valid.get(..needed)?.to_vec();
    if opaque_alpha {
        // Each row's pixels only: in 4-byte steps over the whole buffer, a
        // padding that is not a multiple of 4 put alpha into the padding and
        // then into the next row's colours (B-28).
        for line in out.chunks_exact_mut(stride as usize) {
            for px in line[..row as usize].chunks_exact_mut(4) {
                px[3] = 0xFF;
            }
        }
    }
    Some((stride, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B-28 (Gemini, 2026-12-01): the chunk's offset was ignored, so a frame
    /// that did not start at the buffer's first byte was read from the wrong
    /// place.
    #[test]
    fn the_frame_starts_at_the_chunks_offset() {
        let frame = [1u8, 2, 3, 4, 5, 6, 7, 8];
        let mut bytes = vec![0xEEu8; 8];
        bytes.extend_from_slice(&frame);
        let (stride, cut) = cut_frame(&bytes, 8, 8, 4, 1, 2, false).expect("a whole frame");
        assert_eq!(stride, 4);
        assert_eq!(cut, frame);
    }

    /// B-28: the chunk's size was ignored; a chunk holding less than a frame
    /// (or nothing) was read past its valid bytes.
    #[test]
    fn a_chunk_smaller_than_a_frame_is_skipped() {
        let bytes = [7u8; 16];
        assert!(
            cut_frame(&bytes, 0, 4, 4, 1, 2, false).is_none(),
            "half a frame"
        );
        assert!(
            cut_frame(&bytes, 0, 0, 4, 1, 2, false).is_none(),
            "an empty chunk"
        );
        assert!(
            cut_frame(&bytes, 12, 8, 4, 1, 2, false).is_none(),
            "past the end"
        );
    }

    /// B-28: alpha was forced in 4-byte steps across the whole buffer, so with
    /// row padding that is not a multiple of 4 it landed in the padding and
    /// then in the next row's colour bytes.
    #[test]
    fn opaque_alpha_touches_only_each_rows_pixels() {
        // One pixel a row, rows 6 bytes apart: R G B x, then 2 padding bytes.
        let bytes = [10u8, 20, 30, 0, 9, 9, 40, 50, 60, 0, 9, 9];
        let (_, cut) = cut_frame(&bytes, 0, 12, 6, 1, 2, true).expect("a whole frame");
        assert_eq!(cut, [10, 20, 30, 0xFF, 9, 9, 40, 50, 60, 0xFF, 9, 9]);
    }
}
