use super::{ColorStop, FinderShape, GradientConfig, ImageFormat, ModuleShape};
use crate::{
    BorderWidth, QrcoRender,
    finder_patterns::{
        CustomFinderPattern, FinderLayout, FinderPatternConfig, classify_finder_svg,
        parse_finder_svg,
    },
    gradient_color_to_brush,
    modules::ModuleConfig,
    paint_scene,
};
use qrco_core::wasm::QrCode;
use vello::kurbo::Affine;
use wasm_bindgen::prelude::*;

/// Creator binding: parse an uploaded SVG into a [`CustomFinderPattern`].
///
/// The SVG must contain `<g id="frame">` and `<g id="eye">` groups (variant A).
/// Returns the parsed pattern as a plain JS object that the caller can store and
/// later feed back via `setFinderCustom*`. This is the only entry point that
/// touches SVG parsing; rendering never re-parses.
#[wasm_bindgen(js_name = parseFinderSvg)]
pub fn parse_finder_svg_wasm(svg: &str) -> Result<JsValue, JsValue> {
    let pattern = parse_finder_svg(svg).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_wasm_bindgen::to_value(&pattern).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Creator binding (variant B): classify an uploaded SVG into a
/// [`CustomFinderPattern`] by zone voting - no manual id tagging.
///
/// - `transform` is the user's placement as a kurbo affine in unit-box
///   coordinates, given as the 6 coefficients `[a, b, c, d, e, f]` (matrix
///   `|a c e; b d f|`). Pass an empty array (or omit) for the identity, which
///   means "the artwork fills the whole finder grid".
/// - `layout` is an optional zone-mask object (from [`FinderLayout`]); when
///   `undefined`/`null` the standard 21×21 finder layout is used.
///
/// An **empty** returned pattern means the artwork is not positioned on the
/// canvas yet - the editor should surface that as "not in place", not an error.
#[wasm_bindgen(js_name = classifyFinderSvg)]
pub fn classify_finder_svg_wasm(
    svg: &str,
    transform: Option<Vec<f64>>,
    layout: JsValue,
) -> Result<JsValue, JsValue> {
    let affine = match transform.as_deref() {
        None | Some([]) => Affine::IDENTITY,
        Some([a, b, c, d, e, f]) => Affine::new([*a, *b, *c, *d, *e, *f]),
        Some(_) => {
            return Err(JsValue::from_str(
                "transform must be empty or have 6 elements [a, b, c, d, e, f]",
            ));
        }
    };

    let layout = if layout.is_undefined() || layout.is_null() {
        FinderLayout::standard()
    } else {
        serde_wasm_bindgen::from_value(layout).map_err(|e| JsValue::from_str(&e.to_string()))?
    };

    let pattern =
        classify_finder_svg(svg, affine, &layout).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_wasm_bindgen::to_value(&pattern).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Consumer helper: a JS object (from `parseFinderSvg`) → [`CustomFinderPattern`].
fn custom_from_js(value: JsValue) -> Result<CustomFinderPattern, JsValue> {
    serde_wasm_bindgen::from_value(value).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// QR Code renderer with full customization - ALL rendering options
#[wasm_bindgen]
pub struct QrRenderer {
    qr_code: QrCode,
    width: u32,
    height: u32,

    // Border
    border: u8,

    // Background
    background: Option<ColorStop>,

    // Gradient
    gradient: Option<GradientConfig>,

    // Module settings - ALL options
    module_shape: ModuleShape,
    module_color: Option<ColorStop>,
    module_corner_radius: f64,

    // Finder pattern settings - ALL options
    tl_finder_shape: FinderShape,
    tl_finder_color: Option<ColorStop>,
    tl_finder_inner_color: Option<ColorStop>,

    tr_finder_shape: FinderShape,
    tr_finder_color: Option<ColorStop>,
    tr_finder_inner_color: Option<ColorStop>,

    bl_finder_shape: FinderShape,
    bl_finder_color: Option<ColorStop>,
    bl_finder_inner_color: Option<ColorStop>,

    // Custom (SVG-derived) finder eyes, per corner. When set, they fully
    // replace the corresponding `*_finder_shape`.
    tl_finder_custom: Option<CustomFinderPattern>,
    tr_finder_custom: Option<CustomFinderPattern>,
    bl_finder_custom: Option<CustomFinderPattern>,

    // Center image
    center_image: Option<Vec<u8>>,
    center_image_size_percent: f32,
    center_image_border_width: f64,
}

#[wasm_bindgen]
impl QrRenderer {
    /// Create new renderer with QR code
    #[wasm_bindgen(constructor)]
    pub fn new(qr_code: &QrCode, width: u32, height: u32) -> QrRenderer {
        QrRenderer {
            qr_code: qr_code.clone(),
            width,
            height,
            border: 2,
            background: None,
            gradient: None,
            module_shape: ModuleShape::Square,
            module_color: None,
            module_corner_radius: 14.0,
            tl_finder_shape: FinderShape::Square,
            tl_finder_color: None,
            tl_finder_inner_color: None,
            tr_finder_shape: FinderShape::Square,
            tr_finder_color: None,
            tr_finder_inner_color: None,
            bl_finder_shape: FinderShape::Square,
            bl_finder_color: None,
            bl_finder_inner_color: None,
            tl_finder_custom: None,
            tr_finder_custom: None,
            bl_finder_custom: None,
            center_image: None,
            center_image_size_percent: 25.0,
            center_image_border_width: 0.0,
        }
    }

    // ===== Border Settings =====

    /// Set border width (0-3)
    #[wasm_bindgen(js_name = setBorder)]
    pub fn set_border(&mut self, border: u8) {
        self.border = border.min(3);
    }

    // ===== Background Settings =====

    /// Set background color
    #[wasm_bindgen(js_name = setBackground)]
    pub fn set_background(&mut self, color: ColorStop) {
        self.background = Some(color);
    }

    /// Remove background (transparent)
    #[wasm_bindgen(js_name = clearBackground)]
    pub fn clear_background(&mut self) {
        self.background = None;
    }

    // ===== Gradient Settings =====

    /// Set gradient
    #[wasm_bindgen(js_name = setGradient)]
    pub fn set_gradient(&mut self, gradient: GradientConfig) {
        self.gradient = Some(gradient);
    }

    /// Remove gradient
    #[wasm_bindgen(js_name = clearGradient)]
    pub fn clear_gradient(&mut self) {
        self.gradient = None;
    }

    // ===== Module Settings - ALL options =====

    /// Set module shape (all available shapes)
    #[wasm_bindgen(js_name = setModuleShape)]
    pub fn set_module_shape(&mut self, shape: ModuleShape) {
        self.module_shape = shape;
    }

    /// Set module color (overrides gradient for modules)
    #[wasm_bindgen(js_name = setModuleColor)]
    pub fn set_module_color(&mut self, color: ColorStop) {
        self.module_color = Some(color);
    }

    /// Clear module color (use gradient or default)
    #[wasm_bindgen(js_name = clearModuleColor)]
    pub fn clear_module_color(&mut self) {
        self.module_color = None;
    }

    /// Set module corner radius (for rounded shapes)
    #[wasm_bindgen(js_name = setModuleCornerRadius)]
    pub fn set_module_corner_radius(&mut self, radius: f64) {
        self.module_corner_radius = radius;
    }

    // ===== Finder Pattern Settings - ALL options =====

    /// Set all finder patterns to same shape
    #[wasm_bindgen(js_name = setFinderShape)]
    pub fn set_finder_shape(&mut self, shape: FinderShape) {
        self.tl_finder_shape = shape;
        self.tr_finder_shape = shape;
        self.bl_finder_shape = shape;
    }

    /// Set all finder patterns outer color
    #[wasm_bindgen(js_name = setFinderColor)]
    pub fn set_finder_color(&mut self, color: ColorStop) {
        self.tl_finder_color = Some(color);
        self.tr_finder_color = Some(color);
        self.bl_finder_color = Some(color);
    }

    /// Set all finder patterns inner color
    #[wasm_bindgen(js_name = setFinderInnerColor)]
    pub fn set_finder_inner_color(&mut self, color: ColorStop) {
        self.tl_finder_inner_color = Some(color);
        self.tr_finder_inner_color = Some(color);
        self.bl_finder_inner_color = Some(color);
    }

    // Top-Left Finder Pattern

    #[wasm_bindgen(js_name = setTopLeftFinderShape)]
    pub fn set_top_left_finder_shape(&mut self, shape: FinderShape) {
        self.tl_finder_shape = shape;
    }

    #[wasm_bindgen(js_name = setTopLeftFinderColor)]
    pub fn set_top_left_finder_color(&mut self, color: ColorStop) {
        self.tl_finder_color = Some(color);
    }

    #[wasm_bindgen(js_name = setTopLeftFinderInnerColor)]
    pub fn set_top_left_finder_inner_color(&mut self, color: ColorStop) {
        self.tl_finder_inner_color = Some(color);
    }

    // Top-Right Finder Pattern

    #[wasm_bindgen(js_name = setTopRightFinderShape)]
    pub fn set_top_right_finder_shape(&mut self, shape: FinderShape) {
        self.tr_finder_shape = shape;
    }

    #[wasm_bindgen(js_name = setTopRightFinderColor)]
    pub fn set_top_right_finder_color(&mut self, color: ColorStop) {
        self.tr_finder_color = Some(color);
    }

    #[wasm_bindgen(js_name = setTopRightFinderInnerColor)]
    pub fn set_top_right_finder_inner_color(&mut self, color: ColorStop) {
        self.tr_finder_inner_color = Some(color);
    }

    // Bottom-Left Finder Pattern

    #[wasm_bindgen(js_name = setBottomLeftFinderShape)]
    pub fn set_bottom_left_finder_shape(&mut self, shape: FinderShape) {
        self.bl_finder_shape = shape;
    }

    #[wasm_bindgen(js_name = setBottomLeftFinderColor)]
    pub fn set_bottom_left_finder_color(&mut self, color: ColorStop) {
        self.bl_finder_color = Some(color);
    }

    #[wasm_bindgen(js_name = setBottomLeftFinderInnerColor)]
    pub fn set_bottom_left_finder_inner_color(&mut self, color: ColorStop) {
        self.bl_finder_inner_color = Some(color);
    }

    // ===== Custom Finder Eyes (SVG-derived) =====

    /// Set a custom finder eye (from `parseFinderSvg`) on all three corners.
    /// Overrides the finder shape until cleared.
    #[wasm_bindgen(js_name = setFinderCustom)]
    pub fn set_finder_custom(&mut self, pattern: JsValue) -> Result<(), JsValue> {
        let pattern = custom_from_js(pattern)?;
        self.tl_finder_custom = Some(pattern.clone());
        self.tr_finder_custom = Some(pattern.clone());
        self.bl_finder_custom = Some(pattern);
        Ok(())
    }

    #[wasm_bindgen(js_name = setTopLeftFinderCustom)]
    pub fn set_top_left_finder_custom(&mut self, pattern: JsValue) -> Result<(), JsValue> {
        self.tl_finder_custom = Some(custom_from_js(pattern)?);
        Ok(())
    }

    #[wasm_bindgen(js_name = setTopRightFinderCustom)]
    pub fn set_top_right_finder_custom(&mut self, pattern: JsValue) -> Result<(), JsValue> {
        self.tr_finder_custom = Some(custom_from_js(pattern)?);
        Ok(())
    }

    #[wasm_bindgen(js_name = setBottomLeftFinderCustom)]
    pub fn set_bottom_left_finder_custom(&mut self, pattern: JsValue) -> Result<(), JsValue> {
        self.bl_finder_custom = Some(custom_from_js(pattern)?);
        Ok(())
    }

    /// Clear all custom finder eyes (revert to the configured shapes).
    #[wasm_bindgen(js_name = clearFinderCustom)]
    pub fn clear_finder_custom(&mut self) {
        self.tl_finder_custom = None;
        self.tr_finder_custom = None;
        self.bl_finder_custom = None;
    }

    // ===== Center Image Settings =====

    /// Set center image (PNG, JPEG, WebP, etc.)
    #[wasm_bindgen(js_name = setCenterImage)]
    pub fn set_center_image(&mut self, image_bytes: &[u8], size_percent: f32) {
        // Validate the size percentage.
        if size_percent >= 15.0 && size_percent <= 35.0 {
            self.center_image = Some(image_bytes.to_vec());
            self.center_image_size_percent = size_percent;
        }
    }

    /// Set center image border width (0-16 pixels)
    #[wasm_bindgen(js_name = setCenterImageBorder)]
    pub fn set_center_image_border(&mut self, border_width: f64) {
        // Validate the border width (0-16 pixels).
        if border_width >= 0.0 && border_width <= 16.0 {
            self.center_image_border_width = border_width;
        }
    }

    /// Clear center image
    #[wasm_bindgen(js_name = clearCenterImage)]
    pub fn clear_center_image(&mut self) {
        self.center_image = None;
        self.center_image_border_width = 0.0;
    }

    // ===== Rendering Methods =====

    /// Render to SVG string
    #[wasm_bindgen(js_name = renderSvg)]
    pub fn render_svg(&self) -> String {
        let bg_color = self.background.as_ref().map(|c| (c.r, c.g, c.b, c.a));
        let gradient = self.gradient.as_ref().map(|g| g.to_core());

        let (tl_config, tr_config, bl_config) = self.finder_configs();

        let module_config = ModuleConfig {
            md_shape: Some(self.module_shape.into()),
            md_color: self.module_color.map(|c| (c.r, c.g, c.b, c.a)),
            md_corner_radius: Some(self.module_corner_radius),
        };

        let qr_render = QrcoRender {
            resolution: Some((self.width, self.height)),
            qr_code: self.qr_code.inner().clone(),
            background_color: bg_color.as_ref(),
            gradient_color: gradient,
            border_width: BorderWidth::new(self.border),
            tl_fp_config: Some(&tl_config),
            tr_fp_config: Some(&tr_config),
            bl_fp_config: Some(&bl_config),
            md_config: Some(&module_config),
            center_image: self.center_image.as_deref(),
            center_image_size_percent: if self.center_image.is_some() {
                Some(self.center_image_size_percent)
            } else {
                None
            },
            center_image_border_width: if self.center_image.is_some()
                && self.center_image_border_width > 0.0
            {
                Some(self.center_image_border_width)
            } else {
                None
            },
        };

        qr_render.render_svg().into_string()
    }

    /// Render to PNG
    #[wasm_bindgen(js_name = renderPng)]
    pub async fn render_png(&self) -> Result<Vec<u8>, JsValue> {
        self.render_format(ImageFormat::Png).await
    }

    /// Render to JPEG
    #[wasm_bindgen(js_name = renderJpeg)]
    pub async fn render_jpeg(&self) -> Result<Vec<u8>, JsValue> {
        self.render_format(ImageFormat::Jpeg).await
    }

    /// Render to WebP
    #[wasm_bindgen(js_name = renderWebp)]
    pub async fn render_webp(&self) -> Result<Vec<u8>, JsValue> {
        self.render_format(ImageFormat::WebP).await
    }

    /// Render to specified format
    #[wasm_bindgen(js_name = render)]
    pub async fn render(&self, format: ImageFormat) -> Result<Vec<u8>, JsValue> {
        self.render_format(format).await
    }

    /// Render to raw RGBA pixels (width * height * 4 bytes).
    /// This performs GPU rendering only, without image format encoding.
    /// Use `encodePixels` to encode the result into a specific format.
    #[wasm_bindgen(js_name = renderToPixels)]
    pub async fn render_to_pixels(&self) -> Result<Vec<u8>, JsValue> {
        self.render_pixels().await
    }

    /// Encode raw RGBA pixels into a specific image format.
    /// This is a CPU-bound operation that can be called from a Web Worker.
    /// `pixels` must be width * height * 4 bytes (RGBA).
    #[wasm_bindgen(js_name = encodePixels)]
    pub fn encode_pixels(
        pixels: &[u8],
        width: u32,
        height: u32,
        format: ImageFormat,
    ) -> Result<Vec<u8>, JsValue> {
        let img: image::RgbaImage = image::ImageBuffer::from_raw(width, height, pixels.to_vec())
            .ok_or_else(|| JsValue::from_str("Failed to create image buffer"))?;

        let mut output_buffer = std::io::Cursor::new(Vec::new());
        let img_format = match format {
            ImageFormat::Png => image::ImageFormat::Png,
            ImageFormat::Jpeg => {
                let rgb_img = image::DynamicImage::ImageRgba8(img).to_rgb8();
                rgb_img
                    .write_to(&mut output_buffer, image::ImageFormat::Jpeg)
                    .map_err(|e| JsValue::from_str(&e.to_string()))?;
                return Ok(output_buffer.into_inner());
            }
            ImageFormat::WebP => image::ImageFormat::WebP,
            ImageFormat::Avif => image::ImageFormat::Avif,
            ImageFormat::Tiff => image::ImageFormat::Tiff,
        };

        img.write_to(&mut output_buffer, img_format)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        Ok(output_buffer.into_inner())
    }
}

impl QrRenderer {
    /// Build the three finder configs from the current settings, including any
    /// custom (SVG-derived) eyes. Shared by the SVG and pixel render paths.
    fn finder_configs(
        &self,
    ) -> (
        FinderPatternConfig,
        FinderPatternConfig,
        FinderPatternConfig,
    ) {
        let tl = FinderPatternConfig {
            shape: self.tl_finder_shape.to_core(),
            color: self.tl_finder_color.map(|c| (c.r, c.g, c.b, c.a)),
            inner_color: self.tl_finder_inner_color.map(|c| (c.r, c.g, c.b, c.a)),
            custom: self.tl_finder_custom.clone(),
        };
        let tr = FinderPatternConfig {
            shape: self.tr_finder_shape.to_core(),
            color: self.tr_finder_color.map(|c| (c.r, c.g, c.b, c.a)),
            inner_color: self.tr_finder_inner_color.map(|c| (c.r, c.g, c.b, c.a)),
            custom: self.tr_finder_custom.clone(),
        };
        let bl = FinderPatternConfig {
            shape: self.bl_finder_shape.to_core(),
            color: self.bl_finder_color.map(|c| (c.r, c.g, c.b, c.a)),
            inner_color: self.bl_finder_inner_color.map(|c| (c.r, c.g, c.b, c.a)),
            custom: self.bl_finder_custom.clone(),
        };
        (tl, tr, bl)
    }

    async fn render_pixels(&self) -> Result<Vec<u8>, JsValue> {
        use super::wasm_renderer::QrcoWasmRenderer;

        let bg_color = self.background.as_ref().map(|c| (c.r, c.g, c.b, c.a));
        let gradient = self.gradient.as_ref().map(|g| g.to_core());

        let (tl_config, tr_config, bl_config) = self.finder_configs();

        let module_config = ModuleConfig {
            md_shape: Some(self.module_shape.into()),
            md_color: self.module_color.map(|c| (c.r, c.g, c.b, c.a)),
            md_corner_radius: Some(self.module_corner_radius),
        };

        let qr_code = self.qr_code.inner();
        let border = self.border as f64;
        let effective_size = qr_code.size() as f64 + (2.0 * border);
        let scale = (self.width.min(self.height) as f64) / effective_size;

        let mut renderer = QrcoWasmRenderer::new_async(self.width, self.height, bg_color)
            .await
            .map_err(|e| JsValue::from_str(e.as_str()))?;

        let processed_gradient = gradient
            .as_ref()
            .map(|grd| gradient_color_to_brush(self.width, self.height, grd.clone()));

        let mut buffer = Vec::with_capacity((self.width * self.height * 4) as usize);

        let qr_render_args = QrcoRender {
            resolution: Some((self.width, self.height)),
            qr_code: qr_code.clone(),
            background_color: bg_color.as_ref(),
            gradient_color: gradient,
            border_width: BorderWidth::new(self.border),
            tl_fp_config: Some(&tl_config),
            tr_fp_config: Some(&tr_config),
            bl_fp_config: Some(&bl_config),
            md_config: Some(&module_config),
            center_image: self.center_image.as_deref(),
            center_image_size_percent: if self.center_image.is_some() {
                Some(self.center_image_size_percent)
            } else {
                None
            },
            center_image_border_width: if self.center_image.is_some()
                && self.center_image_border_width > 0.0
            {
                Some(self.center_image_border_width)
            } else {
                None
            },
        };

        renderer
            .render_async(
                |scene| {
                    paint_scene(
                        &qr_render_args,
                        scene,
                        scale,
                        processed_gradient,
                        self.width,
                        self.height,
                    )
                },
                &mut buffer,
            )
            .await;

        Ok(buffer)
    }

    async fn render_format(&self, format: ImageFormat) -> Result<Vec<u8>, JsValue> {
        let buffer = self.render_pixels().await?;
        Self::encode_pixels(&buffer, self.width, self.height, format)
    }
}
