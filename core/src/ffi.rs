//! C ABI used by the C# front end (P/Invoke). **This is the only module that contains
//! `unsafe` code**; everything it calls is safe Rust.
//!
//! Rules enforced here:
//! * Every buffer is passed as `(pointer, length)`; the length is checked against the image
//!   dimensions before any access, so a wrong size is an error code, never a buffer overrun.
//! * Inputs are copied into owned buffers before any output is written, so a caller passing
//!   the same memory as input and output cannot create aliasing `&`/`&mut` slices.
//! * Panics are caught at the boundary and turned into [`WfacError::Panic`].
//! * Return value: 0 on success, otherwise a [`WfacError::code`].

use std::ffi::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::baselines::{self, Baseline};
use crate::color_transfer::ColorTransferParams;
use crate::error::{Result, WfacError};
use crate::global_contrast::GlobalContrastParams;
use crate::image::{image_len, Image};
use crate::local_contrast::LocalContrastParams;
use crate::metrics;
use crate::pipeline::{enhance, Modules, WfacParams};
use crate::synthetic;
use crate::wavelet::LowFrequencyRule;

/// Version of this ABI; bump whenever a struct layout or signature changes.
pub const ABI_VERSION: u32 = 1;

/// Read-only buffer of `len` floats.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WfacConstBuffer {
    /// First element (may be null only where documented).
    pub ptr: *const f32,
    /// Number of elements.
    pub len: usize,
}

/// Writable buffer of `len` floats.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WfacBuffer {
    /// First element; null means "not requested" for optional outputs.
    pub ptr: *mut f32,
    /// Number of elements.
    pub len: usize,
}

/// Flat, C-compatible copy of [`WfacParams`]. Booleans are 0/1 integers.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(missing_docs)]
pub struct WfacParamsFfi {
    pub use_color_correction: i32,
    pub use_global_contrast: i32,
    pub use_local_contrast: i32,
    pub use_wavelet_fusion: i32,
    pub tau: f32,
    pub detail_sigma: f32,
    pub attenuation_radius: i32,
    pub gamma: f32,
    pub mu: f32,
    pub lambda: f32,
    pub sigma: f32,
    pub epsilon: f32,
    pub irls_iterations: i32,
    pub cg_max_iterations: i32,
    pub cg_tolerance: f32,
    pub local_radius: i32,
    pub alpha_limit: f32,
    pub alpha_fallback: f32,
    pub wavelet_levels: i32,
    /// 0 = absolute maximum (paper), 1 = average.
    pub low_frequency_rule: i32,
}

impl From<&WfacParams> for WfacParamsFfi {
    fn from(p: &WfacParams) -> Self {
        WfacParamsFfi {
            use_color_correction: i32::from(p.modules.color_correction),
            use_global_contrast: i32::from(p.modules.global_contrast),
            use_local_contrast: i32::from(p.modules.local_contrast),
            use_wavelet_fusion: i32::from(p.modules.wavelet_fusion),
            tau: p.color.tau,
            detail_sigma: p.color.detail_sigma,
            attenuation_radius: p.color.attenuation_radius as i32,
            gamma: p.global.gamma,
            mu: p.global.mu,
            lambda: p.global.lambda,
            sigma: p.global.sigma,
            epsilon: p.global.epsilon,
            irls_iterations: p.global.irls_iterations as i32,
            cg_max_iterations: p.global.cg_max_iterations as i32,
            cg_tolerance: p.global.cg_tolerance,
            local_radius: p.local.radius as i32,
            alpha_limit: p.local.alpha_limit,
            alpha_fallback: p.local.alpha_fallback,
            wavelet_levels: p.wavelet_levels as i32,
            low_frequency_rule: match p.low_frequency_rule {
                LowFrequencyRule::AbsMax => 0,
                LowFrequencyRule::Average => 1,
            },
        }
    }
}

/// Strict C boolean: only 0 and 1 are accepted, as documented on [`WfacParamsFfi`].
fn flag(v: i32) -> Result<bool> {
    match v {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(WfacError::InvalidParameter),
    }
}

fn non_negative(v: i32, max: i32) -> Result<usize> {
    if (0..=max).contains(&v) {
        Ok(v as usize)
    } else {
        Err(WfacError::InvalidParameter)
    }
}

