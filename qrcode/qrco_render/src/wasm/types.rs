//! WASM type wrappers for rendering

use super::{
    CoreCircle, CoreFinderPatternShape, CoreGradientColorKind, CoreHeptagon, CoreHexagon,
    CoreImageFormat, CoreModuleShape, CoreOctagon, CorePentagon, CoreRhombus, CoreRoundedSquare,
    CoreSquare, CoreSquircle,
};
use crate::finder_patterns::shapes::{
    DROP_BL_RADII, DROP_BR_RADII, DROP_TL_RADII, DROP_TR_RADII, LEAF_DIAGONAL_TLBR_RADII,
    LEAF_DIAGONAL_TRBL_RADII, SINGLE_CORNER_BL_RADII, SINGLE_CORNER_BR_RADII,
    SINGLE_CORNER_TL_RADII, SINGLE_CORNER_TR_RADII, TICKET_BOTTOM_RADII, TICKET_LEFT_RADII,
    TICKET_RIGHT_RADII, TICKET_TOP_RADII,
};
use wasm_bindgen::prelude::*;

/// Image format for rendering
#[wasm_bindgen]
#[derive(Debug, Clone, Copy)]
pub enum ImageFormat {
    Png = 0,
    Jpeg = 1,
    WebP = 2,
    Avif = 3,
    Tiff = 4,
}

impl From<ImageFormat> for CoreImageFormat {
    fn from(format: ImageFormat) -> Self {
        match format {
            ImageFormat::Png => CoreImageFormat::Png,
            ImageFormat::Jpeg => CoreImageFormat::Jpeg,
            ImageFormat::WebP => CoreImageFormat::WebP,
            ImageFormat::Avif => CoreImageFormat::Avif,
            ImageFormat::Tiff => CoreImageFormat::Tiff,
        }
    }
}

/// Color stop for gradients (RGBA)
#[wasm_bindgen]
#[derive(Debug, Clone, Copy)]
pub struct ColorStop {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[wasm_bindgen]
impl ColorStop {
    #[wasm_bindgen(constructor)]
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> ColorStop {
        ColorStop { r, g, b, a }
    }

    /// Create from hex string (#RRGGBB or #RRGGBBAA)
    #[wasm_bindgen(js_name = fromHex)]
    pub fn from_hex(hex: &str) -> Result<ColorStop, JsValue> {
        let hex = hex.trim_start_matches('#');

        let (r, g, b, a) = match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16)
                    .map_err(|e| JsValue::from_str(&e.to_string()))?;
                let g = u8::from_str_radix(&hex[2..4], 16)
                    .map_err(|e| JsValue::from_str(&e.to_string()))?;
                let b = u8::from_str_radix(&hex[4..6], 16)
                    .map_err(|e| JsValue::from_str(&e.to_string()))?;
                (r, g, b, 255)
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16)
                    .map_err(|e| JsValue::from_str(&e.to_string()))?;
                let g = u8::from_str_radix(&hex[2..4], 16)
                    .map_err(|e| JsValue::from_str(&e.to_string()))?;
                let b = u8::from_str_radix(&hex[4..6], 16)
                    .map_err(|e| JsValue::from_str(&e.to_string()))?;
                let a = u8::from_str_radix(&hex[6..8], 16)
                    .map_err(|e| JsValue::from_str(&e.to_string()))?;
                (r, g, b, a)
            }
            _ => {
                return Err(JsValue::from_str(
                    "Invalid hex color format. Use #RRGGBB or #RRGGBBAA",
                ));
            }
        };

        Ok(ColorStop { r, g, b, a })
    }
}

/// Gradient type
#[wasm_bindgen]
#[derive(Debug, Clone, Copy)]
pub enum GradientType {
    Linear = 0,
    Radial = 1,
    Sweep = 2,
}

/// Gradient configuration
#[wasm_bindgen]
pub struct GradientConfig {
    stops: Vec<ColorStop>,
    gradient_type: GradientType,
    param1: f32,
    param2: f32,
}

#[wasm_bindgen]
impl GradientConfig {
    /// Create linear gradient with angle in radians (0 = left→right, π/2 = top→bottom)
    #[wasm_bindgen(js_name = linear)]
    pub fn linear(stops: Vec<ColorStop>, angle: f32) -> GradientConfig {
        GradientConfig {
            stops,
            gradient_type: GradientType::Linear,
            param1: angle,
            param2: 0.0,
        }
    }

    /// Create radial gradient
    #[wasm_bindgen(js_name = radial)]
    pub fn radial(stops: Vec<ColorStop>, radius: f32) -> GradientConfig {
        GradientConfig {
            stops,
            gradient_type: GradientType::Radial,
            param1: radius,
            param2: 0.0,
        }
    }

    /// Create sweep gradient
    #[wasm_bindgen(js_name = sweep)]
    pub fn sweep(stops: Vec<ColorStop>, start_angle: f32, end_angle: f32) -> GradientConfig {
        GradientConfig {
            stops,
            gradient_type: GradientType::Sweep,
            param1: start_angle,
            param2: end_angle,
        }
    }
}

