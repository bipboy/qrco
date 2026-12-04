#![deny(unreachable_pub)]
#![deny(unsafe_code)]
//! # qrco_validator
//!
//! Answers a single product question: *will this styled QR actually scan, and
//! if it's marginal, why?* It runs the real detector ([`qrco_reader::detect`])
//! over a rendered luma image and turns the outcome into an actionable
//! [`ValidationReport`] - scannability, payload match, measured contrast, ECC
//! headroom, logo coverage, plus human-facing [`Warning`]s.
//!
//! The validator is intentionally rendering-agnostic: it takes raw luma plus a
//! small [`DesignMeta`] describing facts the design layer already knows (logo
//! size, how far the chosen finder shape strays from a plain square). It does
//! not reverse-engineer those from pixels.
//!
//! ```ignore
//! let report = validate(&luma, w, h, b"https://example.com", &DesignMeta::default());
//! if !report.scannable { /* surface report.warnings in the editor */ }
//! ```

use qrco_core::spec::blocks::{block_layout, total_codewords};
use qrco_core::{Ecc, Version};
use qrco_reader::detect::{GrayImage, contrast, decode_image, luma_from_rgba};
use serde::{Deserialize, Serialize};

#[cfg(target_arch = "wasm32")]
pub mod wasm;

/// Below this WCAG-style ratio, dark/light separation is too weak to rely on,
/// and we warn (`LowContrast`). A code here is marginal but may still scan.
const MIN_CONTRAST: f32 = 3.0;
/// Hard real-world floor. The reference detector runs on a pristine, noiseless
/// raster, so it happily separates two near-identical luma classes and decodes
/// - but a phone camera, with sensor noise, JPEG and ambient light, cannot. Any
/// render whose contrast is below this is declared *not scannable* regardless of
/// the in-memory decode: a clean decode here is not evidence a camera can repeat
/// it. Conservative on purpose - between this and [`MIN_CONTRAST`] is "marginal".
const MIN_SCANNABLE_CONTRAST: f32 = 2.0;
/// Below this fraction of unused ECC budget, the read is barely holding on.
const LOW_ECC_HEADROOM: f32 = 0.25;
/// Finder-shape risk at or above this is considered when explaining a *failed*
/// or marginal read. It is never a standalone, a-priori warning: stylized and
/// hand-drawn finders scan fine, so shape alone is not a problem.
const RISKY_FINDER: f32 = 0.6;

/// Facts about the rendered design that the editor knows precisely and the
/// validator should not try to infer from pixels.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignMeta {
    /// Center logo extent as a fraction of the symbol's side length (0–1), if a
    /// logo is present. The covered *area* is the square of this.
    pub logo_fraction: Option<f32>,
    /// How far the chosen finder shape deviates from a standard square: 0 for a
    /// plain square, up to 1 for shapes that distort the 1:1:3:1:1 signature
    /// (e.g. sharp rhombus). Supplied by the design layer.
    pub finder_shape_risk: Option<f32>,
}

/// A single advisory about a scannability risk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Warning {
    /// The detector could not read the symbol at all.
    NotScannable,
    /// It decoded, but to something other than the expected payload.
    PayloadMismatch,
    /// Dark/light contrast is below the comfortable threshold.
    LowContrast { ratio: f32 },
    /// Error correction is nearly exhausted; little margin for real-world wear.
    EccNearlyExhausted { headroom: f32 },
    /// The center logo covers more of the symbol than ECC can reconstruct.
    LogoExceedsEccBudget { logo_area: f32, ecc_budget: f32 },
    /// A likely contributing cause of a *failed or marginal* read: the finder
    /// shape strays far from a square. Only emitted alongside an actual problem,
    /// never for a code that decodes comfortably.
    RiskyFinderShape { risk: f32 },
}

/// The result of validating a rendered QR raster.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationReport {
    /// Whether the detector decoded any QR symbol.
    pub scannable: bool,
    /// Whether the decoded payload equals the expected bytes.
    pub decoded_matches: bool,
    /// The decoded payload as text, when it decoded and was valid UTF-8. Lets
    /// the editor show exactly what the detector read.
    pub decoded_text: Option<String>,
    /// Symbol version (1–40) when decoded.
    pub version: Option<u8>,
    /// Error-correction level when decoded.
    pub ecc: Option<Ecc>,
    /// WCAG-style contrast ratio between light and dark (always measured).
    pub contrast: f32,
    /// Fraction of ECC budget left unused (1.0 = pristine), when decoded.
    pub ecc_headroom: Option<f32>,
    /// Logo coverage as an area fraction of the symbol, from [`DesignMeta`].
    pub logo_coverage: Option<f32>,
    /// Ordered advisories; empty means a clean, comfortable read.
    pub warnings: Vec<Warning>,
}

