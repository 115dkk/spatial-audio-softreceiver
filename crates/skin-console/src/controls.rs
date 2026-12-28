//! The controls every page uses. Each files itself as a command of the
//! palette (law 5) and shows the same states: under the pointer, pressed,
//! focused, locked and waiting for its answer.

use std::fmt::Display;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use gpui_kit::base::{Button, ButtonStyles, Switch};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClipboardItem, Div, FontFeatures, FontWeight, SharedString, div};
use screen_kit::{FileKind, print, px};
use screen_model::profile::FileDialog;
use ssr_types::app::Intent;
use std::path::PathBuf;

use crate::draw::{Draw, Run};
use crate::glyph::{Icon, spinner};
use crate::theme::{BODY, CAPTION, CONTROL, SOFT};

static TNUM: LazyLock<FontFeatures> =
    LazyLock::new(|| FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)])));

/// Text styles the pages repeat.
pub(crate) trait Type: Styled + Sized {
    /// Figures of one width, so a number that changes does not shake.
    fn figures(self) -> Self {
        self.font_features(TNUM.clone())
    }

    fn body(self) -> Self {
        self.text_size(px(BODY)).line_height(px(21.))
    }

    fn caption(self) -> Self {
        self.text_size(px(CAPTION)).line_height(px(19.))
    }

    fn strong(self) -> Self {
        self.font_weight(FontWeight::BOLD)
    }
}

impl<T: Styled> Type for T {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// The one primary action.
    Ink,
    Line,
    /// Words with a line under them, beside a value.
    Quiet,
}

/// A button being described; [`Press::draw`] files and draws it.
pub(crate) struct Press<'d> {
    d: &'d Draw<'d>,
    key: SharedString,
    label: SharedString,
    run: Run,
    look: Look,
    locked: Option<SharedString>,
    follows_busy: bool,
    pending: bool,
    pending_label: Option<&'static str>,
    keeps_width: bool,
    min_width: f32,
    about: Option<SharedString>,
    under: Option<(SharedString, SharedString)>,
    expanded: Option<bool>,
    fills: bool,
}

impl<'d> Draw<'d> {
    /// A button that sends an intent. `mine` says whether the intent in
    /// flight, if any, is this button's.
    pub(crate) fn act(
        &'d self,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        intent: Intent,
    ) -> Press<'d> {
        let pending = self.is_sending(|sent| *sent == intent);
        Press {
            pending,
            ..self.press(key, label, self.sender(intent))
        }
    }

    /// A button that does something else. It is locked while an intent is in
    /// flight unless told otherwise.
    pub(crate) fn press(
        &'d self,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        run: Run,
    ) -> Press<'d> {
        Press {
            d: self,
            key: key.into(),
            label: label.into(),
            run,
            look: Look::Line,
            locked: None,
            follows_busy: true,
            pending: false,
            pending_label: None,
            keeps_width: false,
            min_width: 0.,
            about: None,
            under: None,
            expanded: None,
            fills: false,
        }
    }

    /// A button that asks the shell for a file or a folder and sends what
    /// `intent` makes of the path.
    pub(crate) fn pick(
        &'d self,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        dialog: FileDialog,
        intent: impl Fn(PathBuf) -> Intent + Clone + 'static,
    ) -> Press<'d> {
        let act = self.frame.does(move |screen, cx| {
            let intent = intent.clone();
            match dialog.filter {
                None => screen.pick_folder(dialog.title.into(), intent, cx),
                Some(name) => {
                    let kind = FileKind {
                        name: name.into(),
                        extensions: dialog.extensions,
                    };
                    screen.pick_file(dialog.title.into(), kind, intent, cx);
                }
            }
        });
        self.press(key, label, crate::draw::from_click(act))
    }
}

