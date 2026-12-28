//! The inputs as a table (law 6): the driver's three and the ASIO input, or
//! with the apps' sound its two lanes and the app each takes.

use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div};
use screen_kit::{print, px};
use screen_model::entrance::{
    CAPTURE_LANES, PASS_LANE, app_mode, capture_state_word, capture_tone, choose_app, lane_name,
    lane_view, picker_key, picker_options, pickers_locked,
};
use screen_model::format::{
    chain_error_entries, count, describe_carrier, describe_format, describe_unsupported,
    describe_volume,
};
use screen_model::power::ASIO_LANE;
use screen_model::status::asio_line;
use screen_model::upmix::{choice_name, upmix_state};
use screen_model::{Tone, Word};
use ssr_types::app::UpmixerChoice;
use ssr_types::status::{EndpointStatus, EngineStatus};

use crate::choose::{Choice, Item};
use crate::controls::{Type, named};
use crate::draw::Draw;
use crate::glyph::Icon;
use crate::parts::{Col, Grid, Line, cell, stack};
use crate::status::{lane_title, lanes};
use crate::tip::tip;

pub(crate) fn panel(d: &Draw, item: usize) -> AnyElement {
    if app_mode(&d.snapshot) {
        return apps(d, item);
    }
    let t = d.t;
    let s = &t.status;
    let engine = d.engine.as_deref().filter(|_| d.is_running());
    let wide = d.room.width >= 880.;
    let rows = lanes(&d.snapshot)
        .into_iter()
        .map(|lane| {
            let row = if usize::from(lane) == ASIO_LANE {
                asio(d, engine)
            } else {
                endpoint(
                    d,
                    lane,
                    engine.map(|engine| &engine.endpoints[usize::from(lane)]),
                )
            };
            row.line(d, wide)
        })
        .collect();
    let (cols, head): (Vec<Col>, Vec<SharedString>) = if wide {
        (
            vec![
                Col::Share(2.13),
                Col::Share(1.5),
                Col::Share(1.83),
                Col::Figures(120.),
                Col::Share(1.3),
                Col::Share(1.3),
            ],
            vec![
                s.entrances.into(),
                s.state_label.into(),
                t.upmix.plugin_format.into(),
                s.volume.into(),
                t.upmix.choice_label.into(),
                s.chain_errors.into(),
            ],
        )
    } else {
        (
            vec![
                Col::Share(1.45),
                Col::Share(1.1),
                Col::Share(1.3),
                Col::Share(1.15),
            ],
            vec![
                s.entrances.into(),
                s.state_label.into(),
                t.upmix.plugin_format.into(),
                t.upmix.choice_label.into(),
            ],
        )
    };
    d.panel("entrances", s.entrances, item)
        .child(d.grid(Grid {
            id: "entrances",
            label: s.entrances.into(),
            cols,
            head,
            rows,
        }))
        .draw()
}

/// What a row says, before it is laid out in six columns or four.
struct Row {
    lane: u16,
    purpose: &'static str,
    state: Word,
    reason: Option<String>,
    format: Option<String>,
    /// Under the format: how it is carried, or a DAW's buffer.
    under: Option<String>,
    /// How often the format changed.
    epoch: Option<String>,
    volume: Option<String>,
    upmix: AnyElement,
    /// Among six columns, and after their name in a narrow window.
    errors: Errors,
}

/// The sounds an input could not play as they came.
enum Errors {
    /// Not counted now.
    Unknown,
    None,
    /// How many, as a button that opens them by kind, and the kinds while it
    /// is open.
    Some(AnyElement, Option<AnyElement>),
    /// What the ASIO input counts instead, and whether there is any.
    Own(String, bool),
}

impl Row {
    fn line(self, d: &Draw, wide: bool) -> Line {
        let hint = |words: String| d.hint(words).figures().into_any_element();
        let name = stack([
            d.lane_name(self.lane, lane_title(d, self.lane))
                .min_h(px(22.))
                .into_any_element(),
            hint(self.purpose.to_owned()),
        ]);
        let state = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(4.))
            .child(d.word_within(&self.state, 22))
            .children(self.reason.map(hint))
            .into_any_element();
        let epoch = self.epoch.map(|words| {
            d.hint(words)
                .figures()
                .id(("epoch", usize::from(self.lane)))
                .tooltip(tip(&d.p, d.t.status.epoch_hint))
                .into_any_element()
        });
        let format = std::iter::once(d.maybe(self.format))
            .chain(self.under.map(hint))
            .chain(epoch);
        let title = d.t.status.chain_errors;
        if wide {
            let errors = match self.errors {
                Errors::Unknown => d.maybe(None::<String>),
                Errors::None => d.blank(d.t.status.chain_errors_none),
                Errors::Some(button, kinds) => stack(std::iter::once(button).chain(kinds)),
                Errors::Own(words, true) => cell(words),
                Errors::Own(words, false) => d.blank(words),
            };
            return Line::of([
                name,
                state,
                stack(format),
                d.maybe(self.volume),
                self.upmix,
                errors,
            ]);
        }
        let volume = self
            .volume
            .map(|volume| hint(format!("{} {volume}", d.t.status.volume)));
        let errors = match self.errors {
            Errors::Unknown => None,
            Errors::None => Some(hint(format!("{title} {}", d.t.status.chain_errors_none))),
            Errors::Some(button, kinds) => Some(stack(
                std::iter::once(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(6.))
                        .child(hint(title.to_owned()))
                        .child(button)
                        .into_any_element(),
                )
                .chain(kinds),
            )),
            Errors::Own(words, _) => Some(hint(words)),
        };
        Line::of([
            name,
            state,
            stack(format.chain(volume)),
            stack(std::iter::once(self.upmix).chain(errors)),
        ])
    }
}

