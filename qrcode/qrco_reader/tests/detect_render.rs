//! Integration: the detector reads real, GPU-rendered output.
//!
//! The unit tests under `detect/synth.rs` use a crisp, GPU-free rasterizer
//! (hard pixel edges, exact module squares). This suite instead drives the
//! production renderer (`qrco_render`, Vello/GPU): antialiased edges, styled
//! finder/module shapes, and gradient fills - i.e. the artwork the detector
//! must cope with in the wild. It proves the shape-agnostic detector handles
//! genuine raster output, not just the synthetic oracle.
//!
//! Requires a GPU adapter. On machines/CI without one the tests skip cleanly
//! (we probe for an adapter first) rather than aborting - development is
//! GPU-first, but absence of hardware should not be a hard failure.
#![cfg(feature = "detect")]

use qrco_core::{Ecc, encode_text};
use qrco_reader::detect::{decode_image, luma_from_rgba};
use qrco_render::finder_patterns::{Circle, FinderPatternConfig, FinderPatternShape};
use qrco_render::modules::{ModuleConfig, ModuleShape};
use qrco_render::{BorderWidth, GradientColor, GradientColorKind, QrcoRender};

const PAYLOAD: &str = "https://bipboys.com";
const WHITE: (u8, u8, u8, u8) = (255, 255, 255, 255);

/// Probe for a usable GPU adapter; tests no-op when none is present.
fn gpu_available() -> bool {
    let mut ctx = vello::util::RenderContext::new();
    pollster::block_on(ctx.device(None)).is_some()
}

/// Render a configured symbol and run the full detection pipeline, returning
/// the decoded payload bytes.
fn render_and_decode(r: &QrcoRender) -> Vec<u8> {
    let (rgba, w, h) = r.render().into_rgba_buffer();
    let gray = luma_from_rgba(&rgba, w as usize, h as usize).expect("luma conversion");
    let det = decode_image(&gray).expect("detect + decode");
    det.decoded.bytes
}

/// Base render config: 720×720, white quiet zone, default (square) styling.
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

#[test]
fn reads_default_square_render() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    let qr = encode_text(PAYLOAD, Ecc::Medium).unwrap();
    let r = base(qr);
    assert_eq!(render_and_decode(&r), PAYLOAD.as_bytes());
}

#[test]
fn reads_circle_finders_and_modules() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    // Concentric-circle finders and detached circular modules: the run-length
    // signature is degraded and module gaps are antialiased, so this leans on
    // the contour detector and centroid sampling.
    let circle_fp = FinderPatternConfig {
        shape: FinderPatternShape::Circle(Circle),
        color: None,
        inner_color: None,
        custom: None,
    };
    let circle_md = ModuleConfig {
        md_shape: Some(ModuleShape::Circle),
        md_color: Some((0, 0, 0, 255)),
        md_corner_radius: Some(14.0),
    };
    let qr = encode_text(PAYLOAD, Ecc::Quartile).unwrap();
    let mut r = base(qr);
    r.tl_fp_config = Some(&circle_fp);
    r.tr_fp_config = Some(&circle_fp);
    r.bl_fp_config = Some(&circle_fp);
    r.md_config = Some(&circle_md);
    assert_eq!(render_and_decode(&r), PAYLOAD.as_bytes());
}

#[test]
fn reads_gradient_fill() {
    if !gpu_available() {
        eprintln!("skipping: no GPU adapter available");
        return;
    }
    // A dark diagonal gradient on white: colour varies across modules but stays
    // dark, so binarization still separates it cleanly.
    let gradient = GradientColor {
        stops: vec![(12, 24, 96, 255), (0, 0, 0, 255)],
        kind: GradientColorKind::Linear(std::f32::consts::FRAC_PI_4),
    };
    let qr = encode_text(PAYLOAD, Ecc::Medium).unwrap();
    let mut r = base(qr);
    r.gradient_color = Some(gradient);
    assert_eq!(render_and_decode(&r), PAYLOAD.as_bytes());
}
