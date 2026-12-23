//! The profile page. On the left what the sound is made for, headphones with
//! their BRIR set or speakers with a layout or a correction, and how loud it
//! goes out; on the right where the sounds are, and under the map a tone from
//! each of its directions.

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::base::{ElementExt as _, Tab, Tabs, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Div, FocusHandle, FontWeight, IntoElement, Pixels, Role, ScrollHandle,
    SharedString, Window, div, px,
};
use screen_kit::print;
use screen_model::format::one_decimal;
use screen_model::profile::{
    FileDialog, GAIN_MAX, GAIN_MIN, KINDS, LAYOUTS, brir_dialog, change_hint, channel_table,
    correction_dialog, correction_rows, gain, kind_name, layout_locked, profile_tab,
    show_upmix_apply, use_blocked,
};
use screen_model::upmix::applies;
use ssr_types::DirectionId;
use ssr_types::app::{Intent, Language, ProfileKind, UpmixApply};

use crate::Standard;
use crate::bands::GAP;
use crate::controls::Press;
use crate::select::Item;
use crate::theme::{self, CONTROL};
use crate::ui::{Ui, column, row, sized};

/// The map's column, beside the settings in all but a narrow window.
const SIDE: f32 = 380.;

/// How far the map has to go down its column to stay in sight beside a tone
/// at the foot of a long page. The skin's view keeps what it measured last.
#[derive(Clone, Debug, Default)]
pub struct Beside(Rc<Cell<Measured>>);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Measured {
    /// The columns' top from the page's, unscrolled, and their height.
    top: f32,
    tall: f32,
    map: f32,
}

impl Beside {
    fn down(&self, page: &ScrollHandle) -> f32 {
        let it = self.0.get();
        // Where it stands at rest, if that is nearer the page's top.
        let gone = GAP.min(it.top) - f32::from(page.offset().y) - it.top;
        gone.min(it.tall - it.map).max(0.)
    }

    fn measures(
        &self,
        note: fn(&mut Measured, Bounds<Pixels>, &ScrollHandle),
        page: &ScrollHandle,
    ) -> impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static {
        let (cell, page) = (self.0.clone(), page.clone());
        move |bounds, window, _| {
            let mut now = cell.get();
            note(&mut now, bounds, &page);
            // The column's own height counts the way the map has gone.
            if now != cell.get() {
                cell.set(now);
                window.on_next_frame(|window, _| window.refresh());
            }
        }
    }
}

/// The tones' focus, asked for ahead of the map that shows where it is.
struct Tones {
    handles: Vec<FocusHandle>,
    focused: Option<DirectionId>,
}

impl Tones {
    fn new(ui: &Ui, window: &mut Window, cx: &mut App) -> Self {
        let directions = &ui.snapshot.profile.directions;
        let handles: Vec<_> = (0..directions.len())
            .map(|at| {
                window
                    .use_keyed_state(("tone-focus", at), cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            })
            .collect();
        let focused = directions
            .iter()
            .zip(&handles)
            .find(|(_, focus)| focus.is_focused(window) && window.last_input_was_keyboard())
            .map(|(it, _)| it.id);
        Self { handles, focused }
    }
}

impl Ui {
    pub fn profile(&self, own: &Standard, window: &mut Window, cx: &mut App) -> Div {
        let tones = Tones::new(self, window, cx);
        // The pointer's tone, or the one the keyboard is on.
        let lit = self.kept.tone.or(tones.focused);
        let settings = column(16.)
            .child(self.output_kind())
            .child(self.gain(own, window, cx));
        if self.narrow {
            let map = self.map(&own.map, self.inner().min(360.), lit, window);
            return settings.child(map).child(self.tones(tones, self.inner()));
        }
        let side = self.side();
        let room = self.inner() - side - 16.;
        let map = self.map(&own.map, side - 2. * self.pad() - 2., lit, window);
        let beside = &own.beside;
        div()
            .flex()
            .items_start()
            .gap(px(16.))
            .child(
                settings
                    .child(self.tones(tones, room))
                    .flex_1()
                    .on_prepaint(beside.measures(
                        |it, bounds, page| {
                            let top = bounds.top() - page.bounds().top() - page.offset().y;
                            it.top = f32::from(top);
                            it.tall = f32::from(bounds.size.height);
                        },
                        &self.page,
                    )),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(side))
                    .pt(px(beside.down(&self.page)))
                    .child(map.on_prepaint(beside.measures(
                        |it, bounds, _| it.map = f32::from(bounds.size.height),
                        &self.page,
                    ))),
            )
    }

