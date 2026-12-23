#![forbid(unsafe_code)]

use screen_fixtures::snapshot;
use screen_model::{Controller, Tab, Tone, format::*, power::*, status::*};
use ssr_types::{
    BitstreamCodec, BitstreamFormat, OutputMode, PcmFormat, SampleType, SourceFormat,
    app::{Language, Skin},
    status::{ChainErrorCounts, ChainErrorKind, UnsupportedReason},
};
const LANGS: [Language; 2] = [Language::Ko, Language::En];

#[test]
fn numbers_follow_the_original_rounding_and_spacing() {
    for (value, digits) in [
        (12.44, "12.4"),
        (-37.5, "-37.5"),
        (-0.04, "0.0"),
        (-0.05, "0.0"),
        (-0., "0.0"),
        (-1.25, "-1.2"),
        (1.25, "1.3"),
        (-1.251, "-1.3"),
    ] {
        assert_eq!(one_decimal(value), digits);
    }
    assert_eq!(signed(-3.5), "−3.5");
    assert_eq!(signed(0.01), "0.0");
    assert_eq!(signed(2.), "+2.0");
    for (hz, expected) in [
        (48000, "48"),
        (44100, "44.1"),
        (48250, "48.3"),
        (48750, "48.8"),
        (48001, "48.0"),
    ] {
        assert_eq!(describe_rate(hz), format!("{expected}\u{a0}kHz"));
    }
    assert_eq!(count(0), "0");
    assert_eq!(count(999), "999");
    assert_eq!(count(1204), "1,204");
    assert_eq!(rounded_count(1203.5), "1,204");
    assert_eq!(rounded_count(-1203.5), "-1,203");
    assert_eq!(count(u64::MAX), "18,446,744,073,709,551,615");
}

#[test]
fn pcm_and_carrier_do_not_confuse_container_and_encoded_fields() {
    for lang in LANGS {
        let t = ssr_i18n::screen_text(lang, Skin::Standard);
        let mut p = PcmFormat {
            channels: 2,
            sample_rate: 44100,
            bits_per_sample: 32,
            valid_bits: 24,
            sample_type: SampleType::Int,
            channel_mask: 3,
        };
        assert_eq!(
            describe_format(t, Some(SourceFormat::Pcm(p))),
            format!("PCM {} 44.1{NBSP}kHz int24/32", (t.format.channels)(&2))
        );
        p.valid_bits = 0;
        assert_eq!(describe_samples(&p), "int32");
        assert_eq!(describe_carrier(t, Some(SourceFormat::Pcm(p))), None);
        assert_eq!(describe_carrier(t, None), None);
        assert_eq!(describe_format(t, None), t.status.no_input);
        let mut b = BitstreamFormat {
            codec: BitstreamCodec::Eac3Joc,
            container_channels: 2,
            container_rate: 192000,
            encoded_rate: 48000,
            encoded_channels: 6,
        };
        let f = Some(SourceFormat::Bitstream(b));
        assert_eq!(
            describe_format(t, f),
            format!("DD+ JOC {} 48{NBSP}kHz", (t.format.channels)(&6))
        );
        assert_eq!(
            describe_carrier(t, f).unwrap(),
            format!(
                "{} {} 192{NBSP}kHz",
                t.format.container,
                (t.format.channels)(&2)
            )
        );
        b.encoded_rate = 0;
        b.encoded_channels = 0;
        b.codec = BitstreamCodec::Mat21;
        assert_eq!(describe_bitstream(t, &b), "MAT 2.1");
        for (codec, label) in [
            (BitstreamCodec::TrueHd, "TrueHD"),
            (BitstreamCodec::Ac3, "AC-3"),
            (BitstreamCodec::Dts, "DTS"),
        ] {
            assert_eq!(codec_name(t, codec), label);
        }
        assert_eq!(
            codec_name(t, BitstreamCodec::Other(0xabc)),
            (t.format.other_codec)(&"0x00000abc")
        );
        for (r, label) in [
            (UnsupportedReason::Format, t.unsupported.format),
            (UnsupportedReason::SourceRate, t.unsupported.source_rate),
            (UnsupportedReason::DirectLayout, t.unsupported.direct_layout),
        ] {
            assert_eq!(describe_unsupported(t, r), label);
        }
    }
}

