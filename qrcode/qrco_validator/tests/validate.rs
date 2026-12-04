//! Validator behavior over real, rendered rasters and degenerate inputs.
//!
//! GPU-backed cases render genuine styled QR output (`qrco_render`) and check
//! the report; the rest exercise warning logic and the unscannable path without
//! a GPU. GPU cases skip cleanly when no adapter is present.

use qrco_core::{Ecc, encode_text};
use qrco_render::finder_patterns::{
    CustomFinderPath, CustomFinderPattern, FillRule, FinderPatternConfig,
};
use qrco_render::modules::{ModuleConfig, ModuleShape};
use qrco_render::{BorderWidth, QrcoRender};
use qrco_validator::{DesignMeta, Warning, validate, validate_rgba};

const PAYLOAD: &str = "https://bipboys.com";
const WHITE: (u8, u8, u8, u8) = (255, 255, 255, 255);
const NEAR_BLACK: (u8, u8, u8, u8) = (10, 10, 10, 255);

fn gpu_available() -> bool {
    let mut ctx = vello::util::RenderContext::new();
    pollster::block_on(ctx.device(None)).is_some()
}

fn base(qr: qrco_core::QrCode) -> QrcoRender<'static> {
    QrcoRender {
        resolution: Some((720, 720)),
        qr_code: qr,
        background_color: Some(&WHITE),
        gradient_color: None,
        border_width: BorderWidth::new(3),
        tl_fp_config: None,
        bl_fp_config: None,
        tr_fp_config: None,
        md_config: None,
        center_image: None,
        center_image_size_percent: None,
        center_image_border_width: None,
    }
}

fn render(r: &QrcoRender) -> (Vec<u8>, usize, usize) {
    let (rgba, w, h) = r.render().into_rgba_buffer();
    (rgba, w as usize, h as usize)
}

#[test]
fn clean_render_is_clean() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    let qr = encode_text(PAYLOAD, Ecc::Medium).unwrap();
    let (rgba, w, h) = render(&base(qr));
    let report = validate_rgba(&rgba, w, h, PAYLOAD.as_bytes(), &DesignMeta::default());

    assert!(report.scannable);
    assert!(report.decoded_matches);
    // The encoder boosts ECC to the highest level that fits, so don't pin the
    // exact level/version; just confirm they were read.
    assert!(report.version.is_some());
    assert!(report.ecc.is_some());
    assert!(report.contrast > 5.0, "contrast {}", report.contrast);
    assert!(
        report.warnings.is_empty(),
        "warnings: {:?}",
        report.warnings
    );
}

#[test]
fn low_contrast_render_warns() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    // Mid-gray modules on white: still decodable, but uncomfortably low contrast.
    let gray_modules = ModuleConfig {
        md_shape: Some(ModuleShape::Square),
        md_color: Some((120, 120, 120, 255)),
        md_corner_radius: Some(14.0),
    };
    let qr = encode_text(PAYLOAD, Ecc::Medium).unwrap();
    let mut r = base(qr);
    r.md_config = Some(&gray_modules);
    let (rgba, w, h) = render(&r);
    let report = validate_rgba(&rgba, w, h, PAYLOAD.as_bytes(), &DesignMeta::default());

    assert!(report.contrast < 3.0, "contrast {}", report.contrast);
    assert!(
        report
            .warnings
            .iter()
            .any(|w| matches!(w, Warning::LowContrast { .. })),
        "expected LowContrast, got {:?}",
        report.warnings
    );
}

#[test]
fn logo_warns_but_finder_shape_stays_quiet_when_scannable() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    // A decodable render with an oversized logo and a "risky" finder shape: the
    // structural logo-vs-ECC warning fires, but the finder shape must NOT - a
    // code that scans comfortably is not penalized for its eye shape.
    let qr = encode_text(PAYLOAD, Ecc::Low).unwrap();
    let (rgba, w, h) = render(&base(qr));
    let design = DesignMeta {
        logo_fraction: Some(0.9), // 0.81 area - far beyond any ECC budget
        finder_shape_risk: Some(0.8),
    };
    let report = validate_rgba(&rgba, w, h, PAYLOAD.as_bytes(), &design);

    assert!(report.scannable && report.decoded_matches);
    assert_eq!(report.logo_coverage, Some(0.9 * 0.9));
    assert!(
        report
            .warnings
            .iter()
            .any(|w| matches!(w, Warning::LogoExceedsEccBudget { .. })),
        "expected LogoExceedsEccBudget, got {:?}",
        report.warnings
    );
    assert!(
        !report
            .warnings
            .iter()
            .any(|w| matches!(w, Warning::RiskyFinderShape { .. })),
        "finder shape must not warn on a comfortably scannable code, got {:?}",
        report.warnings
    );
}

#[test]
fn finder_shape_flagged_only_when_unscannable() {
    // No GPU: a flat field never decodes. With a high finder-shape risk, the
    // shape is surfaced as a plausible cause *alongside* NotScannable.
    let luma = vec![200u8; 64 * 64];
    let design = DesignMeta {
        logo_fraction: None,
        finder_shape_risk: Some(0.8),
    };
    let report = validate(&luma, 64, 64, PAYLOAD.as_bytes(), &design);
    assert!(!report.scannable);
    assert!(report.warnings.contains(&Warning::NotScannable));
    assert!(
        report
            .warnings
            .iter()
            .any(|w| matches!(w, Warning::RiskyFinderShape { .. })),
        "expected RiskyFinderShape as a cause of the failed read, got {:?}",
        report.warnings
    );
}

