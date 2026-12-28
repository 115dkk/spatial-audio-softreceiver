//! Invented headers, using TS 103 420 §5.5 and the shipped Evolution reader.
use super::*;
use decode::mat_objects::{evolution_at, payload_at};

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
const DELAY: usize = 960;
const OFFSET: usize = 17;
fn packet(
    states: &[probe::ObjectState],
    bit: usize,
    cube: bool,
    beds: bool,
) -> (Vec<u8>, usize, usize) {
    let mut body = Bits::default();
    body.put(1, 1); // discard unknown
    body.put(2, 2);
    body.put(OFFSET, 5); // explicit sample offset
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
#[test]
fn mixed_bed_and_dynamic_count_extension() {
    let states = [probe::ObjectState {
        position: [1., 0., 0.],
        volume: 1.,
        ..Default::default()
    }; 20];
    let (b, _, _) = packet(&states, 51, true, true);
    let m = evolution_at(&b, 51).unwrap();
    assert_eq!((m.object_count, m.beds, m.dynamic), (32, 12, 20));
    assert!(
        m.updates[0].objects[..12]
            .iter()
            .all(|u| u.active && u.position.is_none())
    );
    assert!(
        m.updates[0].objects[12..]
            .iter()
            .all(|u| u.position == Some([1., 0.5, 0.]))
    );
}
#[test]
fn trial_readers_reject_truncated_frames_and_payloads() {
    let states = [probe::ObjectState {
        position: [0.2, 0.3, -0.8],
        volume: 0.5,
        ..Default::default()
    }; 3];
    for bit in 0..8 {
        let (b, bare, bits) = packet(&states, bit, false, false);
        let m = evolution_at(&b, bit).expect("framed");
        assert_eq!(
            (m.key_id, m.protection_bytes, m.bits),
            (Some(2), [1, 0], bits)
        );
        assert_eq!(m.dynamic, 3);
        assert_eq!((m.updates[0].sample_offset, m.updates[0].ramp), (17, 512));
        assert!((m.updates[0].objects[0].gain - 0.501).abs() < 0.002);
        let p = payload_at(&b, bare).expect("bare");
        let mut damaged = b.clone();
        let last = bare + p.bits - 1;
        damaged[last / 8] |= 1 << (7 - last % 8);
        assert!(payload_at(&damaged, bare).is_none());
        assert!(evolution_at(&damaged, bit).is_none());
        for end in 0..b.len() {
            assert!(evolution_at(&b[..end], bit).is_none());
            if end * 8 < bare + p.bits {
                assert!(payload_at(&b[..end], bare).is_none());
            }
        }
    }
}

fn capture(n: usize, ticks: usize, bit: usize, cube: bool, noise: bool) -> (Vec<Frame>, Truth) {
    let full = n == 34;
    let statics = if full { 14 } else { 0 };
    let (_, mut truth) = synthetic(&Layout::planar(), 0);
    truth.requested_seconds = ticks as f64 / 50.;
    truth.objects = (0..n)
        .map(|i| ProbeObject {
            kind: match (full, i) {
                (true, 3) => "AudioObjectType_LowFrequency".into(),
                (true, 12) => "AudioObjectType_StereoLeft".into(),
                (true, 13) => "AudioObjectType_StereoRight".into(),
                (_, i) if i < statics => format!(
                    "AudioObjectType_{}",
                    [
                        "FrontLeft",
                        "FrontRight",
                        "FrontCenter",
                        "LowFrequency",
                        "SideLeft",
                        "SideRight",
                        "BackLeft",
                        "BackRight",
                        "TopFrontLeft",
                        "TopFrontRight",
                        "TopBackLeft",
                        "TopBackRight"
                    ][i]
                ),
                _ => format!("dynamic_{}", i - statics),
            },
            static_position: (i < statics).then_some([0., 0., -1.]),
            audio_object_type: if i < statics { 2 } else { 1 },
            seed: probe::seed(i, n),
        })
        .collect();
    let signals: Vec<_> = truth.objects.iter().map(|o| sequence(o.seed).0).collect();
    // Independent short Blackman FIR, not the analyzer's Hann reference.
    // A non-multiple of four checks the decimation phase as well as the lag.
    let low_solo: Vec<i16> = if full {
        let start = probe::solo_start(3) as usize;
        let taps: Vec<_> = (-192..=192)
            .map(|j| {
                let t = std::f64::consts::PI * f64::from(j);
                let sinc = if j == 0 { 0.125 } else { (t / 8.).sin() / t };
                sinc * (0.42 + 0.5 * (t / 192.).cos() + 0.08 * (t / 96.).cos())
            })
            .collect();
        (0..24000)
            .step_by(4)
            .map(|k| {
                let x = taps
                    .iter()
                    .enumerate()
                    .map(|(j, &h)| {
                        let t = k + j as i32 - 192 - 37;
                        if (0..24000).contains(&t) {
                            h * signals[3][(start + t as usize) % probe::PERIOD]
                        } else {
                            0.
                        }
                    })
                    .sum::<f64>();
                (x * 32768.).round() as i16
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut random = 777u32;
    let mut frames = Vec::new();
    for tick in 0..ticks {
        let mut content = Vec::new();
        for half in 0..2 {
            let t = tick * 960 + half * 480;
            let states = truth
                .objects
                .iter()
                .enumerate()
                .map(|(i, o)| probe::state(i, n, t as u64, o))
                .collect();
            truth.events.push(ProbeEvent {
                qpc: truth.start_qpc + t as u64 + 217,
                objects: states,
                frames: 480,
                available_dynamic: (n - statics) as u32,
            });
            let metadata = &truth.events[t.saturating_sub(DELAY) / 480].objects[statics..];
            let (mut header, _, _) = packet(metadata, bit + half * 8, cube, full);
            header.resize(176 + half * 8 + 2 * (tick % 3), 0);
            if noise {
                for b in &mut header {
                    random ^= random << 13;
                    random ^= random >> 17;
                    random ^= random << 5;
                    *b = random as u8;
                }
            }
            content.extend(header);
            for (i, signal) in signals.iter().enumerate() {
                if full && (i == 12 || i == 13) {
                    continue;
                }
                let low = full && i == 3;
                let mut head = if low {
                    [0xc3, 0x83, 0x41, 0x40, 0xf2, 11, 47]
                } else {
                    [0xc3, 0x83, 0x41, 0x43, 0xc2, 8, 47]
                };
                if t as u64 >= probe::together_start(n) {
                    head[6] += (tick % 2) as u8;
                }
                content.extend(head);
                let vol = truth.events.last().unwrap().objects[i].volume;
                for k in (0..480).step_by(if low { 4 } else { 1 }) {
                    if low
                        && (probe::solo_start(i)..probe::solo_start(i + 1))
                            .contains(&((t + k) as u64))
                    {
                        content.extend(
                            low_solo[(t + k - probe::solo_start(i) as usize) / 4].to_be_bytes(),
                        );
                        continue;
                    }
                    let sample = if probe::audible(i, n, (t + k) as u64) {
                        signal[(t + k) % probe::PERIOD]
                    } else {
                        0.
                    };
                    content.extend(((sample * 32768. * f64::from(vol)) as i16).to_be_bytes());
                }
            }
        }
        content.extend([0xc3, 0xc5, 0xc2, 0xc5, 0xc0, 0xc5, 0xc4, 0, 0x21, 0x66]);
        frames.push(Frame {
            index: tick,
            qpc: truth.start_qpc + (tick * 960) as u64,
            signature: Signature {
                pc: 22,
                payload_bytes: content.len(),
                start: false,
                middle: false,
                end: false,
            },
            truehd: false,
            epoch: 1,
            content,
        });
    }
    (frames, truth)
}
#[test]
fn two_halves_find_unaligned_evolution_permutation_and_delay() {
    for (bit, cube) in [(48, false), (51, true)] {
        let (frames, truth) = capture(3, 450, bit, cube, false);
        let result = analyze(&frames, &truth);
        let m = &result.metadata;
        assert!(
            m.confirmed,
            "{:?} {:?} {:?}",
            m.selected, m.delay, m.matches
        );
        assert_eq!(m.sampled.len(), 40);
        assert_eq!(m.decoded.len(), 900);
        assert_eq!(m.cube, cube);
        assert_eq!(m.delay, Some((DELAY + OFFSET) as i64));
        assert_eq!(m.selected.len(), 2);
        for (half, key) in m.selected.iter().enumerate() {
            assert_eq!(key.bit, bit + half * 8);
            assert_eq!(key.syntax, objects::Syntax::Evolution);
        }
        for (i, row) in m.matches.iter().enumerate() {
            assert_eq!(row.probe, Some(2 - i));
            assert!(row.max_error.unwrap() < 0.035);
            assert!(row.r[3].unwrap() > 0.99);
        }
        assert_eq!(m.examples.len(), 15);
        assert!(
            result
                .records
                .patterns
                .iter()
                .any(|p| !p.silent && p.count == 6 && p.masked.ends_with(".."))
        );
    }
}
#[test]
fn bare_payload_survives_a_missing_envelope() {
    let (mut frames, truth) = capture(3, 270, 51, false, false);
    for f in &mut frames {
        let layout = records::Layout::observe(&f.content).unwrap();
        for (half, gap) in layout.gaps.iter().take(2).enumerate() {
            // Erase just the frame header, including the payload id and size.
            let end = 51 + half * 8 + 24;
            for i in 0..end {
                f.content[gap.offset + i / 8] &= !(1 << (7 - i % 8));
            }
        }
    }
    let refs: Vec<_> = frames.iter().collect();
    let layouts: Vec<_> = frames
        .iter()
        .map(|f| records::Layout::observe(&f.content))
        .collect();
    let m = objects::search(
        &refs,
        &layouts,
        &Clocks(BTreeMap::from([(1, 0)])),
        &truth,
        0,
    );
    assert!(m.confirmed);
    assert_eq!(m.selected.len(), 2);
    assert!(
        m.selected
            .iter()
            .all(|key| key.syntax == objects::Syntax::Bare && key.bit == 75 + key.half * 8)
    );
}
#[test]
fn random_headers_do_not_confirm_object_metadata() {
    let (frames, truth) = capture(3, 80, 27, false, true);
    let refs: Vec<_> = frames.iter().collect();
    let layouts: Vec<_> = frames
        .iter()
        .map(|f| records::Layout::observe(&f.content))
        .collect();
    let m = objects::search(&refs, &layouts, &Clocks::default(), &truth, 0);
    assert_eq!(m.sampled.len(), 40);
    assert!(!m.confirmed && m.selected.is_empty());
    let result = Analysis {
        frames: 80,
        metadata: m,
        ..Analysis::default()
    };
    assert!(
        report::render(&result, Language::En)
            .contains(ssr_i18n::replay::mat_trial_no(Language::En))
    );
}
#[test]
#[ignore = "80 s synthetic capture with two OAMD updates per burst; run in release"]
fn two_half_four_thousand_frame_budget() {
    let (frames, truth) = capture(34, 4000, 51, true, false);
    let mut stream = Vec::with_capacity(4000 * 61440);
    for f in frames {
        bitstream::frame_burst(bitstream::DataType::Mat, &f.content, 61440, &mut stream);
    }
    let bytes = dump(&stream, &truth);
    drop(stream);
    let input = serde_json::to_vec(&truth).unwrap();
    let start = std::time::Instant::now();
    let parsed = serde_json::from_slice(&input).unwrap();
    let a = analyze_dump(&bytes, &parsed).unwrap();
    let text = report::render(&a, Language::En);
    let json = serde_json::to_vec_pretty(&a).unwrap();
    let elapsed = start.elapsed();
    eprintln!(
        "4000 bursts x 34 objects, {} cores: {elapsed:?}, {} lines, {} JSON bytes",
        thread::available_parallelism().unwrap(),
        text.lines().count(),
        json.len()
    );
    assert_eq!(a.metadata.decoded.len(), 8000);
    assert!(a.metadata.confirmed);
    assert_eq!(a.metadata.delay, Some((DELAY + OFFSET) as i64));
    assert_eq!(a.metadata.examples.len(), 30);
    assert_eq!(a.records.stereo, [(12, 0, 1500000), (13, 0, 1500000)]);
    assert_eq!(a.records.lfe.len(), 5);
    let best = &a.records.lfe[0];
    assert_eq!((best.cutoff, best.lag), (3000, 37));
    assert!(best.r > 0.99);
    assert_eq!(a.metadata.matches.len(), 32);
    assert!(
        a.metadata.matches[..12]
            .iter()
            .enumerate()
            .all(|(i, m)| m.probe == Some(i))
    );
    assert!(
        a.metadata.matches[12..]
            .iter()
            .enumerate()
            .all(|(i, m)| m.probe == Some(33 - i))
    );
    assert!((a.records.levels[1].mean - 0.5).abs() < 0.01);
    assert!(text.lines().count() <= 400 && elapsed.as_secs() < 180);
}
