//! SVG renderer for QR codes.
//!
//! This module provides functionality to render QR codes as SVG documents.

use svg::Document;
use svg::node::Node;
use svg::node::element::{Definitions, LinearGradient, Path, RadialGradient, Stop};

use crate::{GradientColor, GradientColorKind};

/// Detects image MIME type from magic bytes.
fn detect_image_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        "image/png"
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if bytes.starts_with(b"RIFF") && bytes.len() > 12 && &bytes[8..12] == b"WEBP" {
        "image/webp"
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        "image/gif"
    } else {
        "application/octet-stream"
    }
}

/// Encodes bytes to base64 string.
fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let mut result = Vec::with_capacity((bytes.len() + 2) / 3 * 4);

    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;

        result.push(ALPHABET[b0 >> 2]);
        result.push(ALPHABET[((b0 & 0x03) << 4) | (b1 >> 4)]);
        result.push(if chunk.len() > 1 {
            ALPHABET[((b1 & 0x0F) << 2) | (b2 >> 6)]
        } else {
            b'='
        });
        result.push(if chunk.len() > 2 {
            ALPHABET[b2 & 0x3F]
        } else {
            b'='
        });
    }

    // base64 alphabet is ASCII, so this is always valid UTF-8
    String::from_utf8(result).expect("base64 encoding produces valid UTF-8")
}

/// Internal structure for building SVG documents.
pub(crate) struct SvgRenderer {
    defs: Definitions,
    elements: Vec<Box<dyn Node>>,
    width: u32,
    height: u32,
    gradient_counter: u32,
    clip_ids: std::collections::HashSet<String>,
}

impl SvgRenderer {
    /// Creates a new SvgRenderer with the specified dimensions.
    ///
    /// The SVG document will have proper xmlns and viewBox attributes set.
    pub(crate) fn new(width: u32, height: u32) -> Self {
        Self {
            defs: Definitions::new(),
            elements: Vec::new(),
            width,
            height,
            gradient_counter: 0,
            clip_ids: std::collections::HashSet::new(),
        }
    }

    /// Builds and returns the final SVG string.
    ///
    /// # Arguments
    /// * `background_color` - Optional RGBA background color. If provided, sets
    ///   `style="background-color: rgba(r,g,b,a)"` on the SVG element.
    pub(crate) fn build(self, background_color: Option<(u8, u8, u8, u8)>) -> String {
        let mut document = Document::new()
            .set("xmlns", "http://www.w3.org/2000/svg")
            .set("viewBox", format!("0 0 {} {}", self.width, self.height))
            .set("width", self.width)
            .set("height", self.height);

        // Set background color as style on SVG element (same as vello's base_color)
        if let Some(color) = background_color {
            let style = format!(
                "background-color: rgba({},{},{},{})",
                color.0, color.1, color.2, color.3
            );
            document = document.set("style", style);
        }

        // Add defs first
        document = document.add(self.defs);

        // Add all collected elements
        for element in self.elements {
            document = document.add(element);
        }

        document.to_string()
    }

    /// Returns the width of the SVG document.
    #[allow(dead_code)]
    pub(crate) fn width(&self) -> u32 {
        self.width
    }

    /// Returns the height of the SVG document.
    #[allow(dead_code)]
    pub(crate) fn height(&self) -> u32 {
        self.height
    }
}

/// Converts an RGBA color tuple to an SVG color string.
///
/// If alpha is 255 (fully opaque), returns `rgb(r,g,b)` format.
/// Otherwise, returns `rgba(r,g,b,a)` format with alpha as a decimal.
pub(crate) fn rgba_to_svg_color(color: (u8, u8, u8, u8)) -> String {
    if color.3 == 255 {
        format!("rgb({},{},{})", color.0, color.1, color.2)
    } else {
        let alpha = color.3 as f64 / 255.0;
        format!("rgba({},{},{},{:.3})", color.0, color.1, color.2, alpha)
    }
}

