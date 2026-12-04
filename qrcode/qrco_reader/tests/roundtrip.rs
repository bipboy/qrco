//! Round-trip tests using the `qrco_core` encoder as an oracle.
//!
//! The encoder is the ground truth: anything it produces, the reader must
//! decode back to the original bytes - across versions, ECC levels, masks and
//! encoding modes. We also inject errors within the ECC budget and confirm the
//! decoder recovers them.

use qrco_core::{Ecc as CoreEcc, Mask, Segment, Version, encode_segments_advanced, encode_text};
use qrco_reader::{BitMatrix, decode_matrix, decode_matrix_with_erasures};

/// Adapter: build a `BitMatrix` from an encoded `QrCode`.
fn to_matrix(qr: &qrco_core::QrCode) -> BitMatrix {
    let size = qr.size() as usize;
    BitMatrix::from_fn(size, |x, y| qr.get_module(x as i32, y as i32))
}

fn core_ecc_ordinal(e: CoreEcc) -> usize {
    e.ordinal()
}

/// Reconstruct the data-region module order (encoder zig-zag, function modules
/// skipped, truncated to the codeword bits) - mirrors the reader internals so a
/// test can inject errors at precise codeword positions.
fn data_module_order(qr: &qrco_core::QrCode) -> Vec<(usize, usize)> {
    let version = qr.version();
    let size = qr.size() as i32;
    let fmap = qrco_core::spec::layout::function_map(version);
    let total = qrco_core::spec::blocks::total_codewords(version);
    let mut order = Vec::with_capacity(total * 8);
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
    order.truncate(total * 8);
    order
}

#[test]
fn round_trip_text_all_ecc_levels() {
    let inputs = [
        "https://bipboys.com",
        "HELLO WORLD 123",
        "1234567890",
        "7",
        "42",
        "Hello, World! Mixed case + punctuation.",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ 0123456789 $%*+-./:",
        "The quick brown fox jumps over the lazy dog.",
    ];

    for ecc in [
        CoreEcc::Low,
        CoreEcc::Medium,
        CoreEcc::Quartile,
        CoreEcc::High,
    ] {
        for input in inputs {
            let qr = encode_text(input, ecc).expect("encode");
            let matrix = to_matrix(&qr);
            let decoded = decode_matrix(&matrix)
                .unwrap_or_else(|e| panic!("decode failed for {input:?} @ {ecc:?}: {e}"));

            assert_eq!(
                decoded.bytes,
                input.as_bytes(),
                "payload mismatch for {input:?} @ {ecc:?}"
            );
            assert_eq!(
                decoded.version.value(),
                qr.version().value(),
                "version mismatch for {input:?}"
            );
            assert_eq!(
                decoded.ecc.ordinal(),
                core_ecc_ordinal(qr.error_correction_level()),
                "ecc mismatch for {input:?}"
            );
            assert_eq!(
                decoded.mask.value(),
                qr.mask().value(),
                "mask mismatch for {input:?}"
            );
        }
    }
}

#[test]
fn round_trip_numeric_every_length() {
    // Exercises the numeric tail paths (len % 3 == 0, 1, 2) - the path whose
    // encoder bug was fixed.
    for len in 1..=40 {
        let input: String = (0..len)
            .map(|i| char::from(b'0' + (i % 10) as u8))
            .collect();
        let qr = encode_text(&input, CoreEcc::Medium).expect("encode");
        let decoded = decode_matrix(&to_matrix(&qr)).expect("decode");
        assert_eq!(decoded.bytes, input.as_bytes(), "numeric len {len}");
    }
}

#[test]
fn round_trip_all_masks() {
    // Force every mask via the advanced API to exercise unmasking for each.
    let segs = [Segment::make_alphanumeric("MASK TEST 12345")];
    for m in 0u8..8 {
        let qr = encode_segments_advanced(
            &segs,
            CoreEcc::Quartile,
            Version::MIN,
            Version::MAX,
            Some(Mask::new(m)),
            false,
        )
        .expect("encode");
        let decoded = decode_matrix(&to_matrix(&qr)).expect("decode");
        assert_eq!(decoded.bytes, b"MASK TEST 12345");
        assert_eq!(decoded.mask.value(), m, "mask {m}");
    }
}

#[test]
fn round_trip_large_multiblock() {
    // Long payload → higher version with multiple RS blocks (exercises
    // de-interleaving).
    let input: String = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. ".repeat(12);
    let qr = encode_text(&input, CoreEcc::Medium).expect("encode");
    let matrix = to_matrix(&qr);
    let decoded = decode_matrix(&matrix).expect("decode");
    assert_eq!(decoded.bytes, input.as_bytes());
    assert!(
        decoded.ecc_stats.blocks > 1,
        "expected multiple blocks, got {}",
        decoded.ecc_stats.blocks
    );
}

#[test]
fn recovers_from_injected_errors() {
    // High ECC (v1, 1 block, 17 EC codewords → corrects up to 8 symbols).
    let qr = encode_text("ERROR TEST", CoreEcc::High).expect("encode");
    let size = qr.size() as usize;
    let mut bits: Vec<bool> = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            bits.push(qr.get_module(x as i32, y as i32));
        }
    }

    // Flip a handful of data modules far from the finders/format areas.
    for &(x, y) in &[(12, 12), (14, 12), (16, 14), (12, 16)] {
        let idx = y * size + x;
        bits[idx] = !bits[idx];
    }

    let matrix = BitMatrix::from_bools(size, bits).unwrap();
    let decoded = decode_matrix(&matrix).expect("decode with errors");
    assert_eq!(decoded.bytes, b"ERROR TEST");
    assert!(
        decoded.ecc_stats.errors_corrected >= 1,
        "expected corrections, got {}",
        decoded.ecc_stats.errors_corrected
    );
}

#[test]
fn detector_erasures_extend_correction() {
    // v1 High: a single block with 17 EC codewords ⇒ errors-only corrects up to
    // 8. We corrupt 10 codewords (beyond that) but flag exactly those modules as
    // low-confidence, the way the detector's confidence channel would. As
    // known-position erasures, 10 ≤ 17 is correctable.
    let qr = encode_text("ERROR TEST", CoreEcc::High).expect("encode");
    assert_eq!(qr.version().value(), 1, "expected version 1");
    let size = qr.size() as usize;
    let order = data_module_order(&qr);

    let mut bits: Vec<bool> = (0..size * size)
        .map(|i| qr.get_module((i % size) as i32, (i / size) as i32))
        .collect();

    // One bit error in each of 10 distinct codewords (v1 is a single block, so
    // raw-stream codeword index == block codeword index).
    let num_corrupt = 10;
    let mut unreliable = vec![false; size * size];
    for c in 0..num_corrupt {
        let (x, y) = order[c * 8];
        let idx = y * size + x;
        bits[idx] = !bits[idx];
        unreliable[idx] = true;
    }
    let matrix = BitMatrix::from_bools(size, bits).unwrap();

    // Errors-only is over budget (10 > 8) and must fail.
    assert!(
        decode_matrix(&matrix).is_err(),
        "errors-only should fail beyond capacity"
    );

    // The detector's confidence hints turn those into erasures, recovering it.
    let decoded = decode_matrix_with_erasures(&matrix, &unreliable).expect("erasure-aided decode");
    assert_eq!(decoded.bytes, b"ERROR TEST");
    assert_eq!(decoded.ecc_stats.errors_corrected, num_corrupt);
}
