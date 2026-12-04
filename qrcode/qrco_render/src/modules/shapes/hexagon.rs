use vello::kurbo::{Affine, BezPath};

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_hexagon_path;

const SIZE_DIVISOR: f64 = 2.1;
const ROTATION: f64 = 0.520;

/// Hexagon-shaped orphan module.
pub struct HexagonOrphan;

impl SingleModuleGeometry for HexagonOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        let path = create_hexagon_path(center.x, center.y, ctx.scale / SIZE_DIVISOR);
        let transform = Affine::rotate_about(ROTATION, center);
        transform * path
    }
}
