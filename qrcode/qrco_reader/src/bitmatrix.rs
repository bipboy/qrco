//! The input grid for decoding: a square matrix of dark/light modules.

use crate::error::DecodeError;

/// A square grid of modules (`true` = dark). Row-major, origin top-left.
///
/// This is the boundary between the (future) detection layer and the decoder:
/// detection produces a `BitMatrix`, the decoder consumes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BitMatrix {
    size: usize,
    bits: Vec<bool>,
}

impl BitMatrix {
    /// Build from a row-major `bits` vector. Errors if `bits.len() != size*size`.
    pub fn from_bools(size: usize, bits: Vec<bool>) -> Result<Self, DecodeError> {
        if bits.len() != size * size {
            return Err(DecodeError::SizeMismatch {
                expected: size * size,
                got: bits.len(),
            });
        }
        Ok(BitMatrix { size, bits })
    }

    /// Build from a closure `f(x, y) -> bool` (column, row).
    pub fn from_fn(size: usize, mut f: impl FnMut(usize, usize) -> bool) -> Self {
        let mut bits = Vec::with_capacity(size * size);
        for y in 0..size {
            for x in 0..size {
                bits.push(f(x, y));
            }
        }
        BitMatrix { size, bits }
    }

    /// Side length in modules.
    #[inline]
    pub fn size(&self) -> usize {
        self.size
    }

    /// Module at `(x, y)` (column, row). Out-of-bounds reads return `false`.
    #[inline]
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x < self.size && y < self.size {
            self.bits[y * self.size + x]
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_wrong_length() {
        assert!(matches!(
            BitMatrix::from_bools(3, vec![false; 8]),
            Err(DecodeError::SizeMismatch { .. })
        ));
    }

    #[test]
    fn from_fn_indexes_correctly() {
        let m = BitMatrix::from_fn(3, |x, y| x == 1 && y == 2);
        assert!(m.get(1, 2));
        assert!(!m.get(2, 1));
        assert!(!m.get(99, 99));
    }
}
