//! A slider with its ends and a readout. The readout follows the thumb; the
//! value is sent once the thumb is let go.

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::slider::{SliderEvent, SliderState};
use gpui_kit::base::{Slider, SliderIndicator, SliderTrack};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, FocusHandle, SharedString, Subscription, Window, div, relative,
};
use screen_kit::{Screen, print, px};
use ssr_types::app::Intent;

use crate::console::OWN_KEYS;
use crate::controls::Type;
use crate::draw::Draw;

/// The room the ring and the halo of a thumb take.
const AROUND: f32 = 26.;

/// A slider the console holds on to while its thumb is moved.
pub(crate) struct Dial {
    key: &'static str,
    ends: (f32, f32),
    slider: Entity<SliderState>,
    focus: FocusHandle,
    /// Around the slider, under its handle for the tests.
    frame: FocusHandle,
    /// Where the thumb is while it is held.
    held: Option<f32>,
    /// The keyboard is on it.
    ringed: bool,
    _moves: Subscription,
}

impl Dial {
    pub(crate) fn new(
        key: &'static str,
        ends: (f32, f32),
        step: f32,
        screen: Entity<Screen>,
        intent: fn(f32) -> Intent,
        cx: &mut Context<Self>,
    ) -> Self {
        let slider = cx.new(|_| SliderState::new().min(ends.0).max(ends.1).step(step));
        let moves = cx.subscribe(&slider, move |this: &mut Self, _, event, cx| {
            match event {
                SliderEvent::Change(value) => this.held = Some(value.end()),
                SliderEvent::Release(value) => {
                    this.held = None;
                    let intent = intent(value.end());
                    screen.update(cx, |screen, cx| screen.send(intent, cx));
                }
            }
            cx.notify();
        });
        Self {
            key,
            ends,
            slider,
            focus: cx.focus_handle().tab_stop(true),
            frame: cx.focus_handle(),
            held: None,
            ringed: false,
            _moves: moves,
        }
    }

    /// Puts the thumb where the snapshot has the value, unless it is held.
    /// Gives the value to show.
    pub(crate) fn follow(
        &mut self,
        value: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> f32 {
        self.ringed = self.focus.is_focused(window) && window.last_input_was_keyboard();
        if let Some(held) = self.held {
            return held;
        }
        if self.slider.read(cx).value().end() != value {
            self.slider
                .update(cx, |slider, cx| slider.set_value(value, window, cx));
        }
        value
    }
}

pub(crate) struct Range {
    pub dial: Entity<Dial>,
    /// From [`Dial::follow`].
    pub value: f32,
    pub label: &'static str,
    /// The words for a value: the readout and what is announced.
    pub says: String,
    pub locked: Option<SharedString>,
}

impl Draw<'_> {
    pub(crate) fn range(&self, range: Range, cx: &gpui_kit::App) -> AnyElement {
        let p = &self.p;
        let Range {
            dial,
            value,
            label,
            says,
            locked,
        } = range;
        let faint = self.is_faint(locked.is_some(), true);
        let reason = self.lock(locked);
        let off = reason.is_some();
        // One see-through part over another shows the line through the thumb,
        // so a faint slider is drawn in lighter ink instead.
        let (ink, words) = if faint {
            (p.line_strong, p.text_3)
        } else {
            (p.ink, p.text)
        };
        let dial = dial.read(cx);
        let (low, high) = dial.ends;
        self.command(dial.key, label, Some(self.t.console.adjust), reason, {
            let focus = dial.focus.clone();
            std::rc::Rc::new(move |window, cx| window.focus(&focus, cx))
        });
        let share = ((value - low) / (high - low)).clamp(0., 1.);
        let end = |value: f32| {
            let words = if value > 0. && low < 0. {
                format!("+{value}")
            } else {
                format!("{value}")
            };
            div()
                .flex_none()
                .caption()
                .figures()
                .text_color(p.text_2)
                .child(print(words).quiet())
        };
        let bar = SliderIndicator::new(&dial.slider)
            .relative()
            .w_full()
            .h(px(4.))
            .rounded_full()
            .bg(if faint { p.line } else { p.line_strong })
            .child(div().h_full().w(relative(share)).rounded_full().bg(ink))
            .child(
                // Round the thumb: the keyboard's ring, or a halo for the
                // pointer. A shadow's corners would not be round enough.
                div()
                    .absolute()
                    .top(px(2. - AROUND * 0.5))
                    .left(relative(share))
                    .ml(px(-AROUND * 0.5))
                    .size(px(AROUND))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .map(|this| {
                        if dial.ringed {
                            this.border(px(2.)).border_color(p.ink).bg(p.surface)
                        } else if dial.held.is_some() {
                            this.bg(p.ink.opacity(0.2))
                        } else if off {
                            this
                        } else {
                            this.group_hover(dial.key, |style| style.bg(p.ink.opacity(0.1)))
                        }
                    })
                    .child(
                        div()
                            .size(px(16.))
                            .rounded_full()
                            .border(px(2.))
                            .border_color(p.surface)
                            .bg(ink)
                            .shadow(p.shadow.clone()),
                    ),
            );
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            .max_w(px(520.))
            .child(end(low))
            .child(
                div()
                    .id(dial.key)
                    .test_support()
                    .track_focus(&dial.frame)
                    .key_context(OWN_KEYS)
                    .group(dial.key)
                    .flex_1()
                    .min_w(px(100.))
                    .child(
                        Slider::new(&dial.slider)
                            .track_focus(&dial.focus.clone().tab_stop(!off))
                            .disabled(off)
                            .accessibility_label(format!("{label}, {says}"))
                            .w_full()
                            .child(
                                SliderTrack::new(&dial.slider)
                                    .disabled(off)
                                    .flex()
                                    .items_center()
                                    .h(px(28.))
                                    .px(px(8.))
                                    .cursor_pointer()
                                    .when(off, |this| this.cursor_not_allowed())
                                    .child(bar),
                            ),
                    ),
            )
            .child(end(high))
            .child(
                div()
                    .flex_none()
                    .w(px(72.))
                    .strong()
                    .figures()
                    .text_right()
                    .text_color(words)
                    .child(print(says).quiet()),
            )
            .into_any_element()
    }
}
