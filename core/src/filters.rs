//! Basic single-plane filters: Gaussian blur, integral images, gradients.
//!
//! All functions take a plane as `&[f32]` plus its width and height and use the
//! symmetric boundary from [`crate::image::reflect`].

use crate::image::reflect;

/// Normalised 1-D Gaussian kernel with radius `ceil(3σ)`.
pub fn gaussian_kernel(sigma: f32) -> Vec<f32> {
    if sigma.is_nan() || sigma <= 0.0 || !sigma.is_finite() {
        return vec![1.0];
    }
    let radius = (3.0 * sigma).ceil().max(1.0) as usize;
    let s2 = 2.0 * sigma * sigma;
    let mut k: Vec<f32> = (0..=2 * radius)
        .map(|i| {
            let d = i as f32 - radius as f32;
            (-d * d / s2).exp()
        })
        .collect();
    let sum: f32 = k.iter().sum();
    for v in &mut k {
        *v /= sum;
    }
    k
}

/// Separable convolution with a symmetric odd-length kernel.
pub fn separable_conv(src: &[f32], w: usize, h: usize, kernel: &[f32]) -> Vec<f32> {
    debug_assert_eq!(src.len(), w * h);
    let r = (kernel.len() / 2) as isize;
    let mut tmp = vec![0.0f32; w * h];
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        for x in 0..w {
            let mut acc = 0.0f32;
            for (k, &kv) in kernel.iter().enumerate() {
                let xx = reflect(x as isize + k as isize - r, w);
                acc += kv * row[xx];
            }
            tmp[y * w + x] = acc;
        }
    }
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0f32;
            for (k, &kv) in kernel.iter().enumerate() {
                let yy = reflect(y as isize + k as isize - r, h);
                acc += kv * tmp[yy * w + x];
            }
            out[y * w + x] = acc;
        }
    }
    out
}

/// Gaussian blur of one plane.
pub fn gaussian_blur(src: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    separable_conv(src, w, h, &gaussian_kernel(sigma))
}

/// Clip the window `[c - r, c + r]` to `0..n`, returning a half-open range `(lo, hi)`.
///
/// Always satisfies `lo < hi <= n` when `c < n` (checked by a Kani harness).
pub fn clip_window(c: usize, r: usize, n: usize) -> (usize, usize) {
    let lo = c.saturating_sub(r);
    let hi = c.saturating_add(r).saturating_add(1).min(n);
    (lo, hi)
}

/// Summed-area table with one row/column of zero padding, accumulated in f64.
///
/// `sum[(y)(w+1) + x]` is the sum of all pixels above and left of (x, y), exclusive.
pub struct IntegralImage {
    w: usize,
    sum: Vec<f64>,
}

impl IntegralImage {
    /// Build from a plane, optionally squaring every value first (for variances).
    pub fn new(src: &[f32], w: usize, h: usize, squared: bool) -> Self {
        debug_assert_eq!(src.len(), w * h);
        let stride = w + 1;
        let mut sum = vec![0.0f64; stride * (h + 1)];
        for y in 0..h {
            let mut row = 0.0f64;
            for x in 0..w {
                let v = f64::from(src[y * w + x]);
                row += if squared { v * v } else { v };
                sum[(y + 1) * stride + x + 1] = sum[y * stride + x + 1] + row;
            }
        }
        IntegralImage { w, sum }
    }

    /// Sum over the half-open rectangle `[x0, x1) × [y0, y1)` (Eq. 12 numerator).
    pub fn rect_sum(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> f64 {
        let s = self.w + 1;
        self.sum[y1 * s + x1] - self.sum[y0 * s + x1] - self.sum[y1 * s + x0]
            + self.sum[y0 * s + x0]
    }
}

/// Local mean and variance over a `(2r+1)²` window (clipped at the border), via
/// integral images of `I` and `I²` (Eq. 11–13, with Eq. 13 corrected to use `ΣI²`).
pub fn local_mean_variance(src: &[f32], w: usize, h: usize, r: usize) -> (Vec<f32>, Vec<f32>) {
    let s1 = IntegralImage::new(src, w, h, false);
    let s2 = IntegralImage::new(src, w, h, true);
    let mut mean = vec![0.0f32; w * h];
    let mut var = vec![0.0f32; w * h];
    for y in 0..h {
        let (y0, y1) = clip_window(y, r, h);
        for x in 0..w {
            let (x0, x1) = clip_window(x, r, w);
            let area = ((x1 - x0) * (y1 - y0)) as f64;
            let m = s1.rect_sum(x0, y0, x1, y1) / area;
            let m2 = s2.rect_sum(x0, y0, x1, y1) / area;
            mean[y * w + x] = m as f32;
            var[y * w + x] = (m2 - m * m).max(0.0) as f32;
        }
    }
    (mean, var)
}

/// Box mean only (used by the attenuation map).
pub fn box_mean(src: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let s1 = IntegralImage::new(src, w, h, false);
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        let (y0, y1) = clip_window(y, r, h);
        for x in 0..w {
            let (x0, x1) = clip_window(x, r, w);
            let area = ((x1 - x0) * (y1 - y0)) as f64;
            out[y * w + x] = (s1.rect_sum(x0, y0, x1, y1) / area) as f32;
        }
    }
    out
}

