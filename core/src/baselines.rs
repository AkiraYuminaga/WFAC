//! Classical comparison methods (training-free, so they can run in the same program):
//! Gray World white balance, histogram equalisation and CLAHE (both on CIELab L).

use crate::color::{cielab_to_srgb, srgb_to_cielab};
use crate::error::{Result, WfacError};
use crate::image::{clamp01, Image};

/// Available comparison methods (the numeric value is the FFI id).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Baseline {
    /// Gray World white balance.
    GrayWorld = 0,
    /// Global histogram equalisation of L.
    HistogramEqualization = 1,
    /// CLAHE on L (8×8 tiles, clip limit 2.0).
    Clahe = 2,
}

impl Baseline {
    /// Map an FFI id to a method.
    pub fn from_id(id: i32) -> Result<Self> {
        match id {
            0 => Ok(Baseline::GrayWorld),
            1 => Ok(Baseline::HistogramEqualization),
            2 => Ok(Baseline::Clahe),
            _ => Err(WfacError::UnknownKind),
        }
    }
}

/// Run a comparison method.
pub fn run(kind: Baseline, img: &Image) -> Result<Image> {
    img.require_rgb()?;
    match kind {
        Baseline::GrayWorld => gray_world(img),
        Baseline::HistogramEqualization => on_lightness(img, |l, _, _| equalize(l)),
        Baseline::Clahe => on_lightness(img, |l, w, h| clahe(l, w, h, 8, 2.0)),
    }
}

/// Scale each channel so its mean equals the mean grey level.
pub fn gray_world(img: &Image) -> Result<Image> {
    let n = img.pixels() as f64;
    let means: Vec<f64> = (0..3)
        .map(|c| img.plane(c).iter().map(|&v| f64::from(v)).sum::<f64>() / n)
        .collect();
    let grey = means.iter().sum::<f64>() / 3.0;
    let mut out = img.clone();
    for (c, &m) in means.iter().enumerate() {
        let gain = if m > 1e-6 { (grey / m) as f32 } else { 1.0 };
        for v in out.plane_mut(c) {
            *v = clamp01(*v * gain);
        }
    }
    Ok(out)
}

