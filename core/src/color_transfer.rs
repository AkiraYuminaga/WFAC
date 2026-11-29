//! Section III-B: colour transfer compensation (Eq. 1–6).
//!
//! 1. Reinhard colour transfer in lαβ space: shift/scale every channel of the raw image so
//!    its mean and standard deviation match a well-lit reference image (Eq. 1–4).
//! 2. Detail layer `I_D = I_CT − G ∗ I_CT`.
//! 3. Maximum attenuation map `I_AM` (Eq. 5): local mean of `1 − I_c^τ`, max over channels.
//! 4. `I_CC = I_AM·I_CT + (1 − I_AM)·I + I_D` (Eq. 6).
//!
//! Notes on the paper's formulas (see the spec for details):
//! * Eq. 4 prints the scale as `δS/δR`; the transfer only matches the reference statistics
//!   with `δR/δS`, which is what Reinhard's method uses, so that is implemented.
//! * Eq. 5 sums over an `M × N` region but is indexed per pixel; it is read as a local
//!   window mean (radius [`ColorTransferParams::attenuation_radius`]).

use crate::color::{lab_reinhard_to_rgb, rgb_to_lab_reinhard};
use crate::error::{in_range, Result, WfacError};
use crate::filters::{box_mean, gaussian_blur};
use crate::image::{clamp01, Image};

/// Parameters of the colour correction step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorTransferParams {
    /// τ in Eq. 5, controls the received light intensity (paper default 1.2).
    pub tau: f32,
    /// σ of the Gaussian used for the detail layer `I_D` (not given in the paper).
    pub detail_sigma: f32,
    /// Window radius of the local mean in Eq. 5 (not given in the paper).
    pub attenuation_radius: usize,
}

impl Default for ColorTransferParams {
    fn default() -> Self {
        ColorTransferParams {
            tau: 1.2,
            detail_sigma: 2.0,
            attenuation_radius: 7,
        }
    }
}

impl ColorTransferParams {
    /// Reject NaN / non-positive values.
    pub fn validate(&self) -> Result<()> {
        if in_range(self.tau, 0.01, 10.0)
            && in_range(self.detail_sigma, 0.0, 50.0)
            && self.attenuation_radius <= 256
        {
            Ok(())
        } else {
            Err(WfacError::InvalidParameter)
        }
    }
}

/// Intermediate results of the colour correction.
pub struct ColorCorrection {
    /// `I_CT`: image after Reinhard colour transfer.
    pub transferred: Image,
    /// `I_AM`: maximum attenuation map, one value per pixel in [0, 1].
    pub attenuation: Vec<f32>,
    /// `I_CC`: final colour-corrected image.
    pub corrected: Image,
}

/// Per-channel mean and standard deviation of an image in lαβ space.
fn lab_statistics(lab: &[Vec<f32>; 3]) -> ([f64; 3], [f64; 3]) {
    let mut mean = [0.0f64; 3];
    let mut std = [0.0f64; 3];
    for c in 0..3 {
        let n = lab[c].len() as f64;
        let m = lab[c].iter().map(|&v| f64::from(v)).sum::<f64>() / n;
        let var = lab[c]
            .iter()
            .map(|&v| (f64::from(v) - m).powi(2))
            .sum::<f64>()
            / n;
        mean[c] = m;
        std[c] = var.sqrt();
    }
    (mean, std)
}

