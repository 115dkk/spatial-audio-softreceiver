//! One line of help: on the pointer for a control that has a label of its
//! own, and behind an (i) that opens on the pointer and on the keyboard alike.

use std::time::Duration;

use gpui_kit::base::{Button, Popup, TestSupportExt as _, Tooltip};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, App, Context, FocusHandle, FontWeight, IntoElement, KeyDownEvent, Render, RenderOnce,
    SharedString, TextRun, Window, div,
};
use screen_kit::{fonts, print, px};

use crate::controls::halo;
use crate::glyph::{Glyph, glyph};
use crate::theme::{self, CONTROL, Theme};
use crate::ui::{Ui, sized};

/// How long the line stays after the pointer has left the (i), so it can
/// cross the gap onto the line (WCAG 1.4.13).
const LINGER: Duration = Duration::from_millis(160);

const WIDEST: f32 = 320.;
/// How far from the pointer a control's line stands.
const CLEAR: f32 = 18.;
const PADDING: f32 = 12.;

/// The line's box, in the same material as a card.
fn paper(c: &Theme) -> gpui_kit::Div {
    sized(theme::UI)
        .max_w(px(WIDEST))
        .px(px(PADDING))
        .py(px(8.))
        .rounded(px(CONTROL))
        .border(px(1.))
        .border_color(c.line_strong)
        .bg(c.surface)
        .shadow(c.lifted())
        .text_color(c.ink)
}

struct Line {
    id: SharedString,
    text: SharedString,
    c: Theme,
}

impl Render for Line {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // It floats outside the page, in no width of its own to wrap in.
        let run = TextRun {
            len: self.text.len(),
            font: fonts::face(fonts::PLEX, FontWeight::NORMAL),
            color: self.c.ink,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line =
            window
                .text_system()
                .shape_line(self.text.clone(), px(theme::UI.0), &[run], None);
        let width = line.width().ceil() + px(2. * PADDING + 2.);
        // Clear of the pointer and of the control under it, on either side.
        Tooltip::new(self.id.clone()).py(px(CLEAR)).child(
            paper(&self.c)
                .font_family(fonts::PLEX)
                .w(width.min(px(WIDEST)))
                .child(print(self.text.clone())),
        )
    }
}

/// What a control shows once the pointer rests on it. The handle is
/// `<control>-tip`.
pub fn line(
    ui: &Ui,
    control: &str,
    text: String,
) -> impl Fn(&mut Window, &mut App) -> AnyView + use<> {
    let id = SharedString::from(format!("{control}-tip"));
    let text = SharedString::from(text);
    let c = ui.c;
    move |_, cx| {
        let line = Line {
            id: id.clone(),
            text: text.clone(),
            c,
        };
        cx.new(|_| line).into()
    }
}

/// An (i) with one line of help.
#[derive(IntoElement)]
pub struct Info {
    id: &'static str,
    label: SharedString,
    text: SharedString,
    c: Theme,
}

impl Ui {
    pub fn info(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        text: impl Into<SharedString>,
    ) -> Info {
        Info {
            id,
            label: label.into(),
            text: text.into(),
            c: self.c,
        }
    }
}

struct Showing {
    focus: FocusHandle,
    /// The pointer is on the (i), and on the line.
    on: [bool; 2],
    /// It is on either, or has only just left.
    over: bool,
    /// Escape closed it; the next visit opens it again.
    closed: bool,
}

impl Showing {
    fn point(&mut self, part: usize, on: bool, cx: &mut Context<Self>) {
        self.on[part] = on;
        if on {
            self.over = true;
            cx.notify();
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LINGER).await;
            this.update(cx, |this, cx| {
                if this.on == [false; 2] {
                    this.over = false;
                    cx.notify();
                }
            })
        })
        .detach_and_log_err(cx);
    }
}

impl RenderOnce for Info {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = self.c;
        let state = window.use_keyed_state(
            SharedString::from(format!("{}-showing", self.id)),
            cx,
            |_, cx| Showing {
                focus: cx.focus_handle(),
                on: [false; 2],
                over: false,
                closed: false,
            },
        );
        let focus = state.read(cx).focus.clone();
        let by_key = focus.is_focused(window) && window.last_input_was_keyboard();
        let (over, closed) = (state.read(cx).over, state.read(cx).closed);
        if closed && !over && !by_key {
            state.update(cx, |it, _| it.closed = false);
        }
        let open = (over || by_key) && !closed;
        let point = |part: usize| {
            let state = state.clone();
            move |on: &bool, _: &mut Window, cx: &mut App| {
                state.update(cx, |it, cx| it.point(part, *on, cx));
            }
        };

        let button = Button::new(self.id)
            .track_focus(&focus)
            .accessibility_label(self.label)
            .aria_description(self.text.clone())
            .size(px(24.))
            .rounded_full()
            .when(open, |it| it.bg(c.pressed))
            .hover(|it| it.bg(c.pressed))
            .on_hover(point(0))
            .on_key_down({
                let state = state.clone();
                move |event: &KeyDownEvent, _, cx| {
                    if open && event.keystroke.key == "escape" {
                        state.update(cx, |it, cx| {
                            it.closed = true;
                            cx.notify();
                        });
                        cx.stop_propagation();
                    }
                }
            })
            .relative()
            .child(glyph(Glyph::Info, 16., if open { c.ink } else { c.muted }))
            .when(by_key, |it| it.child(halo(&c, c.ground, 0.)));

        let popup =
            Popup::new(SharedString::from(format!("{}-popup", self.id)), button).offset(px(6.));
        if !open {
            return popup;
        }
        let id = SharedString::from(format!("{}-tip", self.id));
        popup.content(
            div()
                .id(id)
                .test_support()
                .role(gpui_kit::Role::Tooltip)
                .on_hover(point(1))
                .child(paper(&c).child(print(self.text))),
        )
    }
}
