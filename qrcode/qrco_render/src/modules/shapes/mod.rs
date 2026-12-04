//! Pure geometry implementations for module shapes.
//!
//! Each shape implements geometry traits - no rendering logic.

mod circle;
mod classy;
mod cross;
mod drop;
mod fluid;
mod heart;
mod heptagon;
mod hexagon;
mod octagon;
mod pentagon;
mod rhombus;
mod rounded_square;
mod sparkle;
mod square;
mod squircle;
mod star;
mod triangle;

pub use circle::{Circle, CircleOrphan};
pub use classy::Classy;
pub use cross::CrossOrphan;
pub use drop::{Drop, DropChaos, DropRainLeft, DropRainRight};
pub use fluid::Fluid;
pub use heart::HeartOrphan;
pub use heptagon::HeptagonOrphan;
pub use hexagon::HexagonOrphan;
pub use octagon::OctagonOrphan;
pub use pentagon::PentagonOrphan;
pub use rhombus::RhombusOrphan;
pub use rounded_square::{RoundedSquare, RoundedSquareHBar, RoundedSquareVBar};
pub use sparkle::SparkleOrphan;
pub use square::{Square, SquareOrphan};
pub use squircle::{Squircle, SquircleOrphan};
pub use star::StarOrphan;
pub use triangle::TriangleOrphan;

use serde::{Deserialize, Serialize};
use vello::kurbo::BezPath;

use super::geometry::{GroupContext, GroupModuleGeometry, ModuleContext, SingleModuleGeometry};

/// Enum of all available module shapes.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Default)]
#[allow(dead_code)]
pub enum ModuleShape {
    #[default]
    Square,
    SquareOrphans,
    RoundedSquare,
    RoundedSquareHorizontalBar,
    RoundedSquareVerticalBar,
    Circle,
    CircleOrphans,
    DropOrphans,
    DropChaosOrphans,
    DropRainLeftOrphans,
    DropRainRightOrphans,
    OctagonOrphans,
    PentagonOrphans,
    HeptagonOrphans,
    StarOrphans,
    RhombusOrphans,
    HexagonOrphans,
    Squircle,
    SquircleOrphans,
    Classy,
    HeartOrphans,
    CrossOrphans,
    TriangleOrphans,
    SparkleOrphans,
    Fluid,
}

impl ModuleShape {
    /// Returns true if this shape uses grouping (connected modules).
    pub fn uses_grouping(&self) -> bool {
        matches!(
            self,
            ModuleShape::Square
                | ModuleShape::RoundedSquare
                | ModuleShape::RoundedSquareHorizontalBar
                | ModuleShape::RoundedSquareVerticalBar
                | ModuleShape::Classy
                | ModuleShape::Fluid
        )
    }

    /// Generate path for a single module (non-grouped shapes).
    pub fn single_to_path(&self, ctx: &ModuleContext) -> BezPath {
        match self {
            ModuleShape::SquareOrphans => SquareOrphan.to_path(ctx),
            ModuleShape::Circle => Circle.to_path(ctx),
            ModuleShape::CircleOrphans => CircleOrphan.to_path(ctx),
            ModuleShape::DropOrphans => Drop.to_path(ctx),
            ModuleShape::DropChaosOrphans => DropChaos.to_path(ctx),
            ModuleShape::DropRainLeftOrphans => DropRainLeft.to_path(ctx),
            ModuleShape::DropRainRightOrphans => DropRainRight.to_path(ctx),
            ModuleShape::OctagonOrphans => OctagonOrphan.to_path(ctx),
            ModuleShape::PentagonOrphans => PentagonOrphan.to_path(ctx),
            ModuleShape::HeptagonOrphans => HeptagonOrphan.to_path(ctx),
            ModuleShape::StarOrphans => StarOrphan.to_path(ctx),
            ModuleShape::RhombusOrphans => RhombusOrphan.to_path(ctx),
            ModuleShape::HexagonOrphans => HexagonOrphan.to_path(ctx),
            ModuleShape::Squircle => Squircle.to_path(ctx),
            ModuleShape::SquircleOrphans => SquircleOrphan.to_path(ctx),
            ModuleShape::HeartOrphans => HeartOrphan.to_path(ctx),
            ModuleShape::CrossOrphans => CrossOrphan.to_path(ctx),
            ModuleShape::TriangleOrphans => TriangleOrphan.to_path(ctx),
            ModuleShape::SparkleOrphans => SparkleOrphan.to_path(ctx),
            // Grouped shapes - should use group_to_path instead
            ModuleShape::Square
            | ModuleShape::RoundedSquare
            | ModuleShape::RoundedSquareHorizontalBar
            | ModuleShape::RoundedSquareVerticalBar
            | ModuleShape::Classy
            | ModuleShape::Fluid => {
                unreachable!("Grouped shapes should use group_to_path")
            }
        }
    }

    /// Generate path for a group of modules (grouped shapes).
    pub fn group_to_path(&self, ctx: &GroupContext) -> BezPath {
        match self {
            ModuleShape::Square => {
                if ctx.group.len() == 1 {
                    let (x, y) = ctx.group[0];
                    Square.to_path(&ctx.module_context(x, y))
                } else {
                    square::SquareGroup.to_path(ctx)
                }
            }
            ModuleShape::RoundedSquare => RoundedSquare.to_path(ctx),
            ModuleShape::RoundedSquareHorizontalBar => RoundedSquareHBar.to_path(ctx),
            ModuleShape::RoundedSquareVerticalBar => RoundedSquareVBar.to_path(ctx),
            ModuleShape::Classy => Classy.to_path(ctx),
            ModuleShape::Fluid => Fluid.to_path(ctx),
            // Non-grouped shapes - should use single_to_path instead
            _ => unreachable!("Non-grouped shapes should use single_to_path"),
        }
    }
}
