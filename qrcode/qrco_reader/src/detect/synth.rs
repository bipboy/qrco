//! Test-only synthetic rasterizer.
//!
//! Renders a real QR (encoded by `qrco_core`) into a grayscale image with
//! controllable scale, polarity, rotation and perspective warp - deterministic
//! and GPU-free - so the detector can be exercised against known ground truth.
//! (Styled real renders via `qrco_render` are covered by a separate GPU test.)

use qrco_core::{Ecc, encode_text};

use super::image::GrayImage;
use super::perspective::PerspectiveTransform;

/// Render `text` to a grayscale image. `fg`/`bg` are the dark/light luma values
/// (swap them for an inverted-polarity image). Returns the image and the
/// expected payload bytes.
pub(crate) fn render_qr(
    text: &str,
    ecc: Ecc,
    scale: usize,
    quiet: usize,
    fg: u8,
    bg: u8,
) -> (GrayImage, Vec<u8>) {
    let qr = encode_text(text, ecc).expect("encode");
    let n = qr.size() as usize;
    let dim = (n + 2 * quiet) * scale;
    let mut data = vec![bg; dim * dim];
    for my in 0..n {
        for mx in 0..n {
            if qr.get_module(mx as i32, my as i32) {
                let ox = (mx + quiet) * scale;
                let oy = (my + quiet) * scale;
                for dy in 0..scale {
                    for dx in 0..scale {
                        data[(oy + dy) * dim + ox + dx] = fg;
                    }
                }
            }
        }
    }
    (
        GrayImage::new(dim, dim, data).unwrap(),
        text.as_bytes().to_vec(),
    )
}

/// Rotate a (square or rectangular) grayscale image 90° clockwise.
pub(crate) fn rotate_cw(img: &GrayImage) -> GrayImage {
    let (w, h) = (img.width, img.height);
    let mut data = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            // (x, y) -> (h-1-y, x) in the rotated image of size (h, w).
            let nx = h - 1 - y;
            let ny = x;
            data[ny * h + nx] = img.get(x, y);
        }
    }
    GrayImage::new(h, w, data).unwrap()
}

/// Rotate `img` by an arbitrary angle (degrees, clockwise) into a square canvas
/// large enough to hold the rotated content. Empty area is filled with `bg`.
pub(crate) fn rotate(img: &GrayImage, degrees: f64, bg: u8) -> GrayImage {
    let (w, h) = (img.width as f64, img.height as f64);
    let diag = (w * w + h * h).sqrt().ceil() as usize;
    let out_dim = diag;
    let theta = degrees.to_radians();
    let (s, c) = (theta.sin(), theta.cos());
    let (icx, icy) = (w / 2.0, h / 2.0);
    let ocx = out_dim as f64 / 2.0;
    let mut data = vec![bg; out_dim * out_dim];
    for oy in 0..out_dim {
        for ox in 0..out_dim {
            // Map output pixel back into the source by rotating by -theta.
            let rx = ox as f64 - ocx;
            let ry = oy as f64 - ocx;
            let sx = rx * c + ry * s + icx;
            let sy = -rx * s + ry * c + icy;
            if sx >= 0.0 && sy >= 0.0 && sx < w && sy < h {
                data[oy * out_dim + ox] = img.sample_bilinear(sx, sy);
            }
        }
    }
    GrayImage::new(out_dim, out_dim, data).unwrap()
}

/// Warp `img` into an output of the same size by mapping its corners to the
/// given destination quad (image coords). Areas outside map to `bg`.
pub(crate) fn warp(img: &GrayImage, dst: [(f64, f64); 4], bg: u8) -> GrayImage {
    let (w, h) = (img.width, img.height);
    // dst (treated as grid) -> src corners (image) gives the inverse map.
    let inv = PerspectiveTransform::quad_to_quad(
        dst[0].0,
        dst[0].1,
        dst[1].0,
        dst[1].1,
        dst[2].0,
        dst[2].1,
        dst[3].0,
        dst[3].1,
        0.0,
        0.0,
        w as f64 - 1.0,
        0.0,
        w as f64 - 1.0,
        h as f64 - 1.0,
        0.0,
        h as f64 - 1.0,
    );
    let mut data = vec![bg; w * h];
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = inv.map(x as f64, y as f64);
            if sx >= 0.0 && sy >= 0.0 && sx < w as f64 && sy < h as f64 {
                data[y * w + x] = img.sample_bilinear(sx, sy);
            }
        }
    }
    GrayImage::new(w, h, data).unwrap()
}