fn endpoint(d: &Draw, lane: u16, status: Option<&EndpointStatus>) -> Row {
    let t = d.t;
    let s = &t.status;
    let word = |label: &str, tone| Word {
        label: label.to_owned(),
        tone,
    };
    let (state, reason) = match status {
        None => (word(s.engine_off, Tone::Off), None),
        Some(status) => match (status.unsupported, status.format) {
            (Some(why), _) => (
                word(t.console.not_played, Tone::Warning),
                Some(describe_unsupported(t, why).to_owned()),
            ),
            (None, None) => (word(s.no_input, Tone::Off), None),
            (None, Some(_)) => (word(t.console.receiving, Tone::On), None),
        },
    };
    let format = status.and_then(|status| status.format);
    Row {
        lane,
        purpose: t
            .endpoints
            .get(usize::from(lane))
            .map_or("", |endpoint| endpoint.purpose),
        state,
        reason,
        format: format.map(|it| describe_format(t, Some(it))),
        under: describe_carrier(t, format),
        epoch: status.map(|status| format!("{}\u{a0}{}", s.epoch, count(status.epoch.into()))),
        volume: status.map(|status| describe_volume(t, status.volume_db, status.muted)),
        upmix: upmixer(d, lane),
        errors: status.map_or(Errors::Unknown, |status| errors(d, lane, status)),
    }
}

fn upmixer(d: &Draw, lane: u16) -> AnyElement {
    let t = d.t;
    let view = d
        .snapshot
        .upmix
        .endpoints
        .iter()
        .find(|view| view.endpoint == lane && view.effective != UpmixerChoice::Off);
    let Some(view) = view else {
        return d.blank(t.upmix.off);
    };
    let state = upmix_state(t, &d.snapshot, view, false);
    let name = choice_name(t, view.effective);
    let name = match &view.plugin {
        Some(plugin) => format!("{name} · {}", plugin.name),
        None => name.to_owned(),
    };
    let ink = match state.tone {
        Tone::Warning | Tone::Error => d.p.tone(state.tone).ink,
        _ => d.p.text_2,
    };
    stack([
        cell(name),
        d.hint(state.label).text_color(ink).into_any_element(),
    ])
}

/// How many, and by kind once it is opened. "None" is not a control.
fn errors(d: &Draw, lane: u16, status: &EndpointStatus) -> Errors {
    let t = d.t;
    let p = &d.p;
    let entries = chain_error_entries(t, &status.chain_errors);
    let total = status.chain_errors.total();
    if total == 0 {
        return Errors::None;
    }
    let open = d.state.errors_open.contains(&lane);
    let run = d.turns(move |console, _, _| {
        if !console.state.errors_open.remove(&lane) {
            console.state.errors_open.insert(lane);
        }
    });
    let button = Button::new(SharedString::from(format!("errors-{lane}")))
        .accessibility_label(named(
            Some(lane_title(d, lane)),
            &format!("{} {}", t.status.chain_errors, count(total)),
        ))
        .aria_expanded(open)
        .on_click(move |_, window, cx| run(window, cx))
        .flex_none()
        .h(px(22.))
        .gap(px(4.))
        .ml(px(-4.))
        .px(px(4.))
        .rounded(px(5.))
        .figures()
        .strong()
        .text_color(p.warn.ink)
        .cursor_pointer()
        .hover(|style| style.bg(p.warn.fill))
        .active(|style| style.opacity(0.8))
        .focus_visible(|style| style.shadow(p.ring()))
        .child(print(count(total)).quiet())
        .child((if open { Icon::Up } else { Icon::Down }).draw(p.warn.ink, px(14.)));
    let kinds = open.then(|| {
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(px(2.))
            .children(entries.into_iter().map(|entry| {
                div()
                    .flex()
                    .justify_between()
                    .gap(px(8.))
                    .caption()
                    .text_color(p.text_2)
                    .child(div().min_w_0().child(print(entry.label)))
                    .child(div().flex_none().figures().child(print(count(entry.count))))
            }))
            .into_any_element()
    });
    Errors::Some(button.into_any_element(), kinds)
}

