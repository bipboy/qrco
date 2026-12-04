//! Finder pattern rendering for QR codes.
//!
//! # Architecture
//!
//! This module follows a clean separation of concerns:
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────┐
//! │                    FinderPatternParts                       │
//! │  (pure geometry: outer_path, center_path, stroke_width)     │
//! └─────────────────────────────────────────────────────────────┘
//!                               ▲
//!                               │ impl GeometryProvider
//! ┌─────────────────────────────┴───────────────────────────────┐
//! │   Circle, Square, Hexagon, Pentagon, Heptagon, ...          │
//! │   (only geometry() + to_parts() - pure math)                │
//! └─────────────────────────────────────────────────────────────┘
//!                               │
//!               ┌───────────────┼───────────────┐
//!               ▼               ▼               ▼
//!         VelloRenderer    SvgRenderer    (Future: PDF, etc.)
//! ```
//!
//! - **geometry**: Pure types for shape geometry (no rendering dependencies)
//! - **shapes**: Shape implementations that produce pure BezPath geometry
//! - **renderers**: Backend-specific adapters (Vello, SVG)

pub mod custom;
pub mod custom_parse;
pub mod geometry;
pub mod renderers;
pub mod shapes;

// Re-export commonly used types
pub use custom::{CustomFinderPath, CustomFinderPattern, CustomGroup, FillRule};
pub use custom_parse::{
    FinderLayout, MarkerParseError, Zone, classify_finder_svg, parse_finder_svg,
};
pub use geometry::{CanvasBox, FinderPatternParts, GeometryProvider, ShapeGeometry};
pub use renderers::{
    FinderPatternSvgElement, FinderPatternSvgPart, VelloColors, draw_finder_pattern_vello,
    render_finder_patterns_svg, render_finder_patterns_vello,
};
pub use shapes::{
    Circle, FinderPatternShape, Heptagon, Hexagon, Octagon, Pentagon, Rhombus, RoundedSquare,
    Square, Squircle,
};

use serde::{Deserialize, Serialize};

/// Configuration for a single finder pattern.
///
// TODO(finder-split): future "pro" feature - separate shapes for the outer
// frame and the inner ball (pupil). Today `shape` drives both halves. Plan:
// add an optional `inner_shape: Option<FinderPatternShape>` (None = inherit
// `shape`) and thread it through to the geometry layer (see
// geometry::FinderPatternParts / GeometryProvider). `color`/`inner_color`
// are already independent, so this only adds the shape dimension.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinderPatternConfig {
    pub shape: FinderPatternShape,
    pub color: Option<(u8, u8, u8, u8)>,
    pub inner_color: Option<(u8, u8, u8, u8)>,
    /// When `Some`, a custom SVG-derived "eye" that fully replaces `shape`.
    /// `frame` paths are recolored by `color`, `eye` paths by `inner_color`.
    #[serde(default)]
    pub custom: Option<CustomFinderPattern>,
}

impl Default for FinderPatternConfig {
    fn default() -> Self {
        Self {
            shape: FinderPatternShape::Square(Square),
            color: None,
            inner_color: None,
            custom: None,
        }
    }
}
