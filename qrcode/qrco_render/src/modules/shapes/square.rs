use vello::kurbo::{BezPath, Point, Rect, Shape};

use crate::modules::geometry::{
    GroupContext, GroupModuleGeometry, ModuleContext, SingleModuleGeometry,
};

const ORPHAN_DIVISOR: f64 = 1.14;

/// Full-size square module.
pub struct Square;

impl SingleModuleGeometry for Square {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        let half = ctx.scale / 2.0;
        Rect::new(
            center.x - half,
            center.y - half,
            center.x + half,
            center.y + half,
        )
        .to_path(0.1)
    }
}

/// Smaller orphan square module.
pub struct SquareOrphan;

impl SingleModuleGeometry for SquareOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        let half = ctx.scale / 2.0 / ORPHAN_DIVISOR;
        Rect::new(
            center.x - half,
            center.y - half,
            center.x + half,
            center.y + half,
        )
        .to_path(0.1)
    }
}

/// Group of connected square modules.
pub(crate) struct SquareGroup;

impl GroupModuleGeometry for SquareGroup {
    fn to_path(&self, ctx: &GroupContext) -> BezPath {
        let mut path = BezPath::new();
        for &(px, py) in ctx.group {
            let pos_x = px as f64 * ctx.scale + ctx.border * ctx.scale;
            let pos_y = py as f64 * ctx.scale + ctx.border * ctx.scale;
            path.move_to(Point::new(pos_x, pos_y));
            path.line_to(Point::new(pos_x + ctx.scale, pos_y));
            path.line_to(Point::new(pos_x + ctx.scale, pos_y + ctx.scale));
            path.line_to(Point::new(pos_x, pos_y + ctx.scale));
            path.close_path();
        }
        path
    }
}
