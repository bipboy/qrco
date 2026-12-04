#![deny(unreachable_pub)]
#![deny(unsafe_code)]
use finder_patterns::{
    FinderPatternConfig, FinderPatternSvgPart, render_finder_patterns_svg,
    render_finder_patterns_vello,
};
use modules::{ModuleConfig, render_modules_svg, render_modules_vello};
use peniko::Gradient;
use peniko::color::AlphaColor;
use qrco_core::QrCode;
use render::{QrcoImageRenderer, SvgRenderer, render_to_buffer, rgba_to_svg_color};

use std::io::Cursor;
use vello::Scene;
use vello::kurbo::{Affine, Join, Stroke, StrokeOpts, stroke};

#[cfg(not(target_arch = "wasm32"))]
use utils::compute_filename;

pub mod design;
pub mod finder_patterns;
pub mod image_overlay;
pub mod modules;
pub mod render;
pub mod utils;

#[cfg(target_arch = "wasm32")]
pub mod wasm;

/// Properties for the supported [gradient](Gradient) types.
#[derive(Copy, Clone, PartialEq, Debug)]
#[cfg_attr(feature = "web", derive(serde::Serialize, serde::Deserialize))]
pub enum GradientColorKind {
    /// Linear gradient with angle in radians (0 = left→right, π/2 = top→bottom)
    Linear(f32),
    Radial(f32),
    Sweep(f32, f32),
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "web", derive(serde::Serialize, serde::Deserialize))]
pub struct GradientColor {
    pub stops: Vec<(u8, u8, u8, u8)>,
    pub kind: GradientColorKind,
}

/// Represents the width of the QR code border, constrained to values between 0 and 3.
///
/// # Examples
///
/// ```
/// use qrco_render::BorderWidth;
///
/// // Create using new():
/// let border = BorderWidth::new(2);
/// assert_eq!(border.get(), 2.0);
///
/// // Create using From<u8>:
/// let border: BorderWidth = 2u8.into();
/// assert_eq!(border.get(), 2.0);
///
/// // Values outside 0..=3 range are set to 0:
/// let border = BorderWidth::new(4);
/// assert_eq!(border.get(), 0.0);
/// ```
///
/// # Notes
///
/// - Valid input range is 0..=3
/// - Values outside this range are automatically set to 0
/// - Internal storage is f64, but input is constrained to u8
/// - Implements From<u8> for convenient conversion
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "web", derive(serde::Serialize, serde::Deserialize))]
pub struct BorderWidth(f64);

impl BorderWidth {
    pub fn new(width: u8) -> Self {
        let width = match width {
            0..=3 => width as f64,
            _ => 0.0,
        };
        BorderWidth(width)
    }

    pub fn get(&self) -> f64 {
        self.0
    }
}

impl From<u8> for BorderWidth {
    fn from(width: u8) -> Self {
        BorderWidth::new(width)
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "web", derive(serde::Serialize, serde::Deserialize))]
pub struct QrcoRender<'a> {
    // resolution surface for render image (width, height)
    pub resolution: Option<(u32, u32)>,
    // qr_code: QrCode, QR code to render
    pub qr_code: QrCode,
    // background_color: Option<(u8, u8, u8, u8)>, base rgba color of the image
    pub background_color: Option<&'a (u8, u8, u8, u8)>,
    // gradient color with two stops
    pub gradient_color: Option<GradientColor>,
    // border_width: f64 range from 0. to 3., width of the border in pixels
    pub border_width: BorderWidth,
    // top left finder pattern config
    pub tl_fp_config: Option<&'a FinderPatternConfig>,
    // bottom left finder pattern config
    pub bl_fp_config: Option<&'a FinderPatternConfig>,
    // top right finder pattern config
    pub tr_fp_config: Option<&'a FinderPatternConfig>,
    // modules configuration
    pub md_config: Option<&'a ModuleConfig>,
    // center image bytes (PNG, JPEG, WebP, etc.)
    pub center_image: Option<&'a [u8]>,
    // center image size as percentage of QR code (20-30 recommended)
    pub center_image_size_percent: Option<f32>,
    // center image border width in pixels (0-8)
    pub center_image_border_width: Option<f64>,
}

