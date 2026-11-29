//! Planar floating-point image, values nominally in [0, 1].
//!
//! Layout matches the C# front end: all of channel 0, then all of channel 1, ...
//! Pixel (x, y) of channel c lives at `c * w * h + y * w + x`.

use crate::error::{Result, WfacError};

/// Largest accepted side length. Keeps every index computation far away from overflow.
pub const MAX_SIDE: usize = 1 << 14;

/// Number of elements of a `w × h × c` image, or `None` if a dimension is invalid.
///
/// This is the single place where buffer sizes are derived; the FFI layer relies on it.
pub fn image_len(w: usize, h: usize, c: usize) -> Option<usize> {
    if w == 0 || h == 0 || c == 0 || w > MAX_SIDE || h > MAX_SIDE || c > 4 {
        return None;
    }
    w.checked_mul(h)?.checked_mul(c)
}

/// Mirror an out-of-range coordinate back into `0..n` (symmetric boundary, edge pixel repeated).
///
/// Works for any offset, including ones larger than `n`.
pub fn reflect(i: isize, n: usize) -> usize {
    debug_assert!(n > 0);
    if n == 1 {
        return 0;
    }
    let n = n as isize;
    let period = 2 * n;
    let mut m = i % period;
    if m < 0 {
        m += period;
    }
    let r = if m < n { m } else { period - 1 - m };
    r as usize
}

/// A planar image with `c` channels.
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    w: usize,
    h: usize,
    c: usize,
    data: Vec<f32>,
}

impl Image {
    /// Black image.
    pub fn new(w: usize, h: usize, c: usize) -> Result<Self> {
        let len = image_len(w, h, c).ok_or(WfacError::InvalidSize)?;
        Ok(Image {
            w,
            h,
            c,
            data: vec![0.0; len],
        })
    }

    /// Wrap an existing planar buffer; fails if the length does not match.
    pub fn from_planar(w: usize, h: usize, c: usize, data: Vec<f32>) -> Result<Self> {
        let len = image_len(w, h, c).ok_or(WfacError::InvalidSize)?;
        if data.len() != len {
            return Err(WfacError::LengthMismatch);
        }
        Ok(Image { w, h, c, data })
    }

    /// Build an image from separate channel planes of equal size.
    pub fn from_planes(w: usize, h: usize, planes: &[Vec<f32>]) -> Result<Self> {
        let n = image_len(w, h, 1).ok_or(WfacError::InvalidSize)?;
        if planes.iter().any(|p| p.len() != n) {
            return Err(WfacError::LengthMismatch);
        }
        let mut data = Vec::with_capacity(n * planes.len());
        for p in planes {
            data.extend_from_slice(p);
        }
        Image::from_planar(w, h, planes.len(), data)
    }

    /// Width in pixels.
    pub fn width(&self) -> usize {
        self.w
    }

    /// Height in pixels.
    pub fn height(&self) -> usize {
        self.h
    }

    /// Number of channels.
    pub fn channels(&self) -> usize {
        self.c
    }

    /// Pixels per channel (`w * h`).
    pub fn pixels(&self) -> usize {
        self.w * self.h
    }

    /// Whole planar buffer.
    pub fn data(&self) -> &[f32] {
        &self.data
    }

    /// Consume the image and return its buffer.
    pub fn into_data(self) -> Vec<f32> {
        self.data
    }

    /// One channel plane.
    pub fn plane(&self, c: usize) -> &[f32] {
        let n = self.pixels();
        &self.data[c * n..(c + 1) * n]
    }

    /// One channel plane, mutable.
    pub fn plane_mut(&mut self, c: usize) -> &mut [f32] {
        let n = self.pixels();
        &mut self.data[c * n..(c + 1) * n]
    }

    /// Copies of all planes.
    pub fn planes(&self) -> Vec<Vec<f32>> {
        (0..self.c).map(|c| self.plane(c).to_vec()).collect()
    }

