//! SVG renderer for finder patterns.

use qrco_core::QrCode;
use vello::kurbo::BezPath;

use crate::finder_patterns::{
    FinderPatternConfig,
    custom::{CustomGroup, FillRule},
    geometry::{CanvasBox, GeometryProvider},
};

/// QR code finder pattern canvas size in modules
const FINDER_PATTERN_MODULES: f64 = 7.0;

/// Represents a part of finder pattern for SVG rendering.
#[derive(Debug, Clone)]
pub enum FinderPatternSvgPart {
    /// Stroked path (for outer ring)
    Stroke { path: BezPath, stroke_width: f64 },
    /// Filled path (for center element)
    Fill { path: BezPath },
    /// Filled path from a custom (SVG-derived) finder, carrying its winding
    /// rule. Coordinates are already placed onto the finder canvas.
    CustomFill { path: BezPath, fill_rule: FillRule },
}

/// Represents a finder pattern element with its path and rendering information.
#[derive(Debug, Clone)]
pub struct FinderPatternSvgElement {
    /// The rendering part (stroke or fill)
    pub part: FinderPatternSvgPart,
    /// Whether this is the outer ring (true) or center element (false)
    pub is_outer: bool,
    /// Position index: 0 = top-left, 1 = top-right, 2 = bottom-left
    pub position: usize,
    /// Clip rectangle `(x, y, side)` for custom finder fills, so artwork that
    /// spills past the unit box cannot paint over neighboring modules. `None`
    /// for built-in shapes, which are bounded by construction.
    pub clip: Option<(f64, f64, f64)>,
}

/// Renders finder patterns for SVG output.
///
/// Returns a vector of FinderPatternSvgElement for all three finder patterns.
pub fn render_finder_patterns_svg(
    qr: &QrCode,
    scale: f64,
    border: f64,
    top_left_config: &FinderPatternConfig,
    top_right_config: &FinderPatternConfig,
    bottom_left_config: &FinderPatternConfig,
) -> Vec<FinderPatternSvgElement> {
    let canvas_size = FINDER_PATTERN_MODULES * scale;
    let half_fp = 3.5;

    let configs_and_positions = [
        (
            top_left_config,
            half_fp * scale + border * scale,
            half_fp * scale + border * scale,
            0usize,
        ),
        (
            top_right_config,
            (qr.size() as f64 - half_fp) * scale + border * scale,
            half_fp * scale + border * scale,
            1usize,
        ),
        (
            bottom_left_config,
            half_fp * scale + border * scale,
            (qr.size() as f64 - half_fp) * scale + border * scale,
            2usize,
        ),
    ];

    let mut elements = Vec::new();

    for (config, cx, cy, position) in configs_and_positions {
        let canvas = CanvasBox::new(cx, cy, canvas_size);

        // A custom SVG-derived eye fully replaces the built-in geometry: emit
        // its placed fill paths. `frame` → outer (is_outer = true, recolored by
        // `color`), `eye` → inner (is_outer = false, recolored by `inner_color`).
        if let Some(custom) = &config.custom {
            let half = canvas.size / 2.0;
            let clip = (canvas.center.x - half, canvas.center.y - half, canvas.size);
            for (group, path, fill_rule) in custom.placed(&canvas) {
                elements.push(FinderPatternSvgElement {
                    part: FinderPatternSvgPart::CustomFill { path, fill_rule },
                    is_outer: matches!(group, CustomGroup::Frame),
                    position,
                    clip: Some(clip),
                });
            }
            continue;
        }

        let Some(parts) = config.shape.to_parts_from_canvas(&canvas) else {
            continue;
        };

        // Outer ring (stroked)
        elements.push(FinderPatternSvgElement {
            part: FinderPatternSvgPart::Stroke {
                path: parts.outer_path,
                stroke_width: parts.stroke_width,
            },
            is_outer: true,
            position,
            clip: None,
        });

        // Center element (filled)
        elements.push(FinderPatternSvgElement {
            part: FinderPatternSvgPart::Fill {
                path: parts.center_path,
            },
            is_outer: false,
            position,
            clip: None,
        });
    }

    elements
}