impl Press<'_> {
    pub(crate) fn ink(mut self) -> Self {
        self.look = Look::Ink;
        self
    }

    pub(crate) fn quiet(mut self) -> Self {
        self.look = Look::Quiet;
        self
    }

    /// Why it cannot be used now.
    pub(crate) fn locked(mut self, reason: Option<impl Into<SharedString>>) -> Self {
        self.locked = reason.map(Into::into);
        self
    }

    /// It sends nothing and leads to nothing sent, so it works at any time.
    pub(crate) fn any_time(mut self) -> Self {
        self.follows_busy = false;
        self
    }

    /// The words beside the spinner while its intent is in flight. A button
    /// without them keeps its label's place and shows the spinner alone.
    pub(crate) fn waiting(mut self, label: &'static str) -> Self {
        self.pending_label = Some(label);
        self
    }

    /// The same, but the words are only announced: the button keeps its width.
    pub(crate) fn waiting_in_place(mut self, label: &'static str) -> Self {
        self.keeps_width = true;
        self.waiting(label)
    }

    pub(crate) fn at_least(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }

    /// What the label leaves to the row it stands in, for who hears it alone.
    pub(crate) fn about(mut self, about: impl Into<SharedString>) -> Self {
        self.about = Some(about.into());
        self
    }

    /// A second, smaller line, and what it says aloud.
    pub(crate) fn under(
        mut self,
        line: impl Into<SharedString>,
        says: impl Into<SharedString>,
    ) -> Self {
        self.under = Some((line.into(), says.into()));
        self
    }

    /// It opens and closes something.
    pub(crate) fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
        self
    }

    /// Fills the cell of a grid it stands in.
    pub(crate) fn tile(mut self) -> Self {
        self.fills = true;
        self
    }

    pub(crate) fn draw(self) -> AnyElement {
        let d = self.d;
        let p = &d.p;
        let faint = !self.pending && d.is_faint(self.locked.is_some(), self.follows_busy);
        let why = self.locked;
        let reason = match why.clone() {
            Some(own) => Some(own),
            None if self.follows_busy => d.lock(None),
            None => None,
        };
        d.command(
            self.key.clone(),
            self.label.clone(),
            None,
            reason.clone(),
            self.run.clone(),
        );
        let said = match self.pending_label {
            Some(words) if self.pending => words.into(),
            _ => self.label.clone(),
        };
        // The spinner stands over the label, or before the words that say
        // what is being waited for.
        let over = self.pending && (self.keeps_width || self.pending_label.is_none());
        let shown = if over { &self.label } else { &said };
        let ink = match self.look {
            Look::Ink => p.on_primary,
            Look::Line | Look::Quiet => p.text,
        };
        let words = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .when(over, |this| this.opacity(0.))
            .when(self.pending && !over, |this| {
                this.child(spinner(ink, px(14.)))
            })
            .child(
                // The line is under the words, not under what a trim adds.
                div()
                    .min_w_0()
                    .when(self.look == Look::Quiet, |this| {
                        this.underline().text_decoration_color(p.control)
                    })
                    .child(print(shown.clone()).quiet()),
            )
            .children(d.trim.chip(&self.key, d.frame));
        let mut called = named(self.about.as_ref(), &said);
        if let Some((_, says)) = &self.under {
            called = format!("{called}, {says}").into();
        }
        let run = self.run;
        let button = Button::new(self.key.clone())
            .accessibility_label(called)
            .when_some(why, |this, why| this.aria_description(why))
            .disabled(reason.is_some())
            .on_click(move |_, window, cx| run(window, cx))
            .relative()
            .flex_none()
            .max_w_full()
            .text_center()
            .body()
            .text_color(ink)
            .rounded(px(SOFT))
            .cursor_pointer()
            .focus_visible(|style| style.shadow(p.ring()));
        let button = match self.look {
            Look::Ink => button
                .min_h(px(CONTROL))
                .min_w(px(self.min_width))
                .px(px(16.))
                .py(px(5.))
                .strong()
                .bg(p.primary)
                .hover(|style| style.bg(p.primary_hover))
                .active(|style| style.opacity(0.85)),
            Look::Line => button
                .min_h(px(CONTROL))
                .min_w(px(self.min_width))
                .px(px(14.))
                .py(px(5.))
                .border(px(1.))
                .border_color(p.control)
                .bg(p.surface)
                .hover(|style| style.bg(p.raised))
                .active(|style| style.bg(p.line)),
            Look::Quiet => button
                .rounded(px(4.))
                .hover(|style| style.text_color(p.text).bg(p.raised))
                .active(|style| style.bg(p.line)),
        };
        button
            .styles(|styles: ButtonStyles| {
                let pending = self.pending;
                styles.disabled(|style| {
                    let style = if faint { style.opacity(0.5) } else { style };
                    if pending {
                        style.cursor_default()
                    } else {
                        style.cursor_not_allowed()
                    }
                })
            })
            .when(self.under.is_some(), |this| this.flex_col())
            .when(self.fills, |this| this.w_full().px(px(4.)))
            .child(words)
            .children(self.under.map(|(line, _)| {
                div()
                    .caption()
                    .figures()
                    .text_color(p.text_2)
                    .when(over, |this| this.opacity(0.))
                    .child(print(line).quiet())
            }))
            .when(over, |this| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(spinner(ink, px(14.))),
                )
            })
            .when_some(self.expanded, |this, open| this.aria_expanded(open))
            .into_any_element()
    }
}

/// An on/off switch; its label is part of it, so the whole of it is the
/// target.
pub(crate) struct Toggle {
    pub key: &'static str,
    pub label: &'static str,
    /// What the label leaves to the row it stands in, for who hears it alone.
    pub about: Option<&'static str>,
    /// As the switch shows it: a change in flight already stands where it
    /// goes.
    pub on: bool,
    /// Why it cannot be turned now, beyond an intent in flight.
    pub locked: Option<SharedString>,
    /// Waits while any intent is in flight.
    pub follows_busy: bool,
    /// Its own change is in flight.
    pub busy: bool,
}

