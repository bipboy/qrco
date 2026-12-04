use crate::utils::Version;

/// Represents the mode of a QR segment. This determines how the segment's data bits are interpreted.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SegmentMode {
    Numeric,
    Alphanumeric,
    Byte,
    Kanji,
    Eci,
}

impl SegmentMode {
    /// Returns an unsigned 4-bit integer value (range 0 to 15)
    /// representing the mode indicator bits for this mode object.
    ///
    /// # Returns
    ///
    /// An `u32` representing the mode indicator bits.
    pub fn mode_bits(self) -> u32 {
        use SegmentMode::*;
        match self {
            Numeric => 0x1,
            Alphanumeric => 0x2,
            Byte => 0x4,
            Kanji => 0x8,
            Eci => 0x7,
        }
    }

    /// Returns the bit width of the character count field for a segment in this mode
    /// in a QR Code at the given version number. The result is in the range [0, 16].
    ///
    /// # Arguments
    ///
    /// * `ver` - The version of the QR code.
    ///
    /// # Returns
    ///
    /// * An `u8` representing the number of character count bits.
    pub fn num_char_count_bits(self, ver: Version) -> u8 {
        use SegmentMode::*;
        match self {
            Numeric => match ver.value() {
                1..=9 => 10,
                10..=26 => 12,
                _ => 14,
            },
            Alphanumeric => match ver.value() {
                1..=9 => 9,
                10..=26 => 11,
                _ => 13,
            },
            Byte => match ver.value() {
                1..=9 => 8,
                _ => 16,
            },
            Kanji => match ver.value() {
                1..=9 => 8,
                10..=26 => 10,
                _ => 12,
            },
            Eci => 0,
        }
    }
}

#[test]
fn test_mode_bits() {
    assert_eq!(SegmentMode::Numeric.mode_bits(), 0x1);
    assert_eq!(SegmentMode::Alphanumeric.mode_bits(), 0x2);
    assert_eq!(SegmentMode::Byte.mode_bits(), 0x4);
    assert_eq!(SegmentMode::Kanji.mode_bits(), 0x8);
    assert_eq!(SegmentMode::Eci.mode_bits(), 0x7);
}

#[test]
fn test_num_char_count_bits() {
    let ver_small = Version::new(5);
    let ver_medium = Version::new(15);
    let ver_large = Version::new(35);

    assert_eq!(SegmentMode::Numeric.num_char_count_bits(ver_small), 10);
    assert_eq!(SegmentMode::Numeric.num_char_count_bits(ver_medium), 12);
    assert_eq!(SegmentMode::Numeric.num_char_count_bits(ver_large), 14);

    assert_eq!(SegmentMode::Alphanumeric.num_char_count_bits(ver_small), 9);
    assert_eq!(
        SegmentMode::Alphanumeric.num_char_count_bits(ver_medium),
        11
    );
    assert_eq!(SegmentMode::Alphanumeric.num_char_count_bits(ver_large), 13);

    assert_eq!(SegmentMode::Byte.num_char_count_bits(ver_small), 8);
    assert_eq!(SegmentMode::Byte.num_char_count_bits(ver_medium), 16);
    assert_eq!(SegmentMode::Byte.num_char_count_bits(ver_large), 16);

    assert_eq!(SegmentMode::Kanji.num_char_count_bits(ver_small), 8);
    assert_eq!(SegmentMode::Kanji.num_char_count_bits(ver_medium), 10);
    assert_eq!(SegmentMode::Kanji.num_char_count_bits(ver_large), 12);

    assert_eq!(SegmentMode::Eci.num_char_count_bits(ver_small), 0);
    assert_eq!(SegmentMode::Eci.num_char_count_bits(ver_medium), 0);
    assert_eq!(SegmentMode::Eci.num_char_count_bits(ver_large), 0);
}
