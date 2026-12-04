pub mod decoder;
pub mod geometry;

pub use decoder::decode_center_image;
pub use geometry::{OverlayGeometry, calculate_overlay_params};

use peniko::{BrushRef, Fill, ImageBrush, ImageData};
use vello::{
    Scene,
    kurbo::{Affine, Point, Rect, Size},
};

pub fn render_center_image(
    scene: &mut Scene,
    image_data: &ImageData,
    center_x: f64,
    center_y: f64,
    size: f64,
) -> Result<(), String> {
    if size <= 0.0 {
        return Err("Size must be positive".to_string());
    }

    let image_width = image_data.width as f64;
    let image_height = image_data.height as f64;

    if image_width == 0.0 || image_height == 0.0 {
        return Err("Image has zero dimensions".to_string());
    }

    let scale = size / image_width.max(image_height);
    let brush = BrushRef::Image(ImageBrush {
        image: image_data,
        sampler: peniko::ImageSampler::default(),
    });
    let scaled_width = image_width * scale;
    let scaled_height = image_height * scale;

    let transform = Affine::translate((
        center_x - scaled_width / 2.0,
        center_y - scaled_height / 2.0,
    )) * Affine::scale(scale);
    let rect = Rect::new(0.0, 0.0, image_width, image_height);

    scene.fill(Fill::NonZero, transform, brush, None, &rect);

    Ok(())
}

pub fn render_center_image_with_border(
    scene: &mut Scene,
    image_data: &ImageData,
    center_x: f64,
    center_y: f64,
    size: f64,
    border_width: f64,
    border_color: Option<(u8, u8, u8, u8)>,
) -> Result<(), String> {
    use peniko::color::AlphaColor;
    let bg_size = size + 2.0 * border_width;
    let bg_rect =
        Rect::from_center_size(Point::new(center_x, center_y), Size::new(bg_size, bg_size));

    let color = border_color.unwrap_or((255, 255, 255, 255));
    let fill_color = AlphaColor::from_rgba8(color.0, color.1, color.2, color.3);

    scene.fill(Fill::NonZero, Affine::IDENTITY, fill_color, None, &bg_rect);
    render_center_image(scene, image_data, center_x, center_y, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_image() -> ImageData {
        use peniko::{Blob, ImageAlphaType, ImageFormat};
        use std::sync::Arc;

        let width = 64u32;
        let height = 64u32;
        let data = vec![255u8; (width * height * 4) as usize];

        ImageData {
            data: Blob::new(Arc::new(data)),
            format: ImageFormat::Rgba8,
            width,
            height,
            alpha_type: ImageAlphaType::Alpha,
        }
    }

    #[test]
    fn test_render_center_image_positive_size() {
        let mut scene = Scene::new();
        let image_data = create_test_image();

        let result = render_center_image(&mut scene, &image_data, 512.0, 512.0, 256.0);
        assert!(result.is_ok());
    }

    #[test]
    fn test_render_center_image_zero_size() {
        let mut scene = Scene::new();
        let image_data = create_test_image();

        let result = render_center_image(&mut scene, &image_data, 512.0, 512.0, 0.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_render_center_image_with_border() {
        let mut scene = Scene::new();
        let image_data = create_test_image();

        let result = render_center_image_with_border(
            &mut scene,
            &image_data,
            512.0,
            512.0,
            256.0,
            4.0,
            None,
        );
        assert!(result.is_ok());
    }
}
