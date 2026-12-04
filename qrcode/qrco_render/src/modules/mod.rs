//! QR code module rendering.
//!
//! # Architecture
//!
//! This module follows a clean separation of concerns:
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────┐
//! │                      BezPath                                │
//! │  (pure geometry from SingleModuleGeometry/GroupModuleGeometry)│
//! └─────────────────────────────────────────────────────────────┘
//!                               ▲
//!                               │ impl traits
//! ┌─────────────────────────────┴───────────────────────────────┐
//! │   Circle, Square, RoundedSquare, Star, Drop, ...            │
//! │   (only to_path() - pure math)                              │
//! └─────────────────────────────────────────────────────────────┘
//!                               │
//!               ┌───────────────┼───────────────┐
//!               ▼               ▼               ▼
//!         VelloRenderer    SvgRenderer    (Future: PDF, etc.)
//! ```
//!
//! - **geometry**: Pure types for module context and geometry traits
//! - **shapes**: Shape implementations that produce pure BezPath geometry
//! - **renderers**: Backend-specific adapters (Vello, SVG)

pub mod geometry;
pub mod renderers;
pub mod shapes;

// Re-export commonly used types
pub use geometry::{GroupContext, GroupModuleGeometry, ModuleContext, SingleModuleGeometry};
pub use renderers::{ModuleSvgElement, render_modules_svg, render_modules_vello};
pub use shapes::ModuleShape;

use serde::{Deserialize, Serialize};

/// Configuration for QR code modules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleConfig {
    /// Module shape
    pub md_shape: Option<ModuleShape>,
    /// Module color (RGBA)
    pub md_color: Option<(u8, u8, u8, u8)>,
    /// Corner radius for rounded shapes
    pub md_corner_radius: Option<f64>,
}

impl Default for ModuleConfig {
    fn default() -> Self {
        Self {
            md_shape: Some(ModuleShape::default()),
            md_color: Some((0, 0, 0, 255)),
            md_corner_radius: Some(14.0),
        }
    }
}

// ============================================================================
// Backward compatibility aliases (deprecated, will be removed in future)
// ============================================================================

#[deprecated(note = "Use render_modules_vello instead")]
pub fn render_qr_modules(
    qr: &qrco_core::QrCode,
    scale: f64,
    border: i32,
    scene: &mut vello::Scene,
    config: &ModuleConfig,
    gradient: &Option<peniko::Gradient>,
) {
    render_modules_vello(qr, scale, border, scene, config, gradient);
}
