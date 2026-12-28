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

/// Does not require the rest of the burst. Only a validated prefix is eligible
/// for an early job; the capture thread need not touch any channel samples.
pub fn first_section(bytes: &[u8]) -> Result<Range<usize>, DecodeError> {
    if !starts_as_pcm(bytes) || !first_check_ok(bytes) {
        return Err(corrupt("invalid header or first check"));
    }
    walk(&bytes[4..CHECK], |_| {})?;
    let end = START + usize::from(word(&bytes[CHECK + 2..])) * 2;
    if end <= START || end > bytes.len() {
        return Err(corrupt("invalid first section length"));
    }
    Ok(START..end)
}

/// `rest` begins with the second check and ends with the final check.
fn second_section(rest: &[u8]) -> Result<&[u8], DecodeError> {
    if rest.len() <= 6 || 6 + usize::from(word(&rest[2..])) * 2 != rest.len() {
        return Err(corrupt("invalid second section length"));
    }
    Ok(&rest[4..rest.len() - 2])
}

/// Hypotheses only. Set this once the two trailing checks are confirmed on
/// recordings. A candidate includes the next length when one is present.
const PROVEN_COVERAGE: Option<Coverage> = None;
#[derive(Clone, Copy, Debug)]
pub struct Coverage {
    pub name: &'static str,
    before: usize,
}
pub const CANDIDATES: [Coverage; 3] = [
    Coverage {
        name: "section",
        before: 0,
    },
    Coverage {
        name: "length+section",
        before: 2,
    },
    Coverage {
        name: "check+length+section",
        before: 4,
    },
];
impl Coverage {
    /// Include the preceding word(s) only for the corresponding hypothesis.
    fn section_crc(self, framed: &[u8]) -> u16 {
        crc(0, &framed[4 - self.before..])
    }
    fn compare(self, first_crc: u16, rest: &[u8]) -> [bool; 2] {
        let last = rest.len() - 2;
        [
            crc(first_crc, &rest[2..4]) == word(rest),
            self.section_crc(&rest[..last]) == word(&rest[last..]),
        ]
    }
    pub fn matches(self, bytes: &[u8]) -> Result<[bool; 2], DecodeError> {
        let first = first_section(bytes)?;
        let rest = &bytes[first.end..];
        second_section(rest)?;
        Ok(self.compare(self.section_crc(&bytes[CHECK..first.end]), rest))
    }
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
    let first = first_section(bytes)?;
    let second = second_section(&bytes[first.end..])?;
    if let Some(c) = PROVEN_COVERAGE
        && c.matches(bytes)? != [true, true]
    {
        return Err(corrupt("section check mismatch"));
    }
    Ok([Section::parse(&bytes[first])?, Section::parse(second)?])
}