impl SvgRenderer {
    /// Adds a gradient definition and returns its ID for referencing.
    ///
    /// Supports Linear and Radial gradients. Sweep gradients are not supported
    /// in SVG and will return None (fallback to solid color should be used).
    ///
    /// Gradients use `userSpaceOnUse` coordinate system to ensure consistent
    /// appearance across all elements (global gradient across entire SVG).
    pub(crate) fn add_gradient(&mut self, gradient: &GradientColor) -> Option<String> {
        match gradient.kind {
            GradientColorKind::Linear(angle) => {
                let gradient_id = format!("gradient_{}", self.gradient_counter);
                self.gradient_counter += 1;

                let cx = self.width as f64 / 2.0;
                let cy = self.height as f64 / 2.0;
                let half_w = self.width as f64 / 2.0;
                let half_h = self.height as f64 / 2.0;
                let cos_a = (angle as f64).cos();
                let sin_a = (angle as f64).sin();
                let extent = (half_w * cos_a.abs()) + (half_h * sin_a.abs());

                let x1 = cx - cos_a * extent;
                let y1 = cy - sin_a * extent;
                let x2 = cx + cos_a * extent;
                let y2 = cy + sin_a * extent;

                let mut linear_gradient = LinearGradient::new()
                    .set("id", gradient_id.clone())
                    .set("gradientUnits", "userSpaceOnUse")
                    .set("x1", x1)
                    .set("y1", y1)
                    .set("x2", x2)
                    .set("y2", y2);

                let stop_count = gradient.stops.len();
                for (i, stop_color) in gradient.stops.iter().enumerate() {
                    let offset = if stop_count > 1 {
                        (i as f64 / (stop_count - 1) as f64) * 100.0
                    } else {
                        0.0
                    };

                    let stop = Stop::new()
                        .set("offset", format!("{}%", offset))
                        .set("stop-color", rgba_to_svg_color(*stop_color));

                    linear_gradient = linear_gradient.add(stop);
                }

                self.defs = std::mem::take(&mut self.defs).add(linear_gradient);
                Some(format!("url(#{})", gradient_id))
            }
            GradientColorKind::Radial(radius) => {
                let gradient_id = format!("gradient_{}", self.gradient_counter);
                self.gradient_counter += 1;

                // Use absolute coordinates for global gradient effect
                // Center at middle of SVG, use provided radius (same as main render)
                let cx = self.width as f64 / 2.0;
                let cy = self.height as f64 / 2.0;

                let mut radial_gradient = RadialGradient::new()
                    .set("id", gradient_id.clone())
                    .set("gradientUnits", "userSpaceOnUse")
                    .set("cx", cx)
                    .set("cy", cy)
                    .set("r", radius)
                    .set("fx", cx)
                    .set("fy", cy);

                let stop_count = gradient.stops.len();
                for (i, stop_color) in gradient.stops.iter().enumerate() {
                    let offset = if stop_count > 1 {
                        (i as f64 / (stop_count - 1) as f64) * 100.0
                    } else {
                        0.0
                    };

                    let stop = Stop::new()
                        .set("offset", format!("{}%", offset))
                        .set("stop-color", rgba_to_svg_color(*stop_color));

                    radial_gradient = radial_gradient.add(stop);
                }

                self.defs = std::mem::take(&mut self.defs).add(radial_gradient);
                Some(format!("url(#{})", gradient_id))
            }
            GradientColorKind::Sweep(_, _) => {
                // Sweep gradients are not supported in SVG
                // Return None to signal fallback to solid color
                None
            }
        }
    }

    /// Adds a path element with the specified path data and fill color.
    pub(crate) fn add_path(&mut self, path_data: &str, fill: &str) {
        let path = Path::new().set("d", path_data).set("fill", fill);

        self.elements.push(Box::new(path));
    }

