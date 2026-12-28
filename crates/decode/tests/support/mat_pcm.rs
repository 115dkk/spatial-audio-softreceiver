//! Test-only TS 103 420 + Evolution writer shared with the excitation trials.
#![allow(dead_code)]
use decode::mat_probe as probe;
#[derive(Default)]
struct Bits(Vec<bool>);
impl Bits {
    fn put(&mut self, v: usize, n: usize) {
        assert!(v < 1 << n);
        self.0.extend((0..n).rev().map(|i| v >> i & 1 != 0));
    }
    fn pad(&mut self) {
        self.0.resize(self.0.len().next_multiple_of(8), false);
    }
    fn bytes(&self) -> Vec<u8> {
        let mut b = vec![0; self.0.len().div_ceil(8)];
        for (i, &bit) in self.0.iter().enumerate() {
            b[i / 8] |= u8::from(bit) << (7 - i % 8);
        }
        b
    }
}
pub fn packet_at(
    states: &[probe::ObjectState],
    bit: usize,
    cube: bool,
    beds: bool,
    offset: usize,
) -> (Vec<u8>, usize, usize) {
    let mut body = Bits::default();
    body.put(1, 1); // discard unknown
    body.put(2, 2);
    body.put(offset, 5); // explicit sample offset
    body.put(0, 3); // one block
    body.put(0, 6);
    body.put(1, 2);
    body.put(1, 1); // block offset, ramp, no reserved
    if beds {
        for _ in 0..12 {
            body.put(2, 5);
        } // active, unity, default priority, no table
    }
    for state in states.iter().rev() {
        let start = body.0.len();
        body.put(0, 1);
        if state.volume == 0.5 {
            body.put(2, 2);
            body.put(20, 6);
        } else {
            body.put(0, 2);
        }
        // Explicit priority makes the unity-gain object exactly 36 bits.
        body.put(0, 1);
        body.put(16, 5);
        let [x, y, z] = state.position;
        let norm = if cube {
            x.abs().max(y.abs()).max(z.abs())
        } else {
            1.
        };
        body.put(((1. + x / norm) * 31.).round() as usize, 6);
        body.put(((1. + z / norm) * 31.).round() as usize, 6);
        body.put(usize::from(y >= 0.), 1);
        body.put((y.abs() / norm * 15.).round() as usize, 4);
        body.put(0, 1);
        body.put(0, 3);
        body.put(1, 1);
        body.put(0, 2);
        body.put(0, 1);
        body.put(0, 1);
        body.put(0, 1);
        assert_eq!(
            body.0.len() - start,
            if state.volume == 0.5 { 42 } else { 36 }
        );
    }
    body.pad();
    let mut p = Bits::default();
    p.put(0, 2);
    if beds {
        assert_eq!(states.len(), 20);
        p.put(31, 5);
        p.put(0, 7); // 32 objects
        p.put(0, 1);
        p.put(5, 4); // bed + dynamic
        p.put(0, 3);
        p.put(1, 1); // single standard bed, no distribution
        p.put(0b0010111111, 10); // L/R C LFE sides rears top front/back
        p.put(19, 5);
    } else {
        p.put(states.len() - 1, 5);
        p.put(1, 1);
        p.put(0, 1);
    }
    p.put(0, 1);
    p.put(1, 4);
    p.put(1, 4);
    let size = body.0.len() / 8 - 1;
    if size >= 16 {
        p.put(size / 16 - 1, 4);
        p.put(1, 1);
    }
    p.put(size % 16, 4);
    p.put(0, 1);
    p.0.extend(body.0);
    p.pad();
    let mut f = Bits(vec![true; bit]);
    f.put(0, 2);
    f.put(2, 3);
    f.put(11, 5);
    f.put(1, 5);
    f.put(p.0.len() / 8, 8);
    f.put(0, 1);
    let bare = f.0.len();
    f.0.extend(p.0);
    f.put(0, 5);
    f.put(1, 2);
    f.put(0, 2);
    f.put(123, 8);
    (f.bytes(), bare, f.0.len() - bit)
}

