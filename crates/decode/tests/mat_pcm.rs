#![forbid(unsafe_code)]

#[path = "support/mat_pcm.rs"]
mod fixture;
use decode::{DecodeConfig, DecodeError, MatPart, mat::*};
use fixture::*;
use ssr_types::{
    ObjectRole, Position, SceneSource, Speaker, windows_position_to_room, windows_room_to_direction,
};

#[test]
fn mat_pcm_observed_header_and_section_heads() {
    let part = |h| section(h, Some(&SILENT_METADATA), 32, Some(3), |_, _| 0);
    let mut bytes = frame(&part(1), &part(2));
    assert_eq!(bytes.len(), 60782);
    assert_eq!(&bytes[..22], &HEADER);
    assert_eq!(&bytes[22..26], &[0x99, 0xe2, 0x3b, 0x51]);
    assert_eq!(first_section(&bytes).unwrap(), 26..30396);
    assert_eq!(
        &bytes[26..39],
        &[0x81, 4, 1, 0x80, 0x11, 4, 0x82, 4, 0x78, 0, 6, 0x40, 0x82]
    );
    assert_eq!(&bytes[169..176], &[0x85, 0x83, 0x41, 0x43, 0xc2, 8, 0x2f]);
    assert_eq!(&bytes[1136..1138], &[0xc3, 0x83]);
    assert_eq!(&bytes[30393..30396], &[0xc3, 0xc5, 0xc1]);
    assert_eq!(&bytes[30398..30403], &[0x3b, 0x56, 0x82, 4, 1]);
    assert_eq!(
        &bytes[60772..60780],
        &[0xc3, 0xc5, 0xc2, 0xc5, 0xc0, 0xc5, 0xc4, 0]
    );
    // With the recorded metadata the frame is the recorded one to the last
    // byte, so its checks have to be the recorded checks.
    assert_eq!(&bytes[30396..30398], &[0x17, 0xb4]);
    assert_eq!(&bytes[60780..], &[0x21, 0x66]);
    let sections = parse(&bytes).unwrap();
    for s in sections {
        assert_eq!(s.channels().len(), 32);
        assert_eq!(s.channels()[3].len(), 240);
        assert_eq!(s.metadata.unwrap().len(), 130);
    }
    // The other observed length ends in a single zero after C1. Use a
    // shorter dummy metadata value followed by both extra tags.
    let mut first = section(1, Some(&[0; 127]), 32, Some(3), |_, _| 0);
    first.splice(140..140, [0x11, 1, 0, 4, 1, 0x80]);
    let padded = frame(&first, &part(2));
    assert_eq!(first_section(&padded).unwrap(), 26..30400);
    assert_eq!(&padded[30396..30400], &[0xc3, 0xc5, 0xc1, 0]);
    parse(&padded).unwrap();
    for (length, check) in [
        (0x3b58u16, 0x99d4u16),
        (0x3b59, 0x19d1),
        (0x3b5a, 0x19db),
        (0x3b53, 0x19ed),
    ] {
        bytes[22..24].copy_from_slice(&check.to_be_bytes());
        bytes[24..26].copy_from_slice(&length.to_be_bytes());
        assert!(first_check_ok(&bytes));
    }
}
/// The first four bursts of our recording, up to the first section: the header
/// is a word shorter in two of them. The payload of three is 61,424 bytes, so
/// bytes behind the last check must not make a frame unreadable.
#[test]
fn mat_pcm_first_bursts_of_a_stream() {
    const START: [[u8; 10]; 4] = [
        [0x11, 2, 0x4f, 0x00, 7, 3, 0x28, 0x97, 0xf3, 0x85],
        [0x11, 2, 0x4f, 0x80, 7, 3, 0x28, 0x97, 0xf3, 0x85],
        [4, 0x81, 4, 0x78, 0, 7, 3, 0x28, 0x97, 0xf3],
        [4, 0x81, 4, 0x78, 0, 7, 3, 0x28, 0x97, 0xf3],
    ];
    let checks: [(u16, u16); 4] = [
        (0x1217, 0x3b4b),
        (0xa200, 0x3b4e),
        (0xd921, 0x3b4e),
        (0x597e, 0x3b54),
    ];
    for (i, (tail, (check, words))) in START.iter().zip(checks).enumerate() {
        let mut header = vec![7, 0x9e, 0, 8, 0x84, 1, 1, 2, 0x85, 0x80];
        if i >= 2 {
            header[3] = 9;
            header.push(0x11);
        }
        header.extend(tail);
        if i >= 2 {
            header.push(0x85);
        }
        let mut seen = header.clone();
        seen.extend(check.to_be_bytes());
        seen.extend(words.to_be_bytes());
        assert!(starts_as_pcm(&seen) && first_check_ok(&seen), "burst {i}");

        let part = |h| section(h, Some(&SILENT_METADATA), 32, Some(3), |_, _| 0);
        let mut bytes = frame_after(&header, &part(1), &part(2));
        let exact = bytes.len();
        bytes.resize(61_424, 0);
        assert_eq!(first_section(&bytes).unwrap().start, header.len() + 4);
        assert!(parse(&bytes[..exact]).is_ok() && parse(&bytes).is_ok());
        let mut decoded = MatPcmDecoded::default();
        let mut front = MatPcmFront::new();
        front.decode(MatPart::Whole, &bytes, &mut decoded).unwrap();
        assert_eq!(decoded.frames(), 960);
    }
}
#[test]
fn mat_pcm_truncations_mutations_and_contradictions() {
    let mut data = payload();
    for end in 0..data.len() {
        assert!(parse(&data[..end]).is_err());
    }
    let mut state = 13u32;
    for _ in 0..20_000 {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let i = state as usize % data.len();
        let old = data[i];
        data[i] ^= (state >> 24) as u8 | 1;
        let _ = parse(&data);
        data[i] = old;
    }
    data[22] ^= 1;
    assert!(matches!(
        parse(&data),
        Err(DecodeError::Corrupt { codec: CODEC, .. })
    ));
    data[22] ^= 1;
    let i = data
        .windows(4)
        .position(|v| v == [0x83, 0x41, 0x43, 0xc2])
        .unwrap();
    for at in [i + 4, 40_000] {
        data[at] ^= 1;
        assert!(matches!(
            parse(&data),
            Err(DecodeError::Corrupt { codec: CODEC, .. })
        ));
        data[at] ^= 1;
    }
    data[i + 4] = 99;
    assert!(matches!(
        Section::parse(&data[first_section(&data).unwrap()]),
        Err(DecodeError::Unsupported { codec: CODEC, .. })
    ));
    assert!(walk(&[0x81, 1, 4, 1], |_| {}).is_err());
    assert!(walk(&[0, 0x81], |_| {}).is_err());
    let mut records = Vec::new();
    walk(&[0xfe, 0x22, 1, 0xee, 0], |v| records.push(v)).unwrap();
    assert_eq!(records, [Record::Marker(0xfe), Record::Tag(0x22, &[0xee])]);
    let m = metadata([0., 0., 0.], true);
    let part = |n, lfe| section(1, Some(&m), n, lfe, |_, _| 0);
    let mut front = MatPcmFront::new();
    let mut decoded = MatPcmDecoded::default();
    for bad in [part(31, Some(3)), part(32, None), part(32, Some(2))] {
        let data = frame(&part(32, Some(3)), &bad);
        assert!(matches!(
            front.decode(MatPart::Whole, &data, &mut decoded),
            Err(DecodeError::Corrupt { codec: CODEC, .. })
        ));
        let mut n = 0;
        let mut back = MatPcmBack::new(DecodeConfig::default());
        assert!(back.place(&decoded, 1, 1, &mut |s| n += s.frames).is_err());
        assert_eq!(n, 480);
        assert_eq!(back.layout().source, SceneSource::None);
    }
}
#[test]
fn mat_pcm_samples_beds_lfe_and_raw_rooms() {
    let m = metadata([1., 0., 0.], true);
    let part = |h, meta| {
        section(h, meta, 32, Some(3), |c, i| {
            if c == 3 {
                if h == 1 && i == 119 { 16384 } else { 0 }
            } else {
                (c * 1000 + i) as i16
            }
        })
    };
    let data = frame(&part(1, Some(&m)), &part(2, None));
    let mut front = MatPcmFront::new();
    let mut decoded = MatPcmDecoded::default();
    let mut back = MatPcmBack::new(DecodeConfig {
        max_frames: 127,
        ..Default::default()
    });
    front.decode(MatPart::Whole, &data, &mut decoded).unwrap();
    assert_eq!(decoded.frames(), 960);
    let mut lfe = Vec::new();
    back.place(&decoded, 17, 4, &mut |s| {
        assert_eq!((s.source_qpc, s.epoch), (17, 4));
        assert_eq!(s.objects.len(), 31);
        assert_eq!(s.objects[0].position, Speaker::L.position().unwrap());
        assert_eq!(s.objects[11].position, Position::new(1., 1., 0.));
        for (j, o) in s.objects.iter().enumerate() {
            let c = j + usize::from(j >= 3);
            for (i, &x) in o.signal.iter().enumerate() {
                assert_eq!(x, (1000 * c + (lfe.len() + i) % 480) as f32 / 32768.);
            }
        }
        lfe.extend_from_slice(s.lfe.unwrap());
    })
    .unwrap();
    assert_eq!(lfe.len(), 960);
    assert_eq!(
        lfe.iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0,
        476 + LFE_DELAY
    );
    assert_eq!(back.layout().source, SceneSource::MatPcm);
    assert_eq!(back.layout().roles[11], ObjectRole::Dynamic);
    assert_eq!(back.layout().room[11], Some([1., 0., 0.]));
    let cold = frame(&part(1, None), &part(2, None));
    front.reset();
    front.decode(MatPart::Whole, &cold, &mut decoded).unwrap();
    assert_eq!(decoded.skipped_sections(), 2);
    back.place(&decoded, 18, 5, &mut |_| panic!()).unwrap();
    assert_eq!(back.layout().source, SceneSource::None);
}
#[test]
fn mat_pcm_ramps_and_epoch_changes() {
    let make = |x| {
        let m = metadata([x, 0., 0.], false);
        section(1, Some(&m), 1, None, |_, _| -32768)
    };
    let bytes = frame(&make(0.), &make(1.));
    let mut front = MatPcmFront::new();
    let mut decoded = MatPcmDecoded::default();
    let mut back = MatPcmBack::new(DecodeConfig::default());
    front.decode(MatPart::Whole, &bytes, &mut decoded).unwrap();
    let ramp = decoded.updates().next().unwrap().1;
    assert!(ramp > 0);
    for epoch in [1, 2] {
        let mut positions = Vec::new();
        back.place(&decoded, 99, epoch, &mut |scene| {
            assert_eq!(scene.objects[0].signal[0], -1.);
            positions.push((scene.frames, scene.objects[0].position.x));
        })
        .unwrap();
        assert_eq!(positions[0], (480, -1.));
        assert_eq!(positions[1].1, -1.);
        assert_eq!(positions.last().unwrap().1, -1. + 2. * 256. / ramp as f32);
        assert_eq!(back.layout().room[0], Some([1., 0., 0.]));
    }
    for az in (-180..180).step_by(5) {
        for el in [-75., -45., 0., 45., 75., 90.] {
            for metres in [0.25, 1., 4.] {
                let p = Position::from_angles(az as f32, el);
                let at = Position::new(p.x * metres, p.y * metres, p.z * metres);
                let r = windows_position_to_room(at);
                let d = windows_room_to_direction(r.x, r.y, r.z)
                    .direction()
                    .unwrap();
                for (a, b) in d.into_iter().zip(p.direction().unwrap()) {
                    assert!((a - b).abs() < 1e-5)
                }
            }
        }
    }
    assert_eq!(windows_room_to_direction(0.5, 0.5, 0.).direction(), None);
    // Pairs of what the probe asked for and what the recordings held: beside
    // the listener, far away, and far overhead. OAMD's steps are 1/31 and 1/15.
    for (at, room) in [
        ([-0.8604, 0.5002, 0.0977], [0.0000, 0.5581, 0.2800]),
        ([3.0504, 0.8939, -2.4282], [1.0000, 0.1000, 0.1467]),
        ([-0.2372, 3.9835, 0.2747], [0.4387, 0.5677, 1.0000]),
        ([0.2367, 0.9462, -0.2208], [0.7419, 0.2806, 0.9467]),
    ] {
        let [x, y, z]: [f32; 3] = at;
        let r = windows_position_to_room(Position::new(x, -z, y));
        for (a, b) in [r.x, r.y, r.z].into_iter().zip(room) {
            assert!((a - b).abs() < 0.02, "{at:?}: {r:?}");
        }
    }
}