impl<'a> QrcoRender<'a> {
    pub fn render(&self) -> QrcoRenderResult {
        let (width, height, scale, _transform) =
            calc_dimensions_and_transform(&self.resolution, &self.qr_code, self.border_width.get());

        let processed_gradient_color = self
            .gradient_color
            .as_ref()
            .map(|grd| gradient_color_to_brush(width, height, grd.to_owned()));

        let buffer = render_to_buffer::<QrcoImageRenderer, _>(
            |scene| paint_scene(&self, scene, scale, processed_gradient_color, width, height),
            width,
            height,
            self.background_color.copied(),
        );

        QrcoRenderResult {
            buffer,
            width,
            height,
        }
    }

    /// Renders the QR code as an SVG string.
    ///
    /// This method generates a complete SVG document containing the QR code
    /// with all configured styling options including:
    /// - Background color
    /// - Finder pattern shapes and colors
    /// - Module shapes and colors
    /// - Gradient fills (Linear and Radial; Sweep falls back to solid color)
    ///
    /// # Returns
    /// A `QrcoSvgResult` containing the SVG string with methods for accessing
    /// the content or writing to a file.
    ///
    /// # Example
    /// ```ignore
    /// let svg_result = qrco_render.render_svg();
    /// let svg_string = svg_result.as_str();
    /// // or write to file (non-WASM only)
    /// svg_result.write_to_file("output.svg")?;
    /// ```
    pub fn render_svg(&self) -> QrcoSvgResult {
        let (width, height, scale, _transform) =
            calc_dimensions_and_transform(&self.resolution, &self.qr_code, self.border_width.get());

        let mut svg_renderer = SvgRenderer::new(width, height);

        // Process gradient and get fill reference
        let gradient_fill = self
            .gradient_color
            .as_ref()
            .and_then(|grd| svg_renderer.add_gradient(grd));

        // Default fill color (black) or gradient reference
        let default_fill = gradient_fill
            .clone()
            .unwrap_or_else(|| "rgb(0,0,0)".to_string());

        // Get finder pattern configs for each position
        let default_fp_config = FinderPatternConfig::default();
        let tl_config = self.tl_fp_config.unwrap_or(&default_fp_config);
        let tr_config = self.tr_fp_config.unwrap_or(&default_fp_config);
        let bl_config = self.bl_fp_config.unwrap_or(&default_fp_config);

        // Render finder patterns with individual configs
        let fp_elements = render_finder_patterns_svg(
            &self.qr_code,
            scale,
            self.border_width.get(),
            tl_config,
            tr_config,
            bl_config,
        );

        // Store configs in array for easy lookup by position
        let fp_configs = [tl_config, tr_config, bl_config];

        for element in fp_elements {
            let config = fp_configs[element.position];
            // Priority MUST match the raster (vello) renderer's `process_color`
            // (see finder_patterns/renderers/vello.rs): an explicit custom
            // finder color takes precedence over the global gradient, which is
            // only the fallback when no custom color is set. The previous SVG
            // logic put the gradient first, so custom outer/inner finder colors
            // were silently dropped whenever a gradient was present.
            let fill = if element.is_outer {
                // Outer ring: explicit color → gradient → default (black).
                config
                    .color
                    .map(rgba_to_svg_color)
                    .or_else(|| gradient_fill.clone())
                    .unwrap_or_else(|| default_fill.clone())
            } else {
                // Inner/center element: explicit inner_color → gradient →
                // default (black). Mirrors vello, which keys the center fill on
                // `inner_color` only (no fallback to the outer `color`).
                config
                    .inner_color
                    .map(rgba_to_svg_color)
                    .or_else(|| gradient_fill.clone())
                    .unwrap_or_else(|| default_fill.clone())
            };

            match &element.part {
                FinderPatternSvgPart::Stroke { path, stroke_width } => {
                    // Render the outer ring as a FILLED outline instead of an
                    // SVG `stroke`. Thin strokes collapse and merge with the
                    // center element when the vector is rasterized at small
                    // display sizes (thumbnails/downscaling). Converting the
                    // stroke into a fill outline makes finder patterns
                    // downscale as reliably as the (filled) modules, while
                    // keeping the exact same geometry.
                    let style = Stroke::new(*stroke_width).with_join(Join::Miter);
                    let outline = stroke(path, &style, &StrokeOpts::default(), 0.1);
                    let path_data = outline.to_svg();
                    svg_renderer.add_path(&path_data, &fill);
                }
                FinderPatternSvgPart::Fill { path } => {
                    let path_data = path.to_svg();
                    svg_renderer.add_path(&path_data, &fill);
                }
                FinderPatternSvgPart::CustomFill { path, fill_rule } => {
                    // Custom finder fills carry their own winding rule and are
                    // already placed onto the canvas. Color still follows the
                    // `is_outer` resolution above (frame → color, eye →
                    // inner_color, with gradient/default fallbacks). Clip to the
                    // 7×7 finder box so artwork spilling past the unit box can't
                    // overwrite the separator or data modules (mirrors vello).
                    let path_data = path.to_svg();
                    if let Some((x, y, side)) = element.clip {
                        let clip_id = format!("fpclip_{}", element.position);
                        let clip_ref = svg_renderer.ensure_clip_rect(&clip_id, x, y, side);
                        svg_renderer.add_path_with_rule_clipped(
                            &path_data,
                            &fill,
                            fill_rule.as_svg(),
                            &clip_ref,
                        );
                    } else {
                        svg_renderer.add_path_with_rule(&path_data, &fill, fill_rule.as_svg());
                    }
                }
            }
        }

        // Render modules
        let md_config = self.md_config.cloned().unwrap_or_default();
        let module_elements =
            render_modules_svg(&self.qr_code, scale, self.border_width.get(), &md_config);

        // Determine module fill color - gradient has priority over md_color (same as main render)
        let module_fill = gradient_fill
            .clone()
            .or_else(|| md_config.md_color.map(|c| rgba_to_svg_color(c)))
            .unwrap_or_else(|| default_fill.clone());

        for element in module_elements {
            let path_data = element.path.to_svg();
            svg_renderer.add_path(&path_data, &module_fill);
        }

        // Render center image if provided
        if let Some(image_bytes) = self.center_image {
            let size_percent = self.center_image_size_percent.unwrap_or(25.0);
            let border_width = self.center_image_border_width.unwrap_or(0.0);

            if let Ok(geom) = image_overlay::geometry::calculate_overlay_params(
                self.qr_code.size(),
                scale,
                self.border_width.get(),
                size_percent,
            ) {
                let canvas_center_x = width as f64 / 2.0;
                let canvas_center_y = height as f64 / 2.0;

                svg_renderer.add_center_image(
                    image_bytes,
                    canvas_center_x,
                    canvas_center_y,
                    geom.size,
                    if border_width > 0.0 {
                        Some(border_width)
                    } else {
                        None
                    },
                    self.background_color.copied(),
                );
            }
        }

        QrcoSvgResult {
            svg: svg_renderer.build(self.background_color.copied()),
        }
    }
}