#[test]
fn chain_counts_keep_identity_and_break_ties_by_name() {
    use ChainErrorKind::*;
    let counts = ChainErrorCounts::from_fn(|k| match k {
        MissingDirectLayout => 41,
        DecoderBehind | CorruptPayload => 2,
        _ => 0,
    });
    assert_eq!(chain_error_total(&counts), 45);
    for lang in LANGS {
        let t = ssr_i18n::screen_text(lang, Skin::Standard);
        let entries = chain_error_entries(t, &counts);
        assert_eq!(
            entries.iter().map(|e| e.kind).collect::<Vec<_>>(),
            [MissingDirectLayout, CorruptPayload, DecoderBehind]
        );
        assert_eq!(entries[0].label, t.chain_error_kinds.missing_direct_layout);
        assert_eq!(entries[1].label, t.chain_error_kinds.corrupt_payload);
        assert_eq!(
            chain_error_entries(t, &ChainErrorCounts::from_fn(|_| 1)).len(),
            12
        );
    }
}

#[test]
fn live_inputs_and_meter_groups_use_the_latest_frame() {
    for lang in LANGS {
        let mut ctrl = Controller::new(snapshot("running", lang).unwrap(), Tab::Status);
        let m = ctrl.moment();
        let t = m.t;
        let s = &m.snapshot;
        let mut e = s.engine.clone().unwrap();
        let rows = input_rows(&m);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].name, t.names.endpoint_main);
        assert_eq!(
            rows[0].format,
            format!("PCM {} 48{NBSP}kHz float32", (t.format.channels)(&8))
        );
        assert_eq!(rows[0].volume.as_deref(), Some("-6.0\u{a0}dB"));
        assert_eq!(
            rows[0].error_total.as_deref(),
            Some(t.status.chain_errors_none)
        );
        assert!(rows[1].format.starts_with("DD+ "));
        assert!(
            rows[1]
                .carrier
                .as_ref()
                .unwrap()
                .starts_with(t.format.container)
        );
        assert_eq!(rows[1].errors[0].kind, ChainErrorKind::DecoderBehind);
        assert_eq!(
            rows[2].format,
            format!(
                "{} {} 96{NBSP}kHz int24",
                t.format.direct,
                (t.format.channels)(&12)
            )
        );
        assert_eq!(
            rows[2].volume.as_ref().unwrap(),
            &format!("{} (0.0{NBSP}dB)", t.status.muted)
        );
        assert_eq!(rows[2].unsupported, Some(t.unsupported.direct_layout));
        assert_eq!(rows[2].error_total.as_deref(), Some("41"));
        let [a, b, c, d] = meter_groups(t, s, &e);
        assert_eq!(
            [a.title, b.title, c.title, d.title],
            [
                t.status.health,
                t.status.latency,
                t.status.output_settings,
                t.status.details
            ]
        );
        assert_eq!(a.rows[2].value, "2");
        assert_eq!(a.rows[0].unit, t.meters.times);
        assert_eq!(
            b.rows.iter().map(|r| r.value.as_str()).collect::<Vec<_>>(),
            ["12.4", "18.9", "9.6"]
        );
        assert_eq!(b.rows[0].unit, t.meters.ms);
        assert_eq!(c.rows[0].value, t.meters.exclusive);
        assert_eq!(
            c.rows[2].value,
            format!("{} · -37.5{NBSP}{}", t.meters.asrc, t.meters.ppm)
        );
        assert_eq!(d.rows[0].unit, t.meters.bytes);
        assert_eq!(d.epochs.len(), 3);
        assert_eq!(d.epochs[0].value, "3");
        assert_eq!(stability(t, &e).tone, Tone::Warning);
        e.underruns = 0;
        assert_eq!(stability(t, &e).label, t.status.health_clean);
        e.latency.samples = 0;
        e.endpoints[1].format = None;
        e.output_rate = 0;
        assert_eq!(meter_groups(t, s, &e)[1].rows[0].value, "-");
        assert_eq!(describe_output_format(t, &e), "-");
        e.output_mode = OutputMode::KernelStreaming;
        assert_eq!(describe_output_mode(t, &e), t.meters.kernel_streaming);
        e.output_ks_fallback = true;
        assert_eq!(describe_output_mode(t, &e), t.meters.ks_fell_back);
        e.output_fell_back = true;
        assert_eq!(describe_output_mode(t, &e), t.meters.fell_back);
        e.output_mix_channels = 6;
        assert_eq!(describe_output_mode(t, &e), (t.meters.fell_back_mix)(&6));
        ctrl.meter(e);
        let rows = input_rows(&ctrl.moment());
        assert!(rows[1].idle);
        assert_eq!(rows[1].carrier, None);
        assert_eq!(input_row(t, 0, None, None).format, t.status.engine_off);
        ctrl.show(snapshot("ready", lang).unwrap());
        assert!(input_rows(&ctrl.moment()).is_empty());
        ctrl.show(snapshot("running-apps", lang).unwrap());
        let m = ctrl.moment();
        assert!(input_rows(&m).is_empty());
        let d = &meter_groups(t, &m.snapshot, m.engine.as_deref().unwrap())[3];
        assert_eq!(d.epochs.len(), 2);
        assert_eq!(d.epochs[1].label, t.entrance.lanes[1]);
    }
}

