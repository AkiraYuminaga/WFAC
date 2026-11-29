//! Section III-C-1: global contrast enhancement (Eq. 7–10).
//!
//! * `I_G = I_CC^γ` (Eq. 7).
//! * Bright channel `I_l^G = max_c I_CC` (Eq. 8) as the initial scene illumination.
//! * Structure-aware smoothing of the illumination (Eq. 9):
//!
//!   `argmin_T Σ (T − I_l^G)² + k Σ_x Σ_d M_d(x) (∇_d T)² / (|∇_d T| + ε)`
//!
//!   solved by iteratively re-weighted least squares: with the weights frozen, the problem is
//!   the sparse SPD system `(I + k Dᵀ W D) T = I_l^G`, solved with Jacobi-preconditioned
//!   conjugate gradients. `M_d = 1 / (|G_σ ∗ ∇_d I_l^G| + ε)` follows the paper's text: a
//!   window whose gradients agree in direction (a real edge) gets a small weight, a window of
//!   texture (gradients cancel) gets a large weight and is smoothed away.
//! * Weight map `I_W = T^μ` and fusion `I_global = I_W·I_CC + (1 − I_W)·I_G` (Eq. 10).

use crate::error::{in_range, Result, WfacError};
use crate::filters::{forward_gradients, gaussian_blur};
use crate::image::{clamp01, Image};

/// Parameters of the global contrast step. Only γ is given in the paper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlobalContrastParams {
    /// γ of Eq. 7 (paper: 1.4).
    pub gamma: f32,
    /// μ of `I_W = T^μ`, controls the enhancement degree.
    pub mu: f32,
    /// k of Eq. 9, smoothness weight.
    pub lambda: f32,
    /// σ of the Gaussian window used for `M_d`.
    pub sigma: f32,
    /// ε of Eq. 9.
    pub epsilon: f32,
    /// Outer re-weighting iterations (1–20).
    pub irls_iterations: usize,
    /// Maximum conjugate-gradient iterations per solve.
    pub cg_max_iterations: usize,
    /// Relative residual at which CG stops. 3e-3 keeps `T` within ~0.001 of a tight solve
    /// (well under one grey level) at less than half the cost (see `examples/bench.rs`).
    pub cg_tolerance: f32,
}

impl Default for GlobalContrastParams {
    fn default() -> Self {
        GlobalContrastParams {
            gamma: 1.4,
            mu: 1.0,
            lambda: 0.15,
            sigma: 2.0,
            epsilon: 0.01,
            irls_iterations: 2,
            cg_max_iterations: 300,
            cg_tolerance: 3e-3,
        }
    }
}

impl GlobalContrastParams {
    /// Reject NaN / out-of-range values.
    pub fn validate(&self) -> Result<()> {
        // Upper bounds keep `lambda · M / (|∇T| + ε) ≤ 100 / ε²` far below f32::MAX.
        if in_range(self.gamma, 0.01, 10.0)
            && in_range(self.mu, 0.01, 10.0)
            && in_range(self.lambda, 0.0, 100.0)
            && in_range(self.sigma, 0.0, 50.0)
            && in_range(self.epsilon, 1e-4, 1.0)
            && in_range(self.cg_tolerance, 1e-8, 1.0)
            && (1..=20).contains(&self.irls_iterations)
            && self.cg_max_iterations <= 10_000
        {
            Ok(())
        } else {
            Err(WfacError::InvalidParameter)
        }
    }
}

/// Intermediate results of the global contrast step.
pub struct GlobalContrast {
    /// `I_l^G`, the bright channel.
    pub bright: Vec<f32>,
    /// `T`, the refined illumination.
    pub illumination: Vec<f32>,
    /// `I_W = T^μ`.
    pub weight: Vec<f32>,
    /// `I_G = I_CC^γ`.
    pub gamma_corrected: Image,
    /// `I_global`.
    pub enhanced: Image,
}

/// Sparse operator `A = I + k·Dᵀ W D` on a 4-connected grid, weights per edge.
struct SmoothnessOperator {
    w: usize,
    h: usize,
    /// `k · w_h(x)` for the edge between x and x+1 (0 on the last column).
    wx: Vec<f32>,
    /// `k · w_v(x)` for the edge between x and x+w (0 on the last row).
    wy: Vec<f32>,
}

