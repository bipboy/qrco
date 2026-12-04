//! Snapshot tests for complete QR code rendering with different shape combinations.
//!
//! This file verifies QR code rendering with matching finder-pattern and module
//! shapes:
//!
//! - **Matching shapes**: the same shape for finder patterns and modules
//!   - Circle + Circle (regular and orphaned)
//!   - Square + Square (regular and orphaned)
//!   - RoundedSquare + RoundedSquare (regular, horizontal bar, vertical bar)
//!   - Octagon + Octagon (orphan)
//!   - Pentagon + Pentagon (orphan)
//!   - Heptagon + Heptagon (orphan)
//!   - Hexagon + Hexagon (orphan)
//!   - Rhombus + Rhombus (orphan)
//!
//! - **Stars**: used only for modules and tested with a circular finder pattern
//!   - Circle + Star (orphan)
//!
//! - **Colors**: black, red, blue, green
//! - **Gradients**: Linear, Radial, Sweep
//!
//! To create or update snapshots, run:
//! ```bash
//! VELLO_TEST_CREATE=all cargo test --test snapshot_test_render -- --test-threads=1
//! ```

use qrco_core::{Ecc, Segment, Version, encode_segments_advanced};
use qrco_render::{
    BorderWidth, GradientColor, GradientColorKind, QrcoRender,
    finder_patterns::{
        Circle, FinderPatternConfig, FinderPatternShape, Heptagon, Hexagon, Octagon, Pentagon,
        Rhombus, RoundedSquare, Square, Squircle,
    },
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
    fp_shape: FinderPatternShape,
    md_shape: ModuleShape,
    color: Option<(u8, u8, u8, u8)>,
    gradient: Option<GradientColor>,
) -> Scene {
    let segs = Segment::make_segments(data);
    let qr = encode_segments_advanced(&segs, Ecc::Low, Version::MIN, Version::MAX, None, false)
        .expect("Failed to encode QR code");

    let fp_config = FinderPatternConfig {
        shape: fp_shape,
        color: None,
        inner_color: None,
        custom: None,
    };

    let md_config = ModuleConfig {
        md_shape: Some(md_shape),
        md_color: color,
        md_corner_radius: Some(14.0),
    };

    let background_color = (255, 255, 255, 255);

    let render = QrcoRender {
        resolution: Some((1024, 1024)),
        qr_code: qr,
        background_color: Some(&background_color),
        gradient_color: gradient,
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

// ============================================================================
// Circle Pattern + Circle Module
// ============================================================================

#[test]
fn snapshot_test_render_circle_circle_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::Circle,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/circle_circle_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_circle_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::CircleOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/circle_circle_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_circle_red() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::Circle,
        Some((255, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/circle_circle_red", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_circle_linear_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 0, 0, 255), (0, 0, 255, 255)],
        kind: GradientColorKind::Linear(0.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::Circle,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/circle_circle_linear_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_circle_radial_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 0, 0, 255), (0, 0, 255, 255)],
        kind: GradientColorKind::Radial(512.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::Circle,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/circle_circle_radial_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_circle_sweep_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 0, 0, 255), (0, 0, 255, 255)],
        kind: GradientColorKind::Sweep(0.0, 360.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::Circle,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/circle_circle_sweep_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Square Pattern + Square Module
// ============================================================================

#[test]
fn snapshot_test_render_square_square_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::Square,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/square_square_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_square_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::SquareOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/square_square_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_square_blue() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::Square,
        Some((0, 0, 255, 255)),
        None,
    );
    let params = TestParams::new("render/square_square_blue", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_square_linear_gradient() {
    let gradient = GradientColor {
        stops: vec![(0, 255, 0, 255), (255, 255, 0, 255)],
        kind: GradientColorKind::Linear(0.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::Square,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/square_square_linear_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// RoundedSquare Pattern + RoundedSquare Module
// ============================================================================

#[test]
fn snapshot_test_render_rounded_square_rounded_square_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::RoundedSquare(RoundedSquare::default()),
        ModuleShape::RoundedSquare,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/rounded_square_rounded_square_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_rounded_square_horizontal_bar_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::RoundedSquare(RoundedSquare::default()),
        ModuleShape::RoundedSquareHorizontalBar,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/rounded_square_horizontal_bar_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_rounded_square_vertical_bar_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::RoundedSquare(RoundedSquare::default()),
        ModuleShape::RoundedSquareVerticalBar,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/rounded_square_vertical_bar_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_rounded_square_rounded_square_green() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::RoundedSquare(RoundedSquare::default()),
        ModuleShape::RoundedSquare,
        Some((0, 255, 0, 255)),
        None,
    );
    let params = TestParams::new("render/rounded_square_rounded_square_green", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_rounded_square_rounded_square_radial_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 0, 255, 255), (0, 255, 255, 255)],
        kind: GradientColorKind::Radial(512.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::RoundedSquare(RoundedSquare::default()),
        ModuleShape::RoundedSquare,
        None,
        Some(gradient),
    );
    let params = TestParams::new(
        "render/rounded_square_rounded_square_radial_gradient",
        1024,
        1024,
    );
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Octagon Pattern + Octagon Module
// ============================================================================

#[test]
fn snapshot_test_render_octagon_octagon_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Octagon(Octagon),
        ModuleShape::OctagonOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/octagon_octagon_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_octagon_octagon_orphan_red() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Octagon(Octagon),
        ModuleShape::OctagonOrphans,
        Some((255, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/octagon_octagon_orphan_red", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_octagon_octagon_orphan_sweep_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 165, 0, 255), (128, 0, 128, 255)],
        kind: GradientColorKind::Sweep(0.0, 360.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Octagon(Octagon),
        ModuleShape::OctagonOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/octagon_octagon_orphan_sweep_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Pentagon Pattern + Pentagon Module
// ============================================================================

#[test]
fn snapshot_test_render_pentagon_pentagon_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Pentagon(Pentagon),
        ModuleShape::PentagonOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/pentagon_pentagon_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_pentagon_pentagon_orphan_blue() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Pentagon(Pentagon),
        ModuleShape::PentagonOrphans,
        Some((0, 0, 255, 255)),
        None,
    );
    let params = TestParams::new("render/pentagon_pentagon_orphan_blue", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_pentagon_pentagon_orphan_linear_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 192, 203, 255), (75, 0, 130, 255)],
        kind: GradientColorKind::Linear(0.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Pentagon(Pentagon),
        ModuleShape::PentagonOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new(
        "render/pentagon_pentagon_orphan_linear_gradient",
        1024,
        1024,
    );
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Heptagon Pattern + Heptagon Module
// ============================================================================

#[test]
fn snapshot_test_render_heptagon_heptagon_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Heptagon(Heptagon),
        ModuleShape::HeptagonOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/heptagon_heptagon_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_heptagon_heptagon_orphan_green() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Heptagon(Heptagon),
        ModuleShape::HeptagonOrphans,
        Some((0, 255, 0, 255)),
        None,
    );
    let params = TestParams::new("render/heptagon_heptagon_orphan_green", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_heptagon_heptagon_orphan_radial_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 215, 0, 255), (220, 20, 60, 255)],
        kind: GradientColorKind::Radial(512.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Heptagon(Heptagon),
        ModuleShape::HeptagonOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new(
        "render/heptagon_heptagon_orphan_radial_gradient",
        1024,
        1024,
    );
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Hexagon Pattern + Hexagon Module
// ============================================================================

#[test]
fn snapshot_test_render_hexagon_hexagon_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Hexagon(Hexagon),
        ModuleShape::HexagonOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/hexagon_hexagon_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_hexagon_hexagon_orphan_red() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Hexagon(Hexagon),
        ModuleShape::HexagonOrphans,
        Some((255, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/hexagon_hexagon_orphan_red", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_hexagon_hexagon_orphan_sweep_gradient() {
    let gradient = GradientColor {
        stops: vec![(0, 255, 255, 255), (255, 0, 255, 255)],
        kind: GradientColorKind::Sweep(0.0, 360.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Hexagon(Hexagon),
        ModuleShape::HexagonOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/hexagon_hexagon_orphan_sweep_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Rhombus Pattern + Rhombus Module
// ============================================================================

#[test]
fn snapshot_test_render_rhombus_rhombus_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Rhombus(Rhombus),
        ModuleShape::RhombusOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/rhombus_rhombus_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_rhombus_rhombus_orphan_blue() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Rhombus(Rhombus),
        ModuleShape::RhombusOrphans,
        Some((0, 0, 255, 255)),
        None,
    );
    let params = TestParams::new("render/rhombus_rhombus_orphan_blue", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_rhombus_rhombus_orphan_linear_gradient() {
    let gradient = GradientColor {
        stops: vec![(50, 205, 50, 255), (255, 140, 0, 255)],
        kind: GradientColorKind::Linear(0.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Rhombus(Rhombus),
        ModuleShape::RhombusOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/rhombus_rhombus_orphan_linear_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Circle Pattern + Star Module (stars used only for modules)
// ============================================================================

#[test]
fn snapshot_test_render_circle_star_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::StarOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/circle_star_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_star_orphan_red() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::StarOrphans,
        Some((255, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/circle_star_orphan_red", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_star_orphan_linear_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 215, 0, 255), (255, 69, 0, 255)],
        kind: GradientColorKind::Linear(0.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::StarOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/circle_star_orphan_linear_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_star_orphan_radial_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 255, 0, 255), (255, 0, 255, 255)],
        kind: GradientColorKind::Radial(512.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::StarOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/circle_star_orphan_radial_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_star_orphan_sweep_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 0, 0, 255), (0, 255, 0, 255), (0, 0, 255, 255)],
        kind: GradientColorKind::Sweep(0.0, 360.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::StarOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/circle_star_orphan_sweep_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Squircle Pattern (squircle has no module equivalent - paired with rounded
// square / square modules to isolate the finder shape)
// ============================================================================

#[test]
fn snapshot_test_render_squircle_rounded_square_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Squircle(Squircle),
        ModuleShape::RoundedSquare,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/squircle_rounded_square_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_squircle_square_blue() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Squircle(Squircle),
        ModuleShape::Square,
        Some((0, 0, 255, 255)),
        None,
    );
    let params = TestParams::new("render/squircle_square_blue", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_squircle_square_radial_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 0, 255, 255), (0, 255, 255, 255)],
        kind: GradientColorKind::Radial(512.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Squircle(Squircle),
        ModuleShape::Square,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/squircle_square_radial_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Circle Pattern + Drop Modules (drops only in modules)
// ============================================================================

#[test]
fn snapshot_test_render_circle_drop_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::DropOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/circle_drop_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_drop_orphan_linear_gradient() {
    let gradient = GradientColor {
        stops: vec![(0, 191, 255, 255), (0, 0, 139, 255)],
        kind: GradientColorKind::Linear(0.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::DropOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/circle_drop_orphan_linear_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_drop_chaos_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::DropChaosOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/circle_drop_chaos_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_drop_rain_left_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::DropRainLeftOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/circle_drop_rain_left_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_circle_drop_rain_right_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Circle(Circle),
        ModuleShape::DropRainRightOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/circle_drop_rain_right_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Squircle Modules (soft superellipse - full + orphan)
// ============================================================================

#[test]
fn snapshot_test_render_square_squircle_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::Squircle,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/square_squircle_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_squircle_radial_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 0, 128, 255), (0, 128, 255, 255)],
        kind: GradientColorKind::Radial(512.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::Squircle,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/square_squircle_radial_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_squircle_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::SquircleOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/square_squircle_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Classy Modules (woven leaf - diagonal TL/BR corners)
// ============================================================================

#[test]
fn snapshot_test_render_square_classy_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::Classy,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/square_classy_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_classy_linear_gradient() {
    let gradient = GradientColor {
        stops: vec![(34, 193, 195, 255), (253, 187, 45, 255)],
        kind: GradientColorKind::Linear(0.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::Classy,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/square_classy_linear_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Heart - decorative module + heart finder (Tier 2, lower scannability)
// ============================================================================

#[test]
fn snapshot_test_render_square_heart_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::HeartOrphans,
        Some((220, 20, 60, 255)),
        None,
    );
    let params = TestParams::new("render/square_heart_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_cross_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::CrossOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/square_cross_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_triangle_orphan_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::TriangleOrphans,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/square_triangle_orphan_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_sparkle_orphan_linear_gradient() {
    let gradient = GradientColor {
        stops: vec![(255, 215, 0, 255), (255, 0, 144, 255)],
        kind: GradientColorKind::Linear(0.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::SparkleOrphans,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/square_sparkle_orphan_linear_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}

// ============================================================================
// Connected fluid (Tier 3)
// ============================================================================

#[test]
fn snapshot_test_render_square_fluid_black() {
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::Fluid,
        Some((0, 0, 0, 255)),
        None,
    );
    let params = TestParams::new("render/square_fluid_black", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_render_square_fluid_radial_gradient() {
    let gradient = GradientColor {
        stops: vec![(0, 200, 180, 255), (10, 30, 120, 255)],
        kind: GradientColorKind::Radial(512.0),
    };
    let scene = create_qr_scene(
        TEST_DATA,
        FinderPatternShape::Square(Square),
        ModuleShape::Fluid,
        None,
        Some(gradient),
    );
    let params = TestParams::new("render/square_fluid_radial_gradient", 1024, 1024);
    snapshot_test_scene(scene, params);
}
