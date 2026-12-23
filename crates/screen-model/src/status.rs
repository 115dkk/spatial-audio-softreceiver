//! What the status page reports, independent of how the skin groups its controls.
use crate::{
    Moment, Text, Tone, Word,
    entrance::{app_mode, lane_name},
    format::{self, ChainErrorEntry, count, one_decimal},
    upmix::bypass_reason,
};
use ssr_types::{
    app::{EndpointUpmixView, Snapshot, UpmixState},
    status::{AsioStatus, EndpointStatus, EngineStatus},
};

/// The driver exposes exactly these three named endpoints.
pub const SHOWN_ENDPOINTS: usize = 3;
/// Endpoint descriptions are data; never infer an identity from a name.
pub fn endpoint_name(t: &Text, index: u16) -> String {
    match index {
        0 => t.names.endpoint_main,
        1 => t.names.endpoint_music,
        2 => t.names.endpoint_pass,
        _ => return index.to_string(),
    }
    .into()
}
/// Output kind, profile name and the tag that takes precedence in the summary.
pub fn profile_value<'a>(
    t: &Text,
    s: &'a Snapshot,
) -> (&'static str, &'a str, Option<&'static str>) {
    let p = &s.profile;
    let tag = if p.from_file {
        Some(t.profile.from_file_tag)
    } else if p.kind == ssr_types::app::ProfileKind::Speakers && p.speakers.correction.is_some() {
        Some(t.profile.correction_title)
    } else {
        None
    };
    (crate::profile::kind_name(t, p.kind), &p.name, tag)
}

/// A bypass still names its plugin. Fallback is a different signal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpmixLine {
    pub word: Word,
    pub reason: Option<&'static str>,
}
/// Only a live plugin adds a line to an input.
pub fn upmix_line(t: &Text, v: &EndpointUpmixView) -> Option<UpmixLine> {
    let name = &v.plugin.as_ref()?.name;
    match v.state {
        UpmixState::Running => Some(UpmixLine {
            word: Word::new(
                (t.status.upmix)(name),
                if v.bypass.is_some() {
                    Tone::Off
                } else {
                    Tone::On
                },
            ),
            reason: v.bypass.map(|b| bypass_reason(t, b)),
        }),
        UpmixState::Fallback => Some(UpmixLine {
            word: Word::new((t.status.upmix_fallback)(name), Tone::Warning),
            reason: None,
        }),
        _ => None,
    }
}
/// `None` for volume and error total means no meter reading, not zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputRow {
    pub index: u16,
    pub name: String,
    pub purpose: &'static str,
    pub format: String,
    pub carrier: Option<String>,
    pub volume: Option<String>,
    pub unsupported: Option<&'static str>,
    pub error_total: Option<String>,
    pub errors: Vec<ChainErrorEntry>,
    pub upmix: Option<UpmixLine>,
    pub idle: bool,
}
/// One driver input, including an idle input and a missing meter frame.
pub fn input_row(
    t: &Text,
    index: u16,
    ep: Option<&EndpointStatus>,
    upmix: Option<&EndpointUpmixView>,
) -> InputRow {
    let format = ep.and_then(|e| e.format);
    InputRow {
        index,
        name: endpoint_name(t, index),
        purpose: t
            .endpoints
            .get(usize::from(index))
            .map_or("", |it| it.purpose),
        format: if ep.is_some() {
            format::describe_format(t, format)
        } else {
            t.status.engine_off.into()
        },
        carrier: format::describe_carrier(t, format),
        volume: ep.map(|e| format::describe_volume(t, e.volume_db, e.muted)),
        unsupported: ep
            .and_then(|e| e.unsupported)
            .map(|r| format::describe_unsupported(t, r)),
        error_total: ep.map(|e| match e.chain_errors.total() {
            0 => t.status.chain_errors_none.into(),
            n => count(n),
        }),
        errors: ep.map_or_else(Vec::new, |e| {
            format::chain_error_entries(t, &e.chain_errors)
        }),
        upmix: upmix.and_then(|v| upmix_line(t, v)),
        idle: ep.is_some() && format.is_none(),
    }
}
/// App capture uses the lane pickers instead of driver cards.
pub fn input_rows(m: &Moment) -> Vec<InputRow> {
    if !m.is_running() || app_mode(&m.snapshot) {
        return vec![];
    }
    (0..SHOWN_ENDPOINTS as u16)
        .map(|i| {
            input_row(
                m.t,
                i,
                m.engine
                    .as_ref()
                    .and_then(|e| e.endpoints.get(usize::from(i))),
                m.snapshot.upmix.endpoints.iter().find(|v| v.endpoint == i),
            )
        })
        .collect()
}
/// A failed start has a reason but no client details.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsioRow {
    pub client: Word,
    pub details: Option<AsioDetails>,
    pub warning: Option<&'static str>,
    pub fault: Option<String>,
}
/// All four readouts belong to the same attached DAW.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsioDetails {
    pub rate: String,
    pub buffer: String,
    pub layout: String,
    pub underruns: String,
}
/// Missing status means waiting, not a failed start.
pub fn asio_line(t: &Text, status: Option<&AsioStatus>) -> AsioRow {
    let s = &t.status;
    let mut row = AsioRow {
        client: Word::new(s.asio_waiting, Tone::Off),
        details: None,
        warning: None,
        fault: None,
    };
    let Some(a) = status else { return row };
    if let Some(reason) = &a.fault_reason {
        row.client = Word::new(s.asio_failed, Tone::Error);
        row.fault = Some(reason.clone());
        return row;
    }
    row.client = Word::new(
        if a.client_exe.is_empty() {
            "-"
        } else {
            &a.client_exe
        },
        if a.clock_fault {
            Tone::Warning
        } else {
            Tone::On
        },
    );
    row.warning = a.clock_fault.then_some(s.asio_clock_fault);
    let (rate, ms) = if a.sample_rate == 0 {
        ("-".into(), "-".into())
    } else {
        (
            format::describe_rate(a.sample_rate),
            one_decimal(f64::from(a.buffer_frames) / f64::from(a.sample_rate) * 1000.),
        )
    };
    row.details = Some(AsioDetails {
        rate,
        buffer: (s.asio_buffer)(&count(a.buffer_frames.into()), &ms),
        layout: format!("{} ({})", a.layout.name(), (t.format.channels)(&a.channels)),
        underruns: (s.asio_underruns)(&count(a.underruns)),
    });
    row
}
/// ASIO stands alongside either entrance while enabled and running.
pub fn asio_row(m: &Moment) -> Option<AsioRow> {
    (m.is_running() && m.snapshot.asio.enabled)
        .then(|| asio_line(m.t, m.engine.as_ref().and_then(|e| e.asio.as_ref())))
}
/// Cumulative dropouts, not the console's current issue list.
pub fn stability(t: &Text, e: &EngineStatus) -> Word {
    if e.underruns == 0 {
        Word::new(t.status.health_clean, Tone::On)
    } else {
        Word::new(
            (t.status.asio_underruns)(&count(e.underruns)),
            Tone::Warning,
        )
    }
}

