use std::num::NonZeroUsize;
use vello::Scene;

mod image_renderer;
pub(crate) mod svg_renderer;

pub use image_renderer::QrcoImageRenderer;
pub(crate) use svg_renderer::{SvgRenderer, rgba_to_svg_color};

pub type NormalizedCoord = i16;

#[cfg(target_os = "macos")]
pub const DEFAULT_THREADS: Option<NonZeroUsize> = NonZeroUsize::new(1);
#[cfg(not(target_os = "macos"))]
pub const DEFAULT_THREADS: Option<NonZeroUsize> = None;

pub trait ImageRenderer {
    fn new(width: u32, height: u32, background_color: Option<(u8, u8, u8, u8)>) -> Self;
    fn render<F: FnOnce(&mut Scene)>(&mut self, draw_fn: F, buffer: &mut Vec<u8>);
}

pub fn render_to_buffer<R: ImageRenderer, F: FnOnce(&mut Scene)>(
    draw_fn: F,
    width: u32,
    height: u32,
    background_color: Option<(u8, u8, u8, u8)>,
) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width * height * 4) as usize);
    let mut renderer = R::new(width, height, background_color);
    renderer.render(draw_fn, &mut buf);

    buf
}