/// Apply `f` to the CIELab L channel (values 0..=100 mapped to bins 0..=255) and convert back.
fn on_lightness<F>(img: &Image, f: F) -> Result<Image>
where
    F: Fn(&[u8], usize, usize) -> Vec<u8>,
{
    let (w, h) = (img.width(), img.height());
    let n = w * h;
    let (r, g, b) = (img.plane(0), img.plane(1), img.plane(2));
    let mut lab = Vec::with_capacity(n);
    let mut l8 = Vec::with_capacity(n);
    for i in 0..n {
        let v = srgb_to_cielab([r[i], g[i], b[i]]);
        l8.push((v[0] / 100.0 * 255.0).round().clamp(0.0, 255.0) as u8);
        lab.push(v);
    }
    let mapped = f(&l8, w, h);
    let mut planes = vec![vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    for i in 0..n {
        let rgb = cielab_to_srgb([f32::from(mapped[i]) / 255.0 * 100.0, lab[i][1], lab[i][2]]);
        for c in 0..3 {
            planes[c][i] = rgb[c];
        }
    }
    Image::from_planes(w, h, &planes)
}

fn cdf_lut(hist: &[u32; 256], total: u32) -> [u8; 256] {
    let mut lut = [0u8; 256];
    let mut acc = 0u64;
    for (k, &c) in hist.iter().enumerate() {
        acc += u64::from(c);
        lut[k] = ((acc * 255) / u64::from(total.max(1))) as u8;
    }
    lut
}

/// Global histogram equalisation of an 8-bit plane, standard form
/// `round((cdf(v) − cdf_min) / (N − cdf_min) · 255)`.
pub fn equalize(src: &[u8]) -> Vec<u8> {
    let mut hist = [0u32; 256];
    for &v in src {
        hist[usize::from(v)] += 1;
    }
    let total = src.len() as u64;
    let cdf_min = u64::from(hist.iter().copied().find(|&c| c > 0).unwrap_or(0));
    if total <= cdf_min {
        return src.to_vec(); // a single grey level: nothing to equalise
    }
    let mut lut = [0u8; 256];
    let mut acc = 0u64;
    for (k, &c) in hist.iter().enumerate() {
        acc += u64::from(c);
        let num = acc.saturating_sub(cdf_min) * 255;
        lut[k] = ((num + (total - cdf_min) / 2) / (total - cdf_min)).min(255) as u8;
    }
    src.iter().map(|&v| lut[usize::from(v)]).collect()
}

/// CLAHE with `tiles × tiles` regions, clip limit relative to the mean bin height,
/// and bilinear interpolation between tile mappings.
pub fn clahe(src: &[u8], w: usize, h: usize, tiles: usize, clip: f32) -> Vec<u8> {
    let tx = tiles.clamp(1, w);
    let ty = tiles.clamp(1, h);
    let mut luts = vec![[0u8; 256]; tx * ty];
    for j in 0..ty {
        for i in 0..tx {
            let (x0, x1) = (i * w / tx, (i + 1) * w / tx);
            let (y0, y1) = (j * h / ty, (j + 1) * h / ty);
            let mut hist = [0u32; 256];
            for y in y0..y1 {
                for x in x0..x1 {
                    hist[usize::from(src[y * w + x])] += 1;
                }
            }
            let count = ((x1 - x0) * (y1 - y0)) as u32;
            let limit = ((clip * count as f32 / 256.0).ceil() as u32).max(1);
            let mut excess = 0u32;
            for b in hist.iter_mut() {
                if *b > limit {
                    excess += *b - limit;
                    *b = limit;
                }
            }
            // Redistribute the clipped excess uniformly: `each` to every bin, then the
            // remainder spread at an even stride over the whole range (not packed at bin 0).
            let (each, rest) = (excess / 256, (excess % 256) as usize);
            for b in hist.iter_mut() {
                *b += each;
            }
            for m in 0..rest {
                hist[(m * 256 + 128) / rest] += 1;
            }
            luts[j * tx + i] = cdf_lut(&hist, count);
        }
    }
    // Bilinear interpolation between the four nearest tile centres
    // (fx, fy are pixel positions in tile units, with tile centres at integers).
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        let fy = ((y as f32 + 0.5) * ty as f32 / h as f32 - 0.5).clamp(0.0, (ty - 1) as f32);
        let j0 = fy.floor() as usize;
        let j1 = (j0 + 1).min(ty - 1);
        let wy = fy - j0 as f32;
        for x in 0..w {
            let fx = ((x as f32 + 0.5) * tx as f32 / w as f32 - 0.5).clamp(0.0, (tx - 1) as f32);
            let i0 = fx.floor() as usize;
            let i1 = (i0 + 1).min(tx - 1);
            let wx = fx - i0 as f32;
            let v = usize::from(src[y * w + x]);
            let a = f32::from(luts[j0 * tx + i0][v]);
            let b = f32::from(luts[j0 * tx + i1][v]);
            let c = f32::from(luts[j1 * tx + i0][v]);
            let d = f32::from(luts[j1 * tx + i1][v]);
            let top = a + (b - a) * wx;
            let bottom = c + (d - c) * wx;
            out[y * w + x] = (top + (bottom - top) * wy).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gray_world_balances_means() {
        let img = Image::from_planes(4, 4, &[vec![0.2; 16], vec![0.6; 16], vec![0.4; 16]]).unwrap();
        let out = gray_world(&img).unwrap();
        for c in 0..3 {
            assert!((out.plane(c)[0] - 0.4).abs() < 1e-5);
        }
    }

    #[test]
    fn equalize_spreads_histogram() {
        let src: Vec<u8> = (0..256).map(|i| 100 + (i % 20) as u8).collect();
        let out = equalize(&src);
        assert_eq!(*out.iter().max().unwrap(), 255);
        assert!(*out.iter().min().unwrap() < 20);
    }

    #[test]
    fn clahe_keeps_size_and_handles_tiny_images() {
        let src: Vec<u8> = (0..30 * 20).map(|i| (i % 50) as u8 + 80).collect();
        assert_eq!(clahe(&src, 30, 20, 8, 2.0).len(), 600);
        assert_eq!(clahe(&[7, 9, 11], 3, 1, 8, 2.0).len(), 3);
    }

    #[test]
    fn equalize_uses_cdf_min() {
        // Cross-check finding (agy): black must stay black, two levels must span 0..255.
        assert_eq!(equalize(&[0, 0, 0, 0]), vec![0, 0, 0, 0]);
        assert_eq!(equalize(&[0, 0, 255, 255]), vec![0, 0, 255, 255]);
        assert_eq!(equalize(&[10, 10, 20, 20]), vec![0, 0, 255, 255]);
    }

    #[test]
    fn clahe_spreads_clipped_excess() {
        // Cross-check finding (agy): a flat dark image used to be mapped to pure white
        // because the clipped excess was packed into the lowest bins.
        let src = vec![64u8; 64 * 64];
        let out = clahe(&src, 64, 64, 8, 2.0);
        assert!(
            out.iter().all(|&v| v < 128),
            "max {}",
            out.iter().max().unwrap()
        );
    }

    #[test]
    fn unknown_id_rejected() {
        assert_eq!(Baseline::from_id(9).err(), Some(WfacError::UnknownKind));
    }
}
