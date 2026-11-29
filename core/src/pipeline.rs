//! The complete WFAC pipeline (Fig. 2) with the ablation switches of Table IV.

use std::time::Instant;

use crate::color_transfer::{color_correct, ColorTransferParams};
use crate::error::{Result, WfacError};
use crate::global_contrast::{global_contrast, GlobalContrastParams};
use crate::image::{clamp01, Image};
use crate::local_contrast::{local_contrast, LocalContrastParams};
use crate::wavelet::{fuse_planes, subband_mosaic, LowFrequencyRule};

/// Which stages run. Turning one off reproduces the corresponding row of Table IV.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Modules {
    /// CTCC: colour transfer compensation (off = "-w/o CTCC").
    pub color_correction: bool,
    /// GCIE: global contrast enhancement (off = "-w/o GCIE").
    pub global_contrast: bool,
    /// LCIE: local contrast enhancement (off = "-w/o LCIE").
    pub local_contrast: bool,
    /// WDIF: wavelet decomposition fusion (off = "-w/o WDIF", plain average).
    pub wavelet_fusion: bool,
}

impl Default for Modules {
    fn default() -> Self {
        Modules {
            color_correction: true,
            global_contrast: true,
            local_contrast: true,
            wavelet_fusion: true,
        }
    }
}

/// All parameters of the pipeline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WfacParams {
    /// Stage switches.
    pub modules: Modules,
    /// Colour correction (Section III-B).
    pub color: ColorTransferParams,
    /// Global contrast (Section III-C-1).
    pub global: GlobalContrastParams,
    /// Local contrast (Section III-C-2).
    pub local: LocalContrastParams,
    /// Number of wavelet decomposition levels.
    pub wavelet_levels: usize,
    /// Fusion rule for the coarsest approximation band.
    pub low_frequency_rule: LowFrequencyRule,
}

impl Default for WfacParams {
    fn default() -> Self {
        WfacParams {
            modules: Modules::default(),
            color: ColorTransferParams::default(),
            global: GlobalContrastParams::default(),
            local: LocalContrastParams::default(),
            wavelet_levels: 2,
            low_frequency_rule: LowFrequencyRule::AbsMax,
        }
    }
}

/// Wall-clock time of each stage in milliseconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timings {
    /// Colour correction.
    pub color_ms: f64,
    /// Global contrast.
    pub global_ms: f64,
    /// Local contrast.
    pub local_ms: f64,
    /// Wavelet fusion.
    pub fusion_ms: f64,
    /// Whole pipeline.
    pub total_ms: f64,
}

