//! Section III-C-2: local contrast enhancement (Eq. 11–14).
//!
//! Works on the CIELab lightness L only (a, b are kept), so colours are not shifted.
//! Local mean `μ_B` and variance come from integral images of L and L² (Eq. 11–13), then
//!
//! `I_local = μ_B + α (L − μ_B)` (Eq. 14), with `α = σ_G / σ_B`
//!
//! where σ_G is the standard deviation of the whole L channel and σ_B the local one.
//! The paper replaces α by 2.2 whenever it exceeds 2.5; that rule is kept as published.
//!
//! Correction: Eq. 13 squares the integral-image values (`(ΣI)²`); a variance needs the
//! integral image of the squared values (`ΣI²`), which is what is implemented.

use crate::color::{cielab_to_srgb, srgb_to_cielab};
use crate::error::{in_range, Result, WfacError};
use crate::filters::local_mean_variance;
use crate::image::Image;

/// Parameters of the local contrast step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalContrastParams {
    /// Window radius r of the local block (block size `2r + 1`, not given in the paper).
    pub radius: usize,
    /// Threshold above which α is replaced (paper: 2.5).
    pub alpha_limit: f32,
    /// Replacement value for α (paper: 2.2).
    pub alpha_fallback: f32,
}

impl Default for LocalContrastParams {
    fn default() -> Self {
        LocalContrastParams {
            radius: 12,
            alpha_limit: 2.5,
            alpha_fallback: 2.2,
        }
    }
}

impl LocalContrastParams {
    /// Reject NaN / non-positive values.
    pub fn validate(&self) -> Result<()> {
        if (1..=256).contains(&self.radius)
            && in_range(self.alpha_limit, 0.01, 100.0)
            && in_range(self.alpha_fallback, 0.01, 100.0)
        {
            Ok(())
        } else {
            Err(WfacError::InvalidParameter)
        }
    }
}

/// Intermediate results of the local contrast step.
pub struct LocalContrast {
    /// α per pixel after the fallback rule.
    pub gain: Vec<f32>,
    /// `I_local` in RGB.
    pub enhanced: Image,
}

/// The paper's gain rule: `α = σ_G/σ_B`, replaced by `fallback` when it exceeds `limit`.
pub fn adaptive_gain(sigma_global: f32, sigma_local: f32, limit: f32, fallback: f32) -> f32 {
    let alpha = if sigma_local > 1e-6 {
        sigma_global / sigma_local
    } else {
        f32::INFINITY
    };
    if alpha > limit || !alpha.is_finite() {
        fallback
    } else {
        alpha
    }
}

/// Full local contrast enhancement (Eq. 11–14).
pub fn local_contrast(cc: &Image, p: &LocalContrastParams) -> Result<LocalContrast> {
    p.validate()?;
    cc.require_rgb()?;
    let (w, h) = (cc.width(), cc.height());
    let n = w * h;
    let (r, g, b) = (cc.plane(0), cc.plane(1), cc.plane(2));
    let mut lab = [vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    for i in 0..n {
        let v = srgb_to_cielab([r[i], g[i], b[i]]);
        lab[0][i] = v[0];
        lab[1][i] = v[1];
        lab[2][i] = v[2];
    }

    let l = &lab[0];
    let mean_all = l.iter().map(|&v| f64::from(v)).sum::<f64>() / n as f64;
    let var_all = l
        .iter()
        .map(|&v| (f64::from(v) - mean_all).powi(2))
        .sum::<f64>()
        / n as f64;
    let sigma_global = var_all.sqrt() as f32;

    let (mean, var) = local_mean_variance(l, w, h, p.radius);
    let mut gain = vec![0.0f32; n];
    let mut planes = vec![vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    for i in 0..n {
        let alpha = adaptive_gain(sigma_global, var[i].sqrt(), p.alpha_limit, p.alpha_fallback);
        gain[i] = alpha;
        let new_l = (mean[i] + alpha * (l[i] - mean[i])).clamp(0.0, 100.0);
        let rgb = cielab_to_srgb([new_l, lab[1][i], lab[2][i]]);
        for c in 0..3 {
            planes[c][i] = rgb[c];
        }
    }
    Ok(LocalContrast {
        gain,
        enhanced: Image::from_planes(w, h, &planes)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gain_rule_follows_paper() {
        assert_eq!(adaptive_gain(10.0, 5.0, 2.5, 2.2), 2.0);
        assert_eq!(adaptive_gain(10.0, 3.0, 2.5, 2.2), 2.2); // 3.33 > 2.5
        assert_eq!(adaptive_gain(10.0, 0.0, 2.5, 2.2), 2.2);
        assert_eq!(adaptive_gain(1.0, 4.0, 2.5, 2.2), 0.25);
    }

    #[test]
    fn constant_image_is_unchanged() {
        let cc = Image::from_planar(
            10,
            8,
            3,
            [vec![0.3f32; 80], vec![0.5; 80], vec![0.7; 80]].concat(),
        )
        .unwrap();
        let out = local_contrast(&cc, &LocalContrastParams::default()).unwrap();
        for (a, b) in out.enhanced.data().iter().zip(cc.data()) {
            assert!((a - b).abs() < 2e-3);
        }
    }

    #[test]
    fn local_texture_is_amplified() {
        // Dark left half, bright right half (large global σ) with faint texture (small local σ):
        // α = σ_G/σ_B exceeds the limit, so the texture is amplified by the fallback gain.
        let (w, h) = (64, 32);
        let base: Vec<f32> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let level = if x < w / 2 { 0.3 } else { 0.7 };
                level
                    + if (x / 2 + y / 2) % 2 == 0 {
                        0.02
                    } else {
                        -0.02
                    }
            })
            .collect();
        let cc = Image::from_planes(w, h, &[base.clone(), base.clone(), base.clone()]).unwrap();
        let out = local_contrast(
            &cc,
            &LocalContrastParams {
                radius: 4,
                ..Default::default()
            },
        )
        .unwrap();
        // Texture amplitude in the interior of the left half, before and after.
        let spread = |v: &[f32]| {
            let region: Vec<f32> = (8..24)
                .flat_map(|y| (6..20).map(move |x| v[y * w + x]))
                .collect();
            let max = region.iter().cloned().fold(f32::MIN, f32::max);
            let min = region.iter().cloned().fold(f32::MAX, f32::min);
            max - min
        };
        assert!(spread(out.enhanced.plane(1)) > 1.5 * spread(&base));
    }
}
