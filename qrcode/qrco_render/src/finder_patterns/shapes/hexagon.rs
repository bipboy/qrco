use serde::{Deserialize, Serialize};
use vello::kurbo::Point;

use crate::finder_patterns::geometry::{FinderPatternParts, GeometryProvider, ShapeGeometry};
use crate::utils::create_regular_polygon_path_rotated;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Copy, Default)]
#[serde(rename_all = "camelCase")]
pub struct Hexagon;

impl GeometryProvider for Hexagon {
    fn geometry(&self) -> ShapeGeometry {
        ShapeGeometry {
            outer_ring_percent: 0.85,
            inner_ring_percent: 0.59,
            center_percent: 0.43,
            rotation: 0.520,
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
        let geom = self.geometry();

        FinderPatternParts {
            outer_path: create_regular_polygon_path_rotated(
                center.x,
                center.y,
                outer_r,
                6,
                geom.rotation,
            ),
            stroke_width: outer_r - inner_r,
            center_path: create_regular_polygon_path_rotated(
                center.x,
                center.y,
                center_r,
                6,
                geom.rotation,
            ),
        }
    }
}
