//! SVG renderer for QR code modules.

use qrco_core::QrCode;
use vello::kurbo::BezPath;

use crate::modules::{
    ModuleConfig,
    geometry::{GroupContext, ModuleContext},
};
use crate::utils::get_adjacent_group;

/// Represents a module element with its path for SVG rendering.
#[derive(Debug, Clone)]
pub struct ModuleSvgElement {
    /// The BezPath representing the module shape
    pub path: BezPath,
}

/// Renders QR code modules for SVG output.
pub fn render_modules_svg(
    qr: &QrCode,
    scale: f64,
    border: f64,
    config: &ModuleConfig,
) -> Vec<ModuleSvgElement> {
    let corner_radius = config.md_corner_radius.unwrap_or_default();
    let shape = config.md_shape.unwrap_or_default();
    let qr_size = qr.size();
    let size_minus_8 = qr_size - 8;

    let use_grouping = shape.uses_grouping();
    let mut elements = Vec::new();
    let mut visited = vec![vec![false; qr_size as usize]; qr_size as usize];

    for y in 0..qr_size {
        for x in 0..qr_size {
            // Skip finder pattern areas
            if (x < 7 && y < 7) || (x > size_minus_8 && y < 7) || (x < 7 && y > size_minus_8) {
                continue;
            }

            if !qr.get_module(x, y) || visited[y as usize][x as usize] {
                continue;
            }

            if use_grouping {
                let group = get_adjacent_group(qr, x as i32, y as i32);
                for (gx, gy) in &group {
                    visited[*gy as usize][*gx as usize] = true;
                }

                let ctx = GroupContext::new(&group, qr, scale, border, corner_radius);
                let path = shape.group_to_path(&ctx);
                elements.push(ModuleSvgElement { path });
            } else {
                visited[y as usize][x as usize] = true;

                let ctx = ModuleContext::new(x as i32, y as i32, scale, border);
                let path = shape.single_to_path(&ctx);
                elements.push(ModuleSvgElement { path });
            }
        }
    }

    elements
}