impl TryFrom<&WfacParamsFfi> for WfacParams {
    type Error = WfacError;

    fn try_from(f: &WfacParamsFfi) -> Result<Self> {
        let p = WfacParams {
            modules: Modules {
                color_correction: flag(f.use_color_correction)?,
                global_contrast: flag(f.use_global_contrast)?,
                local_contrast: flag(f.use_local_contrast)?,
                wavelet_fusion: flag(f.use_wavelet_fusion)?,
            },
            color: ColorTransferParams {
                tau: f.tau,
                detail_sigma: f.detail_sigma,
                attenuation_radius: non_negative(f.attenuation_radius, 256)?,
            },
            global: GlobalContrastParams {
                gamma: f.gamma,
                mu: f.mu,
                lambda: f.lambda,
                sigma: f.sigma,
                epsilon: f.epsilon,
                irls_iterations: non_negative(f.irls_iterations, 20)?,
                cg_max_iterations: non_negative(f.cg_max_iterations, 10_000)?,
                cg_tolerance: f.cg_tolerance,
            },
            local: LocalContrastParams {
                radius: non_negative(f.local_radius, 256)?,
                alpha_limit: f.alpha_limit,
                alpha_fallback: f.alpha_fallback,
            },
            wavelet_levels: non_negative(f.wavelet_levels, 8)?,
            low_frequency_rule: match f.low_frequency_rule {
                0 => LowFrequencyRule::AbsMax,
                1 => LowFrequencyRule::Average,
                _ => return Err(WfacError::UnknownKind),
            },
        };
        p.color.validate()?;
        p.global.validate()?;
        p.local.validate()?;
        Ok(p)
    }
}

/// Output buffers of [`wfac_enhance`]. Only `output` is required; null pointers are skipped.
/// RGB buffers hold `3·w·h` floats (planar), map buffers `w·h` floats.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
#[allow(missing_docs)]
pub struct WfacOutputsFfi {
    pub output: WfacBuffer,
    pub corrected: WfacBuffer,
    pub global: WfacBuffer,
    pub local: WfacBuffer,
    pub attenuation: WfacBuffer,
    pub illumination: WfacBuffer,
    pub weight: WfacBuffer,
    pub wavelet_view: WfacBuffer,
    /// Written on success: colour, global, local, fusion, total (milliseconds).
    pub timings_ms: [f64; 5],
}

/// No-reference metrics.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
#[allow(missing_docs)]
pub struct WfacMetricsFfi {
    pub ag: f64,
    pub ei: f64,
    pub ie: f64,
}

// ---------------------------------------------------------------- unsafe helpers

/// Reject null and misaligned pointers before anything is read through them
/// (forming a reference or slice from a misaligned pointer is undefined behaviour).
fn check_ptr<T>(p: *const T) -> Result<()> {
    if p.is_null() {
        Err(WfacError::NullPointer)
    } else if (p as usize) % std::mem::align_of::<T>() != 0 {
        Err(WfacError::Misaligned)
    } else {
        Ok(())
    }
}

/// Borrow an input buffer after checking it is non-null, aligned and exactly `expected` long.
///
/// # Safety
/// `b.ptr` must point to `b.len` initialised floats that stay valid and unmodified for the
/// returned lifetime.
unsafe fn read_slice<'a>(b: WfacConstBuffer, expected: usize) -> Result<&'a [f32]> {
    check_ptr(b.ptr)?;
    if b.len != expected {
        return Err(WfacError::LengthMismatch);
    }
    // SAFETY: non-null, aligned and length checked above; validity is the caller's contract.
    Ok(unsafe { std::slice::from_raw_parts(b.ptr, b.len) })
}

/// Copy an input buffer into an owned image. Every value must be finite (NaN/∞ would
/// spread through the solver); finite values are clamped into [0, 1].
///
/// # Safety
/// Same contract as [`read_slice`].
unsafe fn read_image(b: WfacConstBuffer, w: usize, h: usize, c: usize) -> Result<Image> {
    let len = image_len(w, h, c).ok_or(WfacError::InvalidSize)?;
    // SAFETY: forwarded contract; the borrow ends when `to_vec` returns.
    let mut data = unsafe { read_slice(b, len)? }.to_vec();
    if data.iter().any(|v| !v.is_finite()) {
        return Err(WfacError::InvalidParameter);
    }
    for v in &mut data {
        *v = v.clamp(0.0, 1.0);
    }
    Image::from_planar(w, h, c, data)
}

