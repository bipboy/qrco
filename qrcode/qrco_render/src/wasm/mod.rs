//! WASM bindings for qrco_render
//!
//! This module provides WebAssembly bindings for QR code rendering with full API access.

// Re-export core types for internal use
pub use crate::{
    BorderWidth as CoreBorderWidth, GradientColor as CoreGradientColor,
    GradientColorKind as CoreGradientColorKind, QrcoRenderImageFormat as CoreImageFormat,
    finder_patterns::{
        Circle as CoreCircle, FinderPatternConfig as CoreFinderPatternConfig,
        FinderPatternShape as CoreFinderPatternShape, Heptagon as CoreHeptagon,
        Hexagon as CoreHexagon, Octagon as CoreOctagon, Pentagon as CorePentagon,
        Rhombus as CoreRhombus, RoundedSquare as CoreRoundedSquare, Square as CoreSquare,
        Squircle as CoreSquircle,
    },
    modules::{ModuleConfig as CoreModuleConfig, ModuleShape as CoreModuleShape},
};

mod design;
mod renderer;
mod types;
mod wasm_renderer;

pub use design::*;
pub use renderer::*;
pub use types::*;
pub use wasm_renderer::*;