impl SmoothnessOperator {
    fn apply(&self, t: &[f32], out: &mut [f32]) {
        let (w, h) = (self.w, self.h);
        out.copy_from_slice(t);
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if x + 1 < w {
                    let f = self.wx[i] * (t[i] - t[i + 1]);
                    out[i] += f;
                    out[i + 1] -= f;
                }
                if y + 1 < h {
                    let f = self.wy[i] * (t[i] - t[i + w]);
                    out[i] += f;
                    out[i + w] -= f;
                }
            }
        }
    }

    fn diagonal(&self) -> Vec<f32> {
        let (w, h) = (self.w, self.h);
        let mut d = vec![1.0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if x + 1 < w {
                    d[i] += self.wx[i];
                    d[i + 1] += self.wx[i];
                }
                if y + 1 < h {
                    d[i] += self.wy[i];
                    d[i + w] += self.wy[i];
                }
            }
        }
        d
    }
}

fn dot(a: &[f32], b: &[f32]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| f64::from(x) * f64::from(y))
        .sum()
}

/// Jacobi-preconditioned conjugate gradients for `A x = b`, starting from `x`.
/// Returns the number of iterations performed.
fn conjugate_gradient(
    a: &SmoothnessOperator,
    b: &[f32],
    x: &mut [f32],
    max_iter: usize,
    tol: f32,
) -> usize {
    let n = b.len();
    let inv_diag: Vec<f32> = a.diagonal().iter().map(|&d| 1.0 / d).collect();
    let mut ax = vec![0.0f32; n];
    a.apply(x, &mut ax);
    let mut r: Vec<f32> = b.iter().zip(&ax).map(|(&bi, &ai)| bi - ai).collect();
    let mut z: Vec<f32> = r.iter().zip(&inv_diag).map(|(&ri, &di)| ri * di).collect();
    let mut p = z.clone();
    let mut rz = dot(&r, &z);
    let b_norm = dot(b, b).sqrt().max(1e-12);
    let mut ap = vec![0.0f32; n];
    for it in 0..max_iter {
        if dot(&r, &r).sqrt() / b_norm < f64::from(tol) {
            return it;
        }
        a.apply(&p, &mut ap);
        let pap = dot(&p, &ap);
        // A is SPD, so pap > 0 in exact arithmetic; stop instead of stepping with NaN/∞.
        if !pap.is_finite() || pap <= 0.0 {
            return it;
        }
        let alpha = (rz / pap) as f32;
        if !alpha.is_finite() {
            return it;
        }
        for i in 0..n {
            x[i] += alpha * p[i];
            r[i] -= alpha * ap[i];
        }
        for i in 0..n {
            z[i] = r[i] * inv_diag[i];
        }
        let rz_new = dot(&r, &z);
        if !rz_new.is_finite() {
            return it + 1;
        }
        let beta = (rz_new / rz.max(1e-30)) as f32;
        if !beta.is_finite() {
            return it + 1;
        }
        rz = rz_new;
        for i in 0..n {
            p[i] = z[i] + beta * p[i];
        }
    }
    max_iter
}

/// Solve Eq. 9 for the illumination map `T`.
pub fn estimate_illumination(
    bright: &[f32],
    w: usize,
    h: usize,
    p: &GlobalContrastParams,
) -> Vec<f32> {
    let (gx, gy) = forward_gradients(bright, w, h);
    let (sx, sy) = (
        gaussian_blur(&gx, w, h, p.sigma),
        gaussian_blur(&gy, w, h, p.sigma),
    );
    let mx: Vec<f32> = sx.iter().map(|&g| 1.0 / (g.abs() + p.epsilon)).collect();
    let my: Vec<f32> = sy.iter().map(|&g| 1.0 / (g.abs() + p.epsilon)).collect();

    let mut t = bright.to_vec();
    for _ in 0..p.irls_iterations {
        let (tx, ty) = forward_gradients(&t, w, h);
        let wx = mx
            .iter()
            .zip(&tx)
            .map(|(&m, &g)| p.lambda * m / (g.abs() + p.epsilon))
            .collect();
        let wy = my
            .iter()
            .zip(&ty)
            .map(|(&m, &g)| p.lambda * m / (g.abs() + p.epsilon))
            .collect();
        let op = SmoothnessOperator { w, h, wx, wy };
        conjugate_gradient(&op, bright, &mut t, p.cg_max_iterations, p.cg_tolerance);
    }
    // Last line of defence: never let a numerical failure leak NaN into the output.
    if t.iter().any(|v| !v.is_finite()) {
        t = bright.to_vec();
    }
    for v in &mut t {
        *v = clamp01(*v);
    }
    t
}