/// Check an output buffer: `Ok(false)` if it is optional and null, error if the pointer is
/// misaligned or the size is wrong.
fn check_out(b: WfacBuffer, expected: usize, required: bool) -> Result<bool> {
    if b.ptr.is_null() {
        return if required {
            Err(WfacError::NullPointer)
        } else {
            Ok(false)
        };
    }
    check_ptr(b.ptr)?;
    if b.len != expected {
        return Err(WfacError::LengthMismatch);
    }
    Ok(true)
}

/// Copy `data` into an output buffer previously accepted by [`check_out`].
///
/// # Safety
/// `b.ptr` must point to `b.len` writable floats not accessed by anyone else during the call.
unsafe fn write_slice(b: WfacBuffer, data: &[f32]) {
    if b.ptr.is_null() || b.len != data.len() || check_ptr(b.ptr).is_err() {
        return; // unreachable after check_out; kept as a second line of defence
    }
    // SAFETY: non-null, exact length; exclusivity is the caller's contract.
    let dst = unsafe { std::slice::from_raw_parts_mut(b.ptr, b.len) };
    dst.copy_from_slice(data);
}

fn dims(w: u32, h: u32, c: usize) -> Result<(usize, usize, usize)> {
    let (w, h) = (w as usize, h as usize);
    let len = image_len(w, h, c).ok_or(WfacError::InvalidSize)?;
    Ok((w, h, len))
}

/// Run `f`, converting errors and panics into return codes.
fn guard<F: FnOnce() -> Result<()>>(f: F) -> i32 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => 0,
        Ok(Err(e)) => e.code(),
        Err(_) => WfacError::Panic.code(),
    }
}

// ---------------------------------------------------------------- exported functions

/// ABI version, so the front end can refuse a mismatched DLL.
#[no_mangle]
pub extern "C" fn wfac_abi_version() -> u32 {
    ABI_VERSION
}

/// Static, NUL-terminated message for an error code (never null, never freed).
#[no_mangle]
pub extern "C" fn wfac_error_message(code: i32) -> *const c_char {
    let all = [
        WfacError::NullPointer,
        WfacError::InvalidSize,
        WfacError::LengthMismatch,
        WfacError::ChannelMismatch,
        WfacError::MissingReference,
        WfacError::InvalidParameter,
        WfacError::UnknownKind,
        WfacError::Misaligned,
        WfacError::Panic,
    ];
    let msg = if code == 0 {
        "ok\0"
    } else {
        all.iter()
            .find(|e| e.code() == code)
            .map_or("unknown error code\0", |e| e.message_c())
    };
    msg.as_ptr().cast()
}

/// Write the default parameters into `*out`.
///
/// # Safety
/// `out` must be null or point to a writable `WfacParamsFfi`.
#[no_mangle]
pub unsafe extern "C" fn wfac_default_params(out: *mut WfacParamsFfi) -> i32 {
    guard(|| {
        check_ptr(out.cast_const())?;
        // SAFETY: non-null and aligned; validity is the caller's contract.
        unsafe { out.write(WfacParamsFfi::from(&WfacParams::default())) };
        Ok(())
    })
}

