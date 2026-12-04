use vello::kurbo::{Affine, BezPath, Shape};

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_regular_polygon_path_rotated;

/// Circumradius as a fraction of half the module.
const SIZE_FACTOR: f64 = 1.02;

/// Upward-pointing triangle orphan module. The raw triangle's bounding box is
/// taller above its circumcentre than below, so it is re-centred on its bbox to
/// sit squarely in the cell.
pub struct TriangleOrphan;

impl SingleModuleGeometry for TriangleOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        let r = ctx.scale / 2.0 * SIZE_FACTOR;
        let tri = create_regular_polygon_path_rotated(
            center.x,
            center.y,
            r,
            3,
            -std::f64::consts::FRAC_PI_2,
        );
        if tri.is_empty() {
            return tri;
        }
        let bbox = tri.bounding_box();
        let dx = center.x - (bbox.x0 + bbox.x1) / 2.0;
        let dy = center.y - (bbox.y0 + bbox.y1) / 2.0;
        Affine::translate((dx, dy)) * tri
    }
}
