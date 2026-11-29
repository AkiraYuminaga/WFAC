//! Image quality metrics.
//!
//! No-reference metrics used by the paper (computed on the 0–255 scale, averaged over channels):
//! * AG — average gradient: mean of `sqrt((Δx² + Δy²)/2)`.
//! * EI — edge intensity: mean Sobel gradient magnitude.
//! * IE — information entropy of the 256-bin histogram, in bits.
//!
//! Full-reference metrics for the synthetic data (which has a ground truth):
//! * PSNR and SSIM (Gaussian window σ = 1.5, standard constants).
//!
//! PCQI and CCF from the paper need large external models and are not implemented.

use crate::error::{Result, WfacError};
use crate::filters::{gaussian_blur, sobel_magnitude};
use crate::image::{clamp01, Image};

/// All metrics of one image.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metrics {
    /// Average gradient (↑).
    pub ag: f64,
    /// Edge intensity (↑).
    pub ei: f64,
    /// Information entropy in bits (↑).
    pub ie: f64,
}

fn average_gradient(p: &[f32], w: usize, h: usize) -> f64 {
    if w < 2 || h < 2 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    for y in 0..h - 1 {
        for x in 0..w - 1 {
            let i = y * w + x;
            let dx = f64::from(p[i + 1] - p[i]) * 255.0;
            let dy = f64::from(p[i + w] - p[i]) * 255.0;
            sum += ((dx * dx + dy * dy) / 2.0).sqrt();
        }
    }
    sum / ((w - 1) * (h - 1)) as f64
}

fn edge_intensity(p: &[f32], w: usize, h: usize) -> f64 {
    let s = sobel_magnitude(p, w, h);
    s.iter().map(|&v| f64::from(v) * 255.0).sum::<f64>() / s.len() as f64
}

/// Quantise to 0..=255 the same way the C# front end does.
#[inline]
pub fn to_byte(v: f32) -> u8 {
    (clamp01(v) * 255.0).round() as u8
}

fn entropy(p: &[f32]) -> f64 {
    let mut hist = [0u64; 256];
    for &v in p {
        hist[usize::from(to_byte(v))] += 1;
    }
    let n = p.len() as f64;
    hist.iter()
        .filter(|&&c| c > 0)
        .map(|&c| {
            let q = c as f64 / n;
            -q * q.log2()
        })
        .sum()
}

/// AG, EI and IE of an image, averaged over its channels.
pub fn compute(img: &Image) -> Metrics {
    let (w, h, c) = (img.width(), img.height(), img.channels());
    let mut m = Metrics::default();
    for ch in 0..c {
        let p = img.plane(ch);
        m.ag += average_gradient(p, w, h);
        m.ei += edge_intensity(p, w, h);
        m.ie += entropy(p);
    }
    let c = c as f64;
    Metrics {
        ag: m.ag / c,
        ei: m.ei / c,
        ie: m.ie / c,
    }
}

/// PSNR in dB between two images of the same shape (peak 1.0).
pub fn psnr(a: &Image, b: &Image) -> Result<f64> {
    if !a.same_shape(b) {
        return Err(WfacError::LengthMismatch);
    }
    let mse = a
        .data()
        .iter()
        .zip(b.data())
        .map(|(&x, &y)| f64::from(clamp01(x) - clamp01(y)).powi(2))
        .sum::<f64>()
        / a.data().len() as f64;
    // Cap at 100 dB continuously (mse floor 1e-10), so PSNR never drops as images get closer.
    Ok(10.0 * (1.0 / mse.max(1e-10)).log10())
}

/// Mean SSIM over channels (Wang et al. 2004, Gaussian window σ = 1.5).
pub fn ssim(a: &Image, b: &Image) -> Result<f64> {
    if !a.same_shape(b) {
        return Err(WfacError::LengthMismatch);
    }
    let (w, h) = (a.width(), a.height());
    let (c1, c2) = (0.01f32 * 0.01, 0.03f32 * 0.03);
    let mut total = 0.0f64;
    for ch in 0..a.channels() {
        let (x, y) = (a.plane(ch), b.plane(ch));
        let xx: Vec<f32> = x.iter().map(|v| v * v).collect();
        let yy: Vec<f32> = y.iter().map(|v| v * v).collect();
        let xy: Vec<f32> = x.iter().zip(y).map(|(p, q)| p * q).collect();
        let (mx, my) = (gaussian_blur(x, w, h, 1.5), gaussian_blur(y, w, h, 1.5));
        let (sxx, syy, sxy) = (
            gaussian_blur(&xx, w, h, 1.5),
            gaussian_blur(&yy, w, h, 1.5),
            gaussian_blur(&xy, w, h, 1.5),
        );
        let mut sum = 0.0f64;
        for i in 0..w * h {
            let (mx, my) = (mx[i], my[i]);
            let vx = sxx[i] - mx * mx;
            let vy = syy[i] - my * my;
            let cov = sxy[i] - mx * my;
            let s = ((2.0 * mx * my + c1) * (2.0 * cov + c2))
                / ((mx * mx + my * my + c1) * (vx + vy + c2));
            sum += f64::from(s);
        }
        total += sum / (w * h) as f64;
    }
    Ok(total / a.channels() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_image_has_zero_gradient_and_entropy() {
        let img = Image::from_planar(8, 8, 3, vec![0.5; 192]).unwrap();
        let m = compute(&img);
        assert!(m.ag.abs() < 1e-9 && m.ei.abs() < 1e-6 && m.ie.abs() < 1e-12);
    }

    #[test]
    fn two_level_image_has_one_bit_entropy() {
        let data: Vec<f32> = (0..64)
            .map(|i| if i % 2 == 0 { 0.0 } else { 1.0 })
            .collect();
        let img = Image::from_planar(8, 8, 1, data).unwrap();
        assert!((compute(&img).ie - 1.0).abs() < 1e-12);
    }

    #[test]
    fn identical_images() {
        let img = Image::from_planar(
            16,
            16,
            3,
            (0..768).map(|i| (i % 17) as f32 / 16.0).collect(),
        )
        .unwrap();
        assert!((psnr(&img, &img).unwrap() - 100.0).abs() < 1e-9);
        assert!((ssim(&img, &img).unwrap() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn psnr_known_value() {
        let a = Image::from_planar(4, 4, 1, vec![0.5; 16]).unwrap();
        let b = Image::from_planar(4, 4, 1, vec![0.6; 16]).unwrap();
        assert!((psnr(&a, &b).unwrap() - 20.0).abs() < 1e-3);
    }

    #[test]
    fn psnr_is_monotonic_near_identity() {
        // Cross-check finding (agy): PSNR used to jump from ~114 dB down to 100 dB.
        let a = Image::from_planar(4, 4, 1, vec![0.5; 16]).unwrap();
        let mut last = 0.0;
        for d in [1e-2f32, 1e-3, 1e-4, 2e-6, 1e-6, 0.0] {
            let b = Image::from_planar(4, 4, 1, vec![0.5 + d; 16]).unwrap();
            let p = psnr(&a, &b).unwrap();
            assert!(p >= last && p <= 100.0 + 1e-9, "d={d}: {p} after {last}");
            last = p;
        }
    }

    #[test]
    fn shape_mismatch_is_an_error() {
        let a = Image::new(4, 4, 3).unwrap();
        let b = Image::new(4, 5, 3).unwrap();
        assert_eq!(psnr(&a, &b).err(), Some(WfacError::LengthMismatch));
    }
}
