//! Core value types shared by the encoder and reader.
//!
//! These mirror the equivalents in `qrco_core` (which will migrate to consume
//! these in a follow-up). They are intentionally minimal and dependency-free.

/// QR Code Model 2 version (1–40). Side length is `4 * version + 17` modules.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Version(u8);

impl Version {
    /// Minimum version (1).
    pub const MIN: Version = Version(1);
    /// Maximum version (40).
    pub const MAX: Version = Version(40);

    /// Creates a version, clamping into the range `[1, 40]`.
    pub const fn new(ver: u8) -> Self {
        let v = if ver < 1 {
            1
        } else if ver > 40 {
            40
        } else {
            ver
        };
        Version(v)
    }

    /// Creates a version, returning `None` if out of range `[1, 40]`.
    pub const fn try_new(ver: u8) -> Option<Self> {
        if ver >= 1 && ver <= 40 {
            Some(Version(ver))
        } else {
            None
        }
    }

    /// The version number, in `[1, 40]`.
    pub const fn value(self) -> u8 {
        self.0
    }

    /// The module side length, `4 * version + 17`.
    pub const fn size(self) -> usize {
        (self.0 as usize) * 4 + 17
    }
}

/// Data mask pattern reference (0–7).
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Mask(u8);

impl Mask {
    /// Minimum mask (0).
    pub const MIN: Mask = Mask(0);
    /// Maximum mask (7).
    pub const MAX: Mask = Mask(7);

    /// Creates a mask, clamping into the range `[0, 7]`.
    pub const fn new(mask: u8) -> Self {
        Mask(if mask > 7 { 7 } else { mask })
    }

    /// The mask value, in `[0, 7]`.
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Returns whether the mask inverts module `(x, y)` (column, row).
    ///
    /// Matches the encoder's `apply_mask` conditions exactly.
    pub const fn inverts(self, x: usize, y: usize) -> bool {
        match self.0 {
            0 => (x + y) % 2 == 0,
            1 => y % 2 == 0,
            2 => x % 3 == 0,
            3 => (x + y) % 3 == 0,
            4 => (x / 3 + y / 2) % 2 == 0,
            5 => (x * y) % 2 + (x * y) % 3 == 0,
            6 => ((x * y) % 2 + (x * y) % 3) % 2 == 0,
            _ => ((x + y) % 2 + (x * y) % 3) % 2 == 0,
        }
    }
}

/// Error correction level.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Ecc {
    /// ~7% recoverable.
    #[default]
    Low,
    /// ~15% recoverable.
    Medium,
    /// ~25% recoverable.
    Quartile,
    /// ~30% recoverable.
    High,
}

impl Ecc {
    /// Ordinal `[0, 3]` (Low=0 … High=3) - the table index used by the spec.
    pub const fn ordinal(self) -> usize {
        match self {
            Ecc::Low => 0,
            Ecc::Medium => 1,
            Ecc::Quartile => 2,
            Ecc::High => 3,
        }
    }

    /// The 2-bit value stored in the format information field.
    ///
    /// Note this is *not* the ordinal: the standard assigns M=00, L=01, H=10,
    /// Q=11.
    pub const fn format_bits(self) -> u8 {
        match self {
            Ecc::Low => 1,
            Ecc::Medium => 0,
            Ecc::Quartile => 3,
            Ecc::High => 2,
        }
    }

    /// Inverse of [`Ecc::format_bits`]: maps the 2-bit format value back to a level.
    pub const fn from_format_bits(bits: u8) -> Ecc {
        match bits & 0b11 {
            1 => Ecc::Low,
            0 => Ecc::Medium,
            3 => Ecc::Quartile,
            _ => Ecc::High,
        }
    }

    /// All four levels in ordinal order.
    pub const fn variants() -> [Ecc; 4] {
        [Ecc::Low, Ecc::Medium, Ecc::Quartile, Ecc::High]
    }
}

impl core::fmt::Display for Ecc {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let s = match self {
            Ecc::Low => "Low",
            Ecc::Medium => "Medium",
            Ecc::Quartile => "Quartile",
            Ecc::High => "High",
        };
        f.write_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_clamp_and_size() {
        assert_eq!(Version::new(0).value(), 1);
        assert_eq!(Version::new(99).value(), 40);
        assert_eq!(Version::new(1).size(), 21);
        assert_eq!(Version::new(40).size(), 177);
        assert_eq!(Version::try_new(0), None);
        assert_eq!(Version::try_new(41), None);
        assert_eq!(Version::try_new(7).map(|v| v.value()), Some(7));
    }

    #[test]
    fn ecc_format_bits_round_trip() {
        for ecc in Ecc::variants() {
            assert_eq!(Ecc::from_format_bits(ecc.format_bits()), ecc);
        }
    }

    #[test]
    fn mask_inverts_matches_known() {
        // Mask 0: checkerboard.
        assert!(Mask::new(0).inverts(0, 0));
        assert!(!Mask::new(0).inverts(1, 0));
    }
}