/// The unit is empty for compound values and epochs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeterRow {
    pub label: String,
    pub value: String,
    pub unit: &'static str,
}
/// Epoch rows have a separate explanation within the details group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeterGroup {
    pub title: &'static str,
    pub rows: Vec<MeterRow>,
    pub epochs: Vec<MeterRow>,
}
/// Stability, latency, output settings, then diagnostics in display order.
pub fn meter_groups(t: &Text, s: &Snapshot, e: &EngineStatus) -> [MeterGroup; 4] {
    let m = &t.meters;
    let row = |label: &str, value: String, unit| MeterRow {
        label: label.into(),
        value,
        unit,
    };
    let group = |title, rows| MeterGroup {
        title,
        rows,
        epochs: vec![],
    };
    let latency = |ms| {
        if e.latency.samples == 0 {
            "-".into()
        } else {
            one_decimal(ms)
        }
    };
    let apps = app_mode(s);
    let epochs = (0..if apps { 2 } else { 3 })
        .map(|i| {
            let label = if apps {
                lane_name(t, i)
            } else {
                endpoint_name(t, i)
            };
            row(&label, count(e.endpoints[usize::from(i)].epoch.into()), "")
        })
        .collect();
    [
        group(
            t.status.health,
            vec![
                row(m.underruns, count(e.underruns), m.times),
                row(m.output_restarts, count(e.output_restarts), m.times),
                row(m.decode_refused, count(e.decode_refused), m.times),
            ],
        ),
        group(
            t.status.latency,
            vec![
                row(m.latency_p50, latency(e.latency.p50_ms), m.ms),
                row(m.latency_p99, latency(e.latency.p99_ms), m.ms),
                row(m.ring_level, one_decimal(e.ring_level_ms), m.ms),
            ],
        ),
        group(
            t.status.output_settings,
            vec![
                row(m.output_mode, format::describe_output_mode(t, e), ""),
                row(m.output, format::describe_output_format(t, e), ""),
                row(m.clock, format::describe_clock(t, e), ""),
            ],
        ),
        MeterGroup {
            title: t.status.details,
            rows: vec![row(m.lost_bytes, count(e.lost_bytes), m.bytes)],
            epochs,
        },
    ]
}
