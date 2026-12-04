//! Decode the data bit stream into segments and a concatenated byte payload.
//!
//! Inverts `qrco_core`'s segment encoding: a sequence of `[4-bit mode]
//! [char-count] [data]` blocks terminated by a `0000` mode (or end of data).

use qrco_core::Version;

use crate::bitstream::BitReader;
use crate::error::DecodeError;

const ALPHANUMERIC: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// A decoded segment, preserving its original mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodedSegment {
    /// Decimal digits.
    Numeric(String),
    /// Uppercase alphanumeric subset.
    Alphanumeric(String),
    /// Raw 8-bit bytes.
    Byte(Vec<u8>),
    /// Reconstructed Shift-JIS bytes (kanji mode).
    Kanji(Vec<u8>),
    /// Extended Channel Interpretation assignment value.
    Eci(u32),
}

/// Mode indicators (4-bit).
mod mode {
    pub(super) const TERMINATOR: u32 = 0x0;
    pub(super) const NUMERIC: u32 = 0x1;
    pub(super) const ALPHANUMERIC: u32 = 0x2;
    pub(super) const BYTE: u32 = 0x4;
    pub(super) const KANJI: u32 = 0x8;
    pub(super) const ECI: u32 = 0x7;
}

fn numeric_count_bits(v: u8) -> usize {
    match v {
        1..=9 => 10,
        10..=26 => 12,
        _ => 14,
    }
}

fn alphanumeric_count_bits(v: u8) -> usize {
    match v {
        1..=9 => 9,
        10..=26 => 11,
        _ => 13,
    }
}

fn byte_count_bits(v: u8) -> usize {
    match v {
        1..=9 => 8,
        _ => 16,
    }
}

fn kanji_count_bits(v: u8) -> usize {
    match v {
        1..=9 => 8,
        10..=26 => 10,
        _ => 12,
    }
}

/// Decode the data codewords into segments plus a flat byte payload.
///
/// The payload concatenates: numeric/alphanumeric text as ASCII, byte segments
/// verbatim, kanji as Shift-JIS bytes. ECI segments contribute metadata only.
pub(crate) fn decode_bitstream(
    data: &[u8],
    version: Version,
) -> Result<(Vec<DecodedSegment>, Vec<u8>), DecodeError> {
    let v = version.value();
    let mut reader = BitReader::new(data);
    let mut segments = Vec::new();
    let mut bytes = Vec::new();

    loop {
        // Stop cleanly if fewer than a full mode indicator remains (pad bits).
        if reader.remaining() < 4 {
            break;
        }
        let mode = reader
            .read(4)
            .ok_or(DecodeError::MalformedData("truncated mode"))?;

        match mode {
            mode::TERMINATOR => break,
            mode::NUMERIC => {
                let count = reader
                    .read(numeric_count_bits(v))
                    .ok_or(DecodeError::MalformedData("truncated numeric count"))?
                    as usize;
                let text = decode_numeric(&mut reader, count)?;
                bytes.extend_from_slice(text.as_bytes());
                segments.push(DecodedSegment::Numeric(text));
            }
            mode::ALPHANUMERIC => {
                let count = reader
                    .read(alphanumeric_count_bits(v))
                    .ok_or(DecodeError::MalformedData("truncated alphanumeric count"))?
                    as usize;
                let text = decode_alphanumeric(&mut reader, count)?;
                bytes.extend_from_slice(text.as_bytes());
                segments.push(DecodedSegment::Alphanumeric(text));
            }
            mode::BYTE => {
                let count = reader
                    .read(byte_count_bits(v))
                    .ok_or(DecodeError::MalformedData("truncated byte count"))?
                    as usize;
                let mut buf = Vec::with_capacity(count);
                for _ in 0..count {
                    let b = reader
                        .read(8)
                        .ok_or(DecodeError::MalformedData("truncated byte data"))?;
                    buf.push(b as u8);
                }
                bytes.extend_from_slice(&buf);
                segments.push(DecodedSegment::Byte(buf));
            }
            mode::KANJI => {
                let count = reader
                    .read(kanji_count_bits(v))
                    .ok_or(DecodeError::MalformedData("truncated kanji count"))?
                    as usize;
                let sjis = decode_kanji(&mut reader, count)?;
                bytes.extend_from_slice(&sjis);
                segments.push(DecodedSegment::Kanji(sjis));
            }
            mode::ECI => {
                let value = decode_eci(&mut reader)?;
                segments.push(DecodedSegment::Eci(value));
            }
            other => {
                return Err(DecodeError::MalformedData(match other {
                    0x3 | 0x5 | 0x9 => "unsupported mode (structured append / FNC1)",
                    _ => "unknown mode indicator",
                }));
            }
        }
    }

    Ok((segments, bytes))
}

