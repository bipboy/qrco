#![deny(unreachable_pub)]
#![deny(unsafe_code)]
//! # qrco_reader
//!
//! Pure QR Code decoder: turns a known module matrix ([`BitMatrix`]) into the
//! data it encodes. This is the standards-compliant *decode core* - no computer
//! vision. A future detection layer will produce a `BitMatrix` from an image;
//! this crate decodes it.
//!
//! Pipeline ([`decode_matrix`]):
//! format information → version → unmask → de-interleave blocks →
//! Reed-Solomon correction → bit stream → segments.
//!
//! ```ignore
//! use qrco_reader::{decode_matrix, BitMatrix};
//! let decoded = decode_matrix(&matrix)?;
//! assert_eq!(decoded.bytes, b"https://example.com");
//! ```

mod bitmatrix;
mod bitstream;
mod error;
mod reader;
mod rs_decode;
mod segments;

#[cfg(feature = "detect")]
pub mod detect;

pub use bitmatrix::BitMatrix;
pub use error::DecodeError;
pub use reader::{Decoded, EccStats, decode_matrix, decode_matrix_with_erasures};
pub use segments::DecodedSegment;
