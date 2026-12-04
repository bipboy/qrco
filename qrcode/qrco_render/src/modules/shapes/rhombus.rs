use vello::kurbo::BezPath;

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_regular_polygon_path_rotated;

const SIZE_DIVISOR: f64 = 2.1;

/// Rhombus-shaped orphan module.
pub struct RhombusOrphan;

impl SingleModuleGeometry for RhombusOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        create_regular_polygon_path_rotated(center.x, center.y, ctx.scale / SIZE_DIVISOR, 4, 0.0)
    }
}
