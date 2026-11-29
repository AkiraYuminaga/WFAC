//! Colour-space conversions.
//!
//! * Reinhard's lαβ space (RGB → LMS → log10 → lαβ), used by the colour transfer (Eq. 1–4).
//!   In the paper's notation `b` is the diagonal scaling `diag(1/√3, 1/√6, 1/√2)` and
//!   `c` is the decorrelating matrix `[[1,1,1],[1,1,-2],[1,-1,0]]`.
//! * CIELab (sRGB, D65), used by the local contrast step, which works on L only.

/// RGB → LMS (Reinhard et al., 2001).
pub const RGB_TO_LMS: [[f32; 3]; 3] = [
    [0.3811, 0.5783, 0.0402],
    [0.1967, 0.7244, 0.0782],
    [0.0241, 0.1288, 0.8444],
];

/// LMS → RGB: exact inverse of [`RGB_TO_LMS`].
///
/// Reinhard's paper prints a 4-digit inverse whose round trip drifts by up to 0.004
/// (about one grey level); this matrix is the numerically exact inverse.
pub const LMS_TO_RGB: [[f32; 3]; 3] = [
    [4.468_67, -3.588_676, 0.119_604_4],
    [-1.219_716_6, 2.383_088, -0.162_630_1],
    [0.058_508_5, -0.261_078_4, 1.205_666],
];

/// Smallest LMS value fed to log10, roughly half a grey level of an 8-bit image.
pub const LMS_FLOOR: f32 = 1.0 / 512.0;

#[inline]
fn mul3(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// RGB in [0, 1] → Reinhard lαβ.
pub fn rgb_to_lab_reinhard(rgb: [f32; 3]) -> [f32; 3] {
    let lms = mul3(&RGB_TO_LMS, rgb);
    let l = lms[0].max(LMS_FLOOR).log10();
    let m = lms[1].max(LMS_FLOOR).log10();
    let s = lms[2].max(LMS_FLOOR).log10();
    let (r3, r6, r2) = (3f32.sqrt(), 6f32.sqrt(), 2f32.sqrt());
    [(l + m + s) / r3, (l + m - 2.0 * s) / r6, (l - m) / r2]
}

/// Reinhard lαβ → RGB (not clamped).
pub fn lab_reinhard_to_rgb(lab: [f32; 3]) -> [f32; 3] {
    let (r3, r6, r2) = (3f32.sqrt(), 6f32.sqrt(), 2f32.sqrt());
    let (l, a, b) = (lab[0] / r3, lab[1] / r6, lab[2] / r2);
    let log_lms = [l + a + b, l + a - b, l - 2.0 * a];
    let lms = [
        10f32.powf(log_lms[0]),
        10f32.powf(log_lms[1]),
        10f32.powf(log_lms[2]),
    ];
    mul3(&LMS_TO_RGB, lms)
}

#[inline]
fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
fn linear_to_srgb(v: f32) -> f32 {
    if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

const XN: f32 = 0.950_47;
const ZN: f32 = 1.088_83;
const DELTA: f32 = 6.0 / 29.0;

#[inline]
fn lab_f(t: f32) -> f32 {
    if t > DELTA * DELTA * DELTA {
        t.cbrt()
    } else {
        t / (3.0 * DELTA * DELTA) + 4.0 / 29.0
    }
}

#[inline]
fn lab_f_inv(t: f32) -> f32 {
    if t > DELTA {
        t * t * t
    } else {
        3.0 * DELTA * DELTA * (t - 4.0 / 29.0)
    }
}

/// sRGB in [0, 1] → CIELab (L in [0, 100]).
pub fn srgb_to_cielab(rgb: [f32; 3]) -> [f32; 3] {
    let r = srgb_to_linear(rgb[0].clamp(0.0, 1.0));
    let g = srgb_to_linear(rgb[1].clamp(0.0, 1.0));
    let b = srgb_to_linear(rgb[2].clamp(0.0, 1.0));
    let x = 0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b;
    let z = 0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b;
    let (fx, fy, fz) = (lab_f(x / XN), lab_f(y), lab_f(z / ZN));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// CIELab → sRGB (clamped to [0, 1]).
pub fn cielab_to_srgb(lab: [f32; 3]) -> [f32; 3] {
    let fy = (lab[0] + 16.0) / 116.0;
    let fx = fy + lab[1] / 500.0;
    let fz = fy - lab[2] / 200.0;
    let (x, y, z) = (XN * lab_f_inv(fx), lab_f_inv(fy), ZN * lab_f_inv(fz));
    let r = 3.240_454_2 * x - 1.537_138_5 * y - 0.498_531_4 * z;
    let g = -0.969_266 * x + 1.876_010_8 * y + 0.041_556 * z;
    let b = 0.055_643_4 * x - 0.204_025_9 * y + 1.057_225_2 * z;
    [
        linear_to_srgb(r.clamp(0.0, 1.0)),
        linear_to_srgb(g.clamp(0.0, 1.0)),
        linear_to_srgb(b.clamp(0.0, 1.0)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f32; 3], b: [f32; 3], tol: f32) -> bool {
        a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < tol)
    }

    #[test]
    fn lms_matrices_are_inverse() {
        for v in [[0.2, 0.5, 0.8], [1.0, 0.0, 0.3], [0.6, 0.6, 0.6]] {
            let back = mul3(&LMS_TO_RGB, mul3(&RGB_TO_LMS, v));
            assert!(close(back, v, 2e-3), "{back:?} vs {v:?}");
        }
    }

    #[test]
    fn reinhard_round_trip() {
        for v in [[0.2, 0.5, 0.8], [0.9, 0.1, 0.3], [0.5, 0.5, 0.5]] {
            let back = lab_reinhard_to_rgb(rgb_to_lab_reinhard(v));
            assert!(close(back, v, 3e-3), "{back:?} vs {v:?}");
        }
    }

    #[test]
    fn cielab_round_trip_and_reference_values() {
        let white = srgb_to_cielab([1.0, 1.0, 1.0]);
        assert!((white[0] - 100.0).abs() < 0.05 && white[1].abs() < 0.05 && white[2].abs() < 0.05);
        let black = srgb_to_cielab([0.0, 0.0, 0.0]);
        assert!(black[0].abs() < 1e-3);
        for v in [[0.2, 0.5, 0.8], [0.9, 0.1, 0.3], [0.04, 0.6, 0.2]] {
            let back = cielab_to_srgb(srgb_to_cielab(v));
            assert!(close(back, v, 1e-3), "{back:?} vs {v:?}");
        }
    }
}