impl GradientConfig {
    pub fn to_core(&self) -> crate::GradientColor {
        let kind = match self.gradient_type {
            GradientType::Linear => CoreGradientColorKind::Linear(self.param1),
            GradientType::Radial => CoreGradientColorKind::Radial(self.param1),
            GradientType::Sweep => CoreGradientColorKind::Sweep(self.param1, self.param2),
        };

        crate::GradientColor {
            stops: self.stops.iter().map(|s| (s.r, s.g, s.b, s.a)).collect(),
            kind,
        }
    }
}

/// Module shape types - ALL available shapes
/// Grouped by type: Squares (0-4), Circles (5-6), Drops (7-10), Polygons (11-16)
#[wasm_bindgen]
#[derive(Debug, Clone, Copy)]
pub enum ModuleShape {
    // Squares
    Square = 0,
    SquareOrphans = 1,
    RoundedSquare = 2,
    RoundedSquareHorizontalBar = 3,
    RoundedSquareVerticalBar = 4,
    // Circles
    Circle = 5,
    CircleOrphans = 6,
    // Drops
    DropOrphans = 7,
    DropChaosOrphans = 8,
    DropRainLeftOrphans = 9,
    DropRainRightOrphans = 10,
    // Polygons
    OctagonOrphans = 11,
    PentagonOrphans = 12,
    HeptagonOrphans = 13,
    StarOrphans = 14,
    RhombusOrphans = 15,
    HexagonOrphans = 16,
    // Squircles (soft superellipse)
    Squircle = 17,
    SquircleOrphans = 18,
    // Connected premium style
    Classy = 19,
    // Decorative figures
    HeartOrphans = 20,
    CrossOrphans = 21,
    TriangleOrphans = 22,
    SparkleOrphans = 23,
    // Connected fluid
    Fluid = 24,
}

impl From<ModuleShape> for CoreModuleShape {
    fn from(shape: ModuleShape) -> Self {
        match shape {
            ModuleShape::Square => CoreModuleShape::Square,
            ModuleShape::SquareOrphans => CoreModuleShape::SquareOrphans,
            ModuleShape::RoundedSquare => CoreModuleShape::RoundedSquare,
            ModuleShape::RoundedSquareHorizontalBar => CoreModuleShape::RoundedSquareHorizontalBar,
            ModuleShape::RoundedSquareVerticalBar => CoreModuleShape::RoundedSquareVerticalBar,
            ModuleShape::Circle => CoreModuleShape::Circle,
            ModuleShape::CircleOrphans => CoreModuleShape::CircleOrphans,
            ModuleShape::DropOrphans => CoreModuleShape::DropOrphans,
            ModuleShape::DropChaosOrphans => CoreModuleShape::DropChaosOrphans,
            ModuleShape::DropRainLeftOrphans => CoreModuleShape::DropRainLeftOrphans,
            ModuleShape::DropRainRightOrphans => CoreModuleShape::DropRainRightOrphans,
            ModuleShape::OctagonOrphans => CoreModuleShape::OctagonOrphans,
            ModuleShape::PentagonOrphans => CoreModuleShape::PentagonOrphans,
            ModuleShape::HeptagonOrphans => CoreModuleShape::HeptagonOrphans,
            ModuleShape::StarOrphans => CoreModuleShape::StarOrphans,
            ModuleShape::RhombusOrphans => CoreModuleShape::RhombusOrphans,
            ModuleShape::HexagonOrphans => CoreModuleShape::HexagonOrphans,
            ModuleShape::Squircle => CoreModuleShape::Squircle,
            ModuleShape::SquircleOrphans => CoreModuleShape::SquircleOrphans,
            ModuleShape::Classy => CoreModuleShape::Classy,
            ModuleShape::HeartOrphans => CoreModuleShape::HeartOrphans,
            ModuleShape::CrossOrphans => CoreModuleShape::CrossOrphans,
            ModuleShape::TriangleOrphans => CoreModuleShape::TriangleOrphans,
            ModuleShape::SparkleOrphans => CoreModuleShape::SparkleOrphans,
            ModuleShape::Fluid => CoreModuleShape::Fluid,
        }
    }
}