/// Box blur with the given pixel radius (separable, deterministic). Simulates
/// out-of-focus capture.
pub(crate) fn box_blur(img: &GrayImage, radius: usize) -> GrayImage {
    if radius == 0 {
        return img.clone();
    }
    let (w, h) = (img.width, img.height);
    // Horizontal pass.
    let mut tmp = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let lo = x.saturating_sub(radius);
            let hi = (x + radius).min(w - 1);
            let mut sum = 0u32;
            for xx in lo..=hi {
                sum += img.data[y * w + xx] as u32;
            }
            tmp[y * w + x] = (sum / (hi - lo + 1) as u32) as u8;
        }
    }
    // Vertical pass.
    let mut out = vec![0u8; w * h];
    for x in 0..w {
        for y in 0..h {
            let lo = y.saturating_sub(radius);
            let hi = (y + radius).min(h - 1);
            let mut sum = 0u32;
            for yy in lo..=hi {
                sum += tmp[yy * w + x] as u32;
            }
            out[y * w + x] = (sum / (hi - lo + 1) as u32) as u8;
        }
    }
    GrayImage::new(w, h, out).unwrap()
}

/// Add bounded pseudo-random noise (deterministic xorshift) of amplitude
/// `±amp`. Simulates sensor noise.
pub(crate) fn add_noise(img: &GrayImage, amp: u8, seed: u64) -> GrayImage {
    let mut state = seed | 1;
    let mut next = || {
        // xorshift64
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let span = amp as i32 * 2 + 1;
    let data: Vec<u8> = img
        .data
        .iter()
        .map(|&p| {
            let delta = (next() % span as u64) as i32 - amp as i32;
            (p as i32 + delta).clamp(0, 255) as u8
        })
        .collect();
    GrayImage::new(img.width, img.height, data).unwrap()
}

/// Multiply by a smooth left→right brightness ramp down to `min_factor` on the
/// dark side. Simulates uneven lighting (exercises the adaptive binarizer).
pub(crate) fn uneven_lighting(img: &GrayImage, min_factor: f32) -> GrayImage {
    let (w, h) = (img.width, img.height);
    let data: Vec<u8> = (0..w * h)
        .map(|i| {
            let x = (i % w) as f32 / (w.max(2) - 1) as f32;
            let factor = min_factor + (1.0 - min_factor) * x;
            (img.data[i] as f32 * factor).round().clamp(0.0, 255.0) as u8
        })
        .collect();
    GrayImage::new(w, h, data).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detect::decode_image;

    const URL: &str = "https://bipboys.com";

    #[test]
    fn reads_upright_clean() {
        let (img, expected) = render_qr(URL, Ecc::Medium, 8, 4, 0, 255);
        let det = decode_image(&img).expect("decode upright");
        assert_eq!(det.decoded.bytes, expected);
        // A clean black/white render should be high contrast, full ECC headroom.
        assert!(det.quality.contrast_ratio > 5.0);
        assert!(det.quality.ecc_headroom > 0.99);
    }

    #[test]
    fn reads_small_scale() {
        let (img, expected) = render_qr("HELLO 123", Ecc::Low, 4, 4, 0, 255);
        let det = decode_image(&img).expect("decode small");
        assert_eq!(det.decoded.bytes, expected);
    }

    #[test]
    fn reads_inverted_polarity() {
        // Light modules on a dark background.
        let (img, expected) = render_qr(URL, Ecc::Medium, 8, 4, 235, 20);
        let det = decode_image(&img).expect("decode inverted");
        assert_eq!(det.decoded.bytes, expected);
    }

    #[test]
    fn reads_all_rotations() {
        let (mut img, expected) = render_qr(URL, Ecc::Quartile, 7, 4, 0, 255);
        for turn in 0..4 {
            let det = decode_image(&img).unwrap_or_else(|e| panic!("rotation {turn}: {e}"));
            assert_eq!(det.decoded.bytes, expected, "rotation {turn}");
            img = rotate_cw(&img);
        }
    }

    #[test]
    fn reads_mild_perspective() {
        let (img, expected) = render_qr(URL, Ecc::High, 9, 5, 0, 255);
        let (w, h) = (img.width as f64, img.height as f64);
        // Tilt: push the top edge inward, bottom edge outward.
        let dst = [
            (w * 0.10, h * 0.04),
            (w * 0.90, h * 0.10),
            (w * 0.98, h * 0.96),
            (w * 0.02, h * 0.90),
        ];
        let warped = warp(&img, dst, 255);
        let det = decode_image(&warped).expect("decode perspective");
        assert_eq!(det.decoded.bytes, expected);
    }

    #[test]
    fn reads_rotated_45() {
        // A 45° tilt defeats the axis-aligned run-length scan, so this only
        // reads via the concentric-component (shape/rotation-agnostic) detector.
        // Version 1 (no alignment) keeps the map purely affine under rotation.
        let (img, expected) = render_qr("HI", Ecc::Medium, 10, 4, 0, 255);
        let rotated = rotate(&img, 45.0, 255);
        let det = decode_image(&rotated).expect("decode 45-degree rotation");
        assert_eq!(det.decoded.bytes, expected);
    }

    #[test]
    fn confidence_high_on_crisp_render() {
        // The confidence channel: a hard black/white render is unambiguous, so
        // every sampled module should score near-maximal confidence and yield
        // no erasure hints.
        use crate::detect::binarize::binarize_otsu;
        use crate::detect::contour::find_finders_contour;
        use crate::detect::{locate, sample};

        let (img, _) = render_qr(URL, Ecc::Medium, 8, 4, 0, 255);
        let b = binarize_otsu(&img);
        let finders = find_finders_contour(&b);
        assert!(finders.len() >= 3);
        let triple = [finders[0], finders[1], finders[2]];
        for located in locate::candidates(&b, &triple) {
            // Hard black/white: midpoint ≈127, half-separation ≈127.
            if let Some(s) = sample::sample(&b, &img, 127.0, 127.0, &located) {
                let lowest = s.confidence.iter().cloned().fold(1.0f32, f32::min);
                assert!(lowest > 0.9, "lowest module confidence {lowest} too low");
                return;
            }
        }
        panic!("no in-bounds sample produced");
    }

    #[test]
    fn reads_through_blur() {
        // Out-of-focus capture: modules stay separable at a modest blur radius
        // relative to the module size.
        let (img, expected) = render_qr(URL, Ecc::Medium, 10, 4, 0, 255);
        let blurred = box_blur(&img, 3);
        let det = decode_image(&blurred).expect("decode blurred");
        assert_eq!(det.decoded.bytes, expected);
        // Blur softens edges → lower contrast than a crisp render.
        assert!(det.quality.contrast_ratio > 1.5);
    }

    #[test]
    fn reads_through_noise() {
        // Sensor noise below half the contrast should not defeat binarization.
        let (img, expected) = render_qr(URL, Ecc::Quartile, 8, 4, 0, 255);
        let noisy = add_noise(&img, 70, 0xC0FFEE);
        let det = decode_image(&noisy).expect("decode noisy");
        assert_eq!(det.decoded.bytes, expected);
    }

    #[test]
    fn reads_through_uneven_lighting() {
        // A strong brightness ramp defeats a single global threshold; the
        // adaptive (Sauvola) variant carries it.
        let (img, expected) = render_qr(URL, Ecc::Medium, 9, 4, 10, 245);
        let lit = uneven_lighting(&img, 0.25);
        let det = decode_image(&lit).expect("decode uneven lighting");
        assert_eq!(det.decoded.bytes, expected);
    }

    #[test]
    fn reads_through_combined_degradations() {
        // "Phone photo" simulation: perspective tilt + blur + noise + uneven
        // light, leaning on ECC and the confidence-driven erasures. Large modules
        // give the degradations room without merging.
        let (img, expected) = render_qr(URL, Ecc::High, 12, 5, 0, 255);
        let (w, h) = (img.width as f64, img.height as f64);
        let dst = [
            (w * 0.08, h * 0.05),
            (w * 0.92, h * 0.09),
            (w * 0.97, h * 0.95),
            (w * 0.04, h * 0.92),
        ];
        let warped = warp(&img, dst, 255);
        let lit = uneven_lighting(&warped, 0.4);
        let blurred = box_blur(&lit, 2);
        let noisy = add_noise(&blurred, 30, 0x1234_5678);
        let det = decode_image(&noisy).expect("decode combined degradations");
        assert_eq!(det.decoded.bytes, expected);
    }
}
