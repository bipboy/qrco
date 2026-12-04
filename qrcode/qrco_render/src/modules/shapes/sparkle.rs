use vello::kurbo::BezPath;

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_star_path;

/// Outer radius as a fraction of half the module.
const SIZE_FACTOR: f64 = 0.98;
/// Four points → a "sparkle" / shine glyph (complements the 5-point star).
const POINTS: usize = 4;

/// Four-point sparkle orphan module.
pub struct SparkleOrphan;

impl SingleModuleGeometry for SparkleOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        create_star_path(center, POINTS, ctx.scale / 2.0 * SIZE_FACTOR)
    }
}
