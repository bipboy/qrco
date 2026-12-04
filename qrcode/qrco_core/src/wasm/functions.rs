//! Encoding functions for WASM

use super::{
    CoreSegment, core_encode_binary, core_encode_segments, core_encode_segments_advanced,
    core_encode_text,
};
use super::{Ecc, Mask, QrCode, Segment, Version};
use wasm_bindgen::prelude::*;

/// Encode text with specified error correction level
#[wasm_bindgen(js_name = encodeText)]
pub fn encode_text(text: &str, ecc: Ecc) -> Result<QrCode, JsValue> {
    core_encode_text(text, ecc.into())
        .map(QrCode::from_core)
        .map_err(|e| JsValue::from_str(&format!("Failed to encode: {:?}", e)))
}

/// Encode binary data
#[wasm_bindgen(js_name = encodeBinary)]
pub fn encode_binary(data: &[u8], ecc: Ecc) -> Result<QrCode, JsValue> {
    core_encode_binary(data, ecc.into())
        .map(QrCode::from_core)
        .map_err(|e| JsValue::from_str(&format!("Failed to encode: {:?}", e)))
}

/// Encode segments with specified error correction level
#[wasm_bindgen(js_name = encodeSegments)]
pub fn encode_segments(segments: Vec<Segment>, ecc: Ecc) -> Result<QrCode, JsValue> {
    let core_segments: Vec<CoreSegment> = segments.into_iter().map(|s| s.into_inner()).collect();

    core_encode_segments(&core_segments, ecc.into())
        .map(QrCode::from_core)
        .map_err(|e| JsValue::from_str(&format!("Failed to encode: {:?}", e)))
}

/// Encode with advanced settings (full control)
#[wasm_bindgen(js_name = encodeSegmentsAdvanced)]
pub fn encode_segments_advanced(
    segments: Vec<Segment>,
    ecc: Ecc,
    min_version: Option<Version>,
    max_version: Option<Version>,
    mask: Option<Mask>,
    boost_ecc: bool,
) -> Result<QrCode, JsValue> {
    let core_segments: Vec<CoreSegment> = segments.into_iter().map(|s| s.into_inner()).collect();

    let min_ver = min_version.map(|v| v.into()).unwrap_or(crate::Version::MIN);
    let max_ver = max_version.map(|v| v.into()).unwrap_or(crate::Version::MAX);
    let mask_opt = mask.map(|m| m.into());

    core_encode_segments_advanced(
        &core_segments,
        ecc.into(),
        min_ver,
        max_ver,
        mask_opt,
        boost_ecc,
    )
    .map(QrCode::from_core)
    .map_err(|e| JsValue::from_str(&format!("Failed to encode: {:?}", e)))
}

/// Convenience function: encode text with advanced settings
#[wasm_bindgen(js_name = encodeAdvanced)]
pub fn encode_advanced(
    text: &str,
    ecc: Ecc,
    min_version: Option<Version>,
    max_version: Option<Version>,
    mask: Option<Mask>,
    boost_ecc: bool,
) -> Result<QrCode, JsValue> {
    let segments = Segment::make_segments(text);
    encode_segments_advanced(segments, ecc, min_version, max_version, mask, boost_ecc)
}
