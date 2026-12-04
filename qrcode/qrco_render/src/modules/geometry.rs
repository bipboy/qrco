//! Pure geometry types for QR code modules.
//!
//! This module contains renderer-agnostic geometry that can be consumed
//! by any backend (Vello, SVG, PDF, etc.)

use qrco_core::QrCode;
use vello::kurbo::{BezPath, Point};

/// Context for rendering a single module.
#[derive(Debug, Clone, Copy)]
pub struct ModuleContext {
    /// Grid position X
    pub x: i32,
    /// Grid position Y
    pub y: i32,
    /// Scale factor
    pub scale: f64,
    /// Border width
    pub border: f64,
}

impl ModuleContext {
    pub fn new(x: i32, y: i32, scale: f64, border: f64) -> Self {
        Self {
            x,
            y,
            scale,
            border,
        }
    }

    /// Calculate center position for module in canvas coordinates.
    #[inline]
    pub fn center(&self) -> Point {
        Point::new(
            self.x as f64 * self.scale + self.border * self.scale + 0.5 * self.scale,
            self.y as f64 * self.scale + self.border * self.scale + 0.5 * self.scale,
        )
    }

    /// Calculate top-left position for module in canvas coordinates.
    #[inline]
    pub fn top_left(&self) -> Point {
        Point::new(
            self.x as f64 * self.scale + self.border * self.scale,
            self.y as f64 * self.scale + self.border * self.scale,
        )
    }
}

/// Context for rendering a group of modules.
#[derive(Debug, Clone)]
pub struct GroupContext<'a> {
    /// The group of module positions
    pub group: &'a [(i32, i32)],
    /// Reference to QR code for neighbor lookups
    pub qr: &'a QrCode,
    /// Scale factor
    pub scale: f64,
    /// Border width
    pub border: f64,
    /// Corner radius for rounded shapes
    pub corner_radius: f64,
}

impl<'a> GroupContext<'a> {
    pub fn new(
        group: &'a [(i32, i32)],
        qr: &'a QrCode,
        scale: f64,
        border: f64,
        corner_radius: f64,
    ) -> Self {
        Self {
            group,
            qr,
            scale,
            border,
            corner_radius,
        }
    }

    /// Get neighbor modules for a position [left, top, right, bottom].
    #[inline]
    pub fn get_neighbors(&self, x: i32, y: i32) -> [bool; 4] {
        [
            self.qr.get_module(x - 1, y),
            self.qr.get_module(x, y - 1),
            self.qr.get_module(x + 1, y),
            self.qr.get_module(x, y + 1),
        ]
    }

    /// Create ModuleContext for a position in the group.
    pub fn module_context(&self, x: i32, y: i32) -> ModuleContext {
        ModuleContext::new(x, y, self.scale, self.border)
    }
}

/// Trait for shapes that render individual modules.
pub trait SingleModuleGeometry {
    /// Generate BezPath for a single module.
    fn to_path(&self, ctx: &ModuleContext) -> BezPath;
}

/// Trait for shapes that render groups of modules.
pub trait GroupModuleGeometry {
    /// Generate BezPath for a group of modules.
    fn to_path(&self, ctx: &GroupContext) -> BezPath;
}
