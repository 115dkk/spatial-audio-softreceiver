//! The status history (law 8): the last ninety minutes as the supervisor
//! folded them, like a public status page. A summary of the minute in
//! progress, a row of ninety bars for each part with its uptime, the minute
//! under the pointer or the keyboard in words, and the incidents. Minutes
//! nobody watched stay "no record".

use gpui_kit::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, HitboxBehavior, KeyDownEvent, MouseMoveEvent, Pixels, Role,
    ScrollHandle, SharedString, Window, canvas, div, fill as quad_fill, point, size,
};
use screen_kit::{Announce, print, px};
use screen_model::Text;
use screen_model::entrance::app_mode;
use screen_model::health::{History, HistoryRow, HistorySelection, SLOTS, history, readout};
use ssr_types::app::{HealthPart, MinuteState};

use crate::clock::local;
use crate::controls::Type;
use crate::draw::Draw;
use crate::glyph::tone_glyph;
use crate::parts::{Col, Grid, Line, stack};
use crate::settings::titled;
use crate::theme::{Palette, SOFT};

/// The bars' height; what went wrong stands out over what went well, and a
/// minute that was only unsteady is broken in the middle.
const BARS: f32 = 28.;
const EVEN: f32 = 22.;
const BREAK: f32 = 4.;

pub(crate) const fn part_id(part: HealthPart) -> &'static str {
    match part {
        HealthPart::Driver => "history-driver",
        HealthPart::Engine => "history-engine",
        HealthPart::Output => "history-output",
        HealthPart::Plugins => "history-plugins",
    }
}

/// Scrolls `page` as little as shows all of `bounds`.
fn bring_into_sight(page: &ScrollHandle, bounds: Bounds<Pixels>, window: &mut Window) {
    let (shown, margin) = (page.bounds(), px(24.));
    let over = shown.top() + margin - bounds.top();
    let under = bounds.bottom() + margin - shown.bottom();
    let by = if over > px(0.) {
        over
    } else if under > px(0.) {
        -under
    } else {
        return;
    };
    let at = page.offset();
    page.set_offset(point(at.x, (at.y + by).clamp(-page.max_offset().y, px(0.))));
    window.on_next_frame(|window, _| window.refresh());
}

pub(crate) fn panel(d: &Draw, item: usize, window: &Window, cx: &App) -> AnyElement {
    let t = d.t;
    let c = &t.console;
    let p = &d.p;
    let clock = local(cx);
    let past = history(t, &d.snapshot, &clock);
    let wide = d.room.width >= 800.;
    let tint = p.tone(past.summary.tone);
    let summary = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(14.))
        .py(px(9.))
        .rounded(px(SOFT))
        .bg(tint.fill)
        .child(tone_glyph(past.summary.tone, tint.ink, px(16.)))
        .child(
            div()
                .min_w_0()
                .strong()
                .child(print(past.summary.label.clone())),
        );
    let scale = div()
        .flex()
        .justify_between()
        .caption()
        .text_color(p.text_2)
        .child(print((c.minutes_ago)(&SLOTS)))
        .child(print(c.check_now));
    let picked = d.state.minute;
    let words = picked.map(|picked| readout(t, &d.snapshot, picked, &clock));
    let reading = div()
        .id("history-readout")
        .test_support()
        .role(Role::Status)
        .aria_label(words.clone().unwrap_or_else(|| c.readout_hint.to_owned()))
        // Two lines, so the page does not move as the pointer does.
        .min_h(px(38.))
        .caption()
        .figures()
        .map(|this| match words {
            Some(words) if d.state.reads_history(window) => {
                this.child(print(words).announced(Announce::Polite))
            }
            Some(words) => this.child(print(words).quiet()),
            None => this
                .text_color(p.text_2)
                .child(print(c.readout_hint).quiet()),
        });
    // Under the bars, from where they begin.
    let foot = |inner: AnyElement, end: f32| {
        div()
            .pl(px(if wide { names(d) + 26. } else { 10. }))
            .pr(px(if wide { end } else { 10. }))
            .child(inner)
    };
    let console = d.console.clone();
    let rows = div()
        .id("history-parts")
        .on_hover(move |over, _, cx| {
            let over = *over;
            console.update(cx, |console, cx| {
                console.state.history_hovered = over;
                cx.notify();
            });
        })
        .flex()
        .flex_col()
        .gap(px(if wide { 2. } else { 6. }))
        .children(
            past.rows
                .iter()
                .enumerate()
                .map(|(at, row)| part_row(d, at, row, wide)),
        )
        .child(foot(scale.into_any_element(), uptime_width(d.t) + 26.))
        .child(foot(reading.into_any_element(), 10.).pt(px(6.)));
    d.panel("history", c.history_title, item)
        .lead(c.history_basis)
        .child(summary)
        .child(rows)
        .child(titled(d, c.incidents_title, incidents(d, &past)))
        .draw()
}

