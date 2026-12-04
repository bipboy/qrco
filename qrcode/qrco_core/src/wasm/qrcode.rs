//! QrCode WASM wrapper

use super::{CoreQrCode, Ecc, Mask, Version};
use wasm_bindgen::prelude::*;

/// QR Code
#[wasm_bindgen]
pub struct QrCode {
    pub(crate) inner: CoreQrCode,
}

#[wasm_bindgen]
impl QrCode {
    /// Get QR code size (number of modules per side)
    #[wasm_bindgen(js_name = size)]
    pub fn size(&self) -> i32 {
        self.inner.size()
    }

    /// Get QR code version
    #[wasm_bindgen(js_name = version)]
    pub fn version(&self) -> Version {
        Version(self.inner.version())
    }

    /// Get error correction level
    #[wasm_bindgen(js_name = errorCorrectionLevel)]
    pub fn error_correction_level(&self) -> Ecc {
        self.inner.error_correction_level().into()
    }

    /// Get mask pattern
    #[wasm_bindgen(js_name = mask)]
    pub fn mask(&self) -> Mask {
        Mask(self.inner.mask())
    }

    /// Get module state at position
    #[wasm_bindgen(js_name = getModule)]
    pub fn get_module(&self, x: i32, y: i32) -> bool {
        self.inner.get_module(x, y)
    }

    /// Export as 2D array (flat Uint8Array)
    #[wasm_bindgen(js_name = toArray)]
    pub fn to_array(&self) -> Vec<u8> {
        let size = self.inner.size() as usize;
        let mut result = Vec::with_capacity(size * size);

        for y in 0..size as i32 {
            for x in 0..size as i32 {
                result.push(if self.inner.get_module(x, y) { 1 } else { 0 });
            }
        }

        result
    }

    /// Export as SVG string
    #[wasm_bindgen(js_name = toSvg)]
    pub fn to_svg(&self, border: u32) -> String {
        let size = self.inner.size();
        let total_size = size + (border as i32 * 2);

        let mut svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}">"#,
            total_size, total_size
        );

        svg.push_str(&format!(
            r#"<rect width="{}" height="{}" fill="white"/>"#,
            total_size, total_size
        ));

        for y in 0..size {
            for x in 0..size {
                if self.inner.get_module(x, y) {
                    svg.push_str(&format!(
                        r#"<rect x="{}" y="{}" width="1" height="1" fill="black"/>"#,
                        x + border as i32,
                        y + border as i32
                    ));
                }
            }
        }

        svg.push_str("</svg>");
        svg
    }
}

impl QrCode {
    pub fn from_core(qr: CoreQrCode) -> Self {
        QrCode { inner: qr }
    }

    pub fn inner(&self) -> &CoreQrCode {
        &self.inner
    }
}

impl Clone for QrCode {
    fn clone(&self) -> Self {
        QrCode {
            inner: self.inner.clone(),
        }
    }
}