/// Every intermediate image, so the front end can show the whole pipeline.
pub struct WfacResult {
    /// `I_CC` (equals the input when CTCC is off).
    pub corrected: Image,
    /// `I_AM` (zeros when CTCC is off).
    pub attenuation: Vec<f32>,
    /// Illumination `T` (zeros when GCIE is off).
    pub illumination: Vec<f32>,
    /// Weight map `I_W` (zeros when GCIE is off).
    pub weight: Vec<f32>,
    /// `I_global` (equals `I_CC` when GCIE is off).
    pub global: Image,
    /// `I_local` (equals `I_CC` when LCIE is off).
    pub local: Image,
    /// Final output.
    pub output: Image,
    /// Sub-band mosaic of the output luminance, for display.
    pub wavelet_view: Vec<f32>,
    /// Stage timings.
    pub timings: Timings,
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// Run WFAC on `raw`. `reference` is required when colour correction is enabled.
pub fn enhance(raw: &Image, reference: Option<&Image>, p: &WfacParams) -> Result<WfacResult> {
    raw.require_rgb()?;
    if p.wavelet_levels == 0 || p.wavelet_levels > 8 {
        return Err(WfacError::InvalidParameter);
    }
    let (w, h) = (raw.width(), raw.height());
    let start = Instant::now();
    let mut timings = Timings::default();

    // III-B colour correction.
    let t = Instant::now();
    let (corrected, attenuation) = if p.modules.color_correction {
        let reference = reference.ok_or(WfacError::MissingReference)?;
        let cc = color_correct(raw, reference, &p.color)?;
        (cc.corrected, cc.attenuation)
    } else {
        (raw.clone(), vec![0.0; w * h])
    };
    timings.color_ms = ms(t);

    // III-C-1 global contrast.
    let t = Instant::now();
    let (global, illumination, weight) = if p.modules.global_contrast {
        let g = global_contrast(&corrected, &p.global)?;
        (g.enhanced, g.illumination, g.weight)
    } else {
        (corrected.clone(), vec![0.0; w * h], vec![0.0; w * h])
    };
    timings.global_ms = ms(t);

    // III-C-2 local contrast.
    let t = Instant::now();
    let local = if p.modules.local_contrast {
        local_contrast(&corrected, &p.local)?.enhanced
    } else {
        corrected.clone()
    };
    timings.local_ms = ms(t);

    // III-D fusion. With one contrast branch disabled, its output is used directly
    // ("only local/global contrast enhancement is applied", Section IV-D).
    let t = Instant::now();
    let mut output = match (p.modules.global_contrast, p.modules.local_contrast) {
        (true, true) if p.modules.wavelet_fusion => {
            let planes: Vec<Vec<f32>> = (0..3)
                .map(|c| {
                    fuse_planes(
                        global.plane(c),
                        local.plane(c),
                        w,
                        h,
                        p.wavelet_levels,
                        p.low_frequency_rule,
                    )
                })
                .collect();
            Image::from_planes(w, h, &planes)?
        }
        (true, true) => global.blend(0.5, &local, 0.5)?,
        (true, false) => global.clone(),
        (false, true) => local.clone(),
        (false, false) => corrected.clone(),
    };
    output.clamp01();
    let wavelet_view = subband_mosaic(&output.luminance(), w, h, p.wavelet_levels);
    timings.fusion_ms = ms(t);
    timings.total_ms = ms(start);

    debug_assert!(output.data().iter().all(|&v| v == clamp01(v)));
    Ok(WfacResult {
        corrected,
        attenuation,
        illumination,
        weight,
        global,
        local,
        output,
        wavelet_view,
        timings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synthetic::generate;

    #[test]
    fn full_pipeline_runs_and_stays_in_range() {
        let s = generate(96, 64, 3).unwrap();
        let r = enhance(&s.degraded, Some(&s.reference), &WfacParams::default()).unwrap();
        assert!(r.output.same_shape(&s.degraded));
        assert!(r.output.data().iter().all(|&v| (0.0..=1.0).contains(&v)));
        assert_eq!(r.wavelet_view.len(), 96 * 64);
    }

    #[test]
    fn colour_correction_reduces_green_cast() {
        let s = generate(96, 64, 5).unwrap();
        let r = enhance(&s.degraded, Some(&s.reference), &WfacParams::default()).unwrap();
        let mean = |img: &Image, c: usize| img.plane(c).iter().sum::<f32>() / img.pixels() as f32;
        let cast_before = mean(&s.degraded, 1) - mean(&s.degraded, 0);
        let cast_after = mean(&r.output, 1) - mean(&r.output, 0);
        assert!(
            cast_after < 0.5 * cast_before,
            "{cast_before} -> {cast_after}"
        );
    }

    #[test]
    fn missing_reference_is_an_error() {
        let s = generate(32, 32, 1).unwrap();
        assert_eq!(
            enhance(&s.degraded, None, &WfacParams::default()).err(),
            Some(WfacError::MissingReference)
        );
    }

    #[test]
    fn every_ablation_combination_runs() {
        let s = generate(48, 40, 2).unwrap();
        for bits in 0..16u8 {
            let modules = Modules {
                color_correction: bits & 1 != 0,
                global_contrast: bits & 2 != 0,
                local_contrast: bits & 4 != 0,
                wavelet_fusion: bits & 8 != 0,
            };
            let p = WfacParams {
                modules,
                ..Default::default()
            };
            let r = enhance(&s.degraded, Some(&s.reference), &p).unwrap();
            assert!(r.output.data().iter().all(|&v| (0.0..=1.0).contains(&v)));
        }
    }

    #[test]
    fn everything_off_returns_input() {
        let s = generate(40, 30, 4).unwrap();
        let p = WfacParams {
            modules: Modules {
                color_correction: false,
                global_contrast: false,
                local_contrast: false,
                wavelet_fusion: false,
            },
            ..Default::default()
        };
        let r = enhance(&s.degraded, None, &p).unwrap();
        assert_eq!(r.output.data(), s.degraded.data());
    }
}
