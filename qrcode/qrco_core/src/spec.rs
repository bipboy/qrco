#![deny(unreachable_pub)]
#![deny(unsafe_code)]
//! QR Code Model 2 standard (ISO/IEC 18004) building blocks used by the
//! encoder (`qrco_core`), reader (`qrco_reader`), and validator:
//!
//! - core value types: [`Version`], [`Ecc`], [`Mask`];
//! - the GF(256) field with log/antilog tables ([`gf256`]);
//! - error-correction block layout tables ([`blocks`]);
//! - alignment pattern positions ([`alignment`]);
//! - format/version information BCH coding ([`format_info`]);
//! - the function-module map of a symbol ([`layout`]).
//!
//! Keeping these together means the encoder, decoder, and validator use the
//! same standard tables and cannot silently drift apart.

pub mod alignment;
pub mod blocks;
pub mod format_info;
pub mod gf256;
pub mod layout;
mod types;

pub use types::{Ecc, Mask, Version};
