use vello::kurbo::BezPath;

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_heart_path;

/// Module fill factor. Hearts are wider than tall once normalised, so a touch
/// under the full module keeps neighbours from colliding.
const SIZE_DIVISOR: f64 = 2.05;

/// Outline sample count. Smooth at QR module resolutions.
const HEART_SAMPLES: u32 = 80;

/// Heart-shaped orphan module - decorative, for marketing / events.
pub struct HeartOrphan;

impl SingleModuleGeometry for HeartOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        create_heart_path(center, ctx.scale / SIZE_DIVISOR, HEART_SAMPLES)
    }
}