/// A part's name and its state. The driver's says more where it is not used
/// (ADR 0043).
fn names(d: &Draw) -> f32 {
    if app_mode(&d.snapshot) { 304. } else { 268. }
}

/// The column of the uptimes, on one line under a trim with a longer word for
/// it too.
fn uptime_width(t: &Text) -> f32 {
    if t.console.uptime.chars().count() > 7 {
        132.
    } else {
        104.
    }
}

fn part_row(d: &Draw, at: usize, row: &HistoryRow, wide: bool) -> AnyElement {
    let c = &d.t.console;
    let p = &d.p;
    let part = row.part;
    let now = row.slots[SLOTS - 1];
    let picked = d
        .state
        .minute
        .filter(|picked| picked.part == part)
        .map(|picked| picked.ago);
    let state = d.badge(
        screen_model::health::state_tone(now),
        screen_model::health::state_word(d.t, now),
    );
    let uptime = div()
        .flex()
        .justify_end()
        .gap(px(6.))
        .child(div().text_color(p.text_2).child(print(c.uptime)))
        .child(div().figures().child(print(row.uptime.clone())));
    let console = d.console.clone();
    let bars = bars(d, row, picked);
    let reveal = {
        let (console, page) = (console.clone(), d.frame.page.clone());
        move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            let shown = console.update(cx, |console, _| {
                console.state.history_shown.replace(at) == Some(at)
            });
            // Once for each move, so the wheel can take it out again.
            if !shown {
                bring_into_sight(&page, bounds, window);
            }
        }
    };
    let element = div()
        .id(part_id(part))
        .test_support()
        .track_focus(&d.state.history_focus[at])
        .role(Role::Group)
        .aria_label(row.label.clone())
        .rounded(px(SOFT))
        .px(px(10.))
        .py(px(6.))
        .when(picked.is_some(), |this| this.bg(p.raised))
        .focus_visible(|style| style.shadow(p.ring()))
        .relative()
        .child(
            // GPUI Kit does this for its own controls alone.
            canvas(
                {
                    let focus = d.state.history_focus[at].clone();
                    move |bounds, window, cx| {
                        if focus.is_focused(window) && window.last_input_was_keyboard() {
                            reveal(bounds, window, cx);
                        }
                    }
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            let ago = picked.unwrap_or(0);
            let to = match event.keystroke.key.as_str() {
                "left" => (ago + 1).min(SLOTS - 1),
                "right" => ago.saturating_sub(1),
                "home" => SLOTS - 1,
                "end" => 0,
                _ => return,
            };
            cx.stop_propagation();
            console.update(cx, |console, cx| {
                console.state.minute = Some(HistorySelection { part, ago: to });
                cx.notify();
            });
        });
    let name = div().min_w_0().child(print(row.name).balance());
    if wide {
        element
            .flex()
            .items_center()
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .w(px(names(d)))
                    .child(name)
                    .child(state),
            )
            .child(div().flex_1().min_w_0().child(bars))
            .child(uptime.flex_none().w(px(uptime_width(d.t))))
            .into_any_element()
    } else {
        element
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(name)
                    .child(state)
                    .child(uptime.flex_1()),
            )
            .child(bars)
            .into_any_element()
    }
}

fn bars(d: &Draw, row: &HistoryRow, picked: Option<usize>) -> impl IntoElement {
    let p = d.p.clone();
    let slots = row.slots;
    let part = row.part;
    let console = d.console.clone();
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hitbox, window, _| {
            let step = bounds.size.width / SLOTS as f32;
            let left = move |slot: usize| bounds.left() + (step * slot as f32).round();
            for (slot, state) in slots.into_iter().enumerate() {
                let right = left(slot + 1) - px(if step > px(4.) { 2. } else { 1. });
                bar(&p, state, bounds, left(slot), right, window);
                if picked == Some(SLOTS - 1 - slot) {
                    let around = Bounds::from_corners(
                        point(left(slot) - px(2.), bounds.top() - px(3.)),
                        point(right + px(2.), bounds.bottom() + px(3.)),
                    );
                    window.paint_quad(
                        gpui_kit::outline(around, p.ink, gpui_kit::BorderStyle::Solid)
                            .corner_radii(px(3.)),
                    );
                }
            }
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if !phase.bubble() || !hitbox.is_hovered(window) {
                    return;
                }
                let slot = ((event.position.x - bounds.left()) / step).floor().max(0.);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let ago = SLOTS - 1 - (slot as usize).min(SLOTS - 1);
                let to = Some(HistorySelection { part, ago });
                if console.read(cx).state.minute != to {
                    console.update(cx, |console, cx| {
                        console.state.minute = to;
                        cx.notify();
                    });
                }
            });
        },
    )
    .w_full()
    .h(px(BARS))
}

