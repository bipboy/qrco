//! Format and version information BCH coding.
//!
//! Format info (15 bits): 5 data bits (2 ECC level + 3 mask) protected by a
//! BCH(15,5) code and XOR-masked with `0x5412`. Version info (18 bits, only on
//! versions 7+): 6 data bits protected by BCH(18,6).
//!
//! Decoding is by nearest valid codeword (minimum Hamming distance), which
//! corrects up to 3 bit errors for format info - the spec guarantee.

use crate::spec::types::{Ecc, Mask, Version};

const FORMAT_GENERATOR: u32 = 0x537;
const FORMAT_MASK: u32 = 0x5412;
const VERSION_GENERATOR: u32 = 0x1F25;

/// Encode `(ecc, mask)` into the 15-bit format information value.
pub fn encode_format(ecc: Ecc, mask: Mask) -> u16 {
    let data = u32::from(ecc.format_bits() << 3 | mask.value());
    let mut rem = data;
    for _ in 0..10 {
        rem = (rem << 1) ^ ((rem >> 9) * FORMAT_GENERATOR);
    }
    ((data << 10 | rem) ^ FORMAT_MASK) as u16
}

/// Decode a 15-bit format value to `(ecc, mask)`, correcting up to 3 bit errors.
/// Returns `None` if no candidate is within distance 3.
pub fn decode_format(raw: u16) -> Option<(Ecc, Mask)> {
    let mut best: Option<(Ecc, Mask)> = None;
    let mut best_dist = u32::MAX;

    for ecc in Ecc::variants() {
        for m in 0u8..8 {
            let mask = Mask::new(m);
            let candidate = encode_format(ecc, mask);
            let dist = (candidate ^ raw).count_ones();
            if dist < best_dist {
                best_dist = dist;
                best = Some((ecc, mask));
            }
        }
    }

    if best_dist <= 3 { best } else { None }
}

/// Encode a version (7–40) into the 18-bit version information value.
/// Returns `None` for versions below 7 (which carry no version info).
pub fn encode_version(ver: Version) -> Option<u32> {
    if ver.value() < 7 {
        return None;
    }
    let data = u32::from(ver.value());
    let mut rem = data;
    for _ in 0..12 {
        rem = (rem << 1) ^ ((rem >> 11) * VERSION_GENERATOR);
    }
    Some(data << 12 | rem)
}

/// Decode an 18-bit version value to a [`Version`], correcting up to 3 bit
/// errors. Returns `None` if no version 7–40 is within distance 3.
pub fn decode_version(raw: u32) -> Option<Version> {
    let mut best: Option<Version> = None;
    let mut best_dist = u32::MAX;

    for v in 7u8..=40 {
        let ver = Version::new(v);
        let candidate = encode_version(ver)?;
        let dist = (candidate ^ raw).count_ones();
        if dist < best_dist {
            best_dist = dist;
            best = Some(ver);
        }
    }

    if best_dist <= 3 { best } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_round_trip_clean() {
        for ecc in Ecc::variants() {
            for m in 0u8..8 {
                let mask = Mask::new(m);
                let raw = encode_format(ecc, mask);
                assert_eq!(decode_format(raw), Some((ecc, mask)));
            }
        }
    }

    #[test]
    fn format_corrects_up_to_3_bit_errors() {
        let raw = encode_format(Ecc::Quartile, Mask::new(5));
        for bit in 0..15 {
            let corrupted = raw ^ (1 << bit);
            assert_eq!(
                decode_format(corrupted),
                Some((Ecc::Quartile, Mask::new(5)))
            );
        }
        // Three flipped bits still correctable (min distance of the code is 7).
        let corrupted = raw ^ 0b0000_0000_0001_011;
        assert_eq!(
            decode_format(corrupted),
            Some((Ecc::Quartile, Mask::new(5)))
        );
    }

    #[test]
    fn version_round_trip_clean() {
        for v in 7u8..=40 {
            let ver = Version::new(v);
            let raw = encode_version(ver).unwrap();
            assert_eq!(decode_version(raw), Some(ver));
        }
    }

    #[test]
    fn version_below_7_has_no_info() {
        assert_eq!(encode_version(Version::new(6)), None);
    }
}
