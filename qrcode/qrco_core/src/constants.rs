//! Encoder-only constants.
//!
//! The error-correction block tables now live in `crate::spec::blocks` (shared
//! with the reader). Only the masking penalty weights - which are encoder
//! concerns, not part of the symbol layout - remain here.

pub(crate) const PENALTY_N1: i32 = 3;
pub(crate) const PENALTY_N2: i32 = 3;
pub(crate) const PENALTY_N3: i32 = 40;
pub(crate) const PENALTY_N4: i32 = 10;
