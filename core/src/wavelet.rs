//! Section III-D: wavelet decomposition fusion (Eq. 15–23).
//!
//! The filters of Eq. 15–16 are the (scaled) Haar pair: low-pass `F_H = [0.5, 0.5]`,
//! high-pass `F_G = [0.5, −0.5]`. Filtering rows then columns (Eq. 17–20) gives one
//! approximation band and three detail bands per level. Every band of the two inputs is
//! fused with the absolute-maximum rule (Eq. 21–22) and the result is reconstructed with
//! the inverse filters (Eq. 23): `x[2n] = L + H`, `x[2n+1] = L − H`, which is exact.
//!
//! The paper applies Eq. 21–22 to all bands, including the approximation; that is the
//! default ([`LowFrequencyRule::AbsMax`]). Averaging the approximation is offered as an option.

/// How the coarsest approximation band is fused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LowFrequencyRule {
    /// Absolute-maximum selection, as written in the paper (Eq. 21–22 for all bands).
    AbsMax,
    /// Average of the two approximations.
    Average,
}

/// One level of a 2-D Haar decomposition of a plane with even width and height.
#[derive(Clone, Debug, PartialEq)]
pub struct Subbands {
    /// Width of each band (half the input width).
    pub w: usize,
    /// Height of each band.
    pub h: usize,
    /// Approximation (low-low).
    pub ll: Vec<f32>,
    /// Horizontal detail (low-pass rows, high-pass columns).
    pub lh: Vec<f32>,
    /// Vertical detail (high-pass rows, low-pass columns).
    pub hl: Vec<f32>,
    /// Diagonal detail.
    pub hh: Vec<f32>,
}

/// Absolute-maximum selection (Eq. 21–22): take `a` where `|a| > |b|`, otherwise `b`.
#[inline]
pub fn abs_max_select(a: f32, b: f32) -> f32 {
    if a.abs() > b.abs() {
        a
    } else {
        b
    }
}

/// Forward 2-D Haar transform. `w` and `h` must be even.
pub fn haar_forward(src: &[f32], w: usize, h: usize) -> Subbands {
    debug_assert!(w % 2 == 0 && h % 2 == 0 && src.len() == w * h);
    let (hw, hh) = (w / 2, h / 2);
    // Rows: low and high halves.
    let mut lo = vec![0.0f32; hw * h];
    let mut hi = vec![0.0f32; hw * h];
    for y in 0..h {
        for x in 0..hw {
            let a = src[y * w + 2 * x];
            let b = src[y * w + 2 * x + 1];
            lo[y * hw + x] = 0.5 * (a + b);
            hi[y * hw + x] = 0.5 * (a - b);
        }
    }
    // Columns.
    let mut out = Subbands {
        w: hw,
        h: hh,
        ll: vec![0.0; hw * hh],
        lh: vec![0.0; hw * hh],
        hl: vec![0.0; hw * hh],
        hh: vec![0.0; hw * hh],
    };
    for y in 0..hh {
        for x in 0..hw {
            let (l0, l1) = (lo[2 * y * hw + x], lo[(2 * y + 1) * hw + x]);
            let (h0, h1) = (hi[2 * y * hw + x], hi[(2 * y + 1) * hw + x]);
            let i = y * hw + x;
            out.ll[i] = 0.5 * (l0 + l1);
            out.lh[i] = 0.5 * (l0 - l1);
            out.hl[i] = 0.5 * (h0 + h1);
            out.hh[i] = 0.5 * (h0 - h1);
        }
    }
    out
}

/// Inverse 2-D Haar transform; returns a `2w × 2h` plane.
pub fn haar_inverse(sb: &Subbands) -> Vec<f32> {
    let (hw, hh) = (sb.w, sb.h);
    let (w, h) = (2 * hw, 2 * hh);
    let mut lo = vec![0.0f32; hw * h];
    let mut hi = vec![0.0f32; hw * h];
    for y in 0..hh {
        for x in 0..hw {
            let i = y * hw + x;
            lo[2 * y * hw + x] = sb.ll[i] + sb.lh[i];
            lo[(2 * y + 1) * hw + x] = sb.ll[i] - sb.lh[i];
            hi[2 * y * hw + x] = sb.hl[i] + sb.hh[i];
            hi[(2 * y + 1) * hw + x] = sb.hl[i] - sb.hh[i];
        }
    }
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..hw {
            let (l, d) = (lo[y * hw + x], hi[y * hw + x]);
            out[y * w + 2 * x] = l + d;
            out[y * w + 2 * x + 1] = l - d;
        }
    }
    out
}

