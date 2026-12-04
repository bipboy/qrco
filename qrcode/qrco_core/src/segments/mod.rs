use crate::utils::{BitBuffer, Version};

mod segment_mod;

use segment_mod::SegmentMode;

// The set of all legal characters in alphanumeric mode,
// where each character value maps to the index in the string.
static CHARSET: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Segment {
    pub mode: SegmentMode,
    pub numchars: usize,
    pub data: Vec<bool>,
}

impl Segment {
    /// Creates a segment for the given binary data encoded in byte mode.
    pub fn make_bytes(data: &[u8]) -> Self {
        let mut bb = BitBuffer(Vec::with_capacity(data.len() * 8));
        for &b in data {
            bb.append_bits(u32::from(b), 8);
        }
        Segment::new(SegmentMode::Byte, data.len(), bb.0)
    }

    /// Creates a segment for the given string of decimal digits encoded in numeric mode.
    pub fn make_numeric(text: &str) -> Self {
        let mut bb = BitBuffer(Vec::with_capacity(text.len() * 3 + (text.len() + 2) / 3));
        let mut accumdata: u32 = 0;
        let mut accumcount: u8 = 0;

        for b in text.bytes() {
            assert!(
                (b'0'..=b'9').contains(&b),
                "String contains non-numeric characters"
            );
            accumdata = accumdata * 10 + u32::from(b - b'0');
            accumcount += 1;

            match accumcount {
                3 => {
                    bb.append_bits(accumdata, 10);
                    accumdata = 0;
                    accumcount = 0;
                }
                _ => {}
            }
        }

        if accumcount > 0 {
            // 1 or 2 digits remaining: 2 digits → 7 bits, 1 digit → 4 bits.
            bb.append_bits(accumdata, accumcount * 3 + 1);
        }

        Segment::new(SegmentMode::Numeric, text.len(), bb.0)
    }

    /// Creates a segment for the given text string encoded in alphanumeric mode.
    pub fn make_alphanumeric(text: &str) -> Self {
        let mut bb = BitBuffer(Vec::with_capacity(text.len() * 5 + (text.len() + 1) / 2));
        let mut accumdata: u32 = 0;
        let mut accumcount: u32 = 0;

        for c in text.chars() {
            let i: usize = CHARSET
                .find(c)
                .expect("String contains unencodable characters in alphanumeric mode");
            accumdata = accumdata * 45 + u32::try_from(i).unwrap();
            accumcount += 1;

            match accumcount {
                2 => {
                    bb.append_bits(accumdata, 11);
                    accumdata = 0;
                    accumcount = 0;
                }
                _ => continue,
            }
        }

        if accumcount > 0 {
            bb.append_bits(accumdata, 6);
        }

        Segment::new(SegmentMode::Alphanumeric, text.len(), bb.0)
    }

    /// Returns a list of segments to represent the given Unicode text string.
    pub fn make_segments(text: &str) -> Vec<Self> {
        match text {
            "" => vec![],
            _ if Segment::is_numeric(text) => vec![Segment::make_numeric(text)],
            _ if Segment::is_alphanumeric(text) => vec![Segment::make_alphanumeric(text)],
            _ => vec![Segment::make_bytes(text.as_bytes())],
        }
    }

    /// Creates a segment for an Extended Channel Interpretation (ECI) designator.
    pub fn make_eci(assignval: u32) -> Self {
        let mut bb = BitBuffer(Vec::with_capacity(24));

        match assignval {
            x if x < (1 << 7) => {
                bb.append_bits(assignval, 8);
            }
            x if (1 << 7) <= x && x < (1 << 14) => {
                bb.append_bits(0b10, 2);
                bb.append_bits(assignval, 14);
            }
            x if (1 << 14) <= x && x < 1_000_000 => {
                bb.append_bits(0b110, 3);
                bb.append_bits(assignval, 21);
            }
            _ => {
                panic!("ECI assignment value out of range");
            }
        }

        Segment::new(SegmentMode::Eci, 0, bb.0)
    }

    /// Creates a new QR Code segment with the given attributes and data.
    pub fn new(mode: SegmentMode, numchars: usize, data: Vec<bool>) -> Self {
        Self {
            mode,
            numchars,
            data,
        }
    }

    /// Returns the mode indicator of this segment.
    pub fn mode(&self) -> SegmentMode {
        self.mode
    }

    /// Returns the character count field of this segment.
    pub fn num_chars(&self) -> usize {
        self.numchars
    }

    /// Returns the data bits of this segment.
    pub fn data(&self) -> &Vec<bool> {
        &self.data
    }

