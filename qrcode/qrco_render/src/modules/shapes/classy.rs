use vello::kurbo::{BezPath, RoundedRect, Shape};

use crate::modules::geometry::{GroupContext, GroupModuleGeometry};

/// Fraction of half-module used as the leaf corner radius. Slightly under 1.0
/// keeps the rounded corners crisp without swallowing the whole module.
const RADIUS_FACTOR: f64 = 0.95;

/// "Classy" connected style: only the diagonal corners (top-left and
/// bottom-right) round when exposed, leaving top-right / bottom-left sharp. An
/// isolated module becomes a leaf/eye; connected runs gain a woven, directional
/// flow distinct from [`Smooth`]'s symmetric pills.
///
/// [`Smooth`]: super::smooth::Smooth
pub struct Classy;

impl GroupModuleGeometry for Classy {
    fn to_path(&self, ctx: &GroupContext) -> BezPath {
        let mut path = BezPath::new();
        let half = ctx.scale / 2.0;
        let r = half * RADIUS_FACTOR;

        for &(px, py) in ctx.group {
            let module_ctx = ctx.module_context(px, py);
            let center = module_ctx.center();
            let [left, top, right, bottom] = ctx.get_neighbors(px, py);

            // Round the leaf diagonal corners only when their two orthogonal
            // edges are both exposed; the off-diagonal corners stay sharp.
            let tl = if !top && !left { r } else { 0.0 };
            let br = if !bottom && !right { r } else { 0.0 };
            let radii = (tl, 0.0, br, 0.0); // (TL, TR, BR, BL)

            let rect = RoundedRect::new(
                center.x - half,
                center.y - half,
                center.x + half,
                center.y + half,
                radii,
            );
            for el in rect.path_elements(0.1) {
                path.push(el);
            }
        }
        path
    }
}
