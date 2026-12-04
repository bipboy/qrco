//! Helper functions for WASM

use super::{core_compute_divisor, core_compute_remainder};
use wasm_bindgen::prelude::*;

/// Compute divisor for Reed-Solomon error correction
#[wasm_bindgen(js_name = computeDivisor)]
pub fn compute_divisor(degree: usize) -> Result<Vec<u8>, JsValue> {
    core_compute_divisor(degree)
        .map(|arr| arr.to_vec())
        .map_err(|e| JsValue::from_str(e))
}

/// Compute remainder for Reed-Solomon error correction
#[wasm_bindgen(js_name = computeRemainder)]
pub fn compute_remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    core_compute_remainder(data, divisor)
}
