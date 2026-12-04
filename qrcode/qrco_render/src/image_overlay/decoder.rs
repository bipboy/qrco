use image::ImageReader;
use peniko::{Blob, ImageAlphaType, ImageData, ImageFormat as PenikoImageFormat};
use std::io::Cursor;
use std::sync::Arc;

pub fn decode_center_image(bytes: &[u8]) -> Result<ImageData, String> {
    let image = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("Failed to detect image format: {}", e))?
        .decode()
        .map_err(|e| format!("Failed to decode image: {}", e))?;

    let width = image.width();
    let height = image.height();

    if width == 0 || height == 0 {
        return Err("Image has zero dimensions".to_string());
    }
    if width > 4096 || height > 4096 {
        return Err("Image too large (max 4096x4096)".to_string());
    }

    let rgba_data = image.into_rgba8();

    Ok(ImageData {
        data: Blob::new(Arc::new(rgba_data.into_vec())),
        format: PenikoImageFormat::Rgba8,
        width,
        height,
        alpha_type: ImageAlphaType::Alpha,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_invalid_bytes() {
        let result = decode_center_image(b"invalid");
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_empty_bytes() {
        let result = decode_center_image(b"");
        assert!(result.is_err());
    }
}
