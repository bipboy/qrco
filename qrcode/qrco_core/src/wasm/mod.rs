//! WASM bindings module
//!
//! This module provides WebAssembly bindings with proper type exports.
//! All native API is available through WASM-compatible wrappers.

// Re-export core types for internal use
pub use crate::{
    DataTooLong as CoreDataTooLong, Ecc as CoreEcc, Mask as CoreMask, QrCode as CoreQrCode,
    Segment as CoreSegment, Version as CoreVersion, compute_divisor as core_compute_divisor,
    compute_remainder as core_compute_remainder, encode_binary as core_encode_binary,
    encode_segments as core_encode_segments,
    encode_segments_advanced as core_encode_segments_advanced, encode_text as core_encode_text,
};

mod functions;
mod helpers;
mod qrcode;
mod segment;
mod types;

// Export all WASM types and functions
pub use functions::*;
pub use helpers::*;
pub use qrcode::*;
pub use segment::*;
pub use types::*;