    // Calculates and returns the number of bits needed to encode the given
    // segments at the given version. The result is None if a segment has too many
    // characters to fit its length field, or the total bits exceeds usize::MAX.
    pub fn get_total_bits(segs: &[Self], version: Version) -> Option<usize> {
        let mut r: usize = 0; // r = result
        for seg in segs {
            let ccbits: u8 = seg.mode.num_char_count_bits(version);

            1usize
                .checked_shl(ccbits.into())
                .filter(|&limit| seg.numchars < limit)
                .and_then(|_| r.checked_add(4 + usize::from(ccbits)))
                .and_then(|new_r| {
                    r = new_r;
                    r.checked_add(seg.data.len())
                })
                .map(|new_r| r = new_r)?;
        }
        Some(r)
    }

    /// Tests whether the given string can be encoded as a segment in numeric mode.
    ///
    /// A string is encodable iff each character is in the range 0 to 9.
    pub fn is_numeric(text: &str) -> bool {
        text.chars().all(|c| ('0'..='9').contains(&c))
    }

    /// Tests whether the given string can be encoded as a segment in alphanumeric mode.
    ///
    /// A string is encodable iff each character is in the following set: 0 to 9, A to Z
    /// (uppercase only), space, dollar, percent, asterisk, plus, hyphen, period, slash, colon.
    pub fn is_alphanumeric(text: &str) -> bool {
        text.chars().all(|c| CHARSET.contains(c))
    }
}

#[test]
fn test_make_bytes() {
    let segment = Segment::make_bytes(b"HELLO");
    assert_eq!(segment.mode(), SegmentMode::Byte);
    assert_eq!(segment.num_chars(), 5);
}

#[test]
fn test_make_numeric() {
    let segment = Segment::make_numeric("12345");
    assert_eq!(segment.mode(), SegmentMode::Numeric);
    assert_eq!(segment.num_chars(), 5);
}

#[test]
#[should_panic]
fn test_make_numeric_invalid() {
    Segment::make_numeric("123A5");
}

#[test]
fn test_make_eci_valid_values() {
    let result = Segment::make_eci(64);
    assert_eq!(
        result.data,
        vec![false, true, false, false, false, false, false, false]
    );

    let result = Segment::make_eci(1 << 7);
    assert_eq!(
        result.data,
        vec![
            true, false, false, false, false, false, false, false, true, false, false, false,
            false, false, false, false
        ]
    );

    let result = Segment::make_eci(1 << 14);
    assert_eq!(
        result.data,
        vec![
            true, true, false, false, false, false, false, false, false, true, false, false, false,
            false, false, false, false, false, false, false, false, false, false, false
        ]
    );
}

#[test]
#[should_panic(expected = "ECI assignment value out of range")]
fn test_make_eci_invalid_value() {
    Segment::make_eci(1_000_001);
}

#[test]
fn test_make_segments_empty() {
    let result = Segment::make_segments("");
    assert!(result.is_empty());
}

#[test]
fn test_make_segments_numeric() {
    let result = Segment::make_segments("123456789");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].mode, SegmentMode::Numeric);
}

#[test]
fn test_make_segments_alphanumeric() {
    let result = Segment::make_segments("ABC123");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].mode, SegmentMode::Alphanumeric);
}

#[test]
fn test_make_segments_bytes() {
    let result = Segment::make_segments("こんにちは");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].mode, SegmentMode::Byte);
}

#[test]
fn test_make_alphanumeric() {
    let input = "HELLO";
    let segment = Segment::make_alphanumeric(input);
    assert_eq!(segment.mode, SegmentMode::Alphanumeric);
    assert_eq!(segment.numchars, input.len());

    // ToDo: Add for bit later
    let invalid_input = "Hello!";
    let result = std::panic::catch_unwind(|| Segment::make_alphanumeric(invalid_input));
    assert!(result.is_err());
}

#[test]
fn test_make_numeric_empty() {
    let segment = Segment::make_numeric("");
    assert_eq!(segment.mode, SegmentMode::Numeric);
    assert_eq!(segment.data.len(), 0);
}

#[test]
fn test_make_numeric_single_digit() {
    let segment = Segment::make_numeric("7");
    assert_eq!(segment.mode, SegmentMode::Numeric);
    assert_eq!(segment.data.len(), 4); // 1 trailing digit → 1*3+1 = 4 bits
}

#[test]
fn test_make_numeric_multi_digit() {
    let segment = Segment::make_numeric("123456");
    assert_eq!(segment.mode, SegmentMode::Numeric);
    assert_eq!(segment.data.len(), 20);
}

#[test]
#[should_panic(expected = "String contains non-numeric characters")]
fn test_make_numeric_invalid_chars() {
    Segment::make_numeric("123A45");
}