    /// How wide the map's column is.
    fn side(&self) -> f32 {
        SIDE.min(self.width * 0.38).floor()
    }

    fn output_kind(&self) -> Div {
        let (t, c) = (self.t, self.c);
        let profile = &self.snapshot.profile;
        let open = profile_tab(&self.snapshot, &self.view);
        let tabs = KINDS.into_iter().enumerate().map(|(at, kind)| {
            let chosen = kind == open;
            let in_use = kind == profile.kind;
            let name = kind_name(t, kind);
            let spoken = if in_use {
                format!("{name}, {}", t.profile.in_use)
            } else {
                name.to_owned()
            };
            Tab::new(handle("profile-tab", kind))
                .accessibility_label(spoken)
                .selected(chosen)
                .set_position(at + 1, KINDS.len())
                .h(px(44.))
                .px(px(12.))
                .border_b_2()
                .border_color(if chosen {
                    c.mark
                } else {
                    gpui_kit::transparent_black()
                })
                .gap(px(10.))
                .text_size(px(theme::BODY.0))
                .line_height(px(theme::BODY.1))
                .font_weight(if chosen {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if chosen { c.ink } else { c.muted })
                .hover(move |it| it.text_color(c.ink))
                .focus_visible(move |it| it.rounded(px(CONTROL)).shadow(c.ring(c.surface)))
                .on_click(self.sets(move |view| view.profile_tab = Some(kind)))
                .child(print(name).quiet().one_line())
                .when(in_use, |it| {
                    it.child(
                        row(6.)
                            .child(div().size(px(6.)).rounded_full().bg(c.mark))
                            .child(
                                sized(theme::SMALL)
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c.ink)
                                    .child(print(t.profile.in_use).quiet().one_line()),
                            ),
                    )
                })
        });
        let page = match open {
            ProfileKind::Headphones => self.headphones(),
            ProfileKind::Speakers => self.speakers(),
        };
        self.card()
            .child(self.section(t.profile.output_title))
            .children(
                profile
                    .from_file
                    .then(|| div().pt(px(12.)).child(self.file_note())),
            )
            .child(
                Tabs::new("profile-tabs")
                    .aria_label(t.profile.output_title)
                    .mt(px(4.))
                    .flex()
                    .gap(px(4.))
                    .border_b_1()
                    .border_color(c.line)
                    .children(tabs),
            )
            .child(
                page.id(handle("profile", open))
                    .test_support()
                    .role(Role::TabPanel)
                    .aria_label(kind_name(t, open))
                    .pt(px(20.)),
            )
    }