#[test]
#[ignore = "local timing of synthetic 32-channel MAT PCM"]
fn mat_pcm_section_time() {
    let data = payload();
    let mut front = MatPcmFront::new();
    let mut decoded = MatPcmDecoded::default();
    let mut times = Vec::new();
    for _ in 0..4000 {
        let now = std::time::Instant::now();
        front.decode(MatPart::First, &data, &mut decoded).unwrap();
        times.push(now.elapsed().as_nanos());
    }
    times.sort_unstable();
    println!(
        "{} bytes, ns/section p50 {} p99 {}",
        data.len(),
        times[2000],
        times[3960]
    );
}

#[test]
fn mat_pcm_gain_quantization_and_shape_change() {
    use decode::mat_probe::ObjectState;
    let state = ObjectState {
        position: [0.4, 0.3, -1.],
        volume: 0.5,
        ..Default::default()
    };
    let m = packet_at(&[state], 0, false, false, 0).0;
    let first = section(
        1,
        Some(&metadata([0., 0., 0.], true)),
        32,
        Some(3),
        |_, _| 0,
    );
    let second = section(2, Some(&m), 1, None, |_, _| 8192);
    let mut front = MatPcmFront::new();
    let mut decoded = MatPcmDecoded::default();
    let mut back = MatPcmBack::new(DecodeConfig::default());
    front
        .decode(MatPart::Whole, &frame(&first, &second), &mut decoded)
        .unwrap();
    let mut count = 0;
    back.place(&decoded, 1, 1, &mut |s| {
        if count == 480 {
            assert!(s.lfe.is_none());
            assert_eq!(s.objects.len(), 1);
            let o = &s.objects[0];
            assert_eq!(o.signal[0], 0.25);
            assert!((o.gain - 0.5011872).abs() < 1e-5, "{}", o.gain);
            assert!((o.position.x - 0.4).abs() <= 1. / 62.);
            assert_eq!(o.position.y, 1.);
            assert!((o.position.z - 0.6).abs() <= 1. / 15. + 1e-6);
        }
        count += s.frames;
    })
    .unwrap();
    assert_eq!(count, 960);
    assert_eq!(back.layout().objects, 1);
}
