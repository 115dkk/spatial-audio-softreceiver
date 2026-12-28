//! Uncompressed MAT (ADR 0049). The envelope and record walk borrow the
//! payload; only the decode thread opens Evolution and converts samples.
mod adapter;
use crate::DecodeError;
pub use adapter::{LFE_DELAY, MatPcmBack, MatPcmDecoded, MatPcmFront};
use std::ops::Range;

pub const CODEC: &str = "MAT 2.x PCM";
pub const FRAMES: usize = 480;
const CHECK: usize = 22;
const START: usize = CHECK + 4;

fn corrupt(detail: &'static str) -> DecodeError {
    DecodeError::Corrupt {
        codec: CODEC,
        detail,
    }
}

pub fn starts_as_pcm(bytes: &[u8]) -> bool {
    bytes.starts_with(&[7, 0x9e, 0, 9])
}

const CRC_TABLE: [u16; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut v = (i as u16) << 8;
        let mut j = 0;
        while j < 8 {
            v = (v << 1) ^ if v & 0x8000 != 0 { 0x8005 } else { 0 };
            j += 1;
        }
        table[i] = v;
        i += 1;
    }
    table
};
fn crc(start: u16, bytes: &[u8]) -> u16 {
    bytes.iter().fold(start, |v, &b| {
        (v << 8) ^ CRC_TABLE[usize::from((v >> 8) as u8 ^ b)]
    })
}
fn word(b: &[u8]) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}
pub fn first_check_ok(bytes: &[u8]) -> bool {
    bytes.len() >= START
        && crc(crc(0, &bytes[2..CHECK]), &bytes[CHECK + 2..START]) == word(&bytes[CHECK..])
}

/// The first section of a frame, or of a prefix that already holds it and the
/// check behind it. Reads the header only: the capture thread asks this about
/// an early prefix and need not touch any channel samples.
pub fn first_section(bytes: &[u8]) -> Result<Range<usize>, DecodeError> {
    if !starts_as_pcm(bytes) || !first_check_ok(bytes) {
        return Err(corrupt("invalid header or first check"));
    }
    walk(&bytes[4..CHECK], |_| {})?;
    let end = START + usize::from(word(&bytes[CHECK + 2..])) * 2;
    if end <= START || end + 2 > bytes.len() {
        return Err(corrupt("invalid first section length"));
    }
    Ok(START..end)
}

/// The first section, once the check behind it holds. The three checks do not
/// cover the same things (ADR 0049): the first is over the header and the first
/// length, the second over the first section alone, and the last over the
/// second length and section.
fn checked_first(bytes: &[u8]) -> Result<&[u8], DecodeError> {
    let range = first_section(bytes)?;
    if crc(0, &bytes[range.clone()]) != word(&bytes[range.end..]) {
        return Err(corrupt("first section check mismatch"));
    }
    Ok(&bytes[range])
}

/// `rest` begins with the check behind the first section and ends with the
/// last one.
fn second_section(rest: &[u8]) -> Result<&[u8], DecodeError> {
    if rest.len() <= 6 || 6 + usize::from(word(&rest[2..])) * 2 != rest.len() {
        return Err(corrupt("invalid second section length"));
    }
    let end = rest.len() - 2;
    if crc(0, &rest[2..end]) != word(&rest[end..]) {
        return Err(corrupt("second section check mismatch"));
    }
    Ok(&rest[4..end])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Record<'a> {
    Marker(u8),
    Tag(u8, &'a [u8]),
}

/// The visitor sees unknown markers and tags too. A zero starts terminal
/// alignment padding, never a resynchronization scan inside a broken value.
pub fn walk<'a>(mut bytes: &'a [u8], mut visit: impl FnMut(Record<'a>)) -> Result<(), DecodeError> {
    while let Some((&tag, rest)) = bytes.split_first() {
        bytes = rest;
        match tag {
            0 if bytes.iter().all(|&b| b == 0) => break,
            0 => return Err(corrupt("interior padding")),
            128.. => visit(Record::Marker(tag)),
            _ => {
                let (&n, rest) = bytes.split_first().ok_or(corrupt("missing tag length"))?;
                bytes = rest;
                let len = match n {
                    0..64 => usize::from(n),
                    64..128 => {
                        let (&lo, rest) = bytes.split_first().ok_or(corrupt("short tag length"))?;
                        bytes = rest;
                        usize::from(u16::from_be_bytes([n & 63, lo]))
                    }
                    _ => return Err(corrupt("invalid tag length")),
                };
                let (value, rest) = bytes
                    .split_at_checked(len)
                    .ok_or(corrupt("tag crosses section boundary"))?;
                visit(Record::Tag(tag, value));
                bytes = rest;
            }
        }
    }
    Ok(())
}

#[derive(Debug)]
pub struct Section<'a> {
    pub metadata: Option<&'a [u8]>,
    channels: [&'a [u8]; ssr_types::MAX_OBJECTS],
    count: usize,
}
impl<'a> Section<'a> {
    pub fn channels(&self) -> &[&'a [u8]] {
        &self.channels[..self.count]
    }
    pub fn parse(bytes: &'a [u8]) -> Result<Self, DecodeError> {
        let mut s = Self {
            metadata: None,
            channels: [&[]; ssr_types::MAX_OBJECTS],
            count: 0,
        };
        let mut error = None;
        walk(bytes, |record| match record {
            Record::Tag(6, v) => {
                if s.metadata.replace(v).is_some() || v.is_empty() {
                    error = Some(corrupt("invalid metadata record"))
                }
            }
            Record::Tag(0x41, v) => {
                let samples = match v {
                    [8, 0x2f, ..] => FRAMES,
                    [11, 0x2f, ..] => FRAMES / 4,
                    [] | [_] => {
                        error = Some(corrupt("missing channel format"));
                        return;
                    }
                    _ => {
                        error = Some(DecodeError::Unsupported {
                            codec: CODEC,
                            detail: "unknown channel format",
                        });
                        return;
                    }
                };
                if v.len() != 2 + 2 * samples || s.count == s.channels.len() {
                    error = Some(corrupt("invalid channel length or count"));
                    return;
                }
                s.channels[s.count] = &v[2..];
                s.count += 1;
            }
            _ => {}
        })?;
        if let Some(e) = error {
            return Err(e);
        }
        if s.count == 0 {
            return Err(corrupt("empty section"));
        }
        Ok(s)
    }
}

/// Check the complete structure without decoding metadata or allocating.
pub fn parse(bytes: &[u8]) -> Result<[Section<'_>; 2], DecodeError> {
    let first = checked_first(bytes)?;
    let second = second_section(&bytes[START + first.len()..])?;
    Ok([Section::parse(first)?, Section::parse(second)?])
}