fn decode_numeric(reader: &mut BitReader, count: usize) -> Result<String, DecodeError> {
    let mut out = String::with_capacity(count);
    let mut remaining = count;
    while remaining >= 3 {
        let v = reader
            .read(10)
            .ok_or(DecodeError::MalformedData("truncated numeric triple"))?;
        if v > 999 {
            return Err(DecodeError::InvalidCharacter);
        }
        out.push_str(&format!("{v:03}"));
        remaining -= 3;
    }
    if remaining == 2 {
        let v = reader
            .read(7)
            .ok_or(DecodeError::MalformedData("truncated numeric pair"))?;
        if v > 99 {
            return Err(DecodeError::InvalidCharacter);
        }
        out.push_str(&format!("{v:02}"));
    } else if remaining == 1 {
        let v = reader
            .read(4)
            .ok_or(DecodeError::MalformedData("truncated numeric single"))?;
        if v > 9 {
            return Err(DecodeError::InvalidCharacter);
        }
        out.push_str(&format!("{v}"));
    }
    Ok(out)
}

fn decode_alphanumeric(reader: &mut BitReader, count: usize) -> Result<String, DecodeError> {
    let mut out = String::with_capacity(count);
    let mut remaining = count;
    while remaining >= 2 {
        let v = reader
            .read(11)
            .ok_or(DecodeError::MalformedData("truncated alphanumeric pair"))?
            as usize;
        let hi = v / 45;
        let lo = v % 45;
        if hi >= 45 {
            return Err(DecodeError::InvalidCharacter);
        }
        out.push(ALPHANUMERIC[hi] as char);
        out.push(ALPHANUMERIC[lo] as char);
        remaining -= 2;
    }
    if remaining == 1 {
        let v = reader
            .read(6)
            .ok_or(DecodeError::MalformedData("truncated alphanumeric single"))?
            as usize;
        if v >= 45 {
            return Err(DecodeError::InvalidCharacter);
        }
        out.push(ALPHANUMERIC[v] as char);
    }
    Ok(out)
}

fn decode_kanji(reader: &mut BitReader, count: usize) -> Result<Vec<u8>, DecodeError> {
    let mut out = Vec::with_capacity(count * 2);
    for _ in 0..count {
        let v = reader
            .read(13)
            .ok_or(DecodeError::MalformedData("truncated kanji"))?;
        let combined = ((v / 0xC0) << 8) | (v % 0xC0);
        let sjis = if combined < 0x1F00 {
            combined + 0x8140
        } else {
            combined + 0xC140
        };
        out.push((sjis >> 8) as u8);
        out.push((sjis & 0xFF) as u8);
    }
    Ok(out)
}

fn decode_eci(reader: &mut BitReader) -> Result<u32, DecodeError> {
    let b0 = reader
        .read(8)
        .ok_or(DecodeError::MalformedData("truncated ECI"))?;
    if b0 & 0x80 == 0 {
        Ok(b0 & 0x7F)
    } else if b0 & 0xC0 == 0x80 {
        let rest = reader
            .read(8)
            .ok_or(DecodeError::MalformedData("truncated ECI(2)"))?;
        Ok(((b0 & 0x3F) << 8) | rest)
    } else if b0 & 0xE0 == 0xC0 {
        let rest = reader
            .read(16)
            .ok_or(DecodeError::MalformedData("truncated ECI(3)"))?;
        Ok(((b0 & 0x1F) << 16) | rest)
    } else {
        Err(DecodeError::MalformedData("invalid ECI designator"))
    }
}
