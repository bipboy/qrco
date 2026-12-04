//! Vello renderer for QR code modules.

use peniko::Gradient;
use qrco_core::QrCode;
use vello::{
    Scene,
    kurbo::Affine,
    peniko::{Fill, color::AlphaColor},
};

use crate::modules::{
    ModuleConfig,
    geometry::{GroupContext, ModuleContext},
};
use crate::utils::get_adjacent_group;

/// Renders all QR code modules to a Vello scene.
pub fn render_modules_vello(
    qr: &QrCode,
    scale: f64,
    border: i32,
    scene: &mut Scene,
    config: &ModuleConfig,
    gradient: &Option<Gradient>,
) {
    let corner_radius = config.md_corner_radius.unwrap_or_default();
    let shape = config.md_shape.unwrap_or_default();
    let border_f64 = border as f64;
    let qr_size = qr.size();
    let size_minus_8 = qr_size - 8;

    let (r, g, b, a) = config.md_color.unwrap_or((0, 0, 0, 255));
    let modules_color = AlphaColor::from_rgba8(r, g, b, a);

    let color = match gradient {
        Some(grd) => peniko::BrushRef::Gradient(grd),
        None => peniko::BrushRef::Solid(modules_color),
    };

    let use_grouping = shape.uses_grouping();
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

                let ctx = GroupContext::new(&group, qr, scale, border_f64, corner_radius);
                let path = shape.group_to_path(&ctx);
                scene.fill(Fill::NonZero, Affine::IDENTITY, color, None, &path);
            } else {
                visited[y as usize][x as usize] = true;

                let ctx = ModuleContext::new(x as i32, y as i32, scale, border_f64);
                let path = shape.single_to_path(&ctx);
                scene.fill(Fill::NonZero, Affine::IDENTITY, color, None, &path);
            }
        }
    }
}
