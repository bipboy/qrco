use vello::kurbo::BezPath;

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_regular_polygon_path_rotated;

const SIZE_DIVISOR: f64 = 2.1;
const ROTATION: f64 = 0.392;

/// Octagon-shaped orphan module.
pub struct OctagonOrphan;

impl SingleModuleGeometry for OctagonOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        create_regular_polygon_path_rotated(
            center.x,
            center.y,
            ctx.scale / SIZE_DIVISOR,
            8,
            ROTATION,
        )
    }
}
