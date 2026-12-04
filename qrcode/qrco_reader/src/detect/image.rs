//! Grayscale image container and RGBA → luma conversion.

use super::DetectError;

/// A grayscale image (8-bit luma, row-major).
#[derive(Clone, Debug)]
pub struct GrayImage {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) data: Vec<u8>,
}

impl GrayImage {
    /// Wrap a luma buffer. Errors if `data.len() != width * height`.
    pub fn new(width: usize, height: usize, data: Vec<u8>) -> Result<Self, DetectError> {
        if data.len() != width * height {
            return Err(DetectError::BadDimensions {
                expected: width * height,
                got: data.len(),
            });
        }
        Ok(GrayImage {
            width,
            height,
            data,
        })
    }

    /// Image width in pixels.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Image height in pixels.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Luma at `(x, y)`. Out-of-bounds reads clamp to the edge.
    #[inline]
    pub fn get(&self, x: usize, y: usize) -> u8 {
        let x = x.min(self.width - 1);
        let y = y.min(self.height - 1);
        self.data[y * self.width + x]
    }

    /// Bilinear-sampled luma at a sub-pixel coordinate (clamped to bounds).
    pub fn sample_bilinear(&self, fx: f64, fy: f64) -> u8 {
        let fx = fx.clamp(0.0, (self.width - 1) as f64);
        let fy = fy.clamp(0.0, (self.height - 1) as f64);
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let dx = fx - x0 as f64;
        let dy = fy - y0 as f64;
        let p00 = self.data[y0 * self.width + x0] as f64;
        let p10 = self.data[y0 * self.width + x1] as f64;
        let p01 = self.data[y1 * self.width + x0] as f64;
        let p11 = self.data[y1 * self.width + x1] as f64;
        let top = p00 + (p10 - p00) * dx;
        let bot = p01 + (p11 - p01) * dx;
        (top + (bot - top) * dy).round() as u8
    }
}

/// Convert interleaved RGBA8 to luma using Rec. 601 weights.
pub fn luma_from_rgba(rgba: &[u8], width: usize, height: usize) -> Result<GrayImage, DetectError> {
    if rgba.len() != width * height * 4 {
        return Err(DetectError::BadDimensions {
            expected: width * height * 4,
            got: rgba.len(),
        });
    }
    let mut data = Vec::with_capacity(width * height);
    for px in rgba.chunks_exact(4) {
        // Composite over white so transparent areas read as light (quiet zone).
        let a = px[3] as u32;
        let blend = |c: u32| ((c * a + 255 * (255 - a)) / 255) as f64;
        let y =
            0.299 * blend(px[0] as u32) + 0.587 * blend(px[1] as u32) + 0.114 * blend(px[2] as u32);
        data.push(y.round() as u8);
    }
    GrayImage::new(width, height, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luma_white_and_black() {
        let rgba = vec![255, 255, 255, 255, 0, 0, 0, 255];
        let g = luma_from_rgba(&rgba, 2, 1).unwrap();
        assert_eq!(g.get(0, 0), 255);
        assert_eq!(g.get(1, 0), 0);
    }

    #[test]
    fn transparent_composites_over_white() {
        let rgba = vec![0, 0, 0, 0]; // transparent black → white
        let g = luma_from_rgba(&rgba, 1, 1).unwrap();
        assert_eq!(g.get(0, 0), 255);
    }

    #[test]
    fn bilinear_midpoint() {
        let g = GrayImage::new(2, 1, vec![0, 100]).unwrap();
        assert_eq!(g.sample_bilinear(0.5, 0.0), 50);
    }
}
