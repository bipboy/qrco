use serde::{Deserialize, Serialize};
use vello::kurbo::{Point, RoundedRect, Shape};

use crate::finder_patterns::geometry::{FinderPatternParts, GeometryProvider, ShapeGeometry};

/// Default corner radii for rounded squares
const DEFAULT_CORNER_RADII: (f64, f64, f64, f64) = (40.0, 40.0, 40.0, 40.0);

/// Corner radius (in finder-canvas pixel units) shared by all named
/// corner-radii finder presets below. These presets are the single source of
/// truth for the geometry of the "extended" finder shapes - the front end
/// selects them by name and never specifies radii.
const FINDER_CORNER_PRESET_RADIUS: f64 = 60.0;
const R: f64 = FINDER_CORNER_PRESET_RADIUS;

// Preset corner radii `(top_left, top_right, bottom_right, bottom_left)`.

/// Leaf - opposite corners on the TR↔BL diagonal rounded.
pub const LEAF_DIAGONAL_TRBL_RADII: (f64, f64, f64, f64) = (0.0, R, 0.0, R);
/// Leaf - opposite corners on the TL↔BR diagonal rounded.
pub const LEAF_DIAGONAL_TLBR_RADII: (f64, f64, f64, f64) = (R, 0.0, R, 0.0);

/// Ticket - the two top corners rounded.
pub const TICKET_TOP_RADII: (f64, f64, f64, f64) = (R, R, 0.0, 0.0);
/// Ticket - the two bottom corners rounded.
pub const TICKET_BOTTOM_RADII: (f64, f64, f64, f64) = (0.0, 0.0, R, R);
/// Ticket - the two left corners rounded.
pub const TICKET_LEFT_RADII: (f64, f64, f64, f64) = (R, 0.0, 0.0, R);
/// Ticket - the two right corners rounded.
pub const TICKET_RIGHT_RADII: (f64, f64, f64, f64) = (0.0, R, R, 0.0);

/// Drop - three corners rounded, top-left sharp.
pub const DROP_TL_RADII: (f64, f64, f64, f64) = (0.0, R, R, R);
/// Drop - three corners rounded, top-right sharp.
pub const DROP_TR_RADII: (f64, f64, f64, f64) = (R, 0.0, R, R);
/// Drop - three corners rounded, bottom-right sharp.
pub const DROP_BR_RADII: (f64, f64, f64, f64) = (R, R, 0.0, R);
/// Drop - three corners rounded, bottom-left sharp.
pub const DROP_BL_RADII: (f64, f64, f64, f64) = (R, R, R, 0.0);

/// Single rounded corner (rest sharp) - top-left.
pub const SINGLE_CORNER_TL_RADII: (f64, f64, f64, f64) = (R, 0.0, 0.0, 0.0);
/// Single rounded corner (rest sharp) - top-right.
pub const SINGLE_CORNER_TR_RADII: (f64, f64, f64, f64) = (0.0, R, 0.0, 0.0);
/// Single rounded corner (rest sharp) - bottom-right.
pub const SINGLE_CORNER_BR_RADII: (f64, f64, f64, f64) = (0.0, 0.0, R, 0.0);
/// Single rounded corner (rest sharp) - bottom-left.
pub const SINGLE_CORNER_BL_RADII: (f64, f64, f64, f64) = (0.0, 0.0, 0.0, R);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Copy)]
#[serde(rename_all = "camelCase")]
pub struct RoundedSquare {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner_radii: Option<(f64, f64, f64, f64)>,
}

impl RoundedSquare {
    pub fn new(corner_radii: Option<(f64, f64, f64, f64)>) -> Self {
        Self { corner_radii }
    }

    fn radii(&self) -> (f64, f64, f64, f64) {
        self.corner_radii.unwrap_or(DEFAULT_CORNER_RADII)
    }
}

impl Default for RoundedSquare {
    fn default() -> Self {
        Self { corner_radii: None }
    }
}

impl GeometryProvider for RoundedSquare {
    fn geometry(&self) -> ShapeGeometry {
        ShapeGeometry {
            outer_ring_percent: 1.0,
            inner_ring_percent: 0.70,
            center_percent: 0.43,
            rotation: 0.0,
            stroke_compensation: 0.0,
        }
    }

    fn to_parts(
        &self,
        center: Point,
        outer_r: f64,
        inner_r: f64,
        center_r: f64,
    ) -> FinderPatternParts {
        let stroke_width = outer_r - inner_r;
        let radii = self.radii();

        let stroke_rect = RoundedRect::new(
            center.x - outer_r + stroke_width / 2.0,
            center.y - outer_r + stroke_width / 2.0,
            center.x + outer_r - stroke_width / 2.0,
            center.y + outer_r - stroke_width / 2.0,
            radii,
        );

        let center_rect = RoundedRect::new(
            center.x - center_r,
            center.y - center_r,
            center.x + center_r,
            center.y + center_r,
            (radii.0 / 2.0, radii.1 / 2.0, radii.2 / 2.0, radii.3 / 2.0),
        );

        FinderPatternParts {
            outer_path: stroke_rect.to_path(0.1),
            stroke_width,
            center_path: center_rect.to_path(0.1),
        }
    }
}