/// Run the WFAC pipeline.
///
/// `raw` is a planar RGB image of `3·w·h` floats. `reference` (planar RGB, `3·ref_w·ref_h`)
/// may be null when colour correction is disabled.
///
/// # Safety
/// Every non-null pointer must be valid for its stated length, and output buffers must not
/// be read or written by anyone else during the call.
#[no_mangle]
pub unsafe extern "C" fn wfac_enhance(
    raw: WfacConstBuffer,
    w: u32,
    h: u32,
    reference: WfacConstBuffer,
    ref_w: u32,
    ref_h: u32,
    params: *const WfacParamsFfi,
    out: *mut WfacOutputsFfi,
) -> i32 {
    guard(|| {
        check_ptr(params)?;
        check_ptr(out.cast_const())?;
        // SAFETY: non-null and aligned; validity is the caller's contract. Copied immediately.
        let params = WfacParams::try_from(unsafe { &*params })?;
        let mut o = unsafe { out.read() };

        let (w, h, len3) = dims(w, h, 3)?;
        let len1 = w * h;
        // Validate all outputs before doing any work.
        let rgb_outs = [
            (o.output, true),
            (o.corrected, false),
            (o.global, false),
            (o.local, false),
        ];
        let map_outs = [o.attenuation, o.illumination, o.weight, o.wavelet_view];
        for (b, required) in rgb_outs {
            check_out(b, len3, required)?;
        }
        for b in map_outs {
            check_out(b, len1, false)?;
        }

        // Copy inputs into owned images (ends all borrows of caller memory).
        // SAFETY: pointer, alignment and length checked inside read_image.
        let raw_img = unsafe { read_image(raw, w, h, 3)? };
        let ref_img = if reference.ptr.is_null() {
            None
        } else {
            let (rw, rh, _) = dims(ref_w, ref_h, 3)?;
            Some(unsafe { read_image(reference, rw, rh, 3)? })
        };

        let r = enhance(&raw_img, ref_img.as_ref(), &params)?;

        // SAFETY: every buffer was accepted by check_out with the matching length.
        unsafe {
            write_slice(o.output, r.output.data());
            write_slice(o.corrected, r.corrected.data());
            write_slice(o.global, r.global.data());
            write_slice(o.local, r.local.data());
            write_slice(o.attenuation, &r.attenuation);
            write_slice(o.illumination, &r.illumination);
            write_slice(o.weight, &r.weight);
            write_slice(o.wavelet_view, &r.wavelet_view);
        }
        let t = r.timings;
        o.timings_ms = [t.color_ms, t.global_ms, t.local_ms, t.fusion_ms, t.total_ms];
        // SAFETY: `out` is non-null and writable (caller's contract).
        unsafe { out.write(o) };
        Ok(())
    })
}

/// AG / EI / IE of a planar image with `channels` channels.
///
/// # Safety
/// `img` must be valid for its length and `out` must point to a writable `WfacMetricsFfi`.
#[no_mangle]
pub unsafe extern "C" fn wfac_metrics(
    img: WfacConstBuffer,
    w: u32,
    h: u32,
    channels: u32,
    out: *mut WfacMetricsFfi,
) -> i32 {
    guard(|| {
        check_ptr(out.cast_const())?;
        let (w, h, _) = dims(w, h, channels as usize)?;
        // SAFETY: pointer, alignment and length checked inside read_image.
        let image = unsafe { read_image(img, w, h, channels as usize)? };
        let m = metrics::compute(&image);
        // SAFETY: non-null and aligned; caller's contract.
        unsafe {
            out.write(WfacMetricsFfi {
                ag: m.ag,
                ei: m.ei,
                ie: m.ie,
            })
        };
        Ok(())
    })
}

/// PSNR (dB) and SSIM between two planar images of the same shape.
///
/// # Safety
/// Both buffers must be valid for their lengths; `psnr` and `ssim` must be writable.
#[no_mangle]
pub unsafe extern "C" fn wfac_quality(
    a: WfacConstBuffer,
    b: WfacConstBuffer,
    w: u32,
    h: u32,
    channels: u32,
    psnr: *mut f64,
    ssim: *mut f64,
) -> i32 {
    guard(|| {
        check_ptr(psnr.cast_const())?;
        check_ptr(ssim.cast_const())?;
        let c = channels as usize;
        let (w, h, _) = dims(w, h, c)?;
        // SAFETY: pointer, alignment and length checked inside read_image.
        let ia = unsafe { read_image(a, w, h, c)? };
        let ib = unsafe { read_image(b, w, h, c)? };
        let (p, s) = (metrics::psnr(&ia, &ib)?, metrics::ssim(&ia, &ib)?);
        // SAFETY: non-null and aligned; caller's contract.
        unsafe {
            psnr.write(p);
            ssim.write(s);
        }
        Ok(())
    })
}