/// Finder pattern shape types - ALL available shapes
/// Ordered: Basic shapes (0-2), then Polygons by sides descending (3-6), then
/// Rhombus (7). Single-rounded-corner presets (18-21) are RoundedSquare with
/// fixed radii defined in the core (source of truth - no front-end radii map).
///
// TODO(finder-split): future "pro" feature - pick an independent shape for the
// inner ball (pupil) vs the outer frame. This enum is reused for both halves;
// the split will likely add a separate `inner_shape` to the WASM config /
// renderer setter rather than new enum variants (see
// finder_patterns::FinderPatternConfig and geometry::GeometryProvider).
#[wasm_bindgen]
#[derive(Debug, Clone, Copy)]
pub enum FinderShape {
    Square = 0,
    Circle = 1,
    RoundedSquare = 2,
    Octagon = 3,  // 8 sides
    Heptagon = 4, // 7 sides
    Hexagon = 5,  // 6 sides
    Pentagon = 6, // 5 sides
    Rhombus = 7,  // 4 sides (diamond)
    // Leaf - two opposite corners rounded.
    LeafDiagonalTRBL = 8,
    LeafDiagonalTLBR = 9,
    // Ticket - two adjacent corners rounded.
    TicketTop = 10,
    TicketBottom = 11,
    TicketLeft = 12,
    TicketRight = 13,
    // Drop - three corners rounded, one sharp.
    DropTL = 14,
    DropTR = 15,
    DropBR = 16,
    DropBL = 17,
    // Single rounded corner (rest sharp). Radii presets live in qrco_render
    // core (finder_patterns::shapes::rounded_square).
    CornerTL = 18,
    CornerTR = 19,
    CornerBR = 20,
    CornerBL = 21,
    // Squircle (superellipse) - smooth continuous-corner square.
    Squircle = 22,
}

impl FinderShape {
    pub fn to_core(&self) -> CoreFinderPatternShape {
        self.to_core_with_radii(None)
    }

    fn to_core_with_radii(
        &self,
        corner_radii: Option<(f64, f64, f64, f64)>,
    ) -> CoreFinderPatternShape {
        match self {
            FinderShape::Square => CoreFinderPatternShape::Square(CoreSquare::default()),
            FinderShape::Circle => CoreFinderPatternShape::Circle(CoreCircle::default()),
            FinderShape::RoundedSquare => {
                CoreFinderPatternShape::RoundedSquare(CoreRoundedSquare::new(corner_radii))
            }
            FinderShape::Octagon => CoreFinderPatternShape::Octagon(CoreOctagon::default()),
            FinderShape::Hexagon => CoreFinderPatternShape::Hexagon(CoreHexagon::default()),
            FinderShape::Pentagon => CoreFinderPatternShape::Pentagon(CorePentagon::default()),
            FinderShape::Heptagon => CoreFinderPatternShape::Heptagon(CoreHeptagon::default()),
            FinderShape::Rhombus => CoreFinderPatternShape::Rhombus(CoreRhombus::default()),
            // Named corner-radii presets: radii are fixed in core, the incoming
            // `corner_radii` (if any) is intentionally ignored.
            FinderShape::LeafDiagonalTRBL => CoreFinderPatternShape::RoundedSquare(
                CoreRoundedSquare::new(Some(LEAF_DIAGONAL_TRBL_RADII)),
            ),
            FinderShape::LeafDiagonalTLBR => CoreFinderPatternShape::RoundedSquare(
                CoreRoundedSquare::new(Some(LEAF_DIAGONAL_TLBR_RADII)),
            ),
            FinderShape::TicketTop => CoreFinderPatternShape::RoundedSquare(
                CoreRoundedSquare::new(Some(TICKET_TOP_RADII)),
            ),
            FinderShape::TicketBottom => CoreFinderPatternShape::RoundedSquare(
                CoreRoundedSquare::new(Some(TICKET_BOTTOM_RADII)),
            ),
            FinderShape::TicketLeft => CoreFinderPatternShape::RoundedSquare(
                CoreRoundedSquare::new(Some(TICKET_LEFT_RADII)),
            ),
            FinderShape::TicketRight => CoreFinderPatternShape::RoundedSquare(
                CoreRoundedSquare::new(Some(TICKET_RIGHT_RADII)),
            ),
            FinderShape::DropTL => {
                CoreFinderPatternShape::RoundedSquare(CoreRoundedSquare::new(Some(DROP_TL_RADII)))
            }
            FinderShape::DropTR => {
                CoreFinderPatternShape::RoundedSquare(CoreRoundedSquare::new(Some(DROP_TR_RADII)))
            }
            FinderShape::DropBR => {
                CoreFinderPatternShape::RoundedSquare(CoreRoundedSquare::new(Some(DROP_BR_RADII)))
            }
            FinderShape::DropBL => {
                CoreFinderPatternShape::RoundedSquare(CoreRoundedSquare::new(Some(DROP_BL_RADII)))
            }
            FinderShape::CornerTL => CoreFinderPatternShape::RoundedSquare(CoreRoundedSquare::new(
                Some(SINGLE_CORNER_TL_RADII),
            )),
            FinderShape::CornerTR => CoreFinderPatternShape::RoundedSquare(CoreRoundedSquare::new(
                Some(SINGLE_CORNER_TR_RADII),
            )),
            FinderShape::CornerBR => CoreFinderPatternShape::RoundedSquare(CoreRoundedSquare::new(
                Some(SINGLE_CORNER_BR_RADII),
            )),
            FinderShape::CornerBL => CoreFinderPatternShape::RoundedSquare(CoreRoundedSquare::new(
                Some(SINGLE_CORNER_BL_RADII),
            )),
            FinderShape::Squircle => CoreFinderPatternShape::Squircle(CoreSquircle::default()),
        }
    }
}
