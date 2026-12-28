//! What comes in. With the driver, one row for each of its three devices,
//! there while it is off too, by name and purpose, so it is seen what to play
//! into. With app sound, the lanes and their apps.

use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Div, FontWeight, IntoElement, div, fill, size};
use screen_kit::{moving, print, px};
use screen_model::entrance::{
    CAPTURE_LANES, PASS_LANE, app_mode, capture_state_word, capture_tone, choose_app, lane_name,
    lane_view, picker_key, picker_options, pickers_locked,
};
use screen_model::map::strength;
use screen_model::power::{Signal, lit_lanes, loudest, signals};
use screen_model::status::{
    AsioRow, InputRow, SHOWN_ENDPOINTS, UpmixLine, asio_row, input_row, input_rows,
};
use screen_model::{Tone, Word};
use ssr_types::app::Intent;

use crate::controls::lamp;
use crate::glyph::Glyph;
use crate::select::Item;
use crate::status::GAP as COLUMNS;
use crate::theme;
use crate::ui::{Ui, column, row, sized};

/// The columns a row keeps: its name, and at its end the volume and the
/// errors, both under a heading of their own.
const NAME: f32 = 232.;
const NAME_NARROW: f32 = 212.;
const VOLUME: f32 = 132.;
const ERRORS: f32 = 164.;
/// The card that has room for them beside the longest format and its level.
const COLUMNED: f32 = 930.;

impl Ui {
    /// A row has its volume and errors in columns of their own; without the room
    /// they stand under the format, each with its name.
    fn columned(&self) -> bool {
        self.inner() >= COLUMNED
    }

    /// `None` when there is nothing to list: app sound without the ASIO input.
    pub fn inputs(&self) -> Option<Div> {
        let apps = app_mode(&self.snapshot);
        let rows = if self.is_running() {
            input_rows(self)
        } else if apps {
            Vec::new()
        } else {
            (0..SHOWN_ENDPOINTS as u16)
                .map(|at| input_row(self.t, at, None, None))
                .collect()
        };
        let asio = asio_row(self);
        if rows.is_empty() && asio.is_none() {
            return None;
        }
        let live = self.is_running() && !rows.is_empty();
        let heads = (live && self.columned()).then(|| {
            [
                (self.t.status.volume, VOLUME),
                (self.t.status.chain_errors, ERRORS),
            ]
            .map(|(name, width)| {
                self.muted()
                    .w(px(width))
                    .flex_none()
                    .text_right()
                    .child(print(name).one_line())
            })
        });
        let signals = signals(self.engine.as_deref(), &lit_lanes(&self.snapshot));
        Some(
            self.card()
                .pb(px(8.))
                .child(
                    row(16.)
                        .pb(px(12.))
                        .child(self.section(self.t.status.entrances).flex_1())
                        .children(heads.into_iter().flatten()),
                )
                .children(rows.into_iter().map(|it| {
                    let signal = signals[usize::from(it.index)];
                    self.input(it, signal, live)
                }))
                .children(asio.map(|it| self.asio(it))),
        )
    }

