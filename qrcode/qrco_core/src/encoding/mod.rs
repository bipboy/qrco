//! # QR Code Encoding Module
//!
//! This module provides three levels of encoding functions with different control capabilities:
//!
//! ## Encoding Functions Overview
//!
//! ### 1. `encode_text` - High Level API
//! - Most simple to use
//! - Automatically handles encoding modes
//! - Best for basic text encoding needs
//! ```rust
//! let qr = encode_text("Hello World", Ecc::Medium)?;
//! ```
//!
//! ### 2. `encode_segments` - Mid Level API
//! - Manual segment control
//! - Mixed-mode optimization
//! - Optimal data density
//! ```rust
//! let segments = vec![Segment::make_numeric("12345")];
//! let qr = encode_segments(&segments, Ecc::Medium)?;
//! ```
//!
//! ### 3. `encode_segments_advanced` - Low Level API
//! - Complete parameter control
//! - Custom version ranges
//! - Mask pattern selection
//! - Error correction level boosting
//! ```rust
//! let qr = encode_segments_advanced(
//!     &segments,
//!     Ecc::Medium,
//!     Version::MIN,
//!     Version::MAX,
//!     Some(Mask::new(0)),
//!     true
//! )?;
//! ```
//!
//! ## Control vs Simplicity Trade-off
//!
//! ```text
//! More Control        │ More Complexity
//! ─────────────────────────────────────
//! encode_text         │ Simple
//! encode_segments     │ Moderate
//! encode_segments_adv │ Complex
//! ```
//!
//! Choose the appropriate function based on your specific needs:
//! - Use `encode_text` for simple text encoding
//! - Use `encode_segments` when you need to optimize encoding modes
//! - Use `encode_segments_advanced` for full control over QR parameters

/*---- High-level public API ----*/
use crate::{
    core::qr_code::QrCode,
    masking, segments,
    utils::{BitBuffer, DataTooLong, Ecc, Mask, Version},
};

/// ## High level function
///
/// Encodes the given text into a QR Code at the specified error correction level.
/// Returns a `QrCode` or an error if the data is too lon
///
/// 1. Takes a string and error correction level as input
/// 2. Automatically determines the optimal segment encoding mode (Numeric, Alphanumeric, or Byte)
/// 3. Uses Segment::make_segments() internally to split text into optimal segments
/// 4. Best for basic use cases when you just need to encode text
///
pub fn encode_text(text: &str, ecl: Ecc) -> Result<QrCode, DataTooLong> {
    let segs: Vec<segments::Segment> = segments::Segment::make_segments(text);
    encode_segments(&segs, ecl)
}

/// Encodes the given binary data into a QR Code at the specified error correction level.
/// Returns a `QrCode` or an error if the data is too long.
pub fn encode_binary(data: &[u8], ecl: Ecc) -> Result<QrCode, DataTooLong> {
    let segs: [segments::Segment; 1] = [segments::Segment::make_bytes(data)];
    encode_segments(&segs, ecl)
}

/*---- Mid-level public API ----*/

/// ## Mid level function
///
/// Encodes the given segments into a QR Code at the specified error correction level.
/// Allows custom sequences of segments for more efficient encoding.
/// Returns a `QrCode` or an error if the data is too long.
///
/// 1. Mid-level API that gives more control over encoding
/// 2. Takes pre-made segments and error correction level
/// 3. Allows mixing different encoding modes for optimal data density
/// 4. Simply calls encode_segments_advanced() with default parameters
/// 5. Useful when you want to optimize encoding by manually specifying segments
///
pub fn encode_segments(segs: &[segments::Segment], ecl: Ecc) -> Result<QrCode, DataTooLong> {
    encode_segments_advanced(segs, ecl, Version::MIN, Version::MAX, None, true)
}

