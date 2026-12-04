use vello::kurbo::{BezPath, Ellipse, Shape};

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};

const ORPHAN_DIVISOR: f64 = 2.84;
const FULL_DIVISOR: f64 = 2.0;

/// Full-size circle module.
pub struct Circle;

impl SingleModuleGeometry for Circle {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        let radius = ctx.scale / FULL_DIVISOR;
        Ellipse::new(center, (radius, radius), 0.0).to_path(0.1)
    }
}

/// Smaller orphan circle module.
pub struct CircleOrphan;

impl SingleModuleGeometry for CircleOrphan {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let center = ctx.center();
        let radius = ctx.scale / ORPHAN_DIVISOR;
        Ellipse::new(center, (radius, radius), 0.0).to_path(0.1)
    }
}
