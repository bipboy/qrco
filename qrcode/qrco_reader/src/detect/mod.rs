//! Detection layer: locate and read a QR symbol from a grayscale image.
//!
//! Pipeline: binarize (Otsu, then adaptive Sauvola) → find finder patterns →
//! locate the symbol (corners, version, alignment, perspective transform) →
//! sample the module grid → decode. Both polarities (dark-on-light and
//! light-on-dark) and both finder handedness options are tried, so rotated and
//! colour-inverted renders read without special-casing.

mod binarize;
mod contour;
mod finder;
mod image;
mod locate;
mod perspective;
mod sample;

pub use binarize::{BinaryImage, binarize_otsu, binarize_sauvola};
pub use image::{GrayImage, luma_from_rgba};

use binarize::otsu_threshold;
use contour::find_finders_contour;
use finder::{Finder, find_finders};
use qrco_core::spec::blocks::block_layout;

use crate::reader::{Decoded, decode_matrix_with_erasures};

#[cfg(test)]
mod synth;

/// Confidence below this (normalized `|luma − threshold|`) marks a module as an
/// ambiguous, low-confidence read - a Reed-Solomon erasure hint.
const ERASURE_CONFIDENCE: f32 = 0.12;

/// Errors from the detection layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DetectError {
    /// Buffer length does not match the stated dimensions.
    BadDimensions { expected: usize, got: usize },
    /// No decodable QR symbol was found in the image.
    NotDecodable,
}

impl core::fmt::Display for DetectError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DetectError::BadDimensions { expected, got } => {
                write!(f, "bad dimensions: expected {expected} bytes, got {got}")
            }
            DetectError::NotDecodable => write!(f, "no decodable QR symbol found"),
        }
    }
}

impl std::error::Error for DetectError {}

/// Quality metrics measured during detection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DetectQuality {
    /// Mean luma of light modules (0–255).
    pub light_mean: f32,
    /// Mean luma of dark modules (0–255).
    pub dark_mean: f32,
    /// WCAG-style contrast ratio between light and dark module means.
    pub contrast_ratio: f32,
    /// Fraction of error-correction budget left unused (1.0 = pristine).
    pub ecc_headroom: f32,
}

/// A successful detection: the sampled matrix, the decoded data, and quality.
#[derive(Debug, Clone)]
pub struct Detection {
    /// The decoded symbol.
    pub decoded: Decoded,
    /// Quality metrics for the read.
    pub quality: DetectQuality,
}

/// Detect and decode a QR symbol from a grayscale image.
pub fn decode_image(gray: &GrayImage) -> Result<Detection, DetectError> {
    let min_dim = gray.width.min(gray.height);
    let window = ((min_dim / 16) | 1).max(15);
    // Dark/light midpoint and half-separation, used to score per-module
    // confidence (erasure hints); binarization itself may be adaptive.
    let (dark_mean, light_mean) = class_means(gray);
    let mid = (dark_mean + light_mean) / 2.0;
    let scale = ((light_mean - dark_mean) / 2.0).max(1.0);

    // Binarization variants, in order of preference: global Otsu (clean flat
    // renders), then adaptive Sauvola at two window sizes - the smaller tracks
    // fine local variation, the larger spans enough modules to keep contrast in
    // low-variance regions under a strong lighting gradient.
    let window2 = ((min_dim / 8) | 1).max(window + 2);
    let variants = [
        binarize_otsu(gray),
        binarize_sauvola(gray, window, 0.3),
        binarize_sauvola(gray, window2, 0.2),
    ];

    for base in &variants {
        for inverted in [false, true] {
            let b = if inverted { invert(base) } else { base.clone() };
            // Run-length scan (fast, axis-aligned squares) plus the
            // shape-agnostic concentric-component detector (stylized, rotated,
            // hand-drawn). Merging gives coverage of arbitrary finder artwork.
            let finders = merge_finders(find_finders(&b), find_finders_contour(&b));
            if finders.len() < 3 {
                continue;
            }
            if let Some(decoded) = try_finders(&b, gray, mid, scale, &finders) {
                let quality = measure_quality(gray, &decoded);
                return Ok(Detection { decoded, quality });
            }
        }
    }

    Err(DetectError::NotDecodable)
}

