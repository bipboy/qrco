use serde::{Deserialize, Serialize};
use vello::kurbo::{Point, Rect, Shape};

use crate::finder_patterns::geometry::{FinderPatternParts, GeometryProvider, ShapeGeometry};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Copy, Default)]
#[serde(rename_all = "camelCase")]
pub struct Square;

impl GeometryProvider for Square {
    fn geometry(&self) -> ShapeGeometry {
        ShapeGeometry {
            outer_ring_percent: 1.0,
            inner_ring_percent: 0.70,
            center_percent: 0.43,
            rotation: 0.0,
            stroke_compensation: 0.0,
        }
    }

    fn to_parts(
        &self,
        center: Point,
        outer_r: f64,
        inner_r: f64,
        center_r: f64,
    ) -> FinderPatternParts {
        let stroke_width = outer_r - inner_r;

        // Stroke rect is inset by half stroke width
        let stroke_rect = Rect::new(
            center.x - outer_r + stroke_width / 2.0,
            center.y - outer_r + stroke_width / 2.0,
            center.x + outer_r - stroke_width / 2.0,
            center.y + outer_r - stroke_width / 2.0,
        );

        let center_rect = Rect::new(
            center.x - center_r,
            center.y - center_r,
            center.x + center_r,
            center.y + center_r,
        );

        FinderPatternParts {
            outer_path: stroke_rect.to_path(0.1),
            stroke_width,
            center_path: center_rect.to_path(0.1),
        }
    }
}