pub struct QrcoRenderResult {
    buffer: Vec<u8>,
    width: u32,
    height: u32,
}

/// Result of SVG rendering containing the SVG document as a string.
///
/// Provides methods to access the SVG content or write it to a file.
pub struct QrcoSvgResult {
    svg: String,
}

impl QrcoSvgResult {
    /// Returns a reference to the SVG string.
    pub fn as_str(&self) -> &str {
        &self.svg
    }

    /// Consumes the result and returns the SVG string.
    pub fn into_string(self) -> String {
        self.svg
    }

    /// Writes the SVG content to a file at the specified path.
    ///
    /// Creates parent directories if they don't exist.
    ///
    /// # Arguments
    /// * `path` - The file path to write the SVG to
    ///
    /// # Returns
    /// * `Ok(())` on success
    /// * `Err(std::io::Error)` if the file cannot be written
    ///
    /// # Note
    /// This method is not available in WASM environments.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn write_to_file(&self, path: &str) -> std::io::Result<()> {
        use std::fs::File;
        use std::io::Write;
        use std::path::Path;

        let cargo_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let out_dir = cargo_dir.join(path);

        println!("{:?}", &out_dir);

        let file_path = out_dir.with_extension("svg".to_string());
        println!("Attempting to write to: {:?}", file_path);

