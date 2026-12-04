//! Pure geometry implementations for finder pattern shapes.
//!
//! Each shape implements only `GeometryProvider` - no rendering logic.

mod circle;
mod heptagon;
mod hexagon;
mod octagon;
mod pentagon;
mod rhombus;
mod rounded_square;
mod square;
mod squircle;

pub use circle::Circle;
pub use heptagon::Heptagon;
pub use hexagon::Hexagon;
pub use octagon::Octagon;
pub use pentagon::Pentagon;
pub use rhombus::Rhombus;
pub use rounded_square::{
    DROP_BL_RADII, DROP_BR_RADII, DROP_TL_RADII, DROP_TR_RADII, LEAF_DIAGONAL_TLBR_RADII,
    LEAF_DIAGONAL_TRBL_RADII, RoundedSquare, SINGLE_CORNER_BL_RADII, SINGLE_CORNER_BR_RADII,
    SINGLE_CORNER_TL_RADII, SINGLE_CORNER_TR_RADII, TICKET_BOTTOM_RADII, TICKET_LEFT_RADII,
    TICKET_RIGHT_RADII, TICKET_TOP_RADII,
};
pub use square::Square;
pub use squircle::Squircle;

use serde::{Deserialize, Serialize};
use vello::kurbo::Point;

use super::geometry::{FinderPatternParts, GeometryProvider, ShapeGeometry};

/// Enum of all available finder pattern shapes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Copy)]
pub enum FinderPatternShape {
    Circle(Circle),
    Square(Square),
    Octagon(Octagon),
    Hexagon(Hexagon),
    Pentagon(Pentagon),
    Heptagon(Heptagon),
    Rhombus(Rhombus),
    RoundedSquare(RoundedSquare),
    Squircle(Squircle),
}

impl Default for FinderPatternShape {
    fn default() -> Self {
        FinderPatternShape::Square(Square)
    }
}

// Single dispatch point - no more scattered match statements
impl GeometryProvider for FinderPatternShape {
    fn geometry(&self) -> ShapeGeometry {
        match self {
            FinderPatternShape::Circle(s) => s.geometry(),
            FinderPatternShape::Square(s) => s.geometry(),
            FinderPatternShape::Octagon(s) => s.geometry(),
            FinderPatternShape::Hexagon(s) => s.geometry(),
            FinderPatternShape::Pentagon(s) => s.geometry(),
            FinderPatternShape::Heptagon(s) => s.geometry(),
            FinderPatternShape::Rhombus(s) => s.geometry(),
            FinderPatternShape::RoundedSquare(s) => s.geometry(),
            FinderPatternShape::Squircle(s) => s.geometry(),
        }
    }

    fn to_parts(
        &self,
        center: Point,
        outer_r: f64,
        inner_r: f64,
        center_r: f64,
    ) -> FinderPatternParts {
        match self {
            FinderPatternShape::Circle(s) => s.to_parts(center, outer_r, inner_r, center_r),
            FinderPatternShape::Square(s) => s.to_parts(center, outer_r, inner_r, center_r),
            FinderPatternShape::Octagon(s) => s.to_parts(center, outer_r, inner_r, center_r),
            FinderPatternShape::Hexagon(s) => s.to_parts(center, outer_r, inner_r, center_r),
            FinderPatternShape::Pentagon(s) => s.to_parts(center, outer_r, inner_r, center_r),
            FinderPatternShape::Heptagon(s) => s.to_parts(center, outer_r, inner_r, center_r),
            FinderPatternShape::Rhombus(s) => s.to_parts(center, outer_r, inner_r, center_r),
            FinderPatternShape::RoundedSquare(s) => s.to_parts(center, outer_r, inner_r, center_r),
            FinderPatternShape::Squircle(s) => s.to_parts(center, outer_r, inner_r, center_r),
        }
    }
}
