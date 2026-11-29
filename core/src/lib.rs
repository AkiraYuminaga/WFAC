//! # wfac_core
//!
//! Rust implementation of
//! W. Zhang, Q. Liu, H. Lu, J. Wang, J. Liang, "Underwater Image Enhancement via Wavelet
//! Decomposition Fusion of Advantage Contrast", *IEEE TCSVT*, 35(8):7807–7820, 2025.
//!
//! Pipeline (Fig. 2 of the paper):
//!
//! ```text
//! raw ──► colour transfer compensation (III-B) ──► I_CC ──┬─► global contrast (III-C-1) ──┐
//!                                                          └─► local contrast  (III-C-2) ──┴─► wavelet fusion (III-D) ──► output
//! ```
//!
//! Safety design:
//! * The crate denies `unsafe_code`; only [`ffi`] opts out, and every `unsafe` block there
//!   carries a `SAFETY` comment.
//! * No external dependencies.
//! * Index arithmetic that the FFI layer relies on is proved with Kani (`verification.rs`).

pub mod baselines;
pub mod color;
pub mod color_transfer;
pub mod error;
pub mod filters;
pub mod global_contrast;
pub mod image;
pub mod local_contrast;
pub mod metrics;
pub mod pipeline;
pub mod synthetic;
pub mod wavelet;

#[allow(unsafe_code)]
pub mod ffi;

#[cfg(kani)]
mod verification;

pub use error::{Result, WfacError};
pub use image::Image;
pub use pipeline::{enhance, Modules, WfacParams, WfacResult};