/// A minute: in its status colour, grey while not in use, and a mere tick
/// where nobody watched. Its shape says as much (law 4).
fn bar(
    p: &Palette,
    state: MinuteState,
    row: Bounds<Pixels>,
    left: Pixels,
    right: Pixels,
    window: &mut gpui_kit::Window,
) {
    let (tall, color) = match state {
        MinuteState::NoRecord => (4., p.line_strong),
        MinuteState::Idle => (EVEN, p.line_strong),
        MinuteState::Good => (EVEN, p.good.ink),
        MinuteState::Degraded => (BARS, p.warn.ink),
        MinuteState::Down => (BARS, p.crit.ink),
    };
    let top = row.top() + (row.size.height - px(tall)) * 0.5;
    let mut part = |top: Pixels, tall: f32| {
        let bounds = Bounds::new(point(left, top), size(right - left, px(tall)));
        window.paint_quad(quad_fill(bounds, color).corner_radii(px(1.5)));
    };
    if state == MinuteState::Degraded {
        let half = (tall - BREAK) * 0.5;
        part(top, half);
        part(top + px(half + BREAK), half);
    } else {
        part(top, tall);
    }
}

/// The stretches the supervisor held for one incident, newest first.
fn incidents(d: &Draw, past: &History) -> AnyElement {
    let t = d.t;
    let c = &t.console;
    if past.incidents.is_empty() {
        return d.muted(c.incidents_none).into_any_element();
    }
    let wide = d.room.width >= 760.;
    let rows = past.incidents.iter().map(|incident| {
        let title = div()
            .flex()
            .child(d.word(&incident.title))
            .into_any_element();
        let state = div()
            .flex()
            .child(d.word(&incident.state))
            .into_any_element();
        let words = |words: &str| {
            div()
                .figures()
                .min_h(px(22.))
                .child(print(words.to_owned()))
                .into_any_element()
        };
        if wide {
            return Line::of([
                title,
                state,
                words(&incident.start),
                words(&incident.end),
                words(&incident.duration),
                words(&incident.counts),
            ]);
        }
        let named = |label: &str, value: &str| {
            d.hint(format!("{label} {value}"))
                .figures()
                .into_any_element()
        };
        let counts =
            (incident.counts != "-").then(|| d.hint(incident.counts.clone()).into_any_element());
        Line::of([
            stack([Some(title), counts].into_iter().flatten()),
            state,
            stack([
                named(c.col_start, &incident.start),
                named(c.col_end, &incident.end),
                named(c.col_length, &incident.duration),
            ]),
        ])
    });
    // A trim may have longer words for a state than the console's.
    let mut states = past.incidents.iter().map(|incident| &incident.state.label);
    let (part, state) = if states.any(|state| state.chars().count() > 9) {
        (1.7, 1.1)
    } else {
        (1.7, 0.9)
    };
    let (cols, head): (Vec<Col>, Vec<SharedString>) = if wide {
        (
            vec![
                Col::Share(part),
                Col::Share(state),
                Col::Share(1.2),
                Col::Share(1.2),
                Col::Share(0.7),
                Col::Share(1.1),
            ],
            vec![
                c.incident_part.into(),
                t.status.state_label.into(),
                c.col_start.into(),
                c.col_end.into(),
                c.col_length.into(),
                c.col_counts.into(),
            ],
        )
    } else {
        (
            vec![Col::Share(1.3), Col::Share(0.8), Col::Share(1.3)],
            vec![
                c.incident_part.into(),
                t.status.state_label.into(),
                format!("{} – {}", c.col_start, c.col_end).into(),
            ],
        )
    };
    d.grid(Grid {
        id: "incidents",
        label: c.incidents_title.into(),
        cols,
        head,
        rows: rows.collect(),
    })
}
