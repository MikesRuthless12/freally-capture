//! Numbers from the window, kept finite.
//!
//! `f32::clamp` passes NaN straight through, so a NaN from the webview (or a
//! hand-edited file) became a scroll speed, a keyer's opacity or a stroke's
//! fade time, and stayed: the teleprompter scrolled nowhere, a stroke never
//! faded (Gemini's review, B-40).

/// `value` clamped into `lo..=hi`, or `fallback` when it is not finite.
pub(crate) fn clamp_finite(value: f32, lo: f32, hi: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(lo, hi)
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finite_value_is_clamped_and_any_other_falls_back() {
        assert_eq!(clamp_finite(5.0, 0.0, 1.0, 0.5), 1.0);
        assert_eq!(clamp_finite(0.25, 0.0, 1.0, 0.5), 0.25);
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(clamp_finite(bad, 0.0, 1.0, 0.5), 0.5);
        }
    }
}
