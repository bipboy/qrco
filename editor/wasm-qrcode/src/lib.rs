//! # QRCO WASM
//!
//! WebAssembly bindings for QRCO - Full-featured QR code generator and renderer.
//!
//! This crate provides WebAssembly bindings for the QRCO library, enabling
//! QR code generation and GPU-accelerated rendering in web browsers.
//!
//! ## Features
//!
//! - Complete QR code generation (all versions, error correction levels)
//! - GPU-accelerated rendering via WebGPU
//! - Customizable styles (gradients, shapes, colors)
//! - Multiple output formats (PNG, JPEG, WebP, AVIF, TIFF)
//! - TypeScript type definitions (auto-generated)
//!
//! ## Usage
//!
//! ```javascript
//! import init, { encodeText, Ecc } from 'qrco-wasm';
//!
//! await init();
//! const qr = encodeText("Hello, World!", Ecc.Medium);
//! console.log(`QR size: ${qr.size()}x${qr.size()}`);
//! ```

use wasm_bindgen::prelude::*;

// Re-export all WASM bindings from qrco (unified API)
#[cfg(target_arch = "wasm32")]
pub use qrco::wasm::*;

/// Initialize WASM module with panic hook for better error messages
#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// Get library version
#[wasm_bindgen(js_name = getVersion)]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
