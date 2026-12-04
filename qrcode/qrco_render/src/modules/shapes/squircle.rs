use vello::kurbo::BezPath;

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_superellipse_path;

/// Superellipse exponent. `4.0` is the familiar "squircle": fuller than a
/// rounded square, softer than a square, with continuous-curvature corners.
const SQUIRCLE_EXPONENT: f64 = 4.0;

/// Outline sample count. Smooth at QR module resolutions.
const SQUIRCLE_SAMPLES: u32 = 64;

/// Full-size squircle fills the module like a soft square; neighbours touch at
/// edge midpoints, so a field reads as soft connected tiles.
const FULL_DIVISOR: f64 = 2.0;

/// Smaller "soft dot" variant. Matches `CircleOrphan`'s divisor so the two read
/// at the same visual weight.
const ORPHAN_DIVISOR: f64 = 2.84;

/// Full-size squircle module (soft square).
pub struct Squircle;

impl SingleModuleGeometry for Squircle {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        let radius = ctx.scale / FULL_DIVISOR;
        create_superellipse_path(
            center.x,
            center.y,
            radius,
            SQUIRCLE_EXPONENT,
            SQUIRCLE_SAMPLES,
        )
    }
}

/// Smaller orphan squircle module (soft dot).
pub struct SquircleOrphan;

impl SingleModuleGeometry for SquircleOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        let radius = ctx.scale / ORPHAN_DIVISOR;
        create_superellipse_path(
            center.x,
            center.y,
            radius,
            SQUIRCLE_EXPONENT,
            SQUIRCLE_SAMPLES,
        )
    }
}
