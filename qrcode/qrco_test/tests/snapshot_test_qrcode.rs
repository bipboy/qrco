//! Snapshot tests for a complete QR code with different encoding parameters.
//!
//! This file verifies QR code rendering with different `qrco_core` settings
//! (not rendering settings):
//!
//! - **ECC (Error Correction Level)**: Low, Medium, Quartile, High
//! - **Version**: 1, 5, 10, 20, 40
//! - **Mask**: 0-7 (all 8 mask patterns)
//! - **boost_ecl**: true/false (automatically boost the correction level)
//!
//! All tests use the same render settings:
//! - Finder patterns: Square
//! - Modules: Square (not orphaned)
//! - Border: 2
//! - Resolution: 1024x1024
//!
//! To create or update snapshots, run:
//! ```bash
//! VELLO_TEST_CREATE=all cargo test --test snapshot_test_qrcode -- --test-threads=1
//! ```

use qrco::FinderPatternShape;
use qrco_core::{Ecc, Mask, Segment, Version, encode_segments_advanced};
use qrco_render::{
    BorderWidth, QrcoRender,
    finder_patterns::{FinderPatternConfig, Square},
    modules::{ModuleConfig, ModuleShape},
};
use qrco_test::{TestParams, encode_test_scene, snapshot::snapshot_test_sync};
use vello::Scene;

const TEST_DATA: &str = "https://github.com/linebender/vello";

fn snapshot_test_scene(test_scene: Scene, mut params: TestParams) {
    let scene = encode_test_scene(test_scene, &mut params);
    snapshot_test_sync(scene, &params)
        .unwrap()
        .assert_mean_less_than(0.0095);
}

fn create_qr_scene(
    data: &str,
    ecc: Ecc,
    min_version: Version,
    max_version: Version,
    mask: Option<Mask>,
    boost_ecl: bool,
) -> Scene {
    let segs = Segment::make_segments(data);
    let qr = encode_segments_advanced(&segs, ecc, min_version, max_version, mask, boost_ecl)
        .expect("Failed to encode QR code");

    let fp_config = FinderPatternConfig {
        shape: FinderPatternShape::Square(Square),
        color: None,
        inner_color: None,
        custom: None,
    };

    let md_config = ModuleConfig {
        md_shape: Some(ModuleShape::Square),
        md_color: Some((0, 0, 0, 255)),
        md_corner_radius: Some(14.0),
    };

    let background_color = (255, 255, 255, 255);

    let render = QrcoRender {
        resolution: Some((1024, 1024)),
        qr_code: qr,
        background_color: Some(&background_color),
        gradient_color: None,
        border_width: BorderWidth::new(2),
        tl_fp_config: Some(&fp_config),
        bl_fp_config: Some(&fp_config),
        tr_fp_config: Some(&fp_config),
        md_config: Some(&md_config),
        center_image: None,
        center_image_size_percent: None,
        center_image_border_width: None,
    };

    let result = render.render();
    let (buffer, width, height) = result.into_rgba_buffer();

    let mut scene = Scene::new();
    let image_data = vello::peniko::ImageData {
        data: vello::peniko::Blob::new(std::sync::Arc::new(buffer)),
        format: vello::peniko::ImageFormat::Rgba8,
        alpha_type: vello::peniko::ImageAlphaType::AlphaPremultiplied,
        width,
        height,
    };
    let image = vello::peniko::ImageBrush::new(image_data);
    scene.draw_image(&image, vello::kurbo::Affine::IDENTITY);

    scene
}

// Tests for different error correction levels (ECC)
#[test]
fn snapshot_test_qrcode_ecc_low() {
    let scene = create_qr_scene(TEST_DATA, Ecc::Low, Version::MIN, Version::MAX, None, false);
    let params = TestParams::new("qrcode_ecc_low", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_ecc_medium() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Medium,
        Version::MIN,
        Version::MAX,
        None,
        false,
    );
    let params = TestParams::new("qrcode_ecc_medium", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_ecc_quartile() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Quartile,
        Version::MIN,
        Version::MAX,
        None,
        false,
    );
    let params = TestParams::new("qrcode_ecc_quartile", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_ecc_high() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::High,
        Version::MIN,
        Version::MAX,
        None,
        false,
    );
    let params = TestParams::new("qrcode_ecc_high", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// Tests for different QR code versions
#[test]
fn snapshot_test_qrcode_version_1() {
    let scene = create_qr_scene(
        "QR",
        Ecc::Low,
        Version::new(1),
        Version::new(1),
        None,
        false,
    );
    let params = TestParams::new("qrcode_version_1", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_version_5() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::new(5),
        Version::new(5),
        None,
        false,
    );
    let params = TestParams::new("qrcode_version_5", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_version_10() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::new(10),
        Version::new(10),
        None,
        false,
    );
    let params = TestParams::new("qrcode_version_10", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_version_20() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::new(20),
        Version::new(20),
        None,
        false,
    );
    let params = TestParams::new("qrcode_version_20", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_version_40() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::new(40),
        Version::new(40),
        None,
        false,
    );
    let params = TestParams::new("qrcode_version_40", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// Tests for different masks
#[test]
fn snapshot_test_qrcode_mask_0() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::MIN,
        Version::MAX,
        Some(Mask::new(0)),
        false,
    );
    let params = TestParams::new("qrcode_mask_0", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_mask_1() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::MIN,
        Version::MAX,
        Some(Mask::new(1)),
        false,
    );
    let params = TestParams::new("qrcode_mask_1", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_mask_2() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::MIN,
        Version::MAX,
        Some(Mask::new(2)),
        false,
    );
    let params = TestParams::new("qrcode_mask_2", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_mask_3() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::MIN,
        Version::MAX,
        Some(Mask::new(3)),
        false,
    );
    let params = TestParams::new("qrcode_mask_3", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_mask_4() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::MIN,
        Version::MAX,
        Some(Mask::new(4)),
        false,
    );
    let params = TestParams::new("qrcode_mask_4", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_mask_5() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::MIN,
        Version::MAX,
        Some(Mask::new(5)),
        false,
    );
    let params = TestParams::new("qrcode_mask_5", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_mask_6() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::MIN,
        Version::MAX,
        Some(Mask::new(6)),
        false,
    );
    let params = TestParams::new("qrcode_mask_6", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_mask_7() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Low,
        Version::MIN,
        Version::MAX,
        Some(Mask::new(7)),
        false,
    );
    let params = TestParams::new("qrcode_mask_7", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// Tests with boost_ecl
#[test]
fn snapshot_test_qrcode_boost_ecl_true() {
    let scene = create_qr_scene(TEST_DATA, Ecc::Low, Version::MIN, Version::MAX, None, true);
    let params = TestParams::new("qrcode_boost_ecl_true", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_boost_ecl_false() {
    let scene = create_qr_scene(TEST_DATA, Ecc::Low, Version::MIN, Version::MAX, None, false);
    let params = TestParams::new("qrcode_boost_ecl_false", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// Combined tests
#[test]
fn snapshot_test_qrcode_high_ecc_version_10_mask_3() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::High,
        Version::new(10),
        Version::new(10),
        Some(Mask::new(3)),
        false,
    );
    let params = TestParams::new("qrcode_high_ecc_v10_mask3", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_qrcode_quartile_ecc_version_5_boost() {
    let scene = create_qr_scene(
        TEST_DATA,
        Ecc::Quartile,
        Version::new(5),
        Version::new(5),
        None,
        true,
    );
    let params = TestParams::new("qrcode_quartile_v5_boost", 1024, 1024);
    snapshot_test_scene(scene, params);
}
