//! Synthetic test data: a clear scene, the same scene degraded by an underwater
//! image-formation model, and an independent well-lit reference image for colour transfer.
//!
//! Degradation: `I_c = J_c · t_c + B_c · (1 − t_c)`, `t_c = exp(−β_c · d)`, with red
//! attenuated much faster than green and blue and a blue-green background light `B`.

use crate::error::Result;
use crate::image::{clamp01, Image};

/// Clear scene, degraded version and reference image.
pub struct SyntheticSet {
    /// Ground truth (clear scene).
    pub clear: Image,
    /// Underwater-degraded input.
    pub degraded: Image,
    /// Independent well-lit reference for colour transfer.
    pub reference: Image,
}

/// Small deterministic PRNG (xorshift32) so the data is reproducible without dependencies.
struct Rng(u32);

impl Rng {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// Smooth value noise in [0, 1] on a grid of `cell` pixels.
fn value_noise(w: usize, h: usize, cell: usize, rng: &mut Rng) -> Vec<f32> {
    let gw = w / cell + 2;
    let gh = h / cell + 2;
    let grid: Vec<f32> = (0..gw * gh).map(|_| rng.next_f32()).collect();
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let (gx, gy) = (x / cell, y / cell);
            let fx = smooth((x % cell) as f32 / cell as f32);
            let fy = smooth((y % cell) as f32 / cell as f32);
            let g = |i: usize, j: usize| grid[j * gw + i];
            let top = g(gx, gy) + (g(gx + 1, gy) - g(gx, gy)) * fx;
            let bot = g(gx, gy + 1) + (g(gx + 1, gy + 1) - g(gx, gy + 1)) * fx;
            out[y * w + x] = top + (bot - top) * fy;
        }
    }
    out
}

/// Colourful scene: sandy floor, rocks, coral-like blobs and striped "fish".
fn scene(w: usize, h: usize, seed: u32) -> Result<(Image, Vec<f32>)> {
    let mut rng = Rng(seed.max(1));
    let coarse = value_noise(w, h, (w / 6).max(4), &mut rng);
    let fine = value_noise(w, h, 4, &mut rng);
    let mut planes = vec![vec![0.0f32; w * h]; 3];
    let mut depth = vec![0.0f32; w * h];

    struct Blob {
        cx: f32,
        cy: f32,
        r: f32,
        color: [f32; 3],
        striped: bool,
    }
    let palette = [
        [0.95, 0.45, 0.10], // orange
        [0.85, 0.15, 0.20], // red
        [0.95, 0.85, 0.20], // yellow
        [0.60, 0.25, 0.70], // purple
        [0.20, 0.65, 0.35], // green
        [0.95, 0.95, 0.95], // white
    ];
    let blobs: Vec<Blob> = (0..9)
        .map(|k| Blob {
            cx: rng.next_f32() * w as f32,
            cy: (0.35 + 0.6 * rng.next_f32()) * h as f32,
            r: (0.05 + 0.08 * rng.next_f32()) * w.min(h) as f32 * 1.6,
            color: palette[k % palette.len()],
            striped: k % 3 == 0,
        })
        .collect();

    for y in 0..h {
        let fy = y as f32 / h as f32;
        for x in 0..w {
            let i = y * w + x;
            // Sand floor (bottom) fading into open water (top).
            let sand = [0.80, 0.70, 0.52];
            let water = [0.55, 0.62, 0.70];
            let t = (fy * 1.4 - 0.2).clamp(0.0, 1.0);
            let tex = 0.85 + 0.25 * coarse[i] + 0.12 * (fine[i] - 0.5);
            let mut c = [0.0f32; 3];
            for k in 0..3 {
                c[k] = (water[k] * (1.0 - t) + sand[k] * t) * tex;
            }
            // Scene depth: far at the top, near at the bottom.
            let mut d = 1.0 - 0.75 * fy;
            for b in &blobs {
                let (dx, dy) = (x as f32 - b.cx, (y as f32 - b.cy) * 1.3);
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < b.r {
                    let shade = 0.75 + 0.25 * (1.0 - dist / b.r);
                    let stripe = if b.striped && ((x as f32 / 6.0) as i32) % 2 == 0 {
                        0.25
                    } else {
                        1.0
                    };
                    for (ck, &bk) in c.iter_mut().zip(&b.color) {
                        *ck = bk * shade * stripe * (0.9 + 0.2 * fine[i]);
                    }
                    d = d.min(0.35 + 0.3 * fy);
                }
            }
            for k in 0..3 {
                planes[k][i] = clamp01(c[k]);
            }
            depth[i] = d;
        }
    }
    Ok((Image::from_planes(w, h, &planes)?, depth))
}

/// Generate a reproducible synthetic set of size `w × h`.
pub fn generate(w: usize, h: usize, seed: u32) -> Result<SyntheticSet> {
    let (clear, depth) = scene(w, h, seed)?;
    let (reference, _) = scene(w, h, seed.wrapping_mul(7_919).wrapping_add(17))?;

    // Attenuation coefficients (per unit depth) and background light.
    let beta = [2.2f32, 0.55, 0.45];
    let background = [0.05f32, 0.42, 0.38];
    let mut rng = Rng(seed.wrapping_add(99).max(1));
    let n = w * h;
    let mut planes = vec![vec![0.0f32; n]; 3];
    for c in 0..3 {
        let j = clear.plane(c);
        for i in 0..n {
            let t = (-beta[c] * depth[i]).exp();
            let noise = (rng.next_f32() - 0.5) * 0.02;
            planes[c][i] = clamp01(j[i] * t + background[c] * (1.0 - t) + noise);
        }
    }
    let degraded = Image::from_planes(w, h, &planes)?;
    Ok(SyntheticSet {
        clear,
        degraded,
        reference,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_green_cast() {
        let a = generate(64, 48, 7).unwrap();
        let b = generate(64, 48, 7).unwrap();
        assert_eq!(a.degraded.data(), b.degraded.data());
        let mean = |img: &Image, c: usize| img.plane(c).iter().sum::<f32>() / img.pixels() as f32;
        // Red is strongly attenuated in the degraded image.
        assert!(mean(&a.degraded, 0) < 0.6 * mean(&a.degraded, 1));
        assert!(mean(&a.clear, 0) > 0.8 * mean(&a.clear, 1));
    }
}
