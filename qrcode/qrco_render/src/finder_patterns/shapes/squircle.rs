use serde::{Deserialize, Serialize};
use vello::kurbo::Point;

use crate::finder_patterns::geometry::{FinderPatternParts, GeometryProvider, ShapeGeometry};
use crate::utils::create_superellipse_path;

/// Superellipse exponent. `4.0` yields the familiar smooth "squircle" - fuller
/// than a rounded square, rounder than a square, with continuous curvature.
const SQUIRCLE_EXPONENT: f64 = 4.0;

/// Number of segments approximating the outline. Smooth at QR resolutions.
const SQUIRCLE_SAMPLES: u32 = 96;

/// Squircle (superellipse) finder shape. Square-ish footprint with smoothly
/// rounded sides - a premium, continuous-corner look distinct from the
/// arc-based `RoundedSquare`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Copy, Default)]
#[serde(rename_all = "camelCase")]
pub struct Squircle;

impl GeometryProvider for Squircle {
    fn geometry(&self) -> ShapeGeometry {
        // Fill the finder canvas like a square (it is squarish), with the same
        // ring/center proportions as Square/RoundedSquare.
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
        // Inset the ring by half the stroke width so the OUTER edge of the
        // stroke lands exactly on `outer_r` (the 7×7 finder boundary), matching
        // Square's behaviour. Without this the centred stroke would extend to
        // `outer_r + stroke_width/2` and overflow past the QR border, breaking
        // scannability.
        let ring_radius = (outer_r - stroke_width / 2.0).max(0.0);

        FinderPatternParts {
            outer_path: create_superellipse_path(
                center.x,
                center.y,
                ring_radius,
                SQUIRCLE_EXPONENT,
                SQUIRCLE_SAMPLES,
            ),
            stroke_width,
            center_path: create_superellipse_path(
                center.x,
                center.y,
                center_r,
                SQUIRCLE_EXPONENT,
                SQUIRCLE_SAMPLES,
            ),
        }
    }
}
