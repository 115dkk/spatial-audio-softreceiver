//! The key readings (law 3): each number with its unit under the basis it is
//! measured on, over a trace of the last minute this window has seen.

use gpui_kit::canvas;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, div, point};
use screen_kit::{print, px};
use screen_model::format::{count, one_decimal};
use ssr_types::status::{ClockStatus, EngineStatus};

use crate::console::steady_ms;
use crate::controls::Type;
use crate::draw::Draw;
use crate::glyph::{circle, fill, stroke};
use crate::theme::INNER;

/// What the traces keep, by the reading's name. `None` is no reading.
pub(crate) fn readings(engine: &EngineStatus) -> [(&'static str, Option<f64>); 7] {
    let latency = |ms: f32| (engine.latency.samples > 0).then(|| f64::from(ms));
    #[allow(clippy::cast_precision_loss)]
    let total = |n: u64| Some(n as f64);
    [
        ("p50", latency(engine.latency.p50_ms)),
        ("p99", latency(engine.latency.p99_ms)),
        ("ring", Some(engine.ring_level_ms.into())),
        ("clock", Some(engine.clock_ppm)),
        ("underruns", total(engine.underruns)),
        ("restarts", total(engine.output_restarts)),
        ("reconnects", total(engine.output_reconnects)),
    ]
}

const TRACE: f32 = 28.;

pub(crate) fn panel(d: &Draw, item: usize, cx: &mut App) -> AnyElement {
    let t = d.t;
    let (m, c) = (&t.meters, &t.console);
    let engine = d.engine.clone().filter(|_| d.is_running());
    let read = engine.as_deref().map(readings);
    let labels = [
        (m.latency_p50, m.ms),
        (m.latency_p99, m.ms),
        (m.ring_level, m.ms),
        (m.clock, m.ppm),
        (m.underruns, m.times),
        (m.output_restarts, m.times),
        (c.reconnects, m.times),
    ];
    let clock = engine.as_ref().map(|engine| match engine.clock {
        ClockStatus::Trim => m.trim,
        ClockStatus::Asrc => m.asrc,
    });
    let now = steady_ms(cx);
    let tile = |at: usize| {
        let (label, unit) = labels[at];
        let label = match clock {
            Some(way) if at == 3 => format!("{label} · {way}"),
            _ => label.to_owned(),
        };
        let value = read.as_ref().and_then(|read| read[at].1).map(|value| {
            if at < 4 {
                one_decimal(value)
            } else {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let whole = value as u64;
                count(whole)
            }
        });
        let key = read.as_ref().map(|read| read[at].0);
        reading(d, label, value, unit, key, now)
    };
    // Seven in one row, or the two bases one under the other.
    let one_row = d.room.width >= 900.;
    let group = |basis: &'static str, tiles: std::ops::Range<usize>| {
        let share = tiles.len() as f32;
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(6.))
            .when(one_row, |this| this.flex_basis(px(0.)).flex_grow(share))
            .child(d.hint(basis))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .rounded(px(INNER))
                    .border(px(1.))
                    .border_color(d.p.line)
                    .children(tiles.enumerate().map(|(at, tile_at)| {
                        tile(tile_at)
                            .flex_basis(px(0.))
                            .flex_grow(1.)
                            .when(at > 0, |this| this.border_l(px(1.)).border_color(d.p.line))
                    })),
            )
    };
    let off = engine.is_none().then(|| d.hint(c.basis_off));
    d.panel("kpi", c.kpi_title, item)
        .aside(off)
        .child(
            div()
                .flex()
                .gap(px(if one_row { 12. } else { 16. }))
                .when(!one_row, |this| this.flex_col())
                .child(group(c.basis_window, 0..4))
                .child(group(c.basis_since_on, 4..7)),
        )
        .children(engine.is_some().then(|| {
            let ink = d.p.text;
            div()
                .flex()
                .gap(px(8.))
                .child(
                    // The key to the lines above.
                    div()
                        .flex_none()
                        .mt(px(9.))
                        .w(px(16.))
                        .h(px(2.))
                        .rounded_full()
                        .bg(ink),
                )
                .child(d.hint(c.trace_note).max_w(px(760.)))
        }))
        .draw()
}

fn reading(
    d: &Draw,
    label: String,
    value: Option<String>,
    unit: &'static str,
    trace: Option<&'static str>,
    now: u64,
) -> Div {
    let p = &d.p;
    let has = value.is_some();
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .px(px(12.))
        .pt(px(10.))
        .pb(px(12.))
        .child(
            div()
                .caption()
                .text_color(p.text_2)
                .child(print(label).balance()),
        )
        // The tiles of a row are of one height, so the numbers stand on one
        // line at their foot whatever the names take.
        .child(div().flex_1())
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(4.))
                .mt(px(2.))
                .child(
                    div()
                        .strong()
                        .figures()
                        .text_size(px(24.))
                        .line_height(px(32.))
                        .when(!has, |this| this.text_color(p.text_3))
                        .child(print(value.unwrap_or_else(|| "-".to_owned()))),
                )
                .when(has, |this| {
                    // A print has no baseline of its own; this is the number's.
                    this.child(
                        div()
                            .pb(px(2.5))
                            .caption()
                            .text_color(p.text_2)
                            .child(print(unit)),
                    )
                }),
        )
        .child(div().mt(px(8.)).child(line(d, trace, now)))
}

/// The last sixty seconds. Before there are two samples to join, a broken
/// line stands where the trace will grow from the right.
fn line(d: &Draw, key: Option<&'static str>, now: u64) -> impl IntoElement {
    let p = d.p.clone();
    // The traces move with the window's state, so the points are taken in a
    // unit box here and stretched over the element's width when it is known.
    let points = key.and_then(|key| d.state.traces.points(key, now, 1., f64::from(TRACE)));
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let left = bounds.left();
            let width = bounds.size.width;
            let Some(points) = points else {
                let y = bounds.center().y;
                let ends = [point(left, y), point(bounds.right(), y)];
                stroke(&ends, false, 1., Some(&[3., 4.]), p.line_strong, window);
                return;
            };
            let line: Vec<_> = points
                .iter()
                .map(|(x, y)| point(left + width * *x as f32, bounds.top() + px(*y as f32)))
                .collect();
            let (Some(first), Some(last)) = (line.first().copied(), line.last().copied()) else {
                return;
            };
            let mut under = line.clone();
            under.push(point(last.x, bounds.bottom()));
            under.push(point(first.x, bounds.bottom()));
            // The whole minute, however little of it there is yet.
            let foot = bounds.bottom() - px(0.5);
            let ends = [point(left, foot), point(bounds.right(), foot)];
            stroke(&ends, false, 1., None, p.line, window);
            fill(&under, p.text.opacity(0.06), window);
            stroke(&line, false, 1.5, None, p.text, window);
            fill(&circle(last, 2.5), p.text, window);
        },
    )
    .w_full()
    .h(px(TRACE))
}
