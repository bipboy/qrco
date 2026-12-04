//! Binarization: grayscale → dark/light, plus contrast measurement.
//!
//! Two strategies, tried in order by the detector:
//! - **Otsu** (global): one threshold maximizing between-class variance. Fast,
//!   robust for clean flat-color renders.
//! - **Sauvola** (adaptive): per-pixel threshold from a local window, via
//!   integral images. Handles gradients and uneven lighting.

use super::image::GrayImage;

/// A binary image where `true` means a dark pixel.
#[derive(Clone, Debug)]
pub struct BinaryImage {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) bits: Vec<bool>,
}

impl BinaryImage {
    /// Dark/light at `(x, y)`; out-of-bounds is light (`false`).
    #[inline]
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x < self.width && y < self.height {
            self.bits[y * self.width + x]
        } else {
            false
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }
}

/// Global Otsu threshold (returns the luma cut point; pixels `<= t` are dark).
pub(crate) fn otsu_threshold(img: &GrayImage) -> u8 {
    let mut hist = [0u32; 256];
    for &p in &img.data {
        hist[p as usize] += 1;
    }
    let total = img.data.len() as f64;
    let sum: f64 = (0..256).map(|i| i as f64 * hist[i] as f64).sum();

    let mut sum_b = 0.0;
    let mut w_b = 0.0;
    let mut max_var = -1.0;
    let mut threshold = 127u8;
    for i in 0..256 {
        w_b += hist[i] as f64;
        if w_b == 0.0 {
            continue;
        }
        let w_f = total - w_b;
        if w_f == 0.0 {
            break;
        }
        sum_b += i as f64 * hist[i] as f64;
        let m_b = sum_b / w_b;
        let m_f = (sum - sum_b) / w_f;
        let var = w_b * w_f * (m_b - m_f) * (m_b - m_f);
        if var > max_var {
            max_var = var;
            threshold = i as u8;
        }
    }
    threshold
}

/// Binarize with a global Otsu threshold.
pub fn binarize_otsu(img: &GrayImage) -> BinaryImage {
    let t = otsu_threshold(img) as u32;
    let bits = img.data.iter().map(|&p| (p as u32) <= t).collect();
    BinaryImage {
        width: img.width,
        height: img.height,
        bits,
    }
}

/// Binarize with Sauvola's adaptive method. `window` is the side length of the
/// local neighborhood (odd, in pixels); `k` is the sensitivity (~0.2–0.5).
pub fn binarize_sauvola(img: &GrayImage, window: usize, k: f64) -> BinaryImage {
    let (w, h) = (img.width, img.height);
    let radius = (window.max(3) / 2) as i64;
    let r_dynamic = 128.0; // dynamic range of std for 8-bit

    // Integral images of sum and sum of squares (size (w+1)*(h+1)).
    let stride = w + 1;
    let mut isum = vec![0u64; stride * (h + 1)];
    let mut isq = vec![0u64; stride * (h + 1)];
    for y in 0..h {
        let mut row_sum = 0u64;
        let mut row_sq = 0u64;
        for x in 0..w {
            let v = img.data[y * w + x] as u64;
            row_sum += v;
            row_sq += v * v;
            isum[(y + 1) * stride + (x + 1)] = isum[y * stride + (x + 1)] + row_sum;
            isq[(y + 1) * stride + (x + 1)] = isq[y * stride + (x + 1)] + row_sq;
        }
    }

    let area_sum = |x0: i64, y0: i64, x1: i64, y1: i64, table: &[u64]| -> u64 {
        let x0 = x0.clamp(0, w as i64) as usize;
        let y0 = y0.clamp(0, h as i64) as usize;
        let x1 = x1.clamp(0, w as i64) as usize;
        let y1 = y1.clamp(0, h as i64) as usize;
        table[y1 * stride + x1] + table[y0 * stride + x0]
            - table[y0 * stride + x1]
            - table[y1 * stride + x0]
    };

    let mut bits = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let x0 = x as i64 - radius;
            let y0 = y as i64 - radius;
            let x1 = x as i64 + radius + 1;
            let y1 = y as i64 + radius + 1;
            let cx0 = x0.clamp(0, w as i64);
            let cy0 = y0.clamp(0, h as i64);
            let cx1 = x1.clamp(0, w as i64);
            let cy1 = y1.clamp(0, h as i64);
            let n = ((cx1 - cx0) * (cy1 - cy0)).max(1) as f64;
            let s = area_sum(x0, y0, x1, y1, &isum) as f64;
            let sq = area_sum(x0, y0, x1, y1, &isq) as f64;
            let mean = s / n;
            let var = (sq / n - mean * mean).max(0.0);
            let std = var.sqrt();
            let t = mean * (1.0 + k * (std / r_dynamic - 1.0));
            bits[y * w + x] = (img.data[y * w + x] as f64) <= t;
        }
    }

    BinaryImage {
        width: w,
        height: h,
        bits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(width: usize, height: usize, data: Vec<u8>) -> GrayImage {
        GrayImage::new(width, height, data).unwrap()
    }

    #[test]
    fn otsu_splits_bimodal() {
        // Half very dark, half very light.
        let mut data = vec![20u8; 50];
        data.extend(vec![230u8; 50]);
        let g = img(100, 1, data);
        let t = otsu_threshold(&g);
        assert!((20..230).contains(&t), "threshold {t}");
        let b = binarize_otsu(&g);
        assert!(b.get(0, 0)); // dark
        assert!(!b.get(99, 0)); // light
    }

    #[test]
    fn sauvola_handles_gradient_background() {
        // A dark square on a left-to-right brightness gradient.
        let (w, h) = (40usize, 8usize);
        let mut data = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let bg = (x * 255 / (w - 1)) as u8; // 0..255 ramp
                data[y * w + x] = bg;
            }
        }
        // Dark patch near the bright side so a global threshold would miss it.
        for y in 2..6 {
            for x in 30..34 {
                data[y * w + x] = 60;
            }
        }
        let g = img(w, h, data);
        let b = binarize_sauvola(&g, 9, 0.3);
        // The patch is darker than its local neighborhood → detected as dark.
        assert!(b.get(31, 3), "adaptive should flag local-dark patch");
        // Far bright background stays light.
        assert!(!b.get(38, 3));
    }
}