/// Smallest size ≥ `n` that is a multiple of `2^levels`.
pub fn padded_size(n: usize, levels: usize) -> usize {
    let m = 1usize << levels.min(12);
    n.div_ceil(m) * m
}

/// Pad a plane to `pw × ph` by mirroring (edge pixel repeated).
fn pad(src: &[f32], w: usize, h: usize, pw: usize, ph: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; pw * ph];
    for y in 0..ph {
        let sy = crate::image::reflect(y as isize, h);
        for x in 0..pw {
            let sx = crate::image::reflect(x as isize, w);
            out[y * pw + x] = src[sy * w + sx];
        }
    }
    out
}

fn crop(src: &[f32], pw: usize, w: usize, h: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        out.extend_from_slice(&src[y * pw..y * pw + w]);
    }
    out
}

fn fuse_bands(a: &[f32], b: &[f32]) -> Vec<f32> {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| abs_max_select(x, y))
        .collect()
}

/// Fuse two planes of the same size with an `levels`-level Haar decomposition.
///
/// Planes are padded to a multiple of `2^levels` and cropped back afterwards.
pub fn fuse_planes(
    a: &[f32],
    b: &[f32],
    w: usize,
    h: usize,
    levels: usize,
    rule: LowFrequencyRule,
) -> Vec<f32> {
    debug_assert_eq!(a.len(), w * h);
    debug_assert_eq!(b.len(), w * h);
    let levels = levels.clamp(1, 8);
    let (pw, ph) = (padded_size(w, levels), padded_size(h, levels));
    let mut ca = pad(a, w, h, pw, ph);
    let mut cb = pad(b, w, h, pw, ph);

    // Decompose both inputs, fusing the detail bands level by level.
    let mut fused_details: Vec<Subbands> = Vec::with_capacity(levels);
    let (mut cw, mut ch) = (pw, ph);
    for _ in 0..levels {
        let sa = haar_forward(&ca, cw, ch);
        let sb = haar_forward(&cb, cw, ch);
        fused_details.push(Subbands {
            w: sa.w,
            h: sa.h,
            ll: Vec::new(),
            lh: fuse_bands(&sa.lh, &sb.lh),
            hl: fuse_bands(&sa.hl, &sb.hl),
            hh: fuse_bands(&sa.hh, &sb.hh),
        });
        ca = sa.ll;
        cb = sb.ll;
        cw /= 2;
        ch /= 2;
    }

    // Fuse the coarsest approximation.
    let mut approx: Vec<f32> = match rule {
        LowFrequencyRule::AbsMax => fuse_bands(&ca, &cb),
        LowFrequencyRule::Average => ca.iter().zip(&cb).map(|(&x, &y)| 0.5 * (x + y)).collect(),
    };

    // Inverse pyramid (Eq. 23), coarsest level first.
    while let Some(mut level) = fused_details.pop() {
        level.ll = approx;
        approx = haar_inverse(&level);
    }
    crop(&approx, pw, w, h)
}