/// Combine run-length and contour finder candidates, dropping contour hits that
/// coincide with a run-length hit (the latter carries a more precise module
/// size). Result is sorted strongest-first for the triple search.
fn merge_finders(run_length: Vec<Finder>, contour: Vec<Finder>) -> Vec<Finder> {
    let mut merged = run_length;
    for c in contour {
        let dup = merged.iter().any(|f| {
            let near = 3.0 * f.module.max(c.module);
            (f.x - c.x).abs() <= near && (f.y - c.y).abs() <= near
        });
        if !dup {
            merged.push(c);
        }
    }
    merged.sort_by_key(|f| std::cmp::Reverse(f.count));
    merged
}

/// Try triples from the strongest finder candidates until one decodes. Each
/// sampled grid carries a confidence map; low-confidence modules are passed to
/// the decoder as Reed-Solomon erasure hints.
fn try_finders(
    b: &BinaryImage,
    gray: &GrayImage,
    mid: f32,
    scale: f32,
    finders: &[Finder],
) -> Option<Decoded> {
    let n = finders.len().min(6);
    for i in 0..n {
        for j in (i + 1)..n {
            for k in (j + 1)..n {
                let triple = [finders[i], finders[j], finders[k]];
                for located in locate::candidates(b, &triple) {
                    if let Some(sampled) = sample::sample(b, gray, mid, scale, &located) {
                        let unreliable: Vec<bool> = sampled
                            .confidence
                            .iter()
                            .map(|&c| c < ERASURE_CONFIDENCE)
                            .collect();
                        if let Ok(decoded) =
                            decode_matrix_with_erasures(&sampled.matrix, &unreliable)
                        {
                            return Some(decoded);
                        }
                    }
                }
            }
        }
    }
    None
}

/// Flip every bit (dark↔light) for the opposite polarity.
fn invert(b: &BinaryImage) -> BinaryImage {
    let mut out = b.clone();
    for bit in out.bits.iter_mut() {
        *bit = !*bit;
    }
    out
}

/// Dark and light class means via global Otsu classification.
fn class_means(gray: &GrayImage) -> (f32, f32) {
    let t = otsu_threshold(gray) as u32;
    let mut dark_sum = 0u64;
    let mut dark_n = 0u64;
    let mut light_sum = 0u64;
    let mut light_n = 0u64;
    for &p in &gray.data {
        if (p as u32) <= t {
            dark_sum += p as u64;
            dark_n += 1;
        } else {
            light_sum += p as u64;
            light_n += 1;
        }
    }
    let dark_mean = if dark_n > 0 {
        dark_sum as f32 / dark_n as f32
    } else {
        0.0
    };
    let light_mean = if light_n > 0 {
        light_sum as f32 / light_n as f32
    } else {
        255.0
    };
    (dark_mean, light_mean)
}

/// WCAG-style luma contrast ratio between the light and dark classes. Exposed
/// so a validator can assess a render's contrast even when it fails to decode.
pub fn contrast(gray: &GrayImage) -> f32 {
    let (dark_mean, light_mean) = class_means(gray);
    let l1 = (light_mean / 255.0) + 0.05;
    let l2 = (dark_mean / 255.0) + 0.05;
    l1 / l2
}

/// Measure contrast (re-binarizing the grayscale by Otsu) and ECC headroom.
fn measure_quality(gray: &GrayImage, decoded: &Decoded) -> DetectQuality {
    let (dark_mean, light_mean) = class_means(gray);
    // WCAG contrast on normalized luma (rough; not gamma-corrected).
    let l1 = (light_mean / 255.0) + 0.05;
    let l2 = (dark_mean / 255.0) + 0.05;
    let contrast_ratio = l1 / l2;

    // ECC headroom from the decoded block layout.
    let layout = block_layout(decoded.version, decoded.ecc);
    let correctable = layout.num_blocks * (layout.ec_per_block / 2);
    let ecc_headroom = if correctable > 0 {
        1.0 - (decoded.ecc_stats.errors_corrected as f32 / correctable as f32)
    } else {
        1.0
    };

    DetectQuality {
        light_mean,
        dark_mean,
        contrast_ratio,
        ecc_headroom: ecc_headroom.clamp(0.0, 1.0),
    }
}
