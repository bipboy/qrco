//! Renderer adapters for finder patterns.
//!
//! These take pure geometry from shapes and render to specific backends.

mod svg;
mod vello;

pub use self::svg::{FinderPatternSvgElement, FinderPatternSvgPart, render_finder_patterns_svg};
pub use self::vello::{VelloColors, draw_finder_pattern_vello, render_finder_patterns_vello};