/// Mosaic of an `levels`-level decomposition for display: approximation in the top-left
/// corner, detail bands mapped to `0.5 + gain·d`. Output has the input size.
pub fn subband_mosaic(src: &[f32], w: usize, h: usize, levels: usize) -> Vec<f32> {
    let levels = levels.clamp(1, 8);
    let (pw, ph) = (padded_size(w, levels), padded_size(h, levels));
    let mut mosaic = vec![0.0f32; pw * ph];
    let mut cur = pad(src, w, h, pw, ph);
    let (mut cw, mut ch) = (pw, ph);
    const GAIN: f32 = 4.0;
    for level in 0..levels {
        let sb = haar_forward(&cur, cw, ch);
        let (hw, hh) = (sb.w, sb.h);
        for y in 0..hh {
            for x in 0..hw {
                let i = y * hw + x;
                mosaic[y * pw + hw + x] = (0.5 + GAIN * sb.hl[i]).clamp(0.0, 1.0);
                mosaic[(hh + y) * pw + x] = (0.5 + GAIN * sb.lh[i]).clamp(0.0, 1.0);
                mosaic[(hh + y) * pw + hw + x] = (0.5 + GAIN * sb.hh[i]).clamp(0.0, 1.0);
                if level + 1 == levels {
                    mosaic[y * pw + x] = sb.ll[i].clamp(0.0, 1.0);
                }
            }
        }
        cur = sb.ll;
        cw = hw;
        ch = hh;
    }
    // Resample the padded mosaic to w × h (nearest neighbour) instead of cropping it:
    // cropping would cut off the finest detail bands, which sit at the right/bottom edge.
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        let sy = y * ph / h;
        for x in 0..w {
            out[y * w + x] = mosaic[sy * pw + x * pw / w];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plane(w: usize, h: usize, seed: u32) -> Vec<f32> {
        let mut s = seed;
        (0..w * h)
            .map(|_| {
                s = s.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (s >> 16) as f32 / 65_536.0
            })
            .collect()
    }

    #[test]
    fn haar_round_trip_is_exact() {
        let (w, h) = (16, 10);
        let src = plane(w, h, 7);
        let back = haar_inverse(&haar_forward(&src, w, h));
        for (a, b) in back.iter().zip(&src) {
            assert!((a - b).abs() < 1e-6);
        }
    }

    #[test]
    fn haar_of_constant_has_no_detail() {
        let sb = haar_forward(&[0.3f32; 8 * 6], 8, 6);
        assert!(sb.ll.iter().all(|&v| (v - 0.3).abs() < 1e-7));
        assert!(sb
            .lh
            .iter()
            .chain(&sb.hl)
            .chain(&sb.hh)
            .all(|&v| v.abs() < 1e-7));
    }

    #[test]
    fn fusing_an_image_with_itself_is_identity() {
        for (w, h, levels) in [(17, 13, 1), (32, 24, 3), (9, 30, 2)] {
            let src = plane(w, h, 11);
            for rule in [LowFrequencyRule::AbsMax, LowFrequencyRule::Average] {
                let out = fuse_planes(&src, &src, w, h, levels, rule);
                assert_eq!(out.len(), w * h);
                for (a, b) in out.iter().zip(&src) {
                    assert!((a - b).abs() < 1e-5, "{w}x{h} L{levels}");
                }
            }
        }
    }

    #[test]
    fn abs_max_select_rule() {
        assert_eq!(abs_max_select(-0.5, 0.3), -0.5);
        assert_eq!(abs_max_select(0.2, -0.3), -0.3);
        assert_eq!(abs_max_select(0.3, -0.3), -0.3); // tie -> b (strict '>')
    }

    #[test]
    fn fusion_keeps_stronger_detail() {
        // a: flat, b: a step between x = 6 and x = 7 (inside one Haar pair).
        // Plain averaging would halve the step to 0.3; detail selection keeps the full 0.6.
        let (w, h) = (16, 8);
        let a = vec![0.5f32; w * h];
        let b: Vec<f32> = (0..w * h)
            .map(|i| if i % w < 7 { 0.2 } else { 0.8 })
            .collect();
        let out = fuse_planes(&a, &b, w, h, 1, LowFrequencyRule::Average);
        let row = 3 * w;
        assert!(out[row + 7] - out[row + 6] > 0.55);
    }

    #[test]
    fn mosaic_keeps_finest_bands_when_padded() {
        // Cross-check finding (agy): 8×8 with 4 levels pads to 16×16; cropping used to drop
        // every finest-level band. A checkerboard has detail only at the finest level.
        let (w, h) = (8, 8);
        let src: Vec<f32> = (0..w * h).map(|i| ((i % w + i / w) % 2) as f32).collect();
        let m = subband_mosaic(&src, w, h, 4);
        let strongest = m.iter().map(|v| (v - 0.5).abs()).fold(0.0f32, f32::max);
        assert!(
            strongest > 0.4,
            "finest detail missing (max |m-0.5| = {strongest})"
        );
    }

    #[test]
    fn padded_size_is_multiple() {
        assert_eq!(padded_size(17, 2), 20);
        assert_eq!(padded_size(16, 2), 16);
        assert_eq!(padded_size(1, 3), 8);
    }
}
