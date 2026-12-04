use serde::{Deserialize, Serialize};
use vello::kurbo::{Circle as KurboCircle, Point, Shape};

use crate::finder_patterns::geometry::{FinderPatternParts, GeometryProvider, ShapeGeometry};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Copy, Default)]
#[serde(rename_all = "camelCase")]
pub struct Circle;

impl GeometryProvider for Circle {
    fn geometry(&self) -> ShapeGeometry {
        ShapeGeometry {
            outer_ring_percent: 0.87,
            inner_ring_percent: 0.60,
            center_percent: 0.48,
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
        FinderPatternParts {
            outer_path: KurboCircle::new(center, outer_r).to_path(0.1),
            stroke_width: outer_r - inner_r,
            center_path: KurboCircle::new(center, center_r).to_path(0.1),
        }
    }
}