/// Validate an RGBA8 buffer (convenience wrapper over [`validate`]).
pub fn validate_rgba(
    rgba: &[u8],
    width: usize,
    height: usize,
    expected: &[u8],
    design: &DesignMeta,
) -> ValidationReport {
    match luma_from_rgba(rgba, width, height) {
        Ok(gray) => validate_gray(&gray, expected, design),
        Err(_) => not_scannable_report(0.0, design),
    }
}

/// Validate a grayscale (luma) buffer.
pub fn validate(
    luma: &[u8],
    width: usize,
    height: usize,
    expected: &[u8],
    design: &DesignMeta,
) -> ValidationReport {
    match GrayImage::new(width, height, luma.to_vec()) {
        Ok(gray) => validate_gray(&gray, expected, design),
        Err(_) => not_scannable_report(0.0, design),
    }
}

/// Core validation over a prepared [`GrayImage`].
fn validate_gray(gray: &GrayImage, expected: &[u8], design: &DesignMeta) -> ValidationReport {
    let contrast_ratio = contrast(gray);
    let logo_coverage = design.logo_fraction.map(|f| f * f);
    // A finder shape only counts against us when it actually correlates with a
    // problem (see below) - not a priori. The detector reads stylized and even
    // hand-drawn finders, so most non-square shapes scan fine; flagging them
    // up front would just cry wolf.
    let risky_finder = design.finder_shape_risk.filter(|&r| r >= RISKY_FINDER);

    let mut warnings = Vec::new();
    if contrast_ratio < MIN_CONTRAST {
        warnings.push(Warning::LowContrast {
            ratio: contrast_ratio,
        });
    }

    match decode_image(gray) {
        Ok(det) => {
            let decoded_matches = det.decoded.bytes == expected;
            // The reference detector decoded a pristine raster - but that only
            // means a camera *might* scan it. Below the hard contrast floor it
            // definitely won't, so we override the verdict to not-scannable and
            // lead with that, even though `version`/`ecc`/`decoded_matches` still
            // report what the ideal decoder saw.
            let scannable = contrast_ratio >= MIN_SCANNABLE_CONTRAST;
            if !scannable {
                warnings.insert(0, Warning::NotScannable);
            }
            if !decoded_matches {
                warnings.push(Warning::PayloadMismatch);
            }
            let marginal = det.quality.ecc_headroom < LOW_ECC_HEADROOM;
            if marginal {
                warnings.push(Warning::EccNearlyExhausted {
                    headroom: det.quality.ecc_headroom,
                });
            }
            if let Some(area) = logo_coverage {
                let budget = ecc_budget_fraction(det.decoded.version.value(), det.decoded.ecc);
                if area > budget {
                    warnings.push(Warning::LogoExceedsEccBudget {
                        logo_area: area,
                        ecc_budget: budget,
                    });
                }
            }
            // Surface the finder shape as a likely contributing cause of any read
            // that is not comfortable - marginal ECC, or contrast too low to scan
            // in practice - but never on a clean, comfortably scannable decode.
            if (marginal || !scannable)
                && let Some(risk) = risky_finder
            {
                warnings.push(Warning::RiskyFinderShape { risk });
            }
            ValidationReport {
                scannable,
                decoded_matches,
                version: Some(det.decoded.version.value()),
                ecc: Some(det.decoded.ecc),
                contrast: det.quality.contrast_ratio,
                ecc_headroom: Some(det.quality.ecc_headroom),
                logo_coverage,
                warnings,
                decoded_text: String::from_utf8(det.decoded.bytes).ok(),
            }
        }
        Err(_) => {
            warnings.insert(0, Warning::NotScannable);
            // It does not scan at all; an extreme finder shape is a plausible
            // culprit worth pointing at.
            if let Some(risk) = risky_finder {
                warnings.push(Warning::RiskyFinderShape { risk });
            }
            ValidationReport {
                scannable: false,
                decoded_matches: false,
                version: None,
                ecc: None,
                contrast: contrast_ratio,
                ecc_headroom: None,
                logo_coverage,
                warnings,
                decoded_text: None,
            }
        }
    }
}

/// Report for the degenerate case where the buffer is unusable up front.
fn not_scannable_report(contrast_ratio: f32, design: &DesignMeta) -> ValidationReport {
    ValidationReport {
        scannable: false,
        decoded_matches: false,
        version: None,
        ecc: None,
        contrast: contrast_ratio,
        ecc_headroom: None,
        logo_coverage: design.logo_fraction.map(|f| f * f),
        warnings: vec![Warning::NotScannable],
        decoded_text: None,
    }
}

/// Fraction of the symbol's codewords the error correction could reconstruct -
/// i.e. the largest contiguous obstruction (logo) ECC can paper over.
fn ecc_budget_fraction(version: u8, ecc: Ecc) -> f32 {
    let Some(v) = Version::try_new(version) else {
        return 0.0;
    };
    let layout = block_layout(v, ecc);
    let correctable = layout.num_blocks * (layout.ec_per_block / 2);
    let total = total_codewords(v);
    if total == 0 {
        0.0
    } else {
        correctable as f32 / total as f32
    }
}
