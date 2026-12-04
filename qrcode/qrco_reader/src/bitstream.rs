//! MSB-first bit reader over the decoded data codewords.

/// Reads bits big-endian from a byte slice (bit 0 = MSB of byte 0).
pub(crate) struct BitReader<'a> {
    data: &'a [u8],
    pos: usize, // bit position
}

impl<'a> BitReader<'a> {
    pub(crate) fn new(data: &'a [u8]) -> Self {
        BitReader { data, pos: 0 }
    }

    /// Total number of bits available.
    pub(crate) fn len(&self) -> usize {
        self.data.len() * 8
    }

    /// Bits remaining.
    pub(crate) fn remaining(&self) -> usize {
        self.len().saturating_sub(self.pos)
    }

    /// Read `n` bits (`n <= 32`) as an unsigned integer, or `None` if fewer than
    /// `n` bits remain.
    pub(crate) fn read(&mut self, n: usize) -> Option<u32> {
        debug_assert!(n <= 32);
        if self.remaining() < n {
            return None;
        }
        let mut value = 0u32;
        for _ in 0..n {
            let byte = self.data[self.pos >> 3];
            let bit = (byte >> (7 - (self.pos & 7))) & 1;
            value = (value << 1) | u32::from(bit);
            self.pos += 1;
        }
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_msb_first() {
        let mut r = BitReader::new(&[0b1011_0000, 0b1100_0000]);
        assert_eq!(r.read(4), Some(0b1011));
        assert_eq!(r.read(4), Some(0b0000));
        assert_eq!(r.read(2), Some(0b11));
        assert_eq!(r.remaining(), 6);
    }

    #[test]
    fn returns_none_when_exhausted() {
        let mut r = BitReader::new(&[0xFF]);
        assert_eq!(r.read(8), Some(0xFF));
        assert_eq!(r.read(1), None);
    }
}
