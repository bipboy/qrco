use vello::kurbo::BezPath;

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_regular_polygon_path_rotated;

const SIZE_DIVISOR: f64 = 2.1;
const ROTATION: f64 = -std::f64::consts::FRAC_PI_2;

/// Heptagon-shaped orphan module.
pub struct HeptagonOrphan;

impl SingleModuleGeometry for HeptagonOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        create_regular_polygon_path_rotated(
            center.x,
            center.y,
            ctx.scale / SIZE_DIVISOR,
            7,
            ROTATION,
        )
    }
}
