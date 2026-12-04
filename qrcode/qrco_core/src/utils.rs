//! Encoder-local utilities.
//!
//! The core value types ([`Version`], [`Mask`], [`Ecc`]) live in
//! `crate::spec` and are re-exported here so the rest of the encoder keeps
//! referring to `crate::utils::{Version, Mask, Ecc}` unchanged. This crate
//! owns only the encoder-specific bits ([`DataTooLong`], [`get_bit`],
//! [`BitBuffer`]).

pub(crate) use crate::spec::{Ecc, Mask, Version};

/// Represents errors when the supplied data does not fit any QR Code version.
#[derive(Debug, Clone)]
pub enum DataTooLong {
    /// The segment is too long to be encoded.
    SegmentTooLong,
    /// The data exceeds the maximum capacity for encoding.
    DataOverCapacity(usize, usize),
}

impl std::fmt::Display for DataTooLong {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::SegmentTooLong => write!(f, "Segment too long"),
            Self::DataOverCapacity(datalen, maxcapacity) => write!(
                f,
                "Data length = {} bits, Max capacity = {} bits",
                datalen, maxcapacity
            ),
        }
    }
}

/// Returns `true` if the i'th bit of x is set to 1, otherwise `false`.
///
/// # Examples
///
/// ```
/// use crate::qrco::utils::get_bit;
///
/// assert_eq!(get_bit(5, 0), true);  // Binary: 101
/// assert_eq!(get_bit(5, 1), false); // Binary: 101
/// assert_eq!(get_bit(5, 2), true);  // Binary: 101
/// ```
pub(crate) fn get_bit(x: u32, i: i32) -> bool {
    (x >> i) & 1 != 0
}

/// An appendable sequence of bits (0s and 1s).
///
/// Mainly used by QrSegment.
pub(crate) struct BitBuffer(pub Vec<bool>);

impl BitBuffer {
    /// Creates a new empty `BitBuffer`.
    #[allow(dead_code)]
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }

    /// Appends the given number of low-order bits of the given value to this buffer.
    ///
    /// Requires len &#x2264; 8 and val &lt; 2<sup>len</sup>.
    pub(crate) fn append_bits(&mut self, val: u32, len: u8) {
        assert!(len <= 31 && val >> len == 0, "Value out of range");
        self.0
            .extend((0..i32::from(len)).rev().map(|i| get_bit(val, i))); // Append bit by bit
    }
}

#[test]
fn test_append_bits_original() {
    let mut buffer = BitBuffer::new();
    buffer.append_bits(0b101, 3);
    assert_eq!(buffer.0, vec![true, false, true]);
}

#[test]
fn test_display_error_data_to_long() {
    let error = DataTooLong::SegmentTooLong;
    assert_eq!(format!("{}", error), "Segment too long");

    let error = DataTooLong::DataOverCapacity(100, 80);
    assert_eq!(
        format!("{}", error),
        "Data length = 100 bits, Max capacity = 80 bits"
    );
}