    /// Same size and channel count as `other`?
    pub fn same_shape(&self, other: &Image) -> bool {
        self.w == other.w && self.h == other.h && self.c == other.c
    }

    /// Clamp every value into [0, 1]; NaN becomes 0.
    pub fn clamp01(&mut self) {
        for v in &mut self.data {
            *v = clamp01(*v);
        }
    }

    /// Fail unless this is a 3-channel image.
    pub fn require_rgb(&self) -> Result<()> {
        if self.c == 3 {
            Ok(())
        } else {
            Err(WfacError::ChannelMismatch)
        }
    }

    /// Per-pixel maximum over channels (the "bright channel").
    pub fn max_channel(&self) -> Vec<f32> {
        let n = self.pixels();
        let mut out = self.plane(0).to_vec();
        for c in 1..self.c {
            let p = &self.data[c * n..(c + 1) * n];
            for (o, &v) in out.iter_mut().zip(p) {
                if v > *o {
                    *o = v;
                }
            }
        }
        out
    }

    /// Rec.601 luminance (0.299 R + 0.587 G + 0.114 B); grey images are returned as is.
    pub fn luminance(&self) -> Vec<f32> {
        if self.c < 3 {
            return self.plane(0).to_vec();
        }
        let (r, g, b) = (self.plane(0), self.plane(1), self.plane(2));
        r.iter()
            .zip(g)
            .zip(b)
            .map(|((&r, &g), &b)| 0.299 * r + 0.587 * g + 0.114 * b)
            .collect()
    }

    /// Element-wise `a * self + b * other` (shapes must match).
    pub fn blend(&self, a: f32, other: &Image, b: f32) -> Result<Image> {
        if !self.same_shape(other) {
            return Err(WfacError::LengthMismatch);
        }
        let data = self
            .data
            .iter()
            .zip(&other.data)
            .map(|(&x, &y)| a * x + b * y)
            .collect();
        Image::from_planar(self.w, self.h, self.c, data)
    }
}

/// Clamp into [0, 1]; NaN maps to 0 so it can never leak into the output.
#[inline]
pub fn clamp01(v: f32) -> f32 {
    if v.is_nan() {
        0.0
    } else {
        v.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_len_rejects_bad_sizes() {
        assert_eq!(image_len(0, 5, 3), None);
        assert_eq!(image_len(5, 0, 3), None);
        assert_eq!(image_len(5, 5, 0), None);
        assert_eq!(image_len(MAX_SIDE + 1, 5, 3), None);
        assert_eq!(image_len(4, 5, 3), Some(60));
    }

    #[test]
    fn reflect_stays_in_range_and_mirrors() {
        assert_eq!(reflect(-1, 5), 0);
        assert_eq!(reflect(-2, 5), 1);
        assert_eq!(reflect(5, 5), 4);
        assert_eq!(reflect(6, 5), 3);
        assert_eq!(reflect(2, 5), 2);
        assert_eq!(reflect(-100, 1), 0);
        for i in -50..50 {
            assert!(reflect(i, 7) < 7);
        }
    }

    #[test]
    fn from_planar_checks_length() {
        assert_eq!(
            Image::from_planar(2, 2, 3, vec![0.0; 11]),
            Err(WfacError::LengthMismatch)
        );
        assert!(Image::from_planar(2, 2, 3, vec![0.0; 12]).is_ok());
    }

    #[test]
    fn clamp01_handles_nan_and_range() {
        assert_eq!(clamp01(f32::NAN), 0.0);
        assert_eq!(clamp01(-1.0), 0.0);
        assert_eq!(clamp01(2.0), 1.0);
        assert_eq!(clamp01(0.25), 0.25);
    }

    #[test]
    fn max_channel_picks_brightest() {
        let img =
            Image::from_planes(2, 1, &[vec![0.1, 0.9], vec![0.5, 0.2], vec![0.3, 0.4]]).unwrap();
        assert_eq!(img.max_channel(), vec![0.5, 0.9]);
    }
}