    /// One row's frame: the lamp, the name and purpose, and the rest.
    fn line(&self, lamp: Div, name: String, purpose: Option<&'static str>, rest: Div) -> Div {
        let words = column(0.)
            .child(
                sized(theme::BODY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(self.c.ink)
                    .child(print(name)),
            )
            .children(purpose.map(|it| self.muted().child(print(it).balance())));
        let head = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .flex_none()
            .w(px(if self.narrow { NAME_NARROW } else { NAME }))
            .child(row(0.).h(px(theme::BODY.1)).flex_none().child(lamp))
            .child(words.flex_1());
        div()
            .flex()
            .items_start()
            .gap(px(16.))
            .py(px(14.))
            .border_t(px(1.))
            .border_color(self.c.line)
            .child(head)
            .child(rest.flex_1().min_w_0())
    }

    fn input(&self, it: InputRow, signal: Signal, live: bool) -> impl IntoElement {
        let c = self.c;
        // Sound is a full lamp, a format without sound its ring in the same
        // green, nothing a grey ring.
        let lamp = match signal {
            Signal::Sound => lamp(&c, Tone::On, 8.),
            Signal::Idle => lamp(&c, Tone::Off, 8.).border_color(c.success),
            Signal::None => lamp(&c, Tone::Off, 8.),
        };
        if !live {
            // Off, a row is a name and what it is for, on one line.
            return self.line(
                lamp,
                it.name,
                None,
                div().child(
                    self.muted()
                        .line_height(px(theme::BODY.1))
                        .child(print(it.purpose)),
                ),
            );
        }
        let failing = !it.errors.is_empty();
        let open = failing && self.kept.errors[usize::from(it.index)];
        let silent = it.idle || signal == Signal::None;
        // The level belongs to the sound that comes in, so it ends the line
        // that names it: beside the volume it would pass for its scale.
        let level = (signal != Signal::None).then(|| self.level(it.index));
        let format = row(16.)
            .items_start()
            .child(
                sized(theme::BODY)
                    .flex_1()
                    .min_w_0()
                    .when(!silent, |it| it.font_weight(FontWeight::MEDIUM))
                    .text_color(if silent { c.muted } else { c.ink })
                    .child(print(it.format)),
            )
            .children(level);
        let about = column(4.)
            .items_start()
            .flex_1()
            .child(
                column(0.)
                    .w_full()
                    .child(format)
                    .children(it.carrier.map(|carrier| self.muted().child(print(carrier)))),
            )
            .children(it.upmix.map(|line| self.upmix_line(line)))
            .children(it.unsupported.map(|why| self.alarm(Tone::Warning, why)));

        let volume = it.volume.unwrap_or_default();
        let errors = it.error_total.unwrap_or_default();
        let index = usize::from(it.index);
        let errors = if failing {
            self.press(format!("errors-{index}"), errors)
                .quiet()
                .small()
                .ink(c.warning)
                .glyph(if open { Glyph::Up } else { Glyph::Down })
                .expanded(open)
                .of(it.name.clone())
                .about(Some(self.t.status.chain_errors))
                .on_click(self.keeps(move |kept| kept.errors[index] = !kept.errors[index]))
                .into_any_element()
        } else {
            self.value().child(print(errors)).into_any_element()
        };
        let kinds = open.then(|| {
            column(0.).pt(px(8.)).children(it.errors.iter().map(|kind| {
                self.muted()
                    .flex()
                    .justify_between()
                    .gap(px(16.))
                    .py(px(4.))
                    .child(div().min_w_0().child(print(kind.label)))
                    .child(
                        self.value()
                            .flex_none()
                            .child(print(screen_model::format::count(kind.count))),
                    )
            }))
        });

        let rest = if !self.columned() {
            column(6.)
                .child(about)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(16.))
                        .child(
                            row(8.)
                                .child(self.muted().child(print(self.t.status.volume)))
                                .child(self.value().child(print(volume))),
                        )
                        .child(
                            row(8.)
                                .child(self.muted().child(print(self.t.status.chain_errors)))
                                .child(
                                    // Its padding is not the line's.
                                    div()
                                        .when(failing, |it| it.mx(px(-13.)).my(px(-5.)))
                                        .child(errors),
                                ),
                        ),
                )
                .children(kinds)
        } else {
            column(0.)
                .child(
                    div()
                        .flex()
                        .items_start()
                        .gap(px(16.))
                        .child(about)
                        .child(
                            self.value()
                                .flex_none()
                                .w(px(VOLUME))
                                .line_height(px(theme::BODY.1))
                                .text_right()
                                .child(print(volume)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .w(px(ERRORS))
                                .h(px(theme::BODY.1))
                                .items_center()
                                .justify_end()
                                .child(
                                    // The mark's end stands on the column's.
                                    div().when(failing, |it| it.mr(px(-13.))).child(errors),
                                ),
                        ),
                )
                .children(kinds)
        };
        self.line(lamp, it.name, Some(it.purpose), rest)
    }

