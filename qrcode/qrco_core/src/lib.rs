#![deny(unreachable_pub)]
#![deny(unsafe_code)]

pub use crate::core::qr_code::QrCode;
pub use crate::encoding::{encode_binary, encode_segments, encode_segments_advanced, encode_text};
pub use crate::helpers::{compute_divisor, compute_remainder};
pub use crate::segments::Segment;
pub use crate::spec::{Ecc, Mask, Version};
pub use crate::utils::DataTooLong;

mod constants;
mod core;
mod encoding;
mod helpers;
mod masking;
mod segments;
pub mod spec;
mod utils;

#[cfg(target_arch = "wasm32")]
pub mod wasm;