    /// profile.toml decides everything here: its tag, its name, and what to do.
    fn file_note(&self) -> Div {
        let c = self.c;
        column(4.)
            .px(px(12.))
            .py(px(10.))
            .rounded(px(CONTROL))
            .bg(c.warning_soft)
            .child(
                row(8.)
                    .child(
                        self.tag(self.t.profile.from_file_tag)
                            .border_color(c.warning.opacity(0.45))
                            .text_color(c.warning),
                    )
                    .child(
                        self.value()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(print(self.snapshot.profile.name.clone())),
                    ),
            )
            .child(
                self.value()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.warning)
                    .child(print(self.t.common.profile_file_takes_precedence)),
            )
    }

    /// The switch to a kind that is not in use, first on its tab, and what
    /// changing anything here costs while running.
    fn switch_kind(&self, kind: ProfileKind) -> Option<Div> {
        let p = &self.t.profile;
        let snapshot = &self.snapshot;
        let use_it = (snapshot.profile.kind != kind).then(|| {
            let blocked = use_blocked(self.t, snapshot, kind);
            let label = match kind {
                ProfileKind::Headphones => p.use_headphones,
                ProfileKind::Speakers => p.use_speakers,
            };
            row(12.)
                .flex_wrap()
                .child(
                    self.press(handle("use", kind), label)
                        .primary()
                        .disabled(blocked.is_some())
                        .waits()
                        .sending(
                            self.is_sending(|it| *it == Intent::SetProfileKind(kind)),
                            p.switching,
                        )
                        .about(blocked)
                        .on_click(self.sends(Intent::SetProfileKind(kind))),
                )
                // Under a file the note above has said it.
                .children(
                    blocked
                        .filter(|_| !snapshot.profile.from_file)
                        .map(|why| self.hint(why)),
                )
        });
        let hint = change_hint(self.t, snapshot).filter(|_| !snapshot.profile.from_file);
        if use_it.is_none() && hint.is_none() {
            return None;
        }
        Some(
            column(8.)
                .children(use_it)
                .children(hint.map(|it| self.hint(it))),
        )
    }

    fn headphones(&self) -> Div {
        let p = &self.t.profile;
        let snapshot = &self.snapshot;
        let locked = snapshot.profile.from_file;
        let brir = snapshot.profile.headphones.brir.clone();
        let importing = self.is_sending(|it| matches!(it, Intent::ImportBrir(_)));
        column(20.)
            .children(self.switch_kind(ProfileKind::Headphones))
            .child(
                column(12.)
                    .child(self.lines(&[(p.brir, brir.unwrap_or(p.none.to_owned()))], 96.))
                    .child(self.body(p.brir_body))
                    .child(
                        self.actions()
                            .child(self.picks(
                                "brir-folder",
                                p.brir_folder,
                                brir_dialog(self.t, true),
                                locked,
                                Intent::ImportBrir,
                            ))
                            .child(self.picks(
                                "brir-file",
                                p.brir_file,
                                brir_dialog(self.t, false),
                                locked,
                                Intent::ImportBrir,
                            ))
                            .children(importing.then(|| self.working(p.importing)).flatten()),
                    ),
            )
            .children(self.upmix_apply(ProfileKind::Headphones))
    }

    fn speakers(&self) -> Div {
        column(20.)
            .children(self.switch_kind(ProfileKind::Speakers))
            .child(self.layout())
            .child(self.rule())
            .child(self.correction())
            .child(self.rule())
            .child(self.channels())
            .children(self.upmix_apply(ProfileKind::Speakers))
    }

    /// The layout the speakers stand in while no correction decides it.
    fn layout(&self) -> Div {
        let p = &self.t.profile;
        let speakers = &self.snapshot.profile.speakers;
        let sent = match self.sending.as_deref() {
            Some(Intent::SetSpeakerLayout(layout)) => Some(*layout),
            _ => None,
        };
        let shown = sent.or(speakers.layout);
        // A correction decides the speakers; the saved layout waits behind it.
        let behind = speakers.correction.is_some() && !self.snapshot.profile.from_file;
        column(8.)
            .child(
                row(16.)
                    .child(self.part(p.layout).flex_1())
                    // On the select's line, so nothing under it moves.
                    .children(sent.and_then(|_| self.working(p.applying)))
                    .child(
                        self.select("speaker-layout", p.layout)
                            .items(LAYOUTS.map(|it| Item::new(it.name(), it.name())))
                            .chosen(shown.and_then(|it| LAYOUTS.iter().position(|&l| l == it)))
                            // A speaker profile.toml lays them out its own way.
                            .empty(p.layout_from_file)
                            .width(if shown.is_some() { 132. } else { 200. })
                            .disabled(layout_locked(&self.snapshot))
                            .waits()
                            .sending(sent.is_some())
                            .on_choose(
                                self.chooses((), |(), at| Intent::SetSpeakerLayout(LAYOUTS[at])),
                            ),
                    ),
            )
            .children(behind.then(|| self.hint(p.layout_by_correction)))
    }

    fn correction(&self) -> Div {
        let p = &self.t.profile;
        let snapshot = &self.snapshot;
        let locked = snapshot.profile.from_file;
        let working = match self.sending.as_deref() {
            Some(Intent::ImportCorrection(_)) => Some(p.importing),
            Some(Intent::ClearCorrection) => Some(p.applying),
            _ => None,
        };
        let rows: Vec<_> = correction_rows(self.t, snapshot)
            .into_iter()
            .map(|(name, value)| (name, value.to_owned()))
            .collect();
        let clear = snapshot.profile.speakers.correction.is_some().then(|| {
            self.press("correction-clear", p.correction_clear)
                .disabled(locked)
                .waits()
                .on_click(self.sends(Intent::ClearCorrection))
        });
        column(12.)
            .child(self.part(p.correction_title))
            .child(self.body(p.correction_body))
            .child(self.lines(&rows, 56.))
            .child(
                self.actions()
                    .child(self.picks(
                        "correction-import",
                        p.correction_import,
                        correction_dialog(self.t),
                        locked,
                        Intent::ImportCorrection,
                    ))
                    .children(clear)
                    .children(working.and_then(|it| self.working(it))),
            )
    }

    /// What each channel of the device plays, as many side by side as fit.
    fn channels(&self) -> Div {
        let c = self.c;
        let width = if self.narrow {
            self.inner()
        } else {
            self.inner() - self.side() - 16.
        };
        // A number, the longest name and the subwoofer's tag.
        let least = match self.t.language {
            Language::Ko => 132.,
            Language::En => 160.,
        };
        let across = ((width + 16.) / (least + 16.)).floor().max(1.) as u16;
        let cells = channel_table(self.t, &self.snapshot).into_iter().map(|it| {
            row(8.)
                .h(px(36.))
                .min_w_0()
                .border_t_1()
                .border_color(c.line)
                .child(
                    self.muted()
                        .flex_none()
                        .w(px(20.))
                        .child(print(it.channel.to_string())),
                )
                .child(
                    self.value()
                        .flex_none()
                        .font_weight(FontWeight::MEDIUM)
                        .child(print(it.name.to_owned()).one_line()),
                )
                .children(it.tag.map(|tag| self.tag(tag)))
        });
        column(12.)
            .child(self.part(self.t.profile.channels_title))
            .child(
                div()
                    .grid()
                    .grid_cols(across)
                    .gap_x(px(16.))
                    .children(cells),
            )
    }

    /// Whether this kind takes the upmixers; there only while some input has
    /// one. A profile.toml does not lock it.
    fn upmix_apply(&self, kind: ProfileKind) -> Option<Div> {
        if !show_upmix_apply(&self.snapshot) {
            return None;
        }
        let sent = match self.sending.as_deref() {
            Some(Intent::SetUpmixApply(it)) if it.kind == kind => Some(it.on),
            _ => None,
        };
        let on = sent.unwrap_or_else(|| applies(&self.snapshot, kind));
        let p = &self.t.profile;
        Some(
            column(20.).child(self.rule()).child(
                self.toggle(handle("upmix-apply", kind), p.upmix_apply)
                    .hint(p.upmix_apply_hint)
                    .on(on)
                    .waits()
                    .sending(sent.is_some())
                    .on_change(
                        self.switches(move |on| Intent::SetUpmixApply(UpmixApply { kind, on })),
                    ),
            ),
        )
    }

    fn gain(&self, own: &Standard, window: &mut Window, cx: &mut App) -> Div {
        let p = &self.t.profile;
        let value = own.gain.settle(gain(self), window, cx);
        let marks = [
            (GAIN_MIN, format!("{GAIN_MIN:.0}").into()),
            (0., "0".into()),
            (GAIN_MAX, format!("+{GAIN_MAX:.0}").into()),
        ];
        self.card()
            .gap(px(12.))
            .child(
                column(4.)
                    .child(
                        row(16.)
                            .justify_between()
                            .child(self.section(p.gain_title))
                            .child(self.readout(format!(
                                "{}\u{a0}{}",
                                one_decimal(value),
                                p.gain_unit
                            ))),
                    )
                    .child(self.hint(p.gain_body)),
            )
            .child(self.slider(p.gain_label, &own.gain, &marks, false, window, cx))
    }

    /// A slider's value, at the end of its title's line.
    pub fn readout(&self, text: String) -> Div {
        sized(theme::SECTION)
            .flex_none()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(self.c.ink)
            .child(print(text).one_line())
    }

    /// A tone from each direction, `width` across.
    fn tones(&self, tones: Tones, width: f32) -> Div {
        let p = &self.t.profile;
        let directions = &self.snapshot.profile.directions;
        let running = self.is_running();
        let across = ((width + 8.) / (64. + 8.)).floor().max(1.) as u16;
        let tones = directions.iter().zip(tones.handles).map(|(it, focus)| {
            let id = it.id;
            let key = format!("direction-{}", id.0);
            let angles = (p.angles)(&it.azimuth_deg, &it.elevation_deg);
            let intent = Intent::TestDirection(id);
            let sending = self.sending.as_deref() == Some(&intent);
            self.press(key.clone(), it.name.clone())
                .fills()
                .focus(focus)
                .disabled(!running)
                .waits()
                .spinning(sending, it.name.clone())
                .about(Some(angles.clone()))
                .tip(crate::tip::line(self, &key, angles))
                .on_hover({
                    let point = self.points();
                    move |over, _, cx| point(over.then_some(id), cx)
                })
                .on_click(self.sends(intent))
        });
        self.card()
            .gap(px(12.))
            .child(
                column(4.)
                    .child(self.section(p.test_title))
                    .child(self.hint(p.test_body)),
            )
            .child(if directions.is_empty() {
                self.hint(p.no_directions).into_any_element()
            } else {
                div()
                    .id("directions")
                    .role(Role::Group)
                    .aria_label(p.test_label)
                    .grid()
                    .grid_cols(across)
                    .gap(px(8.))
                    .children(tones)
                    .into_any_element()
            })
            .children(
                (!running && !directions.is_empty())
                    .then(|| self.hint(self.t.common.test_after_enable)),
            )
    }

    /// Asks the shell for a file or a folder and sends what is picked.
    pub fn picks<F>(
        &self,
        id: impl Into<SharedString>,
        label: &'static str,
        dialog: FileDialog,
        locked: bool,
        intent: F,
    ) -> Press
    where
        F: Fn(PathBuf) -> Intent + Clone + 'static,
    {
        self.press(id, label)
            .disabled(locked)
            .waits()
            .on_click(self.does(move |screen, cx| {
                let intent = intent.clone();
                match dialog.filter {
                    None => screen.pick_folder(dialog.title.into(), intent, cx),
                    Some(name) => {
                        let kind = screen_kit::FileKind {
                            name: name.into(),
                            extensions: dialog.extensions,
                        };
                        screen.pick_file(dialog.title.into(), kind, intent, cx);
                    }
                }
            }))
    }
}

/// `profile-tab-headphones` and the like: the name ADR 0041 gives the control.
fn handle(name: &str, kind: ProfileKind) -> SharedString {
    let kind = match kind {
        ProfileKind::Headphones => "headphones",
        ProfileKind::Speakers => "speakers",
    };
    format!("{name}-{kind}").into()
}