fn to_lab_planes(img: &Image) -> [Vec<f32>; 3] {
    let (r, g, b) = (img.plane(0), img.plane(1), img.plane(2));
    let n = img.pixels();
    let mut out = [vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    for i in 0..n {
        let lab = rgb_to_lab_reinhard([r[i], g[i], b[i]]);
        out[0][i] = lab[0];
        out[1][i] = lab[1];
        out[2][i] = lab[2];
    }
    out
}

/// Reinhard colour transfer (Eq. 1–4): match the lαβ mean/std of `src` to `reference`.
///
/// The reference may have a different size; only its statistics are used.
pub fn reinhard_transfer(src: &Image, reference: &Image) -> Result<Image> {
    src.require_rgb()?;
    reference.require_rgb()?;
    let src_lab = to_lab_planes(src);
    let (ms, ss) = lab_statistics(&src_lab);
    let (mr, sr) = lab_statistics(&to_lab_planes(reference));
    let scale: [f64; 3] = std::array::from_fn(|c| if ss[c] > 1e-6 { sr[c] / ss[c] } else { 1.0 });

    let n = src.pixels();
    let mut planes = vec![vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    for i in 0..n {
        let lab: [f32; 3] =
            std::array::from_fn(|c| ((f64::from(src_lab[c][i]) - ms[c]) * scale[c] + mr[c]) as f32);
        let rgb = lab_reinhard_to_rgb(lab);
        for c in 0..3 {
            planes[c][i] = clamp01(rgb[c]);
        }
    }
    Image::from_planes(src.width(), src.height(), &planes)
}

/// Maximum attenuation map (Eq. 5): `max_c mean_window(1 − I_c^τ)`.
pub fn maximum_attenuation_map(src: &Image, tau: f32, radius: usize) -> Vec<f32> {
    let (w, h) = (src.width(), src.height());
    let mut out = vec![0.0f32; w * h];
    for c in 0..src.channels() {
        let att: Vec<f32> = src
            .plane(c)
            .iter()
            .map(|&v| 1.0 - clamp01(v).powf(tau))
            .collect();
        let mean = box_mean(&att, w, h, radius);
        for (o, m) in out.iter_mut().zip(mean) {
            if m > *o {
                *o = m;
            }
        }
    }
    for v in &mut out {
        *v = clamp01(*v);
    }
    out
}

/// Full colour correction (Eq. 1–6).
pub fn color_correct(
    raw: &Image,
    reference: &Image,
    p: &ColorTransferParams,
) -> Result<ColorCorrection> {
    p.validate()?;
    raw.require_rgb()?;
    let (w, h) = (raw.width(), raw.height());
    let transferred = reinhard_transfer(raw, reference)?;
    let attenuation = maximum_attenuation_map(raw, p.tau, p.attenuation_radius);

    let mut corrected = Image::new(w, h, 3)?;
    for c in 0..3 {
        let ct = transferred.plane(c);
        let blurred = gaussian_blur(ct, w, h, p.detail_sigma);
        let orig = raw.plane(c);
        let out = corrected.plane_mut(c);
        for i in 0..w * h {
            let detail = ct[i] - blurred[i];
            let am = attenuation[i];
            out[i] = clamp01(am * ct[i] + (1.0 - am) * orig[i] + detail);
        }
    }
    Ok(ColorCorrection {
        transferred,
        attenuation,
        corrected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_image(w: usize, h: usize, tint: [f32; 3], seed: u32) -> Image {
        let mut s = seed;
        let mut planes = vec![vec![0.0f32; w * h]; 3];
        for i in 0..w * h {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let base = 0.2 + 0.6 * ((s >> 8) as f32 / (1u32 << 24) as f32);
            for (plane, &t) in planes.iter_mut().zip(&tint) {
                plane[i] = (base * t).clamp(0.0, 1.0);
            }
        }
        Image::from_planes(w, h, &planes).unwrap()
    }

    #[test]
    fn transfer_matches_reference_statistics() {
        let src = test_image(24, 16, [0.3, 0.9, 0.8], 1);
        let reference = test_image(20, 20, [0.9, 0.7, 0.5], 2);
        let out = reinhard_transfer(&src, &reference).unwrap();
        let (mo, so) = lab_statistics(&to_lab_planes(&out));
        let (mr, sr) = lab_statistics(&to_lab_planes(&reference));
        for c in 0..3 {
            assert!(
                (mo[c] - mr[c]).abs() < 0.05,
                "mean {c}: {} vs {}",
                mo[c],
                mr[c]
            );
            assert!(
                (so[c] - sr[c]).abs() < 0.05,
                "std {c}: {} vs {}",
                so[c],
                sr[c]
            );
        }
    }

    #[test]
    fn transfer_to_itself_is_near_identity() {
        let src = test_image(16, 12, [0.8, 0.6, 0.7], 3);
        let out = reinhard_transfer(&src, &src).unwrap();
        for (a, b) in out.data().iter().zip(src.data()) {
            assert!((a - b).abs() < 5e-3);
        }
    }

    #[test]
    fn attenuation_map_range() {
        let black = Image::new(8, 8, 3).unwrap();
        assert!(maximum_attenuation_map(&black, 1.2, 2)
            .iter()
            .all(|&v| (v - 1.0).abs() < 1e-6));
        let white = Image::from_planar(8, 8, 3, vec![1.0; 192]).unwrap();
        assert!(maximum_attenuation_map(&white, 1.2, 2)
            .iter()
            .all(|&v| v.abs() < 1e-6));
    }

    #[test]
    fn color_correct_output_in_range_and_rejects_grey() {
        let src = test_image(20, 14, [0.2, 0.9, 0.7], 4);
        let reference = test_image(20, 14, [0.9, 0.8, 0.6], 5);
        let cc = color_correct(&src, &reference, &ColorTransferParams::default()).unwrap();
        assert!(cc
            .corrected
            .data()
            .iter()
            .all(|&v| (0.0..=1.0).contains(&v)));
        let grey = Image::new(4, 4, 1).unwrap();
        assert_eq!(
            color_correct(&grey, &reference, &ColorTransferParams::default()).err(),
            Some(WfacError::ChannelMismatch)
        );
    }

    #[test]
    fn invalid_params_rejected() {
        let p = ColorTransferParams {
            tau: f32::NAN,
            ..Default::default()
        };
        assert_eq!(p.validate(), Err(WfacError::InvalidParameter));
    }
}