pub fn metadata(room: [f32; 3], beds: bool) -> Vec<u8> {
    let [x, y, z] = room;
    let state = probe::ObjectState {
        position: [2. * x - 1., z, 2. * y - 1.],
        volume: 1.,
        ..Default::default()
    };
    packet_at(&vec![state; if beds { 20 } else { 1 }], 0, false, beds, 0).0
}
pub const HEADER: [u8; 22] = [
    7, 0x9e, 0, 9, 0x84, 1, 1, 2, 0x85, 0x80, 0x11, 4, 0x82, 4, 0x78, 0, 7, 3, 0x28, 0x97, 0xf3,
    0x85,
];
fn check(data: &[u8]) -> [u8; 2] {
    let mut crc = 0u16;
    for &b in data {
        crc ^= u16::from(b) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x8005
            } else {
                crc << 1
            };
        }
    }
    crc.to_be_bytes()
}
fn tag(bytes: &mut Vec<u8>, id: u8, v: &[u8]) {
    bytes.push(id);
    if v.len() < 64 {
        bytes.push(v.len() as u8)
    } else {
        bytes.extend((0x4000 | v.len() as u16).to_be_bytes())
    };
    bytes.extend(v);
}
pub fn section(
    half: u8,
    metadata: Option<&[u8]>,
    channels: usize,
    lfe: Option<usize>,
    sample: impl Fn(usize, usize) -> i16,
) -> Vec<u8> {
    let mut s = vec![0x80 + half, 4, 1, 0x80, 0x11, 4, 0x82, 4, 0x78, 0];
    if let Some(m) = metadata {
        tag(&mut s, 6, m);
    }
    if half == 2 {
        s.extend([7, 3, 0x28, 0x97, 0xf3]);
    }
    s.push(0x85);
    for c in 0..channels {
        let low = lfe == Some(c);
        s.push(0x83);
        let mut v = vec![if low { 11 } else { 8 }, 0x2f];
        for i in 0..if low { 120 } else { 480 } {
            v.extend(sample(c, i).to_be_bytes());
        }
        tag(&mut s, 0x41, &v);
        s.push(0xc3);
    }
    s.extend([0xc5, 0xc0 + half]);
    if half == 2 {
        s.extend([0xc5, 0xc0, 0xc5, 0xc4]);
    }
    if s.len() % 2 == 1 {
        s.push(0);
    }
    s
}
pub fn frame(a: &[u8], b: &[u8]) -> Vec<u8> {
    frame_after(&HEADER, a, b)
}
pub fn frame_after(header: &[u8], a: &[u8], b: &[u8]) -> Vec<u8> {
    let words = |s: &[u8]| (s.len() as u16 / 2).to_be_bytes();
    let second = [&words(b), b].concat();
    let mut out = header.to_vec();
    out.extend(check(&[&header[2..], &words(a)].concat()));
    out.extend(words(a));
    out.extend(a);
    out.extend(check(a));
    out.extend(&second);
    out.extend(check(&second));
    out
}
/// What Windows' encoder wrote about 12 beds and 20 objects at rest in front,
/// in the silence at the start of our recording (ADR 0049).
pub const SILENT_METADATA: [u8; 130] = [
    0x0a, 0xc1, 0x00, 0x3d, 0x8f, 0x80, 0x28, 0x97, 0xf3, 0x10, 0xae, 0xc0, 0x01, 0xd6, 0x1f, 0x37,
    0xcd, 0xf3, 0x7c, 0xdf, 0x37, 0xcd, 0xf3, 0x7c, 0xdf, 0x37, 0xcd, 0xf3, 0x7c, 0xdf, 0xf8, 0xd8,
    0x04, 0x0d, 0xff, 0x9f, 0xa0, 0x40, 0xdf, 0xfb, 0x18, 0x04, 0x0d, 0xfc, 0x7e, 0xa8, 0x40, 0xdf,
    0x7f, 0xe8, 0x04, 0x0d, 0xf3, 0x7e, 0xa8, 0x40, 0xdf, 0x03, 0x18, 0x04, 0x0d, 0xf0, 0x1f, 0xa0,
    0x40, 0xdf, 0x00, 0xd8, 0x04, 0x0d, 0xf3, 0x40, 0xa8, 0x40, 0xdf, 0x7c, 0x08, 0x04, 0x0d, 0xfc,
    0x40, 0xa8, 0x40, 0xdf, 0xf8, 0xd8, 0x04, 0x0d, 0xff, 0x9f, 0xa0, 0x40, 0xdf, 0xfb, 0x18, 0x04,
    0x0d, 0xfc, 0x7e, 0xa8, 0x40, 0xdf, 0x7f, 0xe8, 0x04, 0x0d, 0xf3, 0x7e, 0xa8, 0x40, 0xdf, 0x03,
    0x18, 0x04, 0x0d, 0xf0, 0x1f, 0xa0, 0x40, 0x0a, 0xaa, 0xc0, 0x18, 0x03, 0x00, 0x60, 0x00, 0x00,
    0x85, 0x60,
];
pub fn payload() -> Vec<u8> {
    let m = metadata([1., 0., 0.], true);
    let part = |h| {
        section(h, Some(&m), 32, Some(3), |c, i| {
            if c == 0 {
                4096
            } else if c == 3 && i == 119 {
                16384
            } else {
                0
            }
        })
    };
    frame(&part(1), &part(2))
}
pub fn wire() -> Vec<u8> {
    let mut v = Vec::new();
    bitstream::frame_burst(bitstream::DataType::Mat, &payload(), 61440, &mut v);
    v
}
