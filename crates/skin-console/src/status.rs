//! The overview: the key readings, the status history, the processing flow,
//! the inputs, the sound positions beside the output, and every other meter.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Window, div};
use screen_kit::{print, px};
use screen_model::entrance::{app_mode, lane_name};
use screen_model::format::{
    chain_error_total, count, describe_clock, describe_output_format, describe_output_mode,
    one_decimal,
};
use screen_model::power::{ASIO_LANE, LANES};
use screen_model::profile::kind_name;
use screen_model::status::endpoint_name;
use ssr_types::app::{OutputPath, Phase, ProfileKind, Snapshot};
use ssr_types::ports::KsFallbackReason;
use ssr_types::status::EngineStatus;

use crate::controls::Type;
use crate::draw::Draw;
use crate::parts::Items;
use crate::settings::split;
use crate::setup::output_list;
use crate::{entrances, flow, history, kpi, map};

/// The inputs on the map and in the table: the driver's three or the apps'
/// two lanes (ADR 0043), and the ASIO input while it is on.
pub(crate) fn lanes(snapshot: &Snapshot) -> Vec<u16> {
    let own = if app_mode(snapshot) { 2 } else { LANES as u16 };
    (0..own)
        .chain(snapshot.asio.enabled.then_some(ASIO_LANE as u16))
        .collect()
}

pub(crate) fn lane_title(d: &Draw, lane: u16) -> String {
    if usize::from(lane) == ASIO_LANE {
        d.t.asio.to_owned()
    } else if app_mode(&d.snapshot) {
        lane_name(d.t, lane)
    } else {
        endpoint_name(d.t, lane)
    }
}

/// How the output opens.
pub(crate) fn output_way(d: &Draw) -> &'static str {
    let t = d.t;
    let snapshot = &d.snapshot;
    if app_mode(snapshot) {
        return if snapshot.app_capture.exclusive {
            t.meters.exclusive
        } else {
            t.meters.shared
        };
    }
    match snapshot.output_path {
        OutputPath::KernelStreaming => t.meters.kernel_streaming,
        OutputPath::Wasapi => t.settings.output_path_wasapi,
    }
}

pub(crate) fn page(d: &Draw, window: &mut Window, cx: &mut App) -> Items {
    let map = map::panel(d, 4, d.room.half().width);
    let output = output(d);
    vec![
        kpi::panel(d, 0, cx),
        history::panel(d, 1, window, cx),
        flow::panel(d, 2, cx),
        entrances::panel(d, 3),
        split(d, map, output),
        metrics(d),
    ]
}

/// What the sound is made for and where it goes.
fn output(d: &Draw) -> AnyElement {
    let t = d.t;
    let (s, p, e) = (&t.status, &t.profile, &t.entrance);
    let snapshot = &d.snapshot;
    let profile = &snapshot.profile;
    let value = |words: String| print(words).into_any_element();
    let none = |words: &'static str| d.muted(words).into_any_element();
    let made = match profile.kind {
        ProfileKind::Headphones => (
            p.brir,
            profile
                .headphones
                .brir
                .clone()
                .map_or_else(|| none(p.none), value),
        ),
        ProfileKind::Speakers => match (&profile.speakers.correction, profile.speakers.layout) {
            (Some(correction), _) => (p.correction_title, value(correction.title.clone())),
            (None, layout) => (
                p.layout,
                value(
                    layout
                        .map_or(p.layout_from_file, |layout| layout.name())
                        .to_owned(),
                ),
            ),
        },
    };
    let ready = snapshot.phase == Phase::Ready;
    let open = d.view.outputs_open;
    let device = snapshot
        .chosen_output
        .as_ref()
        .map_or_else(|| none(s.no_output), |output| value(output.name.clone()));
    let toggle = ready.then(|| {
        let label = if open {
            s.close_outputs
        } else if snapshot.chosen_output.is_none() {
            s.choose
        } else {
            s.change
        };
        let run = crate::draw::from_click(d.frame.sets(move |view| view.outputs_open = !open));
        d.grouped(t.console.device, || {
            d.press("outputs-toggle", label, run)
                .any_time()
                .quiet()
                .expanded(open)
                .draw()
        })
    });
    let mut rows = d
        .facts()
        .row(p.output_title, [print(kind_name(t, profile.kind))])
        .row(t.console.profile_name, [print(profile.name.clone())])
        .row(made.0, [made.1])
        .row(
            t.console.gain,
            [div().figures().child(print(format!(
                "{}\u{a0}{}",
                one_decimal(profile.gain_db),
                p.gain_unit
            )))],
        )
        .row(
            t.console.device,
            [div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.))
                .w_full()
                .child(div().min_w_0().child(device))
                .children(toggle)],
        );
    if app_mode(snapshot) {
        let discard = snapshot
            .app_capture
            .discard
            .as_ref()
            .map_or_else(|| none(e.no_discard), |output| value(output.name.clone()));
        rows = rows
            .row(e.label, [print(e.app_sound)])
            .row(e.discard, [discard]);
    }
    let rows = rows
        .row(t.settings.output_path, [print(output_way(d))])
        .draw();
    let list = (ready && open).then(|| output_list(d, "status-output"));
    let roles = d.is_running() && snapshot.roles_taken && !app_mode(snapshot);
    let to_profile = {
        let name = (t.console.show)(&t.nav.profile);
        let run = d.turns(|console, window, cx| {
            console.go(screen_model::Tab::Profile, None, window, cx);
        });
        d.press("output-profile", name, run)
            .any_time()
            .quiet()
            .draw()
    };
    d.panel("output", s.output, 4)
        .child(rows)
        .children(list)
        .children(roles.then(|| d.hint(s.roles_taken)))
        .child(div().flex().mt_auto().child(to_profile))
        .draw()
}