        // Create parent directories if they don't exist
        if let Some(parent_dir) = file_path.parent() {
            if !parent_dir.exists() {
                std::fs::create_dir_all(parent_dir)?;
                println!("Created directory: {:?}", parent_dir);
            }
        }

        let mut file = File::create(&file_path).map_err(|e| {
            eprintln!("Failed to create file {:?}: {}", file_path, e);
            e
        })?;

        file.write_all(self.svg.as_bytes())?;
        println!("Successfully wrote file to {:?}", file_path);

        Ok(())
    }

    /// WASM stub - file system operations are not available in WASM.
    #[cfg(target_arch = "wasm32")]
    pub fn write_to_file(&self, _path: &str) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "File system not available in WASM. Use as_str() or into_string() instead.",
        ))
    }
}

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "web", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "web", serde(rename_all = "lowercase"))]
pub enum QrcoRenderImageFormat {
    Png,
    Jpeg,
    Avif,
    Tiff,
    WebP,
}

impl std::fmt::Display for QrcoRenderImageFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QrcoRenderImageFormat::Png => write!(f, "png"),
            QrcoRenderImageFormat::Jpeg => write!(f, "jpeg"),
            QrcoRenderImageFormat::Avif => write!(f, "avif"),
            QrcoRenderImageFormat::Tiff => write!(f, "tiff"),
            QrcoRenderImageFormat::WebP => write!(f, "webp"),
        }
    }
}

impl<'a> QrcoRenderResult {
    #[cfg(target_arch = "wasm32")]
    pub fn write_to_file(
        self,
        _out_directory: Option<&'a str>,
        _format: QrcoRenderImageFormat,
    ) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "File system not available in WASM. Use write_to_buffer() instead.",
        ))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn write_to_file(
        self,
        out_directory: Option<&'a str>,
        format: QrcoRenderImageFormat,
    ) -> std::io::Result<()> {
        use std::fs::File;
        use std::io::Write;

        if let Some(out_path) = out_directory {
            let path = compute_filename(out_path, format);
            println!("Attempting to write to: {:?}", out_path);

            if let Some(parent_dir) = path.parent() {
                if !parent_dir.exists() {
                    std::fs::create_dir_all(parent_dir)?;
                    println!("Created directory: {:?}", parent_dir);
                }
            }

            let mut file = File::create(&path).map_err(|e| {
                eprintln!("Failed to create file {:?}: {}", path, e);
                e
            })?;

            let bytes = self.write_to_buffer(format);

            file.write_all(&bytes)?;

            println!("Successfully wrote file to {:?}", path);
            Ok(())
        } else {
            Ok(())
        }
    }

    pub fn write_to_buffer(self, format: QrcoRenderImageFormat) -> Vec<u8> {
        let img: image::RgbaImage =
            image::ImageBuffer::from_raw(self.width, self.height, self.buffer).expect(
                "Failed to create ImageBuffer from raw data. Check dimensions and buffer size.",
            );
        let mut output_buffer = Cursor::new(Vec::new());

        let processed_format = match format {
            QrcoRenderImageFormat::Png => image::ImageFormat::Png,
            QrcoRenderImageFormat::Jpeg => image::ImageFormat::Jpeg,
            QrcoRenderImageFormat::Avif => image::ImageFormat::Avif,
            QrcoRenderImageFormat::Tiff => image::ImageFormat::Tiff,
            QrcoRenderImageFormat::WebP => image::ImageFormat::WebP,
        };

        match format {
            QrcoRenderImageFormat::Jpeg => {
                let rgb_img = image::DynamicImage::ImageRgba8(img).to_rgb8();
                rgb_img
                    .write_to(&mut output_buffer, processed_format)
                    .expect("Failed to write JPEG image data to buffer");
            }
            _ => {
                img.write_to(&mut output_buffer, processed_format)
                    .expect("Failed to write file image data to buffer");
            }
        }

        output_buffer.into_inner()
    }

    pub fn into_rgba_buffer(self) -> (Vec<u8>, u32, u32) {
        (self.buffer, self.width, self.height)
    }
}

