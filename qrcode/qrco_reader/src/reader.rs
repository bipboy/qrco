//! Decode orchestration: `BitMatrix` → structured data.

use qrco_core::spec::blocks::{BlockLayout, block_layout, total_codewords};
use qrco_core::spec::format_info::decode_format;
use qrco_core::spec::layout::{FunctionMap, function_map};
use qrco_core::{Ecc, Mask, Version};

use crate::bitmatrix::BitMatrix;
use crate::error::DecodeError;
use crate::rs_decode::rs_correct;
use crate::segments::{DecodedSegment, decode_bitstream};

/// Error-correction statistics from a decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EccStats {
    /// Total symbols corrected across all blocks.
    pub errors_corrected: usize,
    /// Number of Reed-Solomon blocks.
    pub blocks: usize,
}

/// A successfully decoded QR symbol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    /// Symbol version (1–40).
    pub version: Version,
    /// Error correction level read from the format information.
    pub ecc: Ecc,
    /// Data mask read from the format information.
    pub mask: Mask,
    /// Decoded segments, in order.
    pub segments: Vec<DecodedSegment>,
    /// Concatenated byte payload (see [`crate::segments`] for the rules).
    pub bytes: Vec<u8>,
    /// Error-correction statistics.
    pub ecc_stats: EccStats,
}

/// Decode a complete QR matrix into structured data.
pub fn decode_matrix(matrix: &BitMatrix) -> Result<Decoded, DecodeError> {
    decode_with_erasures(matrix, None)
}

/// Decode like [`decode_matrix`], but with detector confidence: `unreliable`
/// flags modules sampled with low confidence (row-major, length `size*size`).
/// Codewords touching an unreliable module become Reed-Solomon erasure hints.
/// See [`crate::detect`] for how the confidence map is produced; passing hints
/// never weakens correction relative to [`decode_matrix`].
pub fn decode_matrix_with_erasures(
    matrix: &BitMatrix,
    unreliable: &[bool],
) -> Result<Decoded, DecodeError> {
    decode_with_erasures(matrix, Some(unreliable))
}

fn decode_with_erasures(
    matrix: &BitMatrix,
    unreliable: Option<&[bool]>,
) -> Result<Decoded, DecodeError> {
    let size = matrix.size();
    let version = version_from_size(size)?;

    let (ecc, mask) = read_format_info(matrix)?;
    let fmap = function_map(version);
    debug_assert_eq!(fmap.size(), size);

    let order = data_module_order(matrix, &fmap, version);
    let raw_codewords = pack_codewords(matrix, &order, mask);
    let erased = unreliable.map(|u| codeword_erasures(&order, u, size));
    let data_codewords = deinterleave_and_correct(&raw_codewords, version, ecc, erased.as_deref())?;

    let (segments, bytes) = decode_bitstream(&data_codewords.bytes, version)?;

    Ok(Decoded {
        version,
        ecc,
        mask,
        segments,
        bytes,
        ecc_stats: EccStats {
            errors_corrected: data_codewords.errors_corrected,
            blocks: data_codewords.blocks,
        },
    })
}

/// Derive the version from the matrix side length.
fn version_from_size(size: usize) -> Result<Version, DecodeError> {
    if size < 21 || size > 177 || (size - 17) % 4 != 0 {
        return Err(DecodeError::InvalidSize(size));
    }
    Version::try_new(((size - 17) / 4) as u8).ok_or(DecodeError::InvalidSize(size))
}

/// Read and error-correct the format information (tries both copies).
fn read_format_info(m: &BitMatrix) -> Result<(Ecc, Mask), DecodeError> {
    let size = m.size();
    let bit = |x: usize, y: usize| u32::from(m.get(x, y));

    // Copy 1: around the top-left finder.
    let mut raw1 = 0u32;
    for i in 0..6 {
        raw1 |= bit(8, i) << i;
    }
    raw1 |= bit(8, 7) << 6;
    raw1 |= bit(8, 8) << 7;
    raw1 |= bit(7, 8) << 8;
    for i in 9..15 {
        raw1 |= bit(14 - i, 8) << i;
    }

    // Copy 2: split across the top-right and bottom-left finders.
    let mut raw2 = 0u32;
    for i in 0..8 {
        raw2 |= bit(size - 1 - i, 8) << i;
    }
    for i in 8..15 {
        raw2 |= bit(8, size - 15 + i) << i;
    }

    decode_format(raw1 as u16)
        .or_else(|| decode_format(raw2 as u16))
        .ok_or(DecodeError::FormatInfoUnreadable)
}