    /// Adds a filled path with an explicit `fill-rule` (for custom finders whose
    /// frames may rely on even-odd winding to cut holes).
    pub(crate) fn add_path_with_rule(&mut self, path_data: &str, fill: &str, fill_rule: &str) {
        let path = Path::new()
            .set("d", path_data)
            .set("fill", fill)
            .set("fill-rule", fill_rule);

        self.elements.push(Box::new(path));
    }

    /// Registers a square `clipPath` once per `id` (idempotent) and returns the
    /// `url(#id)` reference. Used to bound custom finder fills to their 7×7 box.
    pub(crate) fn ensure_clip_rect(&mut self, id: &str, x: f64, y: f64, side: f64) -> String {
        use svg::node::element::{ClipPath, Rectangle};
        if self.clip_ids.insert(id.to_string()) {
            let rect = Rectangle::new()
                .set("x", x)
                .set("y", y)
                .set("width", side)
                .set("height", side);
            let clip = ClipPath::new().set("id", id.to_string()).add(rect);
            self.defs = std::mem::take(&mut self.defs).add(clip);
        }
        format!("url(#{})", id)
    }

    /// Like [`Self::add_path_with_rule`], but clipped to a previously-registered
    /// `clip-path` reference (see [`Self::ensure_clip_rect`]).
    pub(crate) fn add_path_with_rule_clipped(
        &mut self,
        path_data: &str,
        fill: &str,
        fill_rule: &str,
        clip_ref: &str,
    ) {
        let path = Path::new()
            .set("d", path_data)
            .set("fill", fill)
            .set("fill-rule", fill_rule)
            .set("clip-path", clip_ref);

        self.elements.push(Box::new(path));
    }

    /// Adds a stroked path element (no fill, only stroke).
    ///
    /// Retained for completeness; the SVG finder-pattern renderer now converts
    /// ring strokes into filled outlines (see `render_svg`) so they downscale
    /// reliably, so this is currently unused by the QR pipeline.
    #[allow(dead_code)]
    pub(crate) fn add_stroke_path(&mut self, path_data: &str, stroke: &str, stroke_width: f64) {
        let path = Path::new()
            .set("d", path_data)
            .set("fill", "none")
            .set("stroke", stroke)
            .set("stroke-width", stroke_width)
            .set("stroke-linejoin", "miter");

        self.elements.push(Box::new(path));
    }

