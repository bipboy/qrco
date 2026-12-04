use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use vello::kurbo::{Affine, BezPath};

use crate::modules::geometry::{ModuleContext, SingleModuleGeometry};
use crate::utils::create_drop_path;

const RADIUS_DIVISOR: f64 = 1.4;
const RAIN_LEFT_ANGLE: f64 = 45.0;
const RAIN_RIGHT_ANGLE: f64 = 315.0;
const CHAOS_ANGLES: [f64; 8] = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];

fn create_drop_with_rotation(ctx: &ModuleContext, angle_degrees: Option<f64>) -> BezPath {
    let center = ctx.center();
    let radius = ctx.scale / RADIUS_DIVISOR;
    let path = create_drop_path(center, radius);

    match angle_degrees {
        Some(degrees) => {
            let angle_radians = degrees.to_radians();
            let transform = Affine::translate(center.to_vec2())
                * Affine::rotate(angle_radians)
                * Affine::translate(-center.to_vec2());
            transform * path
        }
        None => path,
    }
}

fn get_chaos_angle(x: i32, y: i32) -> f64 {
    let mut hasher = DefaultHasher::new();
    x.hash(&mut hasher);
    y.hash(&mut hasher);
    let hash = hasher.finish();
    CHAOS_ANGLES[(hash % 8) as usize]
}

/// Drop shape module (no rotation).
pub struct Drop;

impl SingleModuleGeometry for Drop {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        create_drop_with_rotation(ctx, None)
    }
}

/// Drop shape with chaos rotation based on position.
pub struct DropChaos;

impl SingleModuleGeometry for DropChaos {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        let angle = get_chaos_angle(ctx.x, ctx.y);
        create_drop_with_rotation(ctx, Some(angle))
    }
}

/// Drop shape rotated 45° (rain left).
pub struct DropRainLeft;

impl SingleModuleGeometry for DropRainLeft {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        create_drop_with_rotation(ctx, Some(RAIN_LEFT_ANGLE))
    }
}

/// Drop shape rotated 315° (rain right).
pub struct DropRainRight;

impl SingleModuleGeometry for DropRainRight {
    fn to_path(&self, ctx: &ModuleContext) -> BezPath {
        create_drop_with_rotation(ctx, Some(RAIN_RIGHT_ANGLE))
    }
}