/// The data-region module coordinates in the encoder's zig-zag order, unmasked
/// later, truncated to the codeword bits (remainder bits dropped). Both the bit
/// packing and the erasure mapping walk this single ordering so they stay
/// perfectly aligned.
fn data_module_order(m: &BitMatrix, fmap: &FunctionMap, version: Version) -> Vec<(usize, usize)> {
    let size = m.size() as i32;
    let total = total_codewords(version);
    let mut order: Vec<(usize, usize)> = Vec::with_capacity(total * 8);

    let mut right = size - 1;
    while right >= 1 {
        if right == 6 {
            right = 5;
        }
        for vert in 0..size {
            for j in 0..2 {
                let x = right - j;
                let upward = (right + 1) & 2 == 0;
                let y = if upward { size - 1 - vert } else { vert };
                let (xu, yu) = (x as usize, y as usize);
                if !fmap.is_function(xu, yu) {
                    order.push((xu, yu));
                }
            }
        }
        right -= 2;
    }

    // Only the first `total * 8` bits are codewords; the rest are remainder.
    order.truncate(total * 8);
    order
}

/// Pack the unmasked data-region bits into raw codeword bytes (MSB-first).
fn pack_codewords(m: &BitMatrix, order: &[(usize, usize)], mask: Mask) -> Vec<u8> {
    let total = order.len() / 8;
    let mut bytes = vec![0u8; total];
    for (i, &(xu, yu)) in order.iter().enumerate() {
        let data_bit = m.get(xu, yu) ^ mask.inverts(xu, yu);
        if data_bit {
            bytes[i >> 3] |= 1 << (7 - (i & 7));
        }
    }
    bytes
}

/// Map per-module unreliability onto per-codeword erasure flags: a codeword is
/// erased if any of its eight modules was sampled with low confidence.
fn codeword_erasures(order: &[(usize, usize)], unreliable: &[bool], size: usize) -> Vec<bool> {
    let total = order.len() / 8;
    let mut erased = vec![false; total];
    for (i, &(xu, yu)) in order.iter().enumerate() {
        let idx = yu * size + xu;
        if unreliable.get(idx).copied().unwrap_or(false) {
            erased[i >> 3] = true;
        }
    }
    erased
}

struct CorrectedData {
    bytes: Vec<u8>,
    errors_corrected: usize,
    blocks: usize,
}

/// De-interleave the codeword stream into blocks, RS-correct each (with any
/// erasure hints), and return the concatenated corrected data codewords.
fn deinterleave_and_correct(
    stream: &[u8],
    version: Version,
    ecc: Ecc,
    erased: Option<&[bool]>,
) -> Result<CorrectedData, DecodeError> {
    let layout = block_layout(version, ecc);
    let mut blocks = deinterleave(stream, &layout);
    // The erasure flags ride the exact same interleaving as the codewords, so
    // de-interleaving them yields per-block, per-codeword erasure positions.
    let erased_blocks = erased.map(|e| deinterleave(e, &layout));

    let mut errors_corrected = 0;
    for (index, block) in blocks.iter_mut().enumerate() {
        let positions: Vec<usize> = match &erased_blocks {
            Some(eb) => eb[index]
                .iter()
                .enumerate()
                .filter_map(|(i, &flag)| flag.then_some(i))
                .collect(),
            None => Vec::new(),
        };
        let corrected = rs_correct(block, layout.ec_per_block, &positions)
            .map_err(|_| DecodeError::EccUnrecoverable { block: index })?;
        errors_corrected += corrected;
    }

    // Concatenate the (now corrected) data portions in block order.
    let mut data = Vec::with_capacity(layout.total_data());
    for (index, block) in blocks.iter().enumerate() {
        data.extend_from_slice(&block[..layout.data_len(index)]);
    }

    Ok(CorrectedData {
        bytes: data,
        errors_corrected,
        blocks: layout.num_blocks,
    })
}

/// Rebuild per-block streams from the interleaved sequence. Inverse of the
/// encoder's column-wise interleaving. Generic so the same routine de-interleaves
/// both the codeword bytes and the parallel erasure flags.
fn deinterleave<T: Copy>(stream: &[T], layout: &BlockLayout) -> Vec<Vec<T>> {
    let mut blocks: Vec<Vec<T>> = (0..layout.num_blocks)
        .map(|j| Vec::with_capacity(layout.data_len(j) + layout.ec_per_block))
        .collect();

    let mut idx = 0;

    // Data columns: short blocks skip their (non-existent) last data column.
    for col in 0..layout.long_data_len {
        for (j, block) in blocks.iter_mut().enumerate() {
            if col < layout.data_len(j) {
                block.push(stream[idx]);
                idx += 1;
            }
        }
    }

    // EC columns: every block contributes in every column.
    for _ in 0..layout.ec_per_block {
        for block in blocks.iter_mut() {
            block.push(stream[idx]);
            idx += 1;
        }
    }

    blocks
}