/// Every meter, under the basis it is measured on.
fn metrics(d: &Draw) -> AnyElement {
    let t = d.t;
    let (m, c) = (&t.meters, &t.console);
    let panel = d.panel("metrics", c.all_metrics, 5);
    let Some(engine) = d.engine.as_deref().filter(|_| d.is_running()) else {
        return panel.child(d.muted(c.metrics_off)).draw();
    };
    let times = |label: &'static str, n: u64| (label, count(n), m.times);
    let latency = |ms: f32| {
        if engine.latency.samples == 0 {
            "-".to_owned()
        } else {
            one_decimal(ms)
        }
    };
    let clock = describe_clock(t, engine);
    let clock = clock
        .strip_suffix(m.ppm)
        .map_or((&*clock, ""), |value| (value.trim_end(), m.ppm));
    let window = vec![
        (m.latency_p50, latency(engine.latency.p50_ms), m.ms),
        (m.latency_p99, latency(engine.latency.p99_ms), m.ms),
        (m.ring_level, one_decimal(engine.ring_level_ms), m.ms),
        (m.clock, clock.0.to_owned(), clock.1),
    ];
    let since = vec![
        times(m.underruns, engine.underruns),
        times(m.output_restarts, engine.output_restarts),
        times(c.reconnects, engine.output_reconnects),
        times(c.reconnect_attempts, engine.output_reconnect_attempts),
        times(c.late_resyncs, engine.output_late_resyncs),
        times(m.decode_refused, engine.decode_refused),
        times(m.skipped_records, engine.skipped_records),
        times(
            c.unattributed_errors,
            chain_error_total(&engine.unattributed_chain_errors),
        ),
        (c.dropped_frames, count(engine.dropped_frames), c.frames),
        (m.lost_bytes, count(engine.lost_bytes), m.bytes),
    ];
    let mut output = vec![
        (m.output_mode, describe_output_mode(t, engine), ""),
        (m.output, describe_output_format(t, engine), ""),
        (c.ks_fallback, ks_fallback(engine), ""),
    ];
    // The default roles are the driver's alone (ADR 0043).
    if !app_mode(&d.snapshot) {
        let taken = if d.snapshot.roles_taken {
            c.roles_yes
        } else {
            c.roles_no
        };
        output.push((c.roles, taken.to_owned(), ""));
    }
    let wide = d.room.width >= 760.;
    let column = |groups: Vec<AnyElement>| {
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(20.))
            .when(wide, |this| this.flex_basis(px(0.)).flex_grow(1.))
            .children(groups)
    };
    panel
        .child(
            div()
                .flex()
                .when(!wide, |this| this.flex_col().gap(px(20.)))
                .when(wide, |this| this.gap(px(40.)))
                .child(column(vec![
                    meters(d, c.basis_window, window),
                    meters(d, t.status.output, output),
                ]))
                .child(column(vec![meters(d, c.basis_since_on, since)])),
        )
        .draw()
}

/// Wide enough for 프레임 and frames.
const UNIT: f32 = 44.;

fn meters(
    d: &Draw,
    title: &'static str,
    rows: Vec<(&'static str, String, &'static str)>,
) -> AnyElement {
    let p = &d.p;
    // A group with units has a column for them, so its figures end on one
    // line whatever the unit's length.
    let units = rows.iter().any(|(.., unit)| !unit.is_empty());
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .pb(px(6.))
                .strong()
                .caption()
                .text_color(p.text_2)
                .child(print(title)),
        )
        .children(rows.into_iter().map(|(label, value, unit)| {
            // A value that has its own unit in it runs over the column.
            let own = unit.is_empty();
            div()
                .flex()
                .justify_between()
                .gap(px(16.))
                .py(px(7.))
                .border_t(px(1.))
                .border_color(p.line)
                .child(div().min_w_0().child(print(label)))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .max_w(gpui_kit::relative(0.6))
                        .gap(px(6.))
                        .child(
                            div()
                                .figures()
                                .min_w_0()
                                .text_right()
                                .when(value == "-", |this| this.text_color(p.text_2))
                                .child(print(value)),
                        )
                        .when(units && !own, |this| {
                            this.child(
                                div()
                                    .flex_none()
                                    .w(px(UNIT))
                                    .text_color(p.text_2)
                                    .child(print(unit)),
                            )
                        }),
                )
        }))
        .into_any_element()
}

/// Why kernel streaming did not open, as the engine's log names it.
fn ks_fallback(engine: &EngineStatus) -> String {
    let Some(reason) = engine.output_ks_fallback_reason else {
        return "-".to_owned();
    };
    let name = match reason {
        KsFallbackReason::NoTarget => "no_target",
        KsFallbackReason::FilterOpen => "filter_open",
        KsFallbackReason::NoSinkPin => "no_sink_pin",
        KsFallbackReason::FormatRejected => "format_rejected",
        KsFallbackReason::PinCreate => "pin_create",
        KsFallbackReason::StateChange => "state_change",
        KsFallbackReason::BufferAlloc => "buffer_alloc",
        KsFallbackReason::Other => "other",
    };
    format!("{name} (0x{:08x})", engine.output_ks_fallback_code)
}
