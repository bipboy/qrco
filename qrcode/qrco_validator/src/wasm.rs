//! Browser bindings: validate GPU-rendered pixels for live scannability feedback.
//!
//! The editor renders the styled QR to RGBA pixels via WebGPU
//! (`QrRenderer.renderToPixels`), then hands them here to learn - without any
//! camera or external scanner - whether the artwork still decodes, how much
//! safety margin remains, and which design choices put scannability at risk.
//!
//! All functions take the expected payload as text and return plain JS objects
//! (camelCase) shaped like [`crate::ValidationReport`] / decoded text.

use serde::Serialize;
use wasm_bindgen::prelude::*;

use crate::{DesignMeta, validate, validate_rgba};

/// JS object → [`DesignMeta`]. `undefined`/`null` yields the default.
fn parse_design(design: JsValue) -> Result<DesignMeta, JsValue> {
    if design.is_undefined() || design.is_null() {
        Ok(DesignMeta::default())
    } else {
        serde_wasm_bindgen::from_value(design).map_err(|e| JsValue::from_str(&e.to_string()))
    }
}

/// Serialize a value to a JS object (maps as objects, `None` → `undefined`).
fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
    let serializer = serde_wasm_bindgen::Serializer::new().serialize_maps_as_objects(true);
    value
        .serialize(&serializer)
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Validate interleaved RGBA8 pixels (`width * height * 4` bytes) against the
/// expected payload text. `design` is an optional `{ logoFraction?, finderShapeRisk? }`.
/// Returns a [`crate::ValidationReport`] as a JS object.
#[wasm_bindgen(js_name = validatePixels)]
pub fn validate_pixels(
    pixels: &[u8],
    width: usize,
    height: usize,
    expected: &str,
    design: JsValue,
) -> Result<JsValue, JsValue> {
    let design = parse_design(design)?;
    let report = validate_rgba(pixels, width, height, expected.as_bytes(), &design);
    to_js(&report)
}

/// Validate an 8-bit grayscale buffer (`width * height` bytes) against the
/// expected payload text. Returns a [`crate::ValidationReport`] as a JS object.
#[wasm_bindgen(js_name = validateLuma)]
pub fn validate_luma(
    luma: &[u8],
    width: usize,
    height: usize,
    expected: &str,
    design: JsValue,
) -> Result<JsValue, JsValue> {
    let design = parse_design(design)?;
    let report = validate(luma, width, height, expected.as_bytes(), &design);
    to_js(&report)
}

/// Decode RGBA pixels and return the payload as UTF-8 text, or `undefined` if it
/// does not scan or is not valid UTF-8. A quick "does this read, and to what?"
/// probe independent of an expected value.
#[wasm_bindgen(js_name = decodePixels)]
pub fn decode_pixels(pixels: &[u8], width: usize, height: usize) -> Option<String> {
    let gray = qrco_reader::detect::luma_from_rgba(pixels, width, height).ok()?;
    let det = qrco_reader::detect::decode_image(&gray).ok()?;
    String::from_utf8(det.decoded.bytes).ok()
}
