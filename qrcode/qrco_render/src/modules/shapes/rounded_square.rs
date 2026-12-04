use vello::kurbo::{BezPath, RoundedRect, Shape};

use crate::modules::geometry::{GroupContext, GroupModuleGeometry};
use crate::utils::get_radii_from_neighbors;

use super::square::SquareGroup;

const BAR_DIVISOR: f64 = 1.14;

/// Rounded square module group.
pub struct RoundedSquare;

impl GroupModuleGeometry for RoundedSquare {
    fn to_path(&self, ctx: &GroupContext) -> BezPath {
        if ctx.corner_radius == 0.0 {
            return SquareGroup.to_path(ctx);
        }

        let mut path = BezPath::new();
        let half = ctx.scale / 2.0;

        for &(px, py) in ctx.group {
            let module_ctx = ctx.module_context(px, py);
            let center = module_ctx.center();
            let neighbors = ctx.get_neighbors(px, py);
            let radii = get_radii_from_neighbors(Some(neighbors), ctx.corner_radius);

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

/// Horizontal bar variant of rounded square.
pub struct RoundedSquareHBar;

impl GroupModuleGeometry for RoundedSquareHBar {
    fn to_path(&self, ctx: &GroupContext) -> BezPath {
        let mut path = BezPath::new();
        let half = ctx.scale / 2.0;
        let bar_half = half / BAR_DIVISOR;

        for &(px, py) in ctx.group {
            let module_ctx = ctx.module_context(px, py);
            let center = module_ctx.center();
            let neighbors = ctx.get_neighbors(px, py);

            let radii = match (neighbors[0], neighbors[2]) {
                (false, false) => (
                    ctx.corner_radius,
                    ctx.corner_radius,
                    ctx.corner_radius,
                    ctx.corner_radius,
                ),
                (false, true) => (ctx.corner_radius, 0.0, 0.0, ctx.corner_radius),
                (true, false) => (0.0, ctx.corner_radius, ctx.corner_radius, 0.0),
                (true, true) => (0.0, 0.0, 0.0, 0.0),
            };

            let rect = RoundedRect::new(
                center.x - half,
                center.y - bar_half,
                center.x + half,
                center.y + bar_half,
                radii,
            );

            for el in rect.path_elements(0.1) {
                path.push(el);
            }
        }
        path
    }
}

/// Vertical bar variant of rounded square.
pub struct RoundedSquareVBar;

impl GroupModuleGeometry for RoundedSquareVBar {
    fn to_path(&self, ctx: &GroupContext) -> BezPath {
        let mut path = BezPath::new();
        let half = ctx.scale / 2.0;
        let bar_half = half / BAR_DIVISOR;

        for &(px, py) in ctx.group {
            let module_ctx = ctx.module_context(px, py);
            let center = module_ctx.center();
            let neighbors = ctx.get_neighbors(px, py);

            let radii = match (neighbors[1], neighbors[3]) {
                (false, false) => (
                    ctx.corner_radius,
                    ctx.corner_radius,
                    ctx.corner_radius,
                    ctx.corner_radius,
                ),
                (false, true) => (ctx.corner_radius, ctx.corner_radius, 0.0, 0.0),
                (true, false) => (0.0, 0.0, ctx.corner_radius, ctx.corner_radius),
                (true, true) => (0.0, 0.0, 0.0, 0.0),
            };

            let rect = RoundedRect::new(
                center.x - bar_half,
                center.y - half,
                center.x + bar_half,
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