pub fn paint_scene(
    args: &QrcoRender,
    scene: &mut Scene,
    scale: f64,
    gradient: Option<Gradient>,
    width: u32,
    height: u32,
) {
    scene.reset();

    let default_config = FinderPatternConfig::default();

    render_finder_patterns_vello(
        &args.qr_code,
        scale,
        args.border_width.get(),
        scene,
        &args.tl_fp_config.unwrap_or(&default_config),
        &args.tr_fp_config.unwrap_or(&default_config),
        &args.bl_fp_config.unwrap_or(&default_config),
        gradient.as_ref(),
    );

    render_modules_vello(
        &args.qr_code,
        scale,
        args.border_width.get() as i32,
        scene,
        args.md_config.unwrap_or(&ModuleConfig::default()),
        &gradient,
    );

    // Render center image if provided
    if let Some(image_bytes) = args.center_image {
        if let Ok(image_data) = image_overlay::decode_center_image(image_bytes) {
            let size_percent = args.center_image_size_percent.unwrap_or(25.0);
            let border_width = args.center_image_border_width.unwrap_or(0.0);

            if let Ok(geom) = image_overlay::calculate_overlay_params(
                args.qr_code.size(),
                scale,
                args.border_width.get(),
                size_percent,
            ) {
                let canvas_center_x = width as f64 / 2.0;
                let canvas_center_y = height as f64 / 2.0;

                let _ = if border_width > 0.0 {
                    image_overlay::render_center_image_with_border(
                        scene,
                        &image_data,
                        canvas_center_x,
                        canvas_center_y,
                        geom.size,
                        border_width,
                        args.background_color.copied(),
                    )
                } else {
                    image_overlay::render_center_image(
                        scene,
                        &image_data,
                        canvas_center_x,
                        canvas_center_y,
                        geom.size,
                    )
                };
            }
        }
    }
}

fn calc_dimensions_and_transform(
    resulution_params: &Option<(u32, u32)>,
    qr_code: &QrCode,
    border: f64,
) -> (u32, u32, f64, Affine) {
    let transform = Affine::IDENTITY;
    let (width, height) = resulution_params.unwrap_or((1024, 1024));
    let effective_size = qr_code.size() as f64 + (2.0 * border);
    let scale = (width.min(height) as f64) / effective_size;

    (width, height, scale, transform)
}

pub fn gradient_color_to_brush(width: u32, height: u32, gradient: GradientColor) -> Gradient {
    let gradient_area_bounds = vello::kurbo::Rect::new(0.0, 0.0, width.into(), height.into());

    let kind = gradient.kind;
    let alpha_colors: Vec<AlphaColor<peniko::color::Srgb>> = gradient
        .stops
        .iter()
        .map(|color| AlphaColor::from_rgba8(color.0, color.1, color.2, color.3))
        .collect();
    let alpha_colors_slice: &[AlphaColor<peniko::color::Srgb>] = alpha_colors.as_slice();

    match kind {
        GradientColorKind::Linear(angle) => {
            let cx = gradient_area_bounds.center().x;
            let cy = gradient_area_bounds.center().y;
            let half_w = (gradient_area_bounds.x1 - gradient_area_bounds.x0) / 2.0;
            let half_h = (gradient_area_bounds.y1 - gradient_area_bounds.y0) / 2.0;
            let cos_a = (angle as f64).cos();
            let sin_a = (angle as f64).sin();
            let extent = (half_w * cos_a.abs()) + (half_h * sin_a.abs());

            vello::peniko::Gradient::new_linear(
                vello::kurbo::Point::new(cx - cos_a * extent, cy - sin_a * extent),
                vello::kurbo::Point::new(cx + cos_a * extent, cy + sin_a * extent),
            )
            .with_stops(alpha_colors_slice)
        }
        GradientColorKind::Radial(radii) => vello::peniko::Gradient::new_radial(
            vello::kurbo::Point::new(
                gradient_area_bounds.center().x,
                gradient_area_bounds.center().y,
            ),
            radii,
        )
        .with_stops(alpha_colors_slice),
        GradientColorKind::Sweep(start_angle, end_angle) => vello::peniko::Gradient::new_sweep(
            gradient_area_bounds.center(),
            start_angle,
            end_angle,
        )
        .with_stops(alpha_colors_slice),
    }
}