    /// How loud the input's loudest sound is now, from -60 dBFS up, and an
    /// empty track for a format without sound. The words beside it carry the
    /// row; this only shows that it moves.
    fn level(&self, input: u16) -> Div {
        let filled = self.c.success;
        row(0.)
            .flex_none()
            .w(px(if self.narrow { 48. } else { 72. }))
            .h(px(theme::BODY.1))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(4.))
                    .rounded_full()
                    .bg(self.c.line)
                    .child(moving(self, move |engine, track, window, _| {
                        let level = engine.map_or(0., |it| strength(loudest(it, input)) as f32);
                        if level > 0. {
                            let size = size(track.size.width * level.max(0.06), track.size.height);
                            let bar = Bounds::new(track.origin, size);
                            window.paint_quad(
                                fill(bar, filled).corner_radii(track.size.height * 0.5),
                            );
                        }
                    })),
            )
    }

    /// The upmixer this input goes through and, when its sound goes around it,
    /// why.
    fn upmix_line(&self, line: UpmixLine) -> Div {
        let ink = match line.word.tone {
            Tone::Warning => self.c.warning,
            _ => self.c.ink,
        };
        column(0.)
            .child(self.word(&line.word, theme::UI).text_color(ink))
            .children(
                line.reason
                    .map(|why| self.muted().pl(px(16.)).child(print(why))),
            )
    }

    /// The ASIO input, the last row: the DAW that holds it and how it plays.
    fn asio(&self, it: AsioRow) -> impl IntoElement {
        let c = self.c;
        let tone = it.client.tone;
        let waiting = tone == Tone::Off;
        let ink = match tone {
            Tone::Off => c.muted,
            Tone::Error => c.error,
            _ => c.ink,
        };
        let details = it.details.map(|it| {
            self.muted().child(print(
                [it.rate, it.buffer, it.layout, it.underruns].join(" · "),
            ))
        });
        let rest = column(4.)
            .items_start()
            .child(
                column(0.)
                    .child(
                        sized(theme::BODY)
                            .when(!waiting, |it| it.font_weight(FontWeight::MEDIUM))
                            .text_color(ink)
                            .child(print(it.client.label)),
                    )
                    .children(details),
            )
            .children(it.warning.map(|why| self.alarm(Tone::Warning, why)))
            .children(it.fault.map(|why| self.alarm(Tone::Error, why)));
        self.line(lamp(&c, tone, 8.), self.t.asio.to_owned(), None, rest)
    }

    /// The lanes of the app-sound entrance: the app each takes, and how it
    /// stands. PASS is the driver's alone and says so.
    pub fn captures(&self) -> Div {
        let (t, c) = (self.t, self.c);
        let locked = pickers_locked(t, &self.snapshot);
        // The state stands close by its app, on the line of the measurements'
        // last column.
        let widths = if self.narrow {
            (148., 128.)
        } else {
            (NAME, (self.inner() - 2. * COLUMNS) / 3.)
        };
        let line = |first: gpui_kit::AnyElement, app: Div, state: Div| {
            row(16.)
                .py(px(10.))
                .border_t(px(1.))
                .border_color(c.line)
                .child(div().flex_none().w(px(widths.0)).child(first))
                .child(app.flex_1().min_w_0())
                .child(state.flex_none().w(px(widths.1)))
        };
        let head = |text: &'static str| self.muted().child(print(text).one_line());
        let lanes = CAPTURE_LANES.into_iter().map(|lane| {
            let view = lane_view(&self.snapshot, lane);
            let state = match view {
                Some(view) => self.word(
                    &Word {
                        label: capture_state_word(t, view.state).to_owned(),
                        tone: capture_tone(view.state),
                    },
                    theme::UI,
                ),
                None => self.muted().child(print("-").quiet()),
            };
            line(
                self.lane(lane).into_any_element(),
                div().child(self.picker(lane, locked.is_some())),
                state,
            )
        });
        let pass = line(
            self.lane(PASS_LANE).into_any_element(),
            self.muted().child(print(t.entrance.driver_only)),
            div(),
        );
        self.card()
            .pb(px(self.pad() - 4.))
            .child(self.section(t.entrance.apps_title))
            .child(
                row(16.)
                    .pt(px(12.))
                    .pb(px(8.))
                    .child(
                        div()
                            .flex_none()
                            .w(px(widths.0))
                            .child(head(t.entrance.lane)),
                    )
                    .child(div().flex_1().child(head(t.settings.routing_app)))
                    .child(
                        div()
                            .flex_none()
                            .w(px(widths.1))
                            .child(head(t.status.state_label)),
                    ),
            )
            .children(lanes)
            .child(pass)
            .child(
                column(4.)
                    .pt(px(16.))
                    .border_t(px(1.))
                    .border_color(c.line)
                    // Why the pickers are locked comes first, next to them.
                    .children(locked.map(|why| self.hint(why).text_color(c.ink)))
                    .child(self.hint(t.entrance.closed_app)),
            )
    }

    /// A lane's name beside its colour, as on the sound map.
    fn lane(&self, lane: u16) -> Div {
        let dot = if lane == PASS_LANE {
            lamp(&self.c, Tone::Off, 8.)
        } else {
            div()
                .flex_none()
                .size(px(8.))
                .rounded_full()
                .bg(self.c.lane(lane))
        };
        row(12.).child(dot).child(
            sized(theme::BODY)
                .font_weight(FontWeight::MEDIUM)
                .text_color(self.c.ink)
                .child(print(lane_name(self.t, lane)).one_line()),
        )
    }

    fn picker(&self, lane: u16, locked: bool) -> impl IntoElement + use<> {
        let t = self.t;
        let options = picker_options(t, &self.snapshot, lane);
        let own = lane_view(&self.snapshot, lane).map(|it| it.exe.clone());
        let sent = match self.sending.as_deref() {
            Some(Intent::ChooseCaptureApp(choice)) if choice.lane == lane => {
                Some(choice.exe.clone())
            }
            _ => None,
        };
        let shown = sent.clone().unwrap_or(own);
        let chosen = options.iter().position(|it| it.exe == shown);
        let items: Vec<_> = options
            .iter()
            .map(|it| {
                let key = it.exe.clone().unwrap_or_else(|| "none".to_owned());
                Item::new(key, it.label.clone()).blocked(it.blocked)
            })
            .collect();
        let send = self.chooses(options, move |options, at| {
            choose_app(lane, options[at].exe.clone())
        });
        let name = format!("{} {}", lane_name(t, lane), t.settings.routing_app);
        self.select(picker_key(lane), name)
            .items(items)
            .chosen(chosen)
            .empty(t.entrance.choose_app)
            .disabled(locked)
            .waits()
            .sending(sent.is_some())
            .width(if self.narrow { 264. } else { 360. })
            .on_choose(send)
    }
}
