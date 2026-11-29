//! Kani proof harnesses (bounded model checking). Run with `cargo kani` on Linux/macOS
//! or in CI; they are compiled only under `cfg(kani)`.
//!
//! Each harness proves a property for *all* inputs in the stated range, not just samples.

use crate::filters::clip_window;
use crate::image::{image_len, reflect, MAX_SIDE};
use crate::local_contrast::adaptive_gain;
use crate::wavelet::{abs_max_select, padded_size};

/// `image_len` never overflows and agrees with the plain product when it succeeds.
#[kani::proof]
fn image_len_never_overflows() {
    let (w, h, c): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    if let Some(len) = image_len(w, h, c) {
        assert!(w >= 1 && w <= MAX_SIDE && h >= 1 && h <= MAX_SIDE && c >= 1 && c <= 4);
        assert!(len == w * h * c);
        assert!(len <= MAX_SIDE * MAX_SIDE * 4);
    }
}

/// Boundary reflection always yields a valid index.
#[kani::proof]
fn reflect_is_always_in_bounds() {
    let n: usize = kani::any();
    let i: isize = kani::any();
    kani::assume(n >= 1 && n <= MAX_SIDE);
    kani::assume(i > -(1 << 20) && i < (1 << 20));
    assert!(reflect(i, n) < n);
}

/// Clipped windows are non-empty, inside the image and contain their centre.
#[kani::proof]
fn clip_window_is_well_formed() {
    let (c, r, n): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    kani::assume(n >= 1 && n <= MAX_SIDE && c < n);
    let (lo, hi) = clip_window(c, r, n);
    assert!(lo <= c && c < hi && hi <= n);
}

/// Wavelet padding gives a multiple of 2^levels that is at least the input size.
#[kani::proof]
fn padded_size_is_a_valid_multiple() {
    let (n, levels): (usize, usize) = (kani::any(), kani::any());
    kani::assume(n >= 1 && n <= MAX_SIDE && levels >= 1 && levels <= 8);
    let p = padded_size(n, levels);
    assert!(p >= n && p % (1 << levels) == 0 && p < n + (1 << levels));
}

/// Fusion rule (Eq. 21–22) returns one of its inputs, and the one with the larger magnitude.
#[kani::proof]
fn abs_max_select_picks_larger_magnitude() {
    let (a, b): (f32, f32) = (kani::any(), kani::any());
    kani::assume(a.is_finite() && b.is_finite());
    let s = abs_max_select(a, b);
    assert!(s == a || s == b);
    // The selected value has the larger magnitude of the two (not just one of them).
    assert!(s.abs() >= a.abs() && s.abs() >= b.abs());
}

/// The local-contrast gain is finite and never exceeds max(limit, fallback), for every
/// limit/fallback pair the parameter validator accepts.
#[kani::proof]
fn adaptive_gain_is_bounded() {
    let (sg, sl): (f32, f32) = (kani::any(), kani::any());
    let (limit, fallback): (f32, f32) = (kani::any(), kani::any());
    kani::assume(sg.is_finite() && sl.is_finite() && sg >= 0.0 && sl >= 0.0);
    // Same ranges as LocalContrastParams::validate.
    kani::assume(limit >= 0.01 && limit <= 100.0 && fallback >= 0.01 && fallback <= 100.0);
    let g = adaptive_gain(sg, sl, limit, fallback);
    assert!(g.is_finite());
    assert!(g >= 0.0 && g <= limit.max(fallback));
}
