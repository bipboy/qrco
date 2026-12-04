//! Pure geometry types for finder patterns.
//!
//! This module contains renderer-agnostic geometry that can be consumed
//! by any backend (Vello, SVG, PDF, etc.)

use vello::kurbo::{BezPath, Point};

/// Pure geometry output from a finder pattern shape.
/// Contains all the paths needed to render the pattern.
///
// TODO(finder-split): future "pro" feature - independent shapes for the
// outer frame and the inner ball (pupil), like qr-code-styling. Today both
// `outer_path` and `center_path` are emitted by a SINGLE shape's `to_parts`.
// To split them, `to_parts` (or a new entry point) must accept two shape
// providers - one driving the frame ring, one driving the ball - and combine
// their geometry here. Start with a design plan before touching this.
#[derive(Debug, Clone)]
pub struct FinderPatternParts {
    /// Path for the outer ring (to be stroked)
    pub outer_path: BezPath,
    /// Stroke width for the outer ring
    pub stroke_width: f64,
    /// Path for the center element (to be filled)
    pub center_path: BezPath,
}

/// Geometry configuration for a shape.
/// All values are percentages of max_radius (0.0 - 1.0).
#[derive(Debug, Clone, Copy)]
pub struct ShapeGeometry {
    /// Outer ring: percent of max_radius (typically 0.80-1.0)
    pub outer_ring_percent: f64,
    /// Inner ring boundary: percent of max_radius (typically 0.55-0.70)
    pub inner_ring_percent: f64,
    /// Center element: percent of max_radius (typically 0.40-0.48)
    pub center_percent: f64,
    /// Shape rotation in radians
    pub rotation: f64,
    /// Stroke compensation in pixels (subtracted from radii)
    pub stroke_compensation: f64,
}

impl ShapeGeometry {
    pub fn calculate_outer_radius(&self, max_radius: f64) -> f64 {
        (max_radius * self.outer_ring_percent - self.stroke_compensation).max(0.0)
    }

    pub fn calculate_inner_radius(&self, max_radius: f64) -> f64 {
        (max_radius * self.inner_ring_percent).max(0.0)
    }

    pub fn calculate_center_radius(&self, max_radius: f64) -> f64 {
        (max_radius * self.center_percent).max(0.0)
    }

    pub fn is_valid(&self, outer_r: f64, inner_r: f64, center_r: f64) -> bool {
        outer_r > 0.0 && center_r > 0.0 && inner_r > 0.0 && outer_r > inner_r && inner_r > center_r
    }
}

/// Canvas bounds for rendering a finder pattern.
#[derive(Debug, Clone, Copy)]
pub struct CanvasBox {
    pub center: Point,
    pub size: f64,
    pub max_radius: f64,
}

impl CanvasBox {
    pub fn new(center_x: f64, center_y: f64, size: f64) -> Self {
        Self {
            center: Point::new(center_x, center_y),
            size,
            max_radius: size / 2.0,
        }
    }

    pub fn is_radius_valid(&self, radius: f64) -> bool {
        radius > 0.0 && radius <= self.max_radius
    }
}

/// Trait for shapes that can produce pure geometry.
/// This is the single source of truth for shape geometry.
///
// TODO(finder-split): `to_parts` currently derives BOTH the frame ring and
// the center ball from one shape. For independent frame/ball shapes, either
// add a sibling trait/method that returns only the center geometry, or have
// the caller invoke two providers and merge their `FinderPatternParts`.
pub trait GeometryProvider {
    /// Returns the geometry configuration for this shape.
    fn geometry(&self) -> ShapeGeometry;

    /// Generates the pure geometry paths for this shape.
    ///
    /// # Arguments
    /// * `center` - Center point of the finder pattern
    /// * `outer_r` - Outer radius
    /// * `inner_r` - Inner radius (where outer ring ends)
    /// * `center_r` - Center element radius
    fn to_parts(
        &self,
        center: Point,
        outer_r: f64,
        inner_r: f64,
        center_r: f64,
    ) -> FinderPatternParts;

    /// Convenience method to generate parts from a canvas.
    fn to_parts_from_canvas(&self, canvas: &CanvasBox) -> Option<FinderPatternParts> {
        let geom = self.geometry();
        let outer_r = geom.calculate_outer_radius(canvas.max_radius);
        let inner_r = geom.calculate_inner_radius(canvas.max_radius);
        let center_r = geom.calculate_center_radius(canvas.max_radius);

        if !geom.is_valid(outer_r, inner_r, center_r) || !canvas.is_radius_valid(outer_r) {
            return None;
        }

        Some(self.to_parts(canvas.center, outer_r, inner_r, center_r))
    }
}
