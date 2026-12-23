//! The numbers that say whether the sound is healthy, on segment readouts, and
//! what each input reports in full.

use gpui_kit::prelude::*;
use gpui_kit::{Div, Role, SharedString, Stateful, div};
use screen_model::entrance::{CAPTURE_LANES, app_mode, lane_view};
use screen_model::format::{chain_error_entries, chain_error_total, count, one_decimal, signed};
use ssr_types::status::{ClockStatus, EngineStatus};

use crate::channel::lamp_name;
use crate::parts::{FINE, Glow, LABEL, LedSize, VALUE, group, led, readout, say, spec};
use crate::scope::{Room, Scope};
use crate::theme::Tone;

/// One of the numbers: its printed name, a lamp where it warns, the readout.
fn number(
    scope: &Scope,
    name: impl Into<SharedString>,
    warns: Option<bool>,
    (cells, height): (usize, f32),
    value: &str,
    unit: &'static str,
) -> Div {
    let said = if value.is_empty() {
        String::new()
    } else {
        format!("{value} {unit}")
    };
    div()
        .relative()
        .flex()
        .flex_col()
        .items_start()
        .justify_end()
        .gap(scope.px(6.))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .gap(scope.px(10.))
                .child(say(scope, LABEL.leading(1.3), name))
                .children(warns.map(|on| led(scope, Tone::Wait, Glow::lit(on), LedSize::Sm))),
        )
        .child(readout(scope, (cells, height), value, unit, said))
}

/// The numbers that say whether the sound is healthy, in three columns;
/// dark while the engine is off.
pub(crate) fn numbers(scope: &Scope, width: f32, engine: Option<&EngineStatus>) -> Stateful<Div> {
    let m = &scope.t.meters;
    let e = engine;
    let read = |of: fn(&EngineStatus) -> String| e.map_or_else(String::new, of);
    let ms = |of: fn(&EngineStatus) -> f32| {
        e.map_or_else(String::new, |e| {
            if e.latency.samples == 0 {
                "-".to_owned()
            } else {
                one_decimal(of(e))
            }
        })
    };
    let clock: SharedString = match e.map(|it| it.clock) {
        Some(ClockStatus::Trim) => format!("{} · {}", m.clock, m.trim).into(),
        Some(ClockStatus::Asrc) => format!("{} · {}", m.clock, m.asrc).into(),
        None => m.clock.into(),
    };
    let large = |cells| (cells, 20.);
    let small = |cells| (cells, 14.);
    let list = vec![
        number(
            scope,
            m.latency_p50,
            None,
            large(4),
            &ms(|e| e.latency.p50_ms),
            m.ms,
        ),
        number(
            scope,
            m.latency_p99,
            None,
            large(4),
            &ms(|e| e.latency.p99_ms),
            m.ms,
        ),
        number(
            scope,
            m.ring_level,
            None,
            large(4),
            &read(|e| one_decimal(e.ring_level_ms)),
            m.ms,
        ),
        number(
            scope,
            m.underruns,
            Some(e.is_some_and(|e| e.underruns > 0)),
            large(4),
            &read(|e| count(e.underruns)),
            m.times,
        ),
        number(
            scope,
            clock,
            None,
            large(5),
            &read(|e| signed(e.clock_ppm)),
            m.ppm,
        ),
        number(
            scope,
            m.output_restarts,
            None,
            large(4),
            &read(|e| count(e.output_restarts)),
            m.times,
        ),
        number(
            scope,
            m.decode_refused,
            None,
            small(6),
            &read(|e| count(e.decode_refused)),
            m.times,
        ),
        number(
            scope,
            m.lost_bytes,
            None,
            small(8),
            &read(|e| count(e.lost_bytes)),
            m.bytes,
        ),
        number(
            scope,
            m.skipped_records,
            None,
            small(6),
            &read(|e| count(e.skipped_records)),
            m.times,
        ),
    ];
    let across = if scope.room == Room::Narrow || scope.wide() {
        3
    } else {
        5
    };
    let gap = 14.;
    let column = (width - gap * (across as f32 - 1.)) / across as f32;
    let mut list = list.into_iter();
    let mut lines = Vec::new();
    loop {
        let line: Vec<Div> = list.by_ref().take(across).collect();
        if line.is_empty() {
            break;
        }
        lines.push(
            div().flex().items_end().gap(scope.px(gap)).children(
                line.into_iter()
                    .map(|it| it.flex_none().w(scope.px(column))),
            ),
        );
    }
    div()
        .id("numbers")
        .role(Role::Group)
        .aria_label(scope.t.status.meters)
        .flex_none()
        .w(scope.px(width))
        .flex()
        .flex_col()
        .gap(scope.px(10.))
        .children(lines)
}

/// What each input reports in full: its format's number and its errors by
/// kind.
pub(crate) fn details(scope: &Scope, engine: &EngineStatus) -> Stateful<Div> {
    let t = scope.t;
    let lanes: Vec<u16> = if app_mode(&scope.snapshot) {
        CAPTURE_LANES
            .into_iter()
            .filter(|lane| lane_view(&scope.snapshot, *lane).is_some())
            .collect()
    } else {
        vec![0, 1, 2]
    };
    let plates = lanes.into_iter().map(|lane| {
        let status = &engine.endpoints[usize::from(lane)];
        let total = chain_error_total(&status.chain_errors);
        let mut rows: Vec<(SharedString, SharedString)> = vec![
            (t.status.epoch.into(), count(status.epoch.into()).into()),
            (
                t.status.chain_errors.into(),
                if total == 0 {
                    t.status.chain_errors_none.into()
                } else {
                    count(total).into()
                },
            ),
        ];
        rows.extend(
            chain_error_entries(t, &status.chain_errors)
                .into_iter()
                .map(|it| (it.label.into(), count(it.count).into())),
        );
        div()
            .flex_1()
            .min_w(scope.px(200.))
            .flex()
            .flex_col()
            .gap(scope.px(6.))
            .child(say(scope, VALUE, lamp_name(scope, lane)))
            .child(spec(scope, rows))
    });
    group(scope, t.pedal.details)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(scope.px(28.))
                .children(plates),
        )
        .children(scope.manual.then(|| {
            let words = format!("{}: {}", t.status.epoch, t.status.epoch_hint);
            say(scope, FINE, words)
        }))
}