/// Full global contrast enhancement (Eq. 7–10).
pub fn global_contrast(cc: &Image, p: &GlobalContrastParams) -> Result<GlobalContrast> {
    p.validate()?;
    cc.require_rgb()?;
    let (w, h) = (cc.width(), cc.height());
    let bright = cc.max_channel();
    let illumination = estimate_illumination(&bright, w, h, p);
    let weight: Vec<f32> = illumination
        .iter()
        .map(|&t| clamp01(t.powf(p.mu)))
        .collect();

    let mut gamma_corrected = Image::new(w, h, 3)?;
    let mut enhanced = Image::new(w, h, 3)?;
    for c in 0..3 {
        let src = cc.plane(c);
        let g: Vec<f32> = src.iter().map(|&v| clamp01(v).powf(p.gamma)).collect();
        let out = enhanced.plane_mut(c);
        for i in 0..w * h {
            out[i] = clamp01(weight[i] * src[i] + (1.0 - weight[i]) * g[i]);
        }
        gamma_corrected.plane_mut(c).copy_from_slice(&g);
    }
    Ok(GlobalContrast {
        bright,
        illumination,
        weight,
        gamma_corrected,
        enhanced,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cg_solves_system() {
        let (w, h) = (12, 9);
        let b: Vec<f32> = (0..w * h).map(|i| ((i * 13) % 17) as f32 / 17.0).collect();
        let wx = vec![0.8f32; w * h];
        let wy = vec![0.5f32; w * h];
        let op = SmoothnessOperator { w, h, wx, wy };
        let mut x = vec![0.0f32; w * h];
        conjugate_gradient(&op, &b, &mut x, 500, 1e-6);
        let mut ax = vec![0.0f32; w * h];
        op.apply(&x, &mut ax);
        for (a, bb) in ax.iter().zip(&b) {
            assert!((a - bb).abs() < 1e-4);
        }
    }

    #[test]
    fn operator_is_symmetric() {
        let (w, h) = (5, 4);
        let op = SmoothnessOperator {
            w,
            h,
            wx: (0..w * h).map(|i| (i % 3) as f32 * 0.4).collect(),
            wy: (0..w * h).map(|i| (i % 5) as f32 * 0.3).collect(),
        };
        let u: Vec<f32> = (0..w * h).map(|i| (i as f32 * 0.37).sin()).collect();
        let v: Vec<f32> = (0..w * h).map(|i| (i as f32 * 0.91).cos()).collect();
        let (mut au, mut av) = (vec![0.0; w * h], vec![0.0; w * h]);
        op.apply(&u, &mut au);
        op.apply(&v, &mut av);
        assert!((dot(&au, &v) - dot(&u, &av)).abs() < 1e-4);
    }

    #[test]
    fn constant_illumination_is_unchanged() {
        let bright = vec![0.6f32; 10 * 8];
        let t = estimate_illumination(&bright, 10, 8, &GlobalContrastParams::default());
        assert!(t.iter().all(|&v| (v - 0.6).abs() < 1e-4));
    }

    #[test]
    fn illumination_smooths_texture_but_keeps_step() {
        // Left half dark, right half bright, plus fine checkerboard texture.
        let (w, h) = (32, 16);
        let bright: Vec<f32> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let base = if x < w / 2 { 0.2 } else { 0.8 };
                base + if (x + y) % 2 == 0 { 0.04 } else { -0.04 }
            })
            .collect();
        let t = estimate_illumination(&bright, w, h, &GlobalContrastParams::default());
        let row = 8 * w;
        // Texture removed inside each half...
        assert!((t[row + 4] - t[row + 5]).abs() < 0.03);
        // ...while the step between halves survives.
        assert!(t[row + w - 4] - t[row + 3] > 0.4);
    }

    #[test]
    fn output_in_range() {
        let cc =
            Image::from_planar(6, 5, 3, (0..90).map(|i| (i % 10) as f32 / 9.0).collect()).unwrap();
        let g = global_contrast(&cc, &GlobalContrastParams::default()).unwrap();
        assert!(g.enhanced.data().iter().all(|&v| (0.0..=1.0).contains(&v)));
        assert!(g.weight.iter().all(|&v| (0.0..=1.0).contains(&v)));
    }
}
