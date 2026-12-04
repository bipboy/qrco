use serde::{Deserialize, Serialize};
use vello::kurbo::Point;

use crate::finder_patterns::geometry::{FinderPatternParts, GeometryProvider, ShapeGeometry};
use crate::utils::{create_regular_polygon_path_rotated, recenter_stroked_finder_parts};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Copy, Default)]
#[serde(rename_all = "camelCase")]
pub struct Pentagon;

impl GeometryProvider for Pentagon {
    fn geometry(&self) -> ShapeGeometry {
        ShapeGeometry {
            outer_ring_percent: 0.90,
            inner_ring_percent: 0.66,
            center_percent: 0.48,
            rotation: -std::f64::consts::FRAC_PI_2,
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
        let stroke_width = outer_r - inner_r;

        let outer =
            create_regular_polygon_path_rotated(center.x, center.y, outer_r, 5, geom.rotation);
        let center_path =
            create_regular_polygon_path_rotated(center.x, center.y, center_r, 5, geom.rotation);
        let (outer_path, center_path) =
            recenter_stroked_finder_parts(outer, center_path, stroke_width, center);

        FinderPatternParts {
            outer_path,
            stroke_width,
            center_path,
        }
    }
}
