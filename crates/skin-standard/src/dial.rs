//! A slider whose value is the supervisor's: it follows the snapshot, holds
//! the thumb while it is dragged, and sends once it is let go.

use std::cell::Cell;
use std::mem::discriminant;

use gpui_kit::base::slider::{SliderEvent, SliderState};
use gpui_kit::base::{
    A11yDisabledExt as _, Slider, SliderIndicator, SliderThumb, SliderTrack, TestSupportExt as _,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Entity, FocusHandle, SharedString, Subscription, Window, div, px, relative,
};
use screen_kit::{Screen, print};
use ssr_types::app::Intent;

use crate::Standard;
use crate::controls::halo;
use crate::theme::SMALL;
use crate::ui::{Ui, sized};

/// The thumb's side; the track ends half of it past either end of the scale.
const THUMB: f32 = 18.;

/// Which slider: its entity lives in the skin's view under this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Gain,
    Attenuation,
}

pub struct Dial {
    /// Its handle (ADR 0041).
    id: &'static str,
    state: Entity<SliderState>,
    /// Around the slider's own handle, so its handle's element knows whether
    /// the focus is in it.
    around: FocusHandle,
    focus: FocusHandle,
    /// The value under the user's hand, until its intent is sent.
    held: Option<f32>,
    /// The value the thumb was last put on from outside.
    shown: Cell<Option<f32>>,
    /// The hand has let go, and the intent waits for the one in flight.
    waiting: bool,
    intent: fn(f32) -> Intent,
    _events: Subscription,
}

impl std::fmt::Debug for Dial {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Dial")
            .field("held", &self.held)
            .field("waiting", &self.waiting)
            .finish_non_exhaustive()
    }
}

impl Dial {
    pub fn new(
        (min, max, step): (f32, f32, f32),
        intent: fn(f32) -> Intent,
        which: Which,
        cx: &mut Context<Standard>,
    ) -> Self {
        let state = cx.new(|_| SliderState::new().min(min).max(max).step(step));
        let events = cx.subscribe(&state, move |this: &mut Standard, _, event, cx| {
            let screen = this.screen.clone();
            let dial = this.dial_mut(which);
            match event {
                SliderEvent::Change(value) => dial.held = Some(value.end()),
                SliderEvent::Release(value) => {
                    dial.held = Some(value.end());
                    dial.waiting = true;
                    dial.flush(&screen, cx);
                }
            }
            cx.notify();
        });
        Self {
            id: match which {
                Which::Gain => "gain",
                Which::Attenuation => "asio-attenuation",
            },
            state,
            around: cx.focus_handle(),
            focus: cx.focus_handle(),
            held: None,
            shown: Cell::new(None),
            waiting: false,
            intent,
            _events: events,
        }
    }

    /// Sends the value let go of, once nothing else is in flight.
    pub fn flush(&mut self, screen: &Entity<Screen>, cx: &mut App) {
        if !self.waiting || screen.read(cx).controller().moment().busy() {
            return;
        }
        self.waiting = false;
        if let Some(value) = self.held.take() {
            let intent = (self.intent)(value);
            screen.update(cx, |screen, cx| screen.send(intent, cx));
        }
    }

    /// The value to show: the hand's, else `kept`, which the thumb goes to.
    pub fn settle(&self, kept: f32, window: &mut Window, cx: &mut App) -> f32 {
        if let Some(held) = self.held {
            return held;
        }
        // Only when it changes: the hand may be ahead of what it has told.
        if self.shown.replace(Some(kept)) != Some(kept) {
            self.state
                .update(cx, |state, cx| state.set_value(kept, window, cx));
        }
        kept
    }
}

/// The marks under the track, by value.
pub type Marks = [(f32, SharedString)];

impl Ui {
    /// The slider under the dial's handle, and its scale under it. `says` is
    /// its value as the page shows it: a screen reader has only the bare
    /// number otherwise.
    pub fn slider(
        &self,
        (label, says): (&str, &str),
        dial: &Dial,
        marks: &Marks,
        locked: bool,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement {
        let c = self.c;
        let state = &dial.state;
        let (min, max) = (state.read(cx).min_value(), state.read(cx).max_value());
        let part = |value: f32| ((value - min) / (max - min)).clamp(0., 1.);
        let at = part(state.read(cx).value().end());
        // Its own value in flight does not stop the next step.
        let own = discriminant(&(dial.intent)(min));
        let waiting = self.busy() && !self.is_sending(|it| discriminant(it) == own);
        let disabled = (locked || waiting) && dial.held.is_none();
        let ring = dial.focus.is_focused(window) && window.last_input_was_keyboard();
        let fill = if locked || waiting && self.slow {
            c.edge
        } else {
            c.mark
        };

        let rail = SliderIndicator::new(state)
            .relative()
            .h(px(4.))
            .mx(px(THUMB / 2.))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .left(px(-THUMB / 2.))
                    .right(px(-THUMB / 2.))
                    .rounded_full()
                    .bg(c.line_strong),
            )
            .child(
                div()
                    .absolute()
                    .left(px(-THUMB / 2.))
                    .top_0()
                    .h_full()
                    .right(relative(1. - at))
                    .rounded_full()
                    .bg(fill),
            )
            .child(
                SliderThumb::new(state)
                    .disabled(disabled)
                    .absolute()
                    .left(relative(at))
                    .ml(px(-THUMB / 2.))
                    .top(px(2. - THUMB / 2.))
                    .size(px(THUMB))
                    .rounded_full()
                    .border(px(5.))
                    .border_color(fill)
                    .bg(c.surface)
                    .when(!disabled, |it| {
                        it.hover(|it| it.border(px(4.)))
                            .active(|it| it.border(px(6.)))
                    })
                    .when(ring, |it| it.child(halo(&c, c.surface, 5.))),
            );
        let track = SliderTrack::new(state)
            .disabled(disabled)
            .w_full()
            .h(px(28.))
            .flex()
            .flex_col()
            .justify_center()
            .child(rail);

        let scale = div()
            .relative()
            .h(px(SMALL.1))
            .mx(px(THUMB / 2.))
            .children(marks.iter().map(|(value, text)| {
                let mark = sized(SMALL).text_color(c.ink).absolute().top_0();
                let words = print(text.clone()).quiet();
                match part(*value) {
                    // The ends stand flush with the track's ends.
                    0. => mark.left(px(-THUMB / 2.)).child(words),
                    1. => mark.right(px(-THUMB / 2.)).child(words),
                    part => mark
                        .left(relative(part))
                        .ml(px(-40.))
                        .w(px(80.))
                        .text_center()
                        .child(words),
                }
            }));

        div()
            .id(dial.id)
            .test_support()
            .track_focus(&dial.around)
            .w_full()
            .child(
                Slider::new(state)
                    .disabled(disabled)
                    .track_focus(&dial.focus.clone().tab_stop(!disabled))
                    .accessibility_label(format!("{label}, {says}"))
                    .w_full()
                    .child(track),
            )
            .child(scale)
            // Its frame tells what the slider in it is.
            .a11y_disabled(disabled)
    }
}
