//! Names and numbers shared by the readouts.
use crate::Text;
use ssr_types::{
    BitstreamCodec, BitstreamFormat, PcmFormat, SampleType, SourceFormat,
    ports::OutputMode,
    status::{ChainErrorCounts, ChainErrorKind, ClockStatus, EngineStatus, UnsupportedReason},
};

/// Keep a number and its unit on one line.
pub const NBSP: &str = "\u{a0}";

/// Sample rate including the unit.
pub fn describe_rate(hz: u32) -> String {
    format!("{}{NBSP}kHz", rate_khz(hz))
}

/// Sample rate digits for a separate unit legend.
pub fn rate_khz(hz: u32) -> String {
    if hz.is_multiple_of(1000) {
        return (hz / 1000).to_string();
    }
    let khz = f64::from(hz) / 1000.;
    // Only quarter and three-quarter kHz are exact binary ties. Nudge
    // those toward the larger digit, as toFixed does instead of ties-to-even.
    let khz = if hz % 500 == 250 { khz.next_up() } else { khz };
    format!("{khz:.1}")
}

/// Sample representation, showing padding only when specified.
pub fn describe_samples(f: &PcmFormat) -> String {
    let bits = f.bits_per_sample;
    match f.sample_type {
        SampleType::Float => format!("float{bits}"),
        SampleType::Int if f.valid_bits == bits || f.valid_bits == 0 => format!("int{bits}"),
        SampleType::Int => format!("int{}/{bits}", f.valid_bits),
    }
}

/// Unknown codec identifiers retain all eight hex digits.
pub fn codec_name(t: &Text, codec: BitstreamCodec) -> String {
    let c = &t.codecs;
    match codec {
        BitstreamCodec::Ac3 => c.ac3,
        BitstreamCodec::Eac3 => c.eac3,
        BitstreamCodec::Eac3Joc => c.eac3_joc,
        BitstreamCodec::TrueHd => c.true_hd,
        BitstreamCodec::Mat20 => c.mat20,
        BitstreamCodec::Mat21 => c.mat21,
        BitstreamCodec::Dts => c.dts,
        BitstreamCodec::DtsHd => c.dts_hd,
        BitstreamCodec::Other(id) => return (t.format.other_codec)(&format!("0x{id:08x}")),
    }
    .into()
}

/// A zero mask is direct output, not a speaker assignment.
pub fn describe_pcm(t: &Text, f: &PcmFormat) -> String {
    let kind = if f.channel_mask == 0 {
        t.format.direct
    } else {
        t.format.pcm
    };
    format!(
        "{kind} {} {} {}",
        (t.format.channels)(&f.channels),
        describe_rate(f.sample_rate),
        describe_samples(f)
    )
}

/// Encoded channels and rate are optional, independent of the carrier.
pub fn describe_bitstream(t: &Text, f: &BitstreamFormat) -> String {
    let mut parts = vec![codec_name(t, f.codec)];
    if f.encoded_channels > 0 {
        parts.push((t.format.channels)(&f.encoded_channels));
    }
    if f.encoded_rate > 0 {
        parts.push(describe_rate(f.encoded_rate));
    }
    parts.join(" ")
}

/// What comes in, including the absence of a format.
pub fn describe_format(t: &Text, format: Option<SourceFormat>) -> String {
    match format {
        None => t.status.no_input.into(),
        Some(SourceFormat::Pcm(f)) => describe_pcm(t, &f),
        Some(SourceFormat::Bitstream(f)) => describe_bitstream(t, &f),
    }
}

/// The separate IEC 61937 transport line.
pub fn describe_carrier(t: &Text, format: Option<SourceFormat>) -> Option<String> {
    let SourceFormat::Bitstream(f) = format? else {
        return None;
    };
    Some(format!(
        "{} {} {}",
        t.format.container,
        (t.format.channels)(&f.container_channels),
        describe_rate(f.container_rate)
    ))
}

/// Why this input cannot be played.
pub fn describe_unsupported(t: &Text, reason: UnsupportedReason) -> &'static str {
    match reason {
        UnsupportedReason::Format => t.unsupported.format,
        UnsupportedReason::SourceRate => t.unsupported.source_rate,
        UnsupportedReason::DirectLayout => t.unsupported.direct_layout,
    }
}

/// JavaScript Math.round breaks ties toward positive infinity.
pub(crate) fn round(value: f64) -> f64 {
    if value - value.floor() >= 0.5 {
        value.ceil()
    } else {
        value.floor()
    }
}

