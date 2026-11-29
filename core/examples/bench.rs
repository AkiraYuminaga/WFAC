//! Rough timing of each stage: `cargo run --release --example bench`.

use std::time::Instant;
use wfac_core::color_transfer::{color_correct, ColorTransferParams};
use wfac_core::filters::gaussian_blur;
use wfac_core::global_contrast::{estimate_illumination, global_contrast, GlobalContrastParams};
use wfac_core::local_contrast::{local_contrast, LocalContrastParams};
use wfac_core::synthetic::generate;

fn time<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let t = Instant::now();
    let r = f();
    println!("{name:<36}{:>8.1} ms", t.elapsed().as_secs_f64() * 1000.0);
    r
}

fn main() {
    let s = time("synthetic 512x384", || generate(512, 384, 7).unwrap());
    let plane = s.degraded.plane(0).to_vec();
    time("gaussian blur sigma=2 (1ch)", || {
        gaussian_blur(&plane, 512, 384, 2.0)
    });
    let cc = time("colour correction", || {
        color_correct(&s.degraded, &s.reference, &ColorTransferParams::default()).unwrap()
    });
    time("global contrast", || {
        global_contrast(&cc.corrected, &GlobalContrastParams::default()).unwrap()
    });
    time("local contrast", || {
        local_contrast(&cc.corrected, &LocalContrastParams::default()).unwrap()
    });

    // Illumination solver: accuracy vs. CG tolerance (reference = very tight solve).
    let bright = cc.corrected.max_channel();
    let tight = GlobalContrastParams {
        cg_tolerance: 1e-6,
        cg_max_iterations: 5000,
        ..Default::default()
    };
    let reference = time("illumination tol 1e-6", || {
        estimate_illumination(&bright, 512, 384, &tight)
    });
    for tol in [1e-4f32, 1e-3, 3e-3] {
        let p = GlobalContrastParams {
            cg_tolerance: tol,
            ..Default::default()
        };
        let t = time(&format!("illumination tol {tol:e}"), || {
            estimate_illumination(&bright, 512, 384, &p)
        });
        let max_err = t
            .iter()
            .zip(&reference)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        println!("    max |T - T_ref| = {max_err:.4}");
    }
}
