use vello::kurbo::BezPath;

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_star_path;

const SIZE_DIVISOR: f64 = 2.1;
const POINTS: usize = 5;

/// Star-shaped orphan module.
pub struct StarOrphan;

impl SingleModuleGeometry for StarOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        create_star_path(center, POINTS, ctx.scale / SIZE_DIVISOR)
    }
}