#[test]
fn very_low_contrast_render_not_scannable() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    // Near-black modules on a near-black background: the pristine reference
    // detector still separates the two luma classes and decodes, but the WCAG
    // contrast is below the hard floor, so no real camera could. The verdict
    // must be not-scannable, with both NotScannable and LowContrast surfaced.
    let dark_modules = ModuleConfig {
        md_shape: Some(ModuleShape::Square),
        md_color: Some((30, 30, 30, 255)),
        md_corner_radius: Some(0.0),
    };
    let qr = encode_text(PAYLOAD, Ecc::Medium).unwrap();
    let mut r = base(qr);
    r.background_color = Some(&NEAR_BLACK);
    r.md_config = Some(&dark_modules);
    let (rgba, w, h) = render(&r);
    let report = validate_rgba(&rgba, w, h, PAYLOAD.as_bytes(), &DesignMeta::default());

    assert!(report.contrast < 2.0, "contrast {}", report.contrast);
    assert!(
        !report.scannable,
        "must not be scannable below the contrast floor, report: {report:?}"
    );
    assert!(report.warnings.contains(&Warning::NotScannable));
    assert!(
        report
            .warnings
            .iter()
            .any(|w| matches!(w, Warning::LowContrast { .. })),
        "expected LowContrast alongside NotScannable, got {:?}",
        report.warnings
    );
}

/// The textbook QR finder expressed as a custom marker: a 1-module-thick dark
/// perimeter ring (frame) around a transparent separator and a solid 3×3 dark
/// center (eye). Geometry is identical to a standard finder, so it must scan.
fn textbook_custom_finder() -> CustomFinderPattern {
    CustomFinderPattern {
        // Outer square minus a hole at [1/7, 6/7] → a 1-module-thick ring.
        frame: vec![CustomFinderPath {
            d: "M0 0 H1 V1 H0 Z M0.142857 0.142857 H0.857143 V0.857143 H0.142857 Z".to_string(),
            fill_rule: FillRule::EvenOdd,
        }],
        // Center 3×3 block at [2/7, 5/7].
        eye: vec![CustomFinderPath {
            d: "M0.285714 0.285714 H0.714286 V0.714286 H0.285714 Z".to_string(),
            fill_rule: FillRule::NonZero,
        }],
    }
}

#[test]
fn textbook_custom_finder_scans() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    let cfg = FinderPatternConfig {
        custom: Some(textbook_custom_finder()),
        color: Some(NEAR_BLACK),
        inner_color: Some(NEAR_BLACK),
        ..Default::default()
    };
    let qr = encode_text(PAYLOAD, Ecc::Medium).unwrap();
    let mut r = base(qr);
    r.tl_fp_config = Some(&cfg);
    r.tr_fp_config = Some(&cfg);
    r.bl_fp_config = Some(&cfg);
    let (rgba, w, h) = render(&r);
    let report = validate_rgba(&rgba, w, h, PAYLOAD.as_bytes(), &DesignMeta::default());

    assert!(
        report.scannable && report.decoded_matches,
        "a geometrically-standard custom finder must scan: {report:?}"
    );
}

#[test]
fn overflowing_custom_finder_is_clipped_and_scans() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    // Same finder, but the outer square is pushed far past the unit box. Without
    // clipping the frame would paint over the separator and data modules and
    // break the read; the renderer must clip it to the 7×7 box so it still scans.
    let overflowing = CustomFinderPattern {
        frame: vec![CustomFinderPath {
            d: "M-0.4 -0.4 H1.4 V1.4 H-0.4 Z M0.142857 0.142857 H0.857143 V0.857143 H0.142857 Z"
                .to_string(),
            fill_rule: FillRule::EvenOdd,
        }],
        eye: vec![CustomFinderPath {
            d: "M0.285714 0.285714 H0.714286 V0.714286 H0.285714 Z".to_string(),
            fill_rule: FillRule::NonZero,
        }],
    };
    let cfg = FinderPatternConfig {
        custom: Some(overflowing),
        color: Some(NEAR_BLACK),
        inner_color: Some(NEAR_BLACK),
        ..Default::default()
    };
    let qr = encode_text(PAYLOAD, Ecc::Medium).unwrap();
    let mut r = base(qr);
    r.tl_fp_config = Some(&cfg);
    r.tr_fp_config = Some(&cfg);
    r.bl_fp_config = Some(&cfg);
    let (rgba, w, h) = render(&r);
    let report = validate_rgba(&rgba, w, h, PAYLOAD.as_bytes(), &DesignMeta::default());

    assert!(
        report.scannable && report.decoded_matches,
        "clipping must keep an overflowing custom finder scannable: {report:?}"
    );
}

#[test]
fn uniform_image_not_scannable() {
    // A flat field has no symbol to find.
    let luma = vec![200u8; 64 * 64];
    let report = validate(&luma, 64, 64, PAYLOAD.as_bytes(), &DesignMeta::default());
    assert!(!report.scannable);
    assert!(!report.decoded_matches);
    assert_eq!(report.version, None);
    assert!(report.warnings.contains(&Warning::NotScannable));
}

#[test]
fn bad_dimensions_not_scannable() {
    // Buffer length disagrees with the stated size.
    let luma = vec![0u8; 10];
    let report = validate(&luma, 64, 64, PAYLOAD.as_bytes(), &DesignMeta::default());
    assert!(!report.scannable);
    assert!(report.warnings.contains(&Warning::NotScannable));
}
