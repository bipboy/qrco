//! Renderer adapters for QR code modules.
//!
//! These take pure geometry from shapes and render to specific backends.

mod svg;
mod vello;

pub use self::svg::{ModuleSvgElement, render_modules_svg};
pub use self::vello::render_modules_vello;
