//! WASM binding for random design generation.

use wasm_bindgen::prelude::*;

/// Generate a curated random QR design from `seed`, returned as a JSON string.
///
/// The seed is supplied by the caller (the browser derives it from
/// `crypto.getRandomValues`) so designs are fully reproducible. The JSON shape
/// is documented by `qrco_render::design::RandomDesign` (camelCase keys); the
/// web client maps it onto its `QrSettings`.
#[wasm_bindgen(js_name = generateRandomDesign)]
pub fn generate_random_design(seed: u64) -> String {
    crate::design::generate_random_design_json(seed)
}