/// Forward differences `∇h T(x) = T(x+1) − T(x)` and `∇v`; zero on the last column/row.
pub fn forward_gradients(src: &[f32], w: usize, h: usize) -> (Vec<f32>, Vec<f32>) {
    let mut gx = vec![0.0f32; w * h];
    let mut gy = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if x + 1 < w {
                gx[i] = src[i + 1] - src[i];
            }
            if y + 1 < h {
                gy[i] = src[i + w] - src[i];
            }
        }
    }
    (gx, gy)
}

/// Sobel gradient magnitude.
pub fn sobel_magnitude(src: &[f32], w: usize, h: usize) -> Vec<f32> {
    let at = |x: isize, y: isize| src[reflect(y, h) * w + reflect(x, w)];
    let mut out = vec![0.0f32; w * h];
    for y in 0..h as isize {
        for x in 0..w as isize {
            let gx = (at(x + 1, y - 1) + 2.0 * at(x + 1, y) + at(x + 1, y + 1))
                - (at(x - 1, y - 1) + 2.0 * at(x - 1, y) + at(x - 1, y + 1));
            let gy = (at(x - 1, y + 1) + 2.0 * at(x, y + 1) + at(x + 1, y + 1))
                - (at(x - 1, y - 1) + 2.0 * at(x, y - 1) + at(x + 1, y - 1));
            out[y as usize * w + x as usize] = (gx * gx + gy * gy).sqrt();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp(w: usize, h: usize) -> Vec<f32> {
        (0..w * h)
            .map(|i| ((i * 37) % 101) as f32 / 100.0)
            .collect()
    }

    #[test]
    fn gaussian_kernel_is_normalised_and_symmetric() {
        let k = gaussian_kernel(1.5);
        let sum: f32 = k.iter().sum();
        assert!((sum - 1.0).abs() < 1e-5);
        for i in 0..k.len() / 2 {
            assert!((k[i] - k[k.len() - 1 - i]).abs() < 1e-7);
        }
        assert_eq!(gaussian_kernel(0.0), vec![1.0]);
        assert_eq!(gaussian_kernel(f32::NAN), vec![1.0]);
    }

    #[test]
    fn blur_preserves_constant_image() {
        let src = vec![0.4f32; 9 * 7];
        for v in gaussian_blur(&src, 9, 7, 2.0) {
            assert!((v - 0.4).abs() < 1e-5);
        }
    }

    #[test]
    fn integral_mean_variance_matches_brute_force() {
        let (w, h, r) = (11, 8, 2);
        let src = ramp(w, h);
        let (mean, var) = local_mean_variance(&src, w, h, r);
        for y in 0..h {
            for x in 0..w {
                let (x0, x1) = clip_window(x, r, w);
                let (y0, y1) = clip_window(y, r, h);
                let vals: Vec<f64> = (y0..y1)
                    .flat_map(|yy| (x0..x1).map(move |xx| (yy, xx)))
                    .map(|(yy, xx)| f64::from(src[yy * w + xx]))
                    .collect();
                let m = vals.iter().sum::<f64>() / vals.len() as f64;
                let v = vals.iter().map(|a| (a - m) * (a - m)).sum::<f64>() / vals.len() as f64;
                assert!((f64::from(mean[y * w + x]) - m).abs() < 1e-5);
                assert!((f64::from(var[y * w + x]) - v).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn clip_window_is_well_formed() {
        assert_eq!(clip_window(0, 3, 10), (0, 4));
        assert_eq!(clip_window(9, 3, 10), (6, 10));
        assert_eq!(clip_window(5, 0, 10), (5, 6));
        assert_eq!(clip_window(2, usize::MAX, 10), (0, 10));
    }

    #[test]
    fn sobel_is_zero_on_flat_image() {
        let src = vec![0.7f32; 6 * 5];
        assert!(sobel_magnitude(&src, 6, 5).iter().all(|&v| v.abs() < 1e-6));
    }
}
