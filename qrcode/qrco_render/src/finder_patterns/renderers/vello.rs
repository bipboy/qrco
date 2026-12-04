//! Vello renderer for finder patterns.

use peniko::{Gradient, Mix, color::AlphaColor};
use qrco_core::QrCode;
use vello::{
    Scene,
    kurbo::{Affine, Join, Rect, Stroke},
    peniko::Fill,
};

use crate::finder_patterns::{
    FinderPatternConfig,
    custom::{CustomFinderPattern, CustomGroup},
    geometry::{CanvasBox, GeometryProvider},
};

/// QR code finder pattern canvas size in modules
const FINDER_PATTERN_MODULES: f64 = 7.0;

/// Processed colors for Vello rendering.
pub struct VelloColors<'a> {
    pub outer: peniko::BrushRef<'a>,
    pub inner: peniko::BrushRef<'a>,
}

impl<'a> VelloColors<'a> {
    pub fn new(config: &FinderPatternConfig, gradient: Option<&'a Gradient>) -> Self {
        Self {
            outer: process_color(config.color, gradient),
            inner: process_color(config.inner_color, gradient),
        }
    }
}

fn process_color(
    specific_color: Option<(u8, u8, u8, u8)>,
    gradient: Option<&'_ Gradient>,
) -> peniko::BrushRef<'_> {
    match specific_color {
        Some(color) => {
            peniko::BrushRef::Solid(AlphaColor::from_rgba8(color.0, color.1, color.2, 255))
        }
        None => match gradient {
            Some(grd) => peniko::BrushRef::Gradient(grd),
            None => peniko::BrushRef::Solid(AlphaColor::from_rgba8(0, 0, 0, 255)),
        },
    }
}

/// Renders a single finder pattern to a Vello scene.
pub fn draw_finder_pattern_vello(
    canvas: &CanvasBox,
    config: &FinderPatternConfig,
    scene: &mut Scene,
    gradient: Option<&Gradient>,
) {
    // A custom SVG-derived eye fully replaces the built-in geometry.
    if let Some(custom) = &config.custom {
        draw_custom_finder_vello(canvas, custom, config, scene, gradient);
        return;
    }

    let Some(parts) = config.shape.to_parts_from_canvas(canvas) else {
        return;
    };

    let colors = VelloColors::new(config, gradient);
    let stroke = Stroke::new(parts.stroke_width).with_join(Join::Miter);

    scene.stroke(
        &stroke,
        Affine::IDENTITY,
        colors.outer,
        None,
        &parts.outer_path,
    );

    scene.fill(
        Fill::NonZero,
        Affine::IDENTITY,
        colors.inner,
        None,
        &parts.center_path,
    );
}

/// Renders a custom (SVG-derived) finder eye: `frame` paths use the outer color,
/// `eye` paths use the inner color. Placement maps the marker's unit box onto
/// the finder canvas, and drawing is clipped to that 7×7 box so artwork that
/// spills past the unit box cannot paint over the separator or data modules and
/// silently break scannability.
fn draw_custom_finder_vello(
    canvas: &CanvasBox,
    custom: &CustomFinderPattern,
    config: &FinderPatternConfig,
    scene: &mut Scene,
    gradient: Option<&Gradient>,
) {
    let colors = VelloColors::new(config, gradient);
    let half = canvas.size / 2.0;
    let clip = Rect::new(
        canvas.center.x - half,
        canvas.center.y - half,
        canvas.center.x + half,
        canvas.center.y + half,
    );
    scene.push_layer(Fill::NonZero, Mix::Normal, 1.0, Affine::IDENTITY, &clip);
    for (group, bez, fill_rule) in custom.placed(canvas) {
        let brush = match group {
            CustomGroup::Frame => colors.outer,
            CustomGroup::Eye => colors.inner,
        };
        scene.fill(fill_rule.to_peniko(), Affine::IDENTITY, brush, None, &bez);
    }
    scene.pop_layer();
}

/// Renders all three finder patterns to a Vello scene.
pub fn render_finder_patterns_vello(
    qr: &QrCode,
    scale: f64,
    border: f64,
    scene: &mut Scene,
    top_left_config: &FinderPatternConfig,
    top_right_config: &FinderPatternConfig,
    bottom_left_config: &FinderPatternConfig,
    gradient: Option<&Gradient>,
) {
    let canvas_size = FINDER_PATTERN_MODULES * scale;
    let half_fp = 3.5; // Half of finder pattern size in modules

    let positions = [
        // Top-left
        (
            half_fp * scale + border * scale,
            half_fp * scale + border * scale,
            top_left_config,
        ),
        // Top-right
        (
            (qr.size() as f64 - half_fp) * scale + border * scale,
            half_fp * scale + border * scale,
            top_right_config,
        ),
        // Bottom-left
        (
            half_fp * scale + border * scale,
            (qr.size() as f64 - half_fp) * scale + border * scale,
            bottom_left_config,
        ),
    ];

    for (cx, cy, config) in positions {
        let canvas = CanvasBox::new(cx, cy, canvas_size);
        draw_finder_pattern_vello(&canvas, config, scene, gradient);
    }
}