/// Run a comparison method (0 = Gray World, 1 = HE, 2 = CLAHE) on a planar RGB image.
///
/// # Safety
/// `img` and `out` must be valid for their lengths and must not overlap with concurrent use.
#[no_mangle]
pub unsafe extern "C" fn wfac_baseline(
    kind: i32,
    img: WfacConstBuffer,
    w: u32,
    h: u32,
    out: WfacBuffer,
) -> i32 {
    guard(|| {
        let kind = Baseline::from_id(kind)?;
        let (w, h, len) = dims(w, h, 3)?;
        check_out(out, len, true)?;
        // SAFETY: pointer, alignment and length checked inside read_image.
        let image = unsafe { read_image(img, w, h, 3)? };
        let result = baselines::run(kind, &image)?;
        // SAFETY: accepted by check_out.
        unsafe { write_slice(out, result.data()) };
        Ok(())
    })
}

/// Generate the synthetic test set (clear, degraded, reference), each planar RGB `3·w·h`.
///
/// # Safety
/// The three buffers must be valid for their lengths and must not overlap.
#[no_mangle]
pub unsafe extern "C" fn wfac_synthetic(
    w: u32,
    h: u32,
    seed: u32,
    clear: WfacBuffer,
    degraded: WfacBuffer,
    reference: WfacBuffer,
) -> i32 {
    guard(|| {
        let (w, h, len) = dims(w, h, 3)?;
        for b in [clear, degraded, reference] {
            check_out(b, len, true)?;
        }
        let s = synthetic::generate(w, h, seed)?;
        // SAFETY: accepted by check_out.
        unsafe {
            write_slice(clear, s.clear.data());
            write_slice(degraded, s.degraded.data());
            write_slice(reference, s.reference.data());
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cbuf(v: &[f32]) -> WfacConstBuffer {
        WfacConstBuffer {
            ptr: v.as_ptr(),
            len: v.len(),
        }
    }

    fn mbuf(v: &mut [f32]) -> WfacBuffer {
        WfacBuffer {
            ptr: v.as_mut_ptr(),
            len: v.len(),
        }
    }

    const NONE: WfacBuffer = WfacBuffer {
        ptr: std::ptr::null_mut(),
        len: 0,
    };

    fn outputs(output: WfacBuffer) -> WfacOutputsFfi {
        WfacOutputsFfi {
            output,
            corrected: NONE,
            global: NONE,
            local: NONE,
            attenuation: NONE,
            illumination: NONE,
            weight: NONE,
            wavelet_view: NONE,
            timings_ms: [0.0; 5],
        }
    }

    fn defaults() -> WfacParamsFfi {
        let mut p = WfacParamsFfi::from(&WfacParams::default());
        assert_eq!(unsafe { wfac_default_params(&mut p) }, 0);
        p
    }

    #[test]
    fn params_round_trip() {
        let f = defaults();
        let p = WfacParams::try_from(&f).unwrap();
        assert_eq!(p, WfacParams::default());
    }

    #[test]
    fn invalid_params_rejected() {
        let mut f = defaults();
        f.wavelet_levels = -1;
        assert_eq!(
            WfacParams::try_from(&f).err(),
            Some(WfacError::InvalidParameter)
        );
        let mut f = defaults();
        f.low_frequency_rule = 5;
        assert_eq!(WfacParams::try_from(&f).err(), Some(WfacError::UnknownKind));
        let mut f = defaults();
        f.gamma = f32::NAN;
        assert_eq!(
            WfacParams::try_from(&f).err(),
            Some(WfacError::InvalidParameter)
        );
        // Cross-check finding: booleans must be exactly 0 or 1.
        for bad in [-1, 2, i32::MAX] {
            let mut f = defaults();
            f.use_wavelet_fusion = bad;
            assert_eq!(
                WfacParams::try_from(&f).err(),
                Some(WfacError::InvalidParameter)
            );
        }
    }

    #[test]
    fn enhance_happy_path_with_all_outputs() {
        let (w, h) = (12u32, 10u32);
        let n = (w * h) as usize;
        let (mut clear, mut deg, mut reference) =
            (vec![0.0; 3 * n], vec![0.0; 3 * n], vec![0.0; 3 * n]);
        assert_eq!(
            unsafe {
                wfac_synthetic(
                    w,
                    h,
                    3,
                    mbuf(&mut clear),
                    mbuf(&mut deg),
                    mbuf(&mut reference),
                )
            },
            0
        );

        let mut out = vec![-1.0f32; 3 * n];
        let mut corrected = vec![-1.0f32; 3 * n];
        let mut view = vec![-1.0f32; n];
        let mut o = outputs(mbuf(&mut out));
        o.corrected = mbuf(&mut corrected);
        o.wavelet_view = mbuf(&mut view);
        let p = defaults();
        let rc = unsafe { wfac_enhance(cbuf(&deg), w, h, cbuf(&reference), w, h, &p, &mut o) };
        assert_eq!(rc, 0);
        assert!(out
            .iter()
            .chain(&corrected)
            .chain(&view)
            .all(|&v| (0.0..=1.0).contains(&v)));
        assert!(o.timings_ms[4] >= 0.0);
    }

    #[test]
    fn enhance_rejects_bad_arguments() {
        let (w, h) = (8u32, 8u32);
        let img = vec![0.5f32; 3 * 64];
        let mut out = vec![0.0f32; 3 * 64];
        let p = defaults();

        // Null params / outputs.
        let mut o = outputs(mbuf(&mut out));
        assert_eq!(
            unsafe { wfac_enhance(cbuf(&img), w, h, cbuf(&img), w, h, std::ptr::null(), &mut o) },
            1
        );
        assert_eq!(
            unsafe { wfac_enhance(cbuf(&img), w, h, cbuf(&img), w, h, &p, std::ptr::null_mut()) },
            1
        );

        // Wrong input length.
        let mut o = outputs(mbuf(&mut out));
        assert_eq!(
            unsafe { wfac_enhance(cbuf(&img[1..]), w, h, cbuf(&img), w, h, &p, &mut o) },
            3
        );

        // Wrong output length.
        let mut short = vec![0.0f32; 10];
        let mut o = outputs(mbuf(&mut short));
        assert_eq!(
            unsafe { wfac_enhance(cbuf(&img), w, h, cbuf(&img), w, h, &p, &mut o) },
            3
        );

        // Missing required output.
        let mut o = outputs(NONE);
        assert_eq!(
            unsafe { wfac_enhance(cbuf(&img), w, h, cbuf(&img), w, h, &p, &mut o) },
            1
        );

        // Zero size.
        let mut o = outputs(mbuf(&mut out));
        assert_eq!(
            unsafe { wfac_enhance(cbuf(&img), 0, h, cbuf(&img), w, h, &p, &mut o) },
            2
        );

        // Colour correction without reference.
        let mut o = outputs(mbuf(&mut out));
        let none = WfacConstBuffer {
            ptr: std::ptr::null(),
            len: 0,
        };
        assert_eq!(
            unsafe { wfac_enhance(cbuf(&img), w, h, none, 0, 0, &p, &mut o) },
            5
        );
    }

    #[test]
    fn same_buffer_for_input_and_output_is_safe() {
        let (w, h) = (8u32, 8u32);
        let mut buf: Vec<f32> = (0..3 * 64).map(|i| (i % 7) as f32 / 7.0).collect();
        let mut p = defaults();
        p.use_color_correction = 0;
        // Both views derive from one raw pointer, as a C caller passing one array twice would.
        let raw = buf.as_mut_ptr();
        let input = WfacConstBuffer {
            ptr: raw,
            len: buf.len(),
        };
        let mut o = outputs(WfacBuffer {
            ptr: raw,
            len: buf.len(),
        });
        let none = WfacConstBuffer {
            ptr: std::ptr::null(),
            len: 0,
        };
        assert_eq!(
            unsafe { wfac_enhance(input, w, h, none, 0, 0, &p, &mut o) },
            0
        );
    }

    #[test]
    fn metrics_quality_and_baselines() {
        let (w, h) = (16u32, 12u32);
        let n = (w * h) as usize;
        let img: Vec<f32> = (0..3 * n).map(|i| (i % 11) as f32 / 10.0).collect();
        let mut m = WfacMetricsFfi::default();
        assert_eq!(unsafe { wfac_metrics(cbuf(&img), w, h, 3, &mut m) }, 0);
        assert!(m.ag > 0.0 && m.ie > 0.0);

        let (mut p, mut s) = (0.0, 0.0);
        assert_eq!(
            unsafe { wfac_quality(cbuf(&img), cbuf(&img), w, h, 3, &mut p, &mut s) },
            0
        );
        // Approximate: Miri deliberately perturbs log10 results by an ulp or so.
        assert!((p - 100.0).abs() < 1e-9, "psnr {p}");

        for kind in 0..3 {
            let mut out = vec![0.0f32; 3 * n];
            assert_eq!(
                unsafe { wfac_baseline(kind, cbuf(&img), w, h, mbuf(&mut out)) },
                0
            );
        }
        let mut out = vec![0.0f32; 3 * n];
        assert_eq!(
            unsafe { wfac_baseline(7, cbuf(&img), w, h, mbuf(&mut out)) },
            7
        );
    }

    #[test]
    fn misaligned_pointers_are_rejected() {
        // Cross-check finding: misaligned buffers/structs must be refused before any read.
        let (w, h) = (4u32, 4u32);
        let bytes = [0u8; 3 * 16 * 4 + 8];
        let base = bytes.as_ptr();
        // Pick an offset in 1..=2 such that base + off is NOT a multiple of 4
        // (off = 1 would land on an aligned address when base % 4 == 3).
        let off = if (base as usize) % 4 == 3 { 2 } else { 1 };
        assert_ne!((base as usize + off) % 4, 0);
        let bad = WfacConstBuffer {
            ptr: base.wrapping_add(off).cast::<f32>(),
            len: 3 * 16,
        };
        let mut out = vec![0.0f32; 3 * 16];
        assert_eq!(
            unsafe { wfac_baseline(0, bad, w, h, mbuf(&mut out)) },
            WfacError::Misaligned.code()
        );
        let mut m = WfacMetricsFfi::default();
        assert_eq!(
            unsafe { wfac_metrics(bad, w, h, 3, &mut m) },
            WfacError::Misaligned.code()
        );
        let bad_struct = base.wrapping_add(off).cast::<WfacParamsFfi>().cast_mut();
        assert_eq!(
            unsafe { wfac_default_params(bad_struct) },
            WfacError::Misaligned.code()
        );
    }

    #[test]
    fn non_finite_pixels_are_rejected() {
        // Cross-check finding: NaN/∞ inputs must not reach the solver.
        let (w, h) = (4u32, 4u32);
        let mut img = vec![0.5f32; 3 * 16];
        let mut out = vec![0.0f32; 3 * 16];
        let mut p = defaults();
        p.use_color_correction = 0;
        let none = WfacConstBuffer {
            ptr: std::ptr::null(),
            len: 0,
        };
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            img[5] = bad;
            let mut o = outputs(mbuf(&mut out));
            assert_eq!(
                unsafe { wfac_enhance(cbuf(&img), w, h, none, 0, 0, &p, &mut o) },
                WfacError::InvalidParameter.code()
            );
        }
        // Finite values outside [0, 1] are clamped, not rejected.
        img[5] = 7.0;
        let mut o = outputs(mbuf(&mut out));
        assert_eq!(
            unsafe { wfac_enhance(cbuf(&img), w, h, none, 0, 0, &p, &mut o) },
            0
        );
        assert!(out.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn extreme_parameters_are_rejected() {
        // Cross-check finding: lambda = f32::MAX used to overflow to ∞ and produce NaN weights.
        for set in [
            |p: &mut WfacParamsFfi| p.lambda = f32::MAX,
            |p: &mut WfacParamsFfi| p.lambda = 1e6,
            |p: &mut WfacParamsFfi| p.epsilon = 1e-30,
            |p: &mut WfacParamsFfi| p.gamma = 1e9,
            |p: &mut WfacParamsFfi| p.cg_tolerance = 0.0,
            |p: &mut WfacParamsFfi| p.alpha_limit = f32::INFINITY,
            |p: &mut WfacParamsFfi| p.irls_iterations = 0,
        ] {
            let mut f = defaults();
            set(&mut f);
            assert_eq!(
                WfacParams::try_from(&f).err(),
                Some(WfacError::InvalidParameter)
            );
        }
    }

    #[test]
    fn error_messages_are_nul_terminated() {
        for code in [0, 1, 2, 3, 4, 5, 6, 7, 8, 99, 12345] {
            let p = wfac_error_message(code);
            let s = unsafe { std::ffi::CStr::from_ptr(p) };
            assert!(!s.to_bytes().is_empty());
        }
        assert_eq!(wfac_abi_version(), ABI_VERSION);
    }
}