impl Draw<'_> {
    /// `turn` makes what sends the new value.
    pub(crate) fn toggle(&self, toggle: Toggle, turn: impl FnOnce(bool) -> Run) -> AnyElement {
        let p = &self.p;
        let Toggle {
            key,
            label,
            about,
            on,
            locked,
            follows_busy,
            busy,
        } = toggle;
        let faint = !busy && self.is_faint(locked.is_some(), follows_busy);
        let why = locked.clone();
        let locked = if follows_busy {
            self.lock(locked)
        } else {
            locked
        };
        let run = turn(!on);
        let word = if on {
            self.t.common.turn_off
        } else {
            self.t.common.turn_on
        };
        let said = named(about, label);
        self.command(key, said.clone(), Some(word), locked.clone(), run.clone());
        let off = locked.is_some();
        Switch::new(key)
            .accessibility_label(said)
            .when_some(why, |this, why| this.aria_description(why))
            .checked(on)
            .disabled(off)
            .on_change(move |_, _, window, cx| run(window, cx))
            .flex()
            .items_center()
            .gap(px(10.))
            .min_h(px(CONTROL))
            .max_w_full()
            .rounded(px(6.))
            .group(key)
            .cursor_pointer()
            .focus_visible(|style| style.shadow(p.ring()))
            .when(off, |this| this.cursor_not_allowed())
            .child(
                div()
                    .relative()
                    .flex_none()
                    .when(!off, |this| {
                        this.group_hover(key, |style| {
                            if on {
                                style.opacity(0.85)
                            } else {
                                style.bg(p.raised).border_color(p.text_2)
                            }
                        })
                    })
                    .w(px(36.))
                    .h(px(20.))
                    .rounded_full()
                    .border(px(2.))
                    .border_color(if on { p.ink } else { p.control })
                    .bg(if on { p.ink } else { p.surface })
                    .when(faint, |this| this.opacity(0.5))
                    .child(
                        div()
                            .absolute()
                            .top(px(2.))
                            .left(px(if on { 18. } else { 2. }))
                            .size(px(12.))
                            .rounded_full()
                            .bg(if on { p.on_ink } else { p.control }),
                    ),
            )
            .child(
                div()
                    .min_w_0()
                    .when(faint, |this| this.text_color(p.text_3))
                    .child(print(label).quiet()),
            )
            .when(busy, |this| this.child(spinner(p.text_2, px(14.))))
            .into_any_element()
    }

    /// A button that copies text people paste elsewhere: a glyph beside a
    /// value, or a worded one in a section's head. It says so for a moment.
    pub(crate) fn copy(
        &self,
        key: &'static str,
        value: String,
        label: &'static str,
        worded: bool,
    ) -> AnyElement {
        let p = &self.p;
        let done = self.state.copied == Some(key);
        let run = self.turns(move |console, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
            console.state.copied = Some(key);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SAID).await;
                this.update(cx, |console, cx| {
                    if console.state.copied == Some(key) {
                        console.state.copied = None;
                        cx.notify();
                    }
                })
            })
            .detach();
        });
        self.command(key, label, None, None, run.clone());
        let words = if done { self.t.console.copied } else { label };
        let ink = if done { p.good.ink } else { p.text_2 };
        let icon = if done { Icon::Done } else { Icon::Copy };
        Button::new(key)
            .accessibility_label(words)
            .on_click(move |_, window, cx| run(window, cx))
            .flex_none()
            .h(px(28.))
            .gap(px(6.))
            .rounded(px(SOFT))
            .caption()
            .text_color(ink)
            .cursor_pointer()
            .hover(|style| style.bg(p.raised))
            .active(|style| style.bg(p.line))
            .focus_visible(|style| style.shadow(p.ring()))
            .map(|this| {
                if worded {
                    this.px(px(10.))
                        .border(px(1.))
                        .border_color(p.line_strong)
                        .bg(p.surface)
                } else {
                    this.w(px(28.))
                }
            })
            .child(icon.draw(ink, px(14.)))
            .when(worded, |this| this.child(print(words).quiet()))
            .into_any_element()
    }
}

/// A control's name with what it is about, for who does not see the row it
/// stands in.
pub(crate) fn named(about: Option<impl Display>, label: &str) -> SharedString {
    match about {
        Some(about) => format!("{about}: {label}").into(),
        None => label.to_owned().into(),
    }
}

/// How long a copy says it was made.
const SAID: Duration = Duration::from_millis(1600);

/// A row of buttons; it wraps in a narrow window.
pub(crate) fn actions(buttons: impl IntoIterator<Item = AnyElement>) -> Div {
    div().flex().flex_wrap().gap(px(8.)).children(buttons)
}