fn asio(d: &Draw, engine: Option<&EngineStatus>) -> Row {
    let t = d.t;
    let (s, c) = (&t.status, &t.console);
    let word = |label: &str, tone| Word {
        label: label.to_owned(),
        tone,
    };
    let status = engine.and_then(|engine| engine.asio.as_ref());
    let line = asio_line(t, status);
    let (state, reason) = match (engine, status) {
        (None, _) => (word(s.engine_off, Tone::Off), None),
        (_, None) => (word(c.waiting, Tone::Off), Some(s.asio_waiting.to_owned())),
        (_, Some(asio)) if asio.fault_reason.is_some() => {
            (word(s.asio_failed, Tone::Error), line.fault.clone())
        }
        (_, Some(asio)) if asio.clock_fault => (
            word(c.clock_stand_in, Tone::Warning),
            Some(s.asio_clock_fault.to_owned()),
        ),
        (_, Some(asio)) => (
            word(c.connected, Tone::On),
            (!asio.client_exe.is_empty()).then(|| asio.client_exe.clone()),
        ),
    };
    let (format, under, errors) = match line.details {
        None => (None, None, Errors::Unknown),
        Some(details) => (
            Some(format!("{} {}", details.layout, details.rate)),
            Some(details.buffer),
            Errors::Own(
                details.underruns,
                status.is_some_and(|asio| asio.underruns > 0),
            ),
        ),
    };
    Row {
        lane: ASIO_LANE as u16,
        purpose: c.asio_purpose,
        state,
        reason,
        format,
        under,
        epoch: None,
        volume: None,
        upmix: d.maybe(None::<String>),
        errors,
    }
}

/// The lanes of the apps' sound (ADR 0043): each its app, with the app also a
/// command, and why the choice is locked while the engine runs.
fn apps(d: &Draw, item: usize) -> AnyElement {
    let t = d.t;
    let e = &t.entrance;
    let snapshot = &d.snapshot;
    let locked = pickers_locked(t, snapshot);
    let rows = d.grouped(e.apps_title, || {
        CAPTURE_LANES
            .into_iter()
            .chain([PASS_LANE])
            .map(|lane| {
                let middle = |inner: AnyElement| {
                    div()
                        .flex()
                        .items_center()
                        .min_h(px(34.))
                        .child(inner)
                        .into_any_element()
                };
                let name = middle(d.lane_name(lane, lane_name(t, lane)).into_any_element());
                if lane == PASS_LANE {
                    return Line::of([
                        name,
                        middle(d.muted(e.driver_only).into_any_element()),
                        middle(d.muted("-").into_any_element()),
                    ]);
                }
                let view = lane_view(snapshot, lane);
                let state = match view {
                    None => d.muted("-").into_any_element(),
                    Some(view) => d
                        .badge(capture_tone(view.state), capture_state_word(t, view.state))
                        .into_any_element(),
                };
                Line::of([name, picker(d, lane, locked), middle(state)])
            })
            .collect()
    });
    d.panel("capture", e.apps_title, item)
        .child(d.grid(Grid {
            id: "capture",
            label: e.apps_title.into(),
            cols: vec![Col::Share(1.), Col::Share(1.6), Col::Share(1.)],
            head: vec![
                e.lane.into(),
                t.settings.routing_app.into(),
                t.status.state_label.into(),
            ],
            rows,
        }))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .children(locked.map(|why| d.hint(why)))
                .child(d.hint(e.closed_app)),
        )
        .draw()
}

fn picker(d: &Draw, lane: u16, locked: Option<&'static str>) -> AnyElement {
    let t = d.t;
    let options = picker_options(t, &d.snapshot, lane);
    let chosen = lane_view(&d.snapshot, lane).map(|view| view.exe.clone());
    // The first lane needs an app; the second may go without.
    let current = if chosen.is_none() && lane == 0 {
        None
    } else {
        options.iter().position(|option| option.exe == chosen)
    };
    d.choose(Choice {
        key: picker_key(lane).into(),
        label: lane_name(t, lane).into(),
        about: None,
        current,
        items: options
            .into_iter()
            .map(|option| Item {
                value: option
                    .exe
                    .clone()
                    .unwrap_or_else(|| "none".to_owned())
                    .into(),
                label: option.label.into(),
                blocked: option.blocked.map(Into::into),
                intent: choose_app(lane, option.exe),
            })
            .collect(),
        placeholder: Some(t.entrance.choose_app),
        locked: locked.map(Into::into),
        fills: true,
    })
}