/// ## Mid level function with full control
///
/// Encodes the given segments into a QR Code with specific encoding parameters.
/// Allows custom sequences of segments for more efficient encoding.
/// Returns a `QrCode` or an error if the data doesn't fit within the specified parameters.
///
/// 1. Gives complete control over QR code parameters
/// 2. Used internally by other encoding functions
///
pub fn encode_segments_advanced(
    segs: &[segments::Segment],
    mut ecl: Ecc,
    minversion: Version,
    maxversion: Version,
    mask: Option<Mask>,
    boostecl: bool,
) -> Result<QrCode, DataTooLong> {
    assert!(minversion <= maxversion, "Invalid value");

    // Find the minimal version number to use
    let mut version: Version = minversion;
    let datausedbits: usize = loop {
        let datacapacitybits: usize = crate::spec::blocks::num_data_codewords(version, ecl) * 8; // Number of data bits available
        let dataused: Option<usize> = segments::Segment::get_total_bits(segs, version);
        if dataused.map_or(false, |n| n <= datacapacitybits) {
            break dataused.unwrap(); // This version number is found to be suitable
        } else if version >= maxversion {
            // All versions in the range could not fit the given data
            return Err(match dataused {
                None => DataTooLong::SegmentTooLong,
                Some(n) => DataTooLong::DataOverCapacity(n, datacapacitybits),
            });
        } else {
            version = Version::new(version.value() + 1);
        }
    };

    // Increase the error correction level while the data still fits in the current version number
    for &newecl in &[Ecc::Medium, Ecc::Quartile, Ecc::High] {
        // From low to high
        if boostecl && datausedbits <= crate::spec::blocks::num_data_codewords(version, newecl) * 8
        {
            ecl = newecl;
        }
    }

    // Concatenate all segments to create the data bit string
    let mut bb = BitBuffer(Vec::new());
    for seg in segs {
        bb.append_bits(seg.mode().mode_bits(), 4);
        bb.append_bits(
            u32::try_from(seg.numchars).unwrap(),
            seg.mode().num_char_count_bits(version),
        );
        bb.0.extend_from_slice(&seg.data);
    }
    debug_assert_eq!(bb.0.len(), datausedbits);

    // Add terminator and pad up to a byte if applicable
    let datacapacitybits: usize = crate::spec::blocks::num_data_codewords(version, ecl) * 8;
    debug_assert!(bb.0.len() <= datacapacitybits);
    let numzerobits: usize = std::cmp::min(4, datacapacitybits - bb.0.len());
    bb.append_bits(0, u8::try_from(numzerobits).unwrap());
    let numzerobits: usize = bb.0.len().wrapping_neg() & 7;
    bb.append_bits(0, u8::try_from(numzerobits).unwrap());
    debug_assert_eq!(bb.0.len() % 8, 0);

    // Pad with alternating bytes until data capacity is reached
    for &padbyte in [0xEC, 0x11].iter().cycle() {
        if bb.0.len() >= datacapacitybits {
            break;
        }
        bb.append_bits(padbyte, 8);
    }

    // Pack bits into bytes in big endian
    let mut datacodewords = vec![0u8; bb.0.len() / 8];
    for (i, &bit) in bb.0.iter().enumerate() {
        datacodewords[i >> 3] |= u8::from(bit) << (7 - (i & 7));
    }

    // Create the QR Code object
    Ok(encode_codewords(version, ecl, &datacodewords, mask))
}

/*---- Low-level public API ----*/

/// Creates a new QR Code with the given version number,
/// error correction level, data codeword bytes, and mask number.
///
/// This is a low-level API that most users should not use directly.
/// A mid-level API is the `encode_segments()` function.
///
pub(crate) fn encode_codewords(
    ver: Version,
    ecl: Ecc,
    datacodewords: &[u8],
    mut msk: Option<Mask>,
) -> QrCode {
    // Initialize fields
    let size = usize::from(ver.value()) * 4 + 17;
    let mut result: QrCode = QrCode {
        version: ver,
        size: size as i32,
        mask: Mask::new(0), // Dummy value
        errorcorrectionlevel: ecl,
        modules: vec![false; size * size], // Initially all light
        isfunction: vec![false; size * size],
    };

    // Compute ECC, draw modules
    result.draw_function_patterns();
    let allcodewords: Vec<u8> = result.add_ecc_and_interleave(datacodewords);
    result.draw_codewords(&allcodewords);

    // Do masking
    if msk.is_none() {
        // Automatically choose best mask
        let mut minpenalty = i32::MAX;
        for i in 0u8..8 {
            let i = Mask::new(i);
            masking::apply_mask(&mut result, i);
            result.draw_format_bits(i);
            let penalty: i32 = masking::get_penalty_score(&mut result);
            if penalty < minpenalty {
                msk = Some(i);
                minpenalty = penalty;
            }
            masking::apply_mask(&mut result, i); // Undoes the mask due to XOR
        }
    }
    let msk: Mask = msk.unwrap();
    result.mask = msk;
    masking::apply_mask(&mut result, msk); // Apply the final choice of mask
    result.draw_format_bits(msk); // Overwrite old format bits

    result.isfunction.clear();
    result.isfunction.shrink_to_fit();
    result
}