/// A single decimal, suppressing negative zero after rounding.
pub fn one_decimal(value: impl Into<f64>) -> String {
    let rounded = round(value.into() * 10.) / 10.;
    if rounded == 0. {
        "0.0".into()
    } else {
        format!("{rounded:.1}")
    }
}

/// A signed pedal readout, with the typographic minus.
pub fn signed(value: impl Into<f64>) -> String {
    let digits = one_decimal(value);
    if let Some(rest) = digits.strip_prefix('-') {
        format!("−{rest}")
    } else if digits == "0.0" {
        digits
    } else {
        format!("+{digits}")
    }
}

/// Muting leaves the actual gain visible.
pub fn describe_volume(t: &Text, volume_db: f32, muted: bool) -> String {
    let db = format!("{}{NBSP}dB", one_decimal(volume_db));
    if muted {
        format!("{} ({db})", t.status.muted)
    } else {
        db
    }
}

/// Group whole engine counters without losing precision above 2^53.
pub fn count(value: u64) -> String {
    grouped(value.to_string())
}

/// Round a derived measurement before grouping it like a counter.
pub fn rounded_count(value: f64) -> String {
    let value = round(value);
    if value == 0. {
        return "0".into();
    }
    let digits = grouped(format!("{:.0}", value.abs()));
    if value < 0. {
        format!("-{digits}")
    } else {
        digits
    }
}

fn grouped(mut digits: String) -> String {
    for at in (1..digits.len()).rev().skip(2).step_by(3) {
        digits.insert(at, ',');
    }
    digits
}

/// One nonzero count, retaining its identity across languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainErrorEntry {
    pub kind: ChainErrorKind,
    pub label: &'static str,
    pub count: u64,
}

/// Largest first, breaking ties by the stable contract name.
pub fn chain_error_entries(t: &Text, map: &ChainErrorCounts) -> Vec<ChainErrorEntry> {
    use ChainErrorKind::*;
    let c = &t.chain_error_kinds;
    let mut entries: Vec<_> = map
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(kind, count)| {
            let label = match kind {
                BadFormatRecord => c.bad_format_record,
                BadRecordLength => c.bad_record_length,
                BadVolumeRecord => c.bad_volume_record,
                CorruptPayload => c.corrupt_payload,
                DecoderBehind => c.decoder_behind,
                MissingDirectLayout => c.missing_direct_layout,
                MissingFormat => c.missing_format,
                TruncatedRecord => c.truncated_record,
                UnsupportedCodec => c.unsupported_codec,
                UnsupportedFormat => c.unsupported_format,
                UnsupportedSceneRate => c.unsupported_scene_rate,
                WrongRoute => c.wrong_route,
            };
            ChainErrorEntry { kind, label, count }
        })
        .collect();
    entries.sort_by_key(|entry| (std::cmp::Reverse(entry.count), entry.kind.name()));
    entries
}

/// All chain errors, including kinds not visible in a collapsed list.
pub fn chain_error_total(map: &ChainErrorCounts) -> u64 {
    map.total()
}

/// Actual output path, giving the mix fallback precedence.
pub fn describe_output_mode(t: &Text, e: &EngineStatus) -> String {
    let m = &t.meters;
    if e.output_fell_back {
        return if e.output_mix_channels > 0 {
            (m.fell_back_mix)(&e.output_mix_channels)
        } else {
            m.fell_back.into()
        };
    }
    if e.output_ks_fallback {
        return m.ks_fell_back.into();
    }
    match e.output_mode {
        OutputMode::Exclusive => m.exclusive,
        OutputMode::Shared => m.shared,
        OutputMode::KernelStreaming => m.kernel_streaming,
    }
    .into()
}

/// Output rate and channel count once negotiated.
pub fn describe_output_format(t: &Text, e: &EngineStatus) -> String {
    if e.output_rate == 0 {
        return "-".into();
    }
    format!(
        "{} · {}",
        describe_rate(e.output_rate),
        (t.format.channels)(&e.output_channels)
    )
}

/// Clock source with its current correction.
pub fn describe_clock(t: &Text, e: &EngineStatus) -> String {
    let name = match e.clock {
        ClockStatus::Trim => t.meters.trim,
        ClockStatus::Asrc => t.meters.asrc,
    };
    format!(
        "{name} · {}{NBSP}{}",
        one_decimal(e.clock_ppm),
        t.meters.ppm
    )
}