    /// Adds a center image with optional border.
    ///
    /// # Arguments
    /// * `image_bytes` - Raw image bytes (PNG, JPEG, WebP, etc.)
    /// * `center_x` - Center X coordinate
    /// * `center_y` - Center Y coordinate
    /// * `size` - Image size (width = height)
    /// * `border_width` - Optional border width
    /// * `border_color` - Border color (defaults to white if None)
    pub(crate) fn add_center_image(
        &mut self,
        image_bytes: &[u8],
        center_x: f64,
        center_y: f64,
        size: f64,
        border_width: Option<f64>,
        border_color: Option<(u8, u8, u8, u8)>,
    ) {
        use svg::node::element::{Image, Rectangle};

        // Detect image format and create data URI
        let mime_type = detect_image_mime(image_bytes);
        let base64_data = base64_encode(image_bytes);
        let data_uri = format!("data:{};base64,{}", mime_type, base64_data);

        // Calculate positions
        let half_size = size / 2.0;
        let img_x = center_x - half_size;
        let img_y = center_y - half_size;

        // Add border rect if border_width > 0
        if let Some(bw) = border_width {
            if bw > 0.0 {
                let bg_size = size + 2.0 * bw;
                let bg_half = bg_size / 2.0;
                let color = border_color.unwrap_or((255, 255, 255, 255));

                let rect = Rectangle::new()
                    .set("x", center_x - bg_half)
                    .set("y", center_y - bg_half)
                    .set("width", bg_size)
                    .set("height", bg_size)
                    .set("fill", rgba_to_svg_color(color));

                self.elements.push(Box::new(rect));
            }
        }

        // Add image element
        let image = Image::new()
            .set("x", img_x)
            .set("y", img_y)
            .set("width", size)
            .set("height", size)
            .set("href", data_uri)
            .set("preserveAspectRatio", "xMidYMid meet");

        self.elements.push(Box::new(image));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgba_to_svg_color_opaque() {
        let color = (255, 128, 0, 255);
        assert_eq!(rgba_to_svg_color(color), "rgb(255,128,0)");
    }

    #[test]
    fn test_rgba_to_svg_color_transparent() {
        let color = (255, 128, 0, 128);
        let result = rgba_to_svg_color(color);
        assert!(result.starts_with("rgba(255,128,0,"));
        assert!(result.contains("0.502")); // 128/255 ≈ 0.502
    }

    #[test]
    fn test_rgba_to_svg_color_fully_transparent() {
        let color = (0, 0, 0, 0);
        assert_eq!(rgba_to_svg_color(color), "rgba(0,0,0,0.000)");
    }

    #[test]
    fn test_svg_renderer_new() {
        let renderer = SvgRenderer::new(100, 200);
        assert_eq!(renderer.width(), 100);
        assert_eq!(renderer.height(), 200);
    }

    #[test]
    fn test_svg_renderer_build_basic() {
        let renderer = SvgRenderer::new(100, 100);
        let svg = renderer.build(None);

        assert!(svg.contains("xmlns"));
        assert!(svg.contains("viewBox"));
        assert!(svg.contains("0 0 100 100"));
    }

    #[test]
    fn test_svg_renderer_build_with_background() {
        let renderer = SvgRenderer::new(100, 100);
        let svg = renderer.build(Some((255, 255, 255, 255)));

        assert!(svg.contains("style=\"background-color: rgba(255,255,255,255)\""));
    }

    #[test]
    fn test_svg_renderer_build_with_transparent_background() {
        let renderer = SvgRenderer::new(100, 100);
        let svg = renderer.build(Some((155, 155, 255, 100)));

        assert!(svg.contains("background-color: rgba(155,155,255,100)"));
    }

    #[test]
    fn test_svg_renderer_add_path() {
        let mut renderer = SvgRenderer::new(100, 100);
        renderer.add_path("M 0 0 L 10 10", "black");
        let svg = renderer.build(None);

        assert!(svg.contains("<path"));
        assert!(svg.contains("d=\"M 0 0 L 10 10\""));
        assert!(svg.contains("fill=\"black\""));
    }

    #[test]
    fn test_svg_renderer_add_linear_gradient() {
        let mut renderer = SvgRenderer::new(100, 100);
        let gradient = GradientColor {
            stops: vec![(255, 0, 0, 255), (0, 0, 255, 255)],
            kind: GradientColorKind::Linear(0.0),
        };

        let gradient_ref = renderer.add_gradient(&gradient);
        assert!(gradient_ref.is_some());
        assert!(gradient_ref.unwrap().starts_with("url(#gradient_"));

        let svg = renderer.build(None);
        assert!(svg.contains("<linearGradient"));
        assert!(svg.contains("<stop"));
    }

    #[test]
    fn test_svg_renderer_add_radial_gradient() {
        let mut renderer = SvgRenderer::new(100, 100);
        let gradient = GradientColor {
            stops: vec![(255, 0, 0, 255), (0, 255, 0, 255), (0, 0, 255, 255)],
            kind: GradientColorKind::Radial(50.0),
        };

        let gradient_ref = renderer.add_gradient(&gradient);
        assert!(gradient_ref.is_some());

        let svg = renderer.build(None);
        assert!(svg.contains("<radialGradient"));
        assert!(svg.contains("<stop"));
    }

    #[test]
    fn test_svg_renderer_sweep_gradient_returns_none() {
        let mut renderer = SvgRenderer::new(100, 100);
        let gradient = GradientColor {
            stops: vec![(255, 0, 0, 255), (0, 0, 255, 255)],
            kind: GradientColorKind::Sweep(0.0, 360.0),
        };

        let gradient_ref = renderer.add_gradient(&gradient);
        assert!(gradient_ref.is_none());
    }
}
