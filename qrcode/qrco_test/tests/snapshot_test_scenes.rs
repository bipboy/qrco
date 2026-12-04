use qrco_render::finder_patterns::{
    CanvasBox, Circle, FinderPatternConfig, FinderPatternShape, Heptagon, Hexagon, Octagon,
    Pentagon, Rhombus, RoundedSquare, Square, Squircle, draw_finder_pattern_vello,
};
use qrco_test::{TestParams, encode_test_scene, snapshot::snapshot_test_sync};
use vello::Scene;

fn snapshot_test_scene(test_scene: Scene, mut params: TestParams) {
    let scene = encode_test_scene(test_scene, &mut params);
    snapshot_test_sync(scene, &params)
        .unwrap()
        .assert_mean_less_than(0.0095);
}

#[test]
fn snapshot_test_finder_patterns_square() {
    let scale = 146.4;
    let border = 0.0;
    let config = FinderPatternConfig {
        shape: FinderPatternShape::Square(Square),
        color: None,
        inner_color: None,
        custom: None,
    };

    let mut scene = Scene::new();
    let canvas = CanvasBox::new(
        3.5 * scale + border * scale,
        3.5 * scale + border * scale,
        7.0 * scale,
    );

    draw_finder_pattern_vello(&canvas, &config, &mut scene, None);

    let params = TestParams::new("finder_pattern_square", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_finder_patterns_circle() {
    let scale = 146.3;
    let border = 0.;
    let config = FinderPatternConfig {
        shape: FinderPatternShape::Circle(Circle),
        color: None,
        inner_color: None,
        custom: None,
    };

    let mut scene = Scene::new();
    let canvas = CanvasBox::new(
        3.5 * scale + border * scale,
        3.5 * scale + border * scale,
        7.0 * scale,
    );

    draw_finder_pattern_vello(&canvas, &config, &mut scene, None);

    let params = TestParams::new("finder_pattern_circle", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_finder_patterns_octagon() {
    let scale = 146.3;
    let border = 0.;
    let config = FinderPatternConfig {
        shape: FinderPatternShape::Octagon(Octagon),
        color: None,
        inner_color: None,
        custom: None,
    };

    let mut scene = Scene::new();
    let canvas = CanvasBox::new(
        3.5 * scale + border * scale,
        3.5 * scale + border * scale,
        7.0 * scale,
    );

    draw_finder_pattern_vello(&canvas, &config, &mut scene, None);

    let params = TestParams::new("finder_pattern_octagon", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_finder_patterns_hexagon() {
    let scale = 146.3;
    let border = 0.;
    let config = FinderPatternConfig {
        shape: FinderPatternShape::Hexagon(Hexagon),
        color: None,
        inner_color: None,
        custom: None,
    };

    let mut scene = Scene::new();
    let canvas = CanvasBox::new(
        3.5 * scale + border * scale,
        3.5 * scale + border * scale,
        7.0 * scale,
    );

    draw_finder_pattern_vello(&canvas, &config, &mut scene, None);

    let params = TestParams::new("finder_pattern_hexagon", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_finder_patterns_rhombus() {
    let scale = 146.3;
    let border = 0.;
    let config = FinderPatternConfig {
        shape: FinderPatternShape::Rhombus(Rhombus),
        color: None,
        inner_color: None,
        custom: None,
    };

    let mut scene = Scene::new();
    let canvas = CanvasBox::new(
        3.5 * scale + border * scale,
        3.5 * scale + border * scale,
        7.0 * scale,
    );

    draw_finder_pattern_vello(&canvas, &config, &mut scene, None);

    let params = TestParams::new("finder_pattern_rhombus", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_finder_patterns_rounded_square() {
    let scale = 146.4;
    let border = 0.0;
    let config = FinderPatternConfig {
        shape: FinderPatternShape::RoundedSquare(RoundedSquare::new(Some((
            10.0, 10.0, 10.0, 300.0,
        )))),
        color: None,
        inner_color: None,
        custom: None,
    };

    let mut scene = Scene::new();
    let canvas = CanvasBox::new(
        3.5 * scale + border * scale,
        3.5 * scale + border * scale,
        7.0 * scale,
    );

    draw_finder_pattern_vello(&canvas, &config, &mut scene, None);

    let params = TestParams::new("finder_pattern_rounded_square", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_finder_patterns_pentagon() {
    let scale = 146.3;
    let border = 0.;
    let config = FinderPatternConfig {
        shape: FinderPatternShape::Pentagon(Pentagon),
        color: None,
        inner_color: None,
        custom: None,
    };

    let mut scene = Scene::new();
    let canvas = CanvasBox::new(
        3.5 * scale + border * scale,
        3.5 * scale + border * scale,
        7.0 * scale,
    );

    draw_finder_pattern_vello(&canvas, &config, &mut scene, None);

    let params = TestParams::new("finder_pattern_pentagon", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_finder_patterns_heptagon() {
    let scale = 146.3;
    let border = 0.;
    let config = FinderPatternConfig {
        shape: FinderPatternShape::Heptagon(Heptagon),
        color: None,
        inner_color: None,
        custom: None,
    };

    let mut scene = Scene::new();
    let canvas = CanvasBox::new(
        3.5 * scale + border * scale,
        3.5 * scale + border * scale,
        7.0 * scale,
    );

    draw_finder_pattern_vello(&canvas, &config, &mut scene, None);

    let params = TestParams::new("finder_pattern_heptagon", 1024, 1024);
    snapshot_test_scene(scene, params);
}

#[test]
fn snapshot_test_finder_patterns_squircle() {
    let scale = 146.3;
    let border = 0.;
    let config = FinderPatternConfig {
        shape: FinderPatternShape::Squircle(Squircle),
        color: None,
        inner_color: None,
        custom: None,
    };

    let mut scene = Scene::new();
    let canvas = CanvasBox::new(
        3.5 * scale + border * scale,
        3.5 * scale + border * scale,
        7.0 * scale,
    );

    draw_finder_pattern_vello(&canvas, &config, &mut scene, None);

    let params = TestParams::new("finder_pattern_squircle", 1024, 1024);
    snapshot_test_scene(scene, params);
}