#[test]
fn asio_waits_attaches_warns_and_reports_verbatim_faults() {
    for lang in LANGS {
        let mut ctrl = Controller::new(snapshot("ready", lang).unwrap(), Tab::Status);
        let t = ctrl.text();
        assert_eq!(asio_row(&ctrl.moment()), None);
        let mut s = snapshot("running", lang).unwrap();
        s.asio.enabled = false;
        ctrl.show(s);
        assert!(asio_row(&ctrl.moment()).is_none());
        ctrl.show(snapshot("running", lang).unwrap());
        let waiting = asio_row(&ctrl.moment()).unwrap();
        assert_eq!(waiting.client.label, t.status.asio_waiting);
        assert!(waiting.details.is_none());
        for (name, tone, signal) in [
            ("running-asio", Tone::On, Signal::Sound),
            ("running-asio-clock-fault", Tone::Warning, Signal::Idle),
            ("running-asio-fault", Tone::Error, Signal::None),
        ] {
            let mut e = snapshot(name, lang).unwrap().engine.unwrap();
            assert_eq!(signals(Some(&e), &[])[ASIO_LANE], signal);
            ctrl.meter(e.clone());
            let row = asio_row(&ctrl.moment()).unwrap();
            assert_eq!(row.client.tone, tone);
            let a = e.asio.as_mut().unwrap();
            if tone == Tone::Error {
                assert_eq!(row.client.label, t.status.asio_failed);
                assert_eq!(row.fault, a.fault_reason);
                assert!(row.details.is_none() && row.warning.is_none());
                continue;
            }
            assert_eq!(row.client.label, "reaper.exe");
            let d = row.details.unwrap();
            assert_eq!(d.rate, "48\u{a0}kHz");
            if tone == Tone::Warning {
                assert_eq!(row.warning, Some(t.status.asio_clock_fault));
                assert_eq!(d.underruns, (t.status.asio_underruns)(&37));
                assert_eq!(d.buffer, (t.status.asio_buffer)(&128, &"2.7"));
            } else {
                assert_eq!(d.layout, format!("7.1.4 ({})", (t.format.channels)(&12)));
                assert_eq!(d.buffer, (t.status.asio_buffer)(&256, &"5.3"));
            }
            a.sample_rate = 0;
            a.client_exe.clear();
            let unknown = asio_line(t, Some(a));
            assert_eq!(unknown.client.label, "-");
            assert_eq!(unknown.details.unwrap().rate, "-");
        }
    }
}
