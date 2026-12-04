use vello::kurbo::{BezPath, Point};

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};

/// Half-extent of the cross as a fraction of half the module (slight inset so
/// neighbours don't merge into a solid block).
const REACH_FACTOR: f64 = 0.92;
/// Arm thickness as a fraction of the reach.
const ARM_FACTOR: f64 = 0.36;

/// Plus / cross orphan module - retro / pixel / medical vibe.
pub struct CrossOrphan;

impl SingleModuleGeometry for CrossOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        let r = ctx.scale / 2.0 * REACH_FACTOR;
        let t = r * ARM_FACTOR;
        let (cx, cy) = (center.x, center.y);

        let pts = [
            (cx - t, cy - r),
            (cx + t, cy - r),
            (cx + t, cy - t),
            (cx + r, cy - t),
            (cx + r, cy + t),
            (cx + t, cy + t),
            (cx + t, cy + r),
            (cx - t, cy + r),
            (cx - t, cy + t),
            (cx - r, cy + t),
            (cx - r, cy - t),
            (cx - t, cy - t),
        ];

        let mut path = BezPath::new();
        path.move_to(Point::new(pts[0].0, pts[0].1));
        for &(x, y) in &pts[1..] {
            path.line_to(Point::new(x, y));
        }
        path.close_path();
        path
    }
}
