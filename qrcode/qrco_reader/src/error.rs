//! Decoder error type.

/// Reasons a matrix could not be decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// The matrix side length does not correspond to any QR version (1–40).
    InvalidSize(usize),
    /// The bit buffer length does not match `size * size`.
    SizeMismatch { expected: usize, got: usize },
    /// Neither copy of the format information could be corrected.
    FormatInfoUnreadable,
    /// The version information (v7+) could not be corrected and disagrees with
    /// the size-derived version.
    VersionInfoUnreadable,
    /// A Reed-Solomon block had more errors than the code can correct.
    EccUnrecoverable { block: usize },
    /// The decoded bit stream is malformed (bad mode, truncated, etc.).
    MalformedData(&'static str),
    /// A character could not be mapped (e.g. alphanumeric value out of range).
    InvalidCharacter,
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DecodeError::InvalidSize(s) => write!(f, "invalid matrix size {s}"),
            DecodeError::SizeMismatch { expected, got } => {
                write!(f, "bit buffer length {got}, expected {expected}")
            }
            DecodeError::FormatInfoUnreadable => write!(f, "format information unreadable"),
            DecodeError::VersionInfoUnreadable => write!(f, "version information unreadable"),
            DecodeError::EccUnrecoverable { block } => {
                write!(f, "error correction failed in block {block}")
            }
            DecodeError::MalformedData(m) => write!(f, "malformed data: {m}"),
            DecodeError::InvalidCharacter => write!(f, "invalid character in data"),
        }
    }
}

impl std::error::Error for DecodeError {}
