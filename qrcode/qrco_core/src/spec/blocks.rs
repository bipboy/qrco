//! Error-correction block layout per (version, ECC level).
//!
//! These are the canonical ISO/IEC 18004 tables. The decoder uses them to
//! de-interleave the codeword stream back into Reed-Solomon blocks; the encoder
//! uses the same values to build it.

use crate::spec::types::{Ecc, Version};

/// Number of EC codewords per block, indexed `[ecc.ordinal()][version]`
/// (version index 0 is unused padding).
static ECC_CODEWORDS_PER_BLOCK: [[i8; 41]; 4] = [
    [
        -1, 7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28,
        30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        -1, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28,
        28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    ],
    [
        -1, 13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30,
        30, 30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        -1, 17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24,
        30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
];

/// Number of error-correction blocks, indexed `[ecc.ordinal()][version]`.
static NUM_ERROR_CORRECTION_BLOCKS: [[i8; 41]; 4] = [
    [
        -1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12,
        13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25,
    ],
    [
        -1, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21,
        23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49,
    ],
    [
        -1, 1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27,
        29, 34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68,
    ],
    [
        -1, 1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32,
        35, 37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81,
    ],
];

/// Number of EC codewords in each block for this version + level.
pub fn ec_codewords_per_block(ver: Version, ecc: Ecc) -> usize {
    ECC_CODEWORDS_PER_BLOCK[ecc.ordinal()][ver.value() as usize] as usize
}

/// Number of Reed-Solomon blocks for this version + level.
pub fn num_blocks(ver: Version, ecc: Ecc) -> usize {
    NUM_ERROR_CORRECTION_BLOCKS[ecc.ordinal()][ver.value() as usize] as usize
}

/// Total data-region modules (function modules already excluded), including
/// remainder bits. May not be a multiple of 8.
pub fn num_raw_data_modules(ver: Version) -> usize {
    let v = ver.value() as usize;
    let base = (16 * v + 128) * v + 64;
    match v {
        1 => base,
        2..=6 => base - ((25 * (v / 7 + 2) - 10) * (v / 7 + 2) - 55),
        _ => base - ((25 * (v / 7 + 2) - 10) * (v / 7 + 2) - 55) - 36,
    }
}

/// Total codewords (data + EC) for this version: `num_raw_data_modules / 8`.
pub fn total_codewords(ver: Version) -> usize {
    num_raw_data_modules(ver) / 8
}

/// Number of 8-bit data (non-EC) codewords for this version + level.
pub fn num_data_codewords(ver: Version, ecc: Ecc) -> usize {
    total_codewords(ver) - ec_codewords_per_block(ver, ecc) * num_blocks(ver, ecc)
}

/// Resolved per-block geometry used to (de)interleave the codeword stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockLayout {
    /// Total number of blocks.
    pub num_blocks: usize,
    /// EC codewords per block (same for every block).
    pub ec_per_block: usize,
    /// Number of short blocks (they carry one fewer data codeword).
    pub num_short_blocks: usize,
    /// Data codewords in a short block.
    pub short_data_len: usize,
    /// Data codewords in a long block (`short_data_len + 1`).
    pub long_data_len: usize,
}

impl BlockLayout {
    /// Total data codewords across all blocks.
    pub fn total_data(&self) -> usize {
        self.num_short_blocks * self.short_data_len
            + (self.num_blocks - self.num_short_blocks) * self.long_data_len
    }

    /// Data codewords in block `index`.
    pub fn data_len(&self, index: usize) -> usize {
        if index < self.num_short_blocks {
            self.short_data_len
        } else {
            self.long_data_len
        }
    }
}

/// Compute the block layout for a version + level. Mirrors the encoder's
/// `add_ecc_and_interleave` parameters exactly.
pub fn block_layout(ver: Version, ecc: Ecc) -> BlockLayout {
    let num_blocks = num_blocks(ver, ecc);
    let ec_per_block = ec_codewords_per_block(ver, ecc);
    let raw_codewords = total_codewords(ver);
    let num_short_blocks = num_blocks - raw_codewords % num_blocks;
    let short_block_len = raw_codewords / num_blocks; // includes EC
    let short_data_len = short_block_len - ec_per_block;
    BlockLayout {
        num_blocks,
        ec_per_block,
        num_short_blocks,
        short_data_len,
        long_data_len: short_data_len + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_codewords_known_values() {
        // ISO/IEC 18004 reference values.
        assert_eq!(num_data_codewords(Version::new(1), Ecc::Low), 19);
        assert_eq!(num_data_codewords(Version::new(1), Ecc::High), 9);
        assert_eq!(num_data_codewords(Version::new(40), Ecc::Low), 2956);
        assert_eq!(num_data_codewords(Version::new(5), Ecc::Quartile), 62);
    }

    #[test]
    fn layout_total_matches_data_codewords() {
        for v in 1u8..=40 {
            for ecc in Ecc::variants() {
                let ver = Version::new(v);
                let layout = block_layout(ver, ecc);
                assert_eq!(
                    layout.total_data(),
                    num_data_codewords(ver, ecc),
                    "v{v} {ecc:?}"
                );
                // EC + data across all blocks fills the raw codeword budget.
                let total = layout.total_data() + layout.num_blocks * layout.ec_per_block;
                assert_eq!(total, total_codewords(ver), "v{v} {ecc:?} total");
            }
        }
    }
}
