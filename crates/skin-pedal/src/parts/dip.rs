//! A bank of DIP switches, the kind under a pedal's lid (법칙 1): a black
//! body with a white lever per position. Each position is a toggle with its
//! name printed beside it.

use std::rc::Rc;

use gpui_kit::base::{Button, transition};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClickEvent, Div, ElementId, FontWeight, IntoElement, SharedString, Window,
    accesskit::Toggled, div, linear_color_stop, linear_gradient,
};
use screen_kit::{print, px};

use super::choice::{Press, focus_of, focus_ring, near};
use super::led::blink;
use super::print::{FINE, Type, VALUE, plain, say};
use super::slide::run;
use crate::materials::{drop_shadow, inset_shadow};
use crate::scope::Scope;
use crate::theme::{BLACK, WHITE, hex};

const NUMBER: Type = Type::new(10.5, 700).quiet();
/// The body's width and a position's height.
const BODY: f32 = 44.;
const PITCH: f32 = 25.;

/// One position of a bank.
#[derive(IntoElement)]
pub(crate) struct Lever {
    scope: Scope,
    key: &'static str,
    label: SharedString,
    /// Its number, while the legend that uses it is printed.
    number: Option<usize>,
    on: bool,
    off: bool,
    locked: bool,
    busy: bool,
    about: Option<SharedString>,
    press: Option<Press>,
    mark: Option<Div>,
}

impl Lever {
    pub(crate) fn new(
        scope: &Scope,
        key: &'static str,
        label: impl Into<SharedString>,
        on: bool,
    ) -> Self {
        Self {
            scope: scope.clone(),
            key,
            label: label.into(),
            number: None,
            on,
            off: false,
            locked: false,
            busy: false,
            about: None,
            press: None,
            mark: None,
        }
    }

    /// Cannot be moved now.
    pub(crate) fn off(mut self, off: bool) -> Self {
        self.off = off;
        self
    }

    pub(crate) fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    pub(crate) fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// What its position does now.
    pub(crate) fn about(mut self, about: impl Into<SharedString>) -> Self {
        self.about = Some(about.into());
        self
    }

    pub(crate) fn mark(mut self, mark: Option<Div>) -> Self {
        self.mark = mark;
        self
    }

    /// Moves it to its other position.
    pub(crate) fn press(
        mut self,
        press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.press = Some(Rc::new(press));
        self
    }
}

impl RenderOnce for Lever {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.scope;
        let key = SharedString::new_static(self.key);
        let handle = focus_of(&key, window, cx);
        let live = !self.off && !self.locked;
        let at = transition(
            SharedString::from(format!("{key}-at")),
            if self.on { 1. } else { 0. },
            run(),
            window,
            cx,
        );
        let lever = div()
            .absolute()
            .top(scope.px(2.))
            .left(scope.px(2.) + scope.px(14.) * at)
            .w(scope.px(14.))
            .h(scope.px(10.))
            .rounded(scope.px(1.5))
            .bg(linear_gradient(
                180.,
                linear_color_stop(if self.off { hex(0xa9_abad) } else { WHITE }, 0.),
                linear_color_stop(
                    if self.off {
                        hex(0x7d_7f82)
                    } else {
                        hex(0xc6_c8ca)
                    },
                    1.,
                ),
            ))
            .shadow(vec![drop_shadow(0.5, 1., 1.5, BLACK.alpha(0.8))]);
        let lever = if self.busy {
            blink(
                "lever",
                scope.still,
                false,
                div().absolute().inset_0().child(lever),
            )
        } else {
            lever.into_any_element()
        };
        let group = SharedString::from(format!("{key}-group"));
        let switch = div()
            .flex_none()
            .w(scope.px(BODY))
            .flex()
            .justify_center()
            .child(
                div()
                    .relative()
                    .w(scope.px(32.))
                    .h(scope.px(14.))
                    .rounded(scope.px(2.))
                    .bg(hex(0x07_0708))
                    .shadow(vec![
                        inset_shadow(0., 1., 2., BLACK),
                        drop_shadow(0., 1., 0., WHITE.alpha(0.1)),
                    ])
                    // A finger over it lightens the slot, never the lever:
                    // where that stands is the state.
                    .when(live, |it| {
                        it.child(near(&group, 0.22).rounded(scope.px(2.)))
                    })
                    .child(lever),
            );
        let ink = scope.palette.ink;
        let style = if self.off {
            VALUE.quiet().weight(600)
        } else {
            VALUE
        };
        let ring = focus_ring(scope, &handle, 0., scope.px(3.), window);
        let toggle = Button::new(ElementId::Name(key))
            .relative()
            .group(group)
            .flex_initial()
            .min_h(scope.px(PITCH))
            .min_w(px(0.))
            .gap(scope.px(9.))
            .pr(scope.px(6.))
            .justify_start()
            .map(|it| {
                if live {
                    it.cursor_pointer()
                } else {
                    it.cursor_default()
                }
            })
            .accessibility_label(self.label.clone())
            .aria_toggled(if self.on {
                Toggled::True
            } else {
                Toggled::False
            })
            .when_some(self.about.clone(), |it, about| it.aria_description(about))
            .track_focus(&handle)
            .disabled(!live)
            .when_some(self.press.filter(|_| live), |it, press| {
                it.on_click(move |event, window, cx| press(event, window, cx))
            })
            .child(switch)
            .children(self.number.map(|number| {
                plain(scope, NUMBER, number.to_string())
                    .flex_none()
                    .w(scope.px(9.))
            }))
            .child(plain(scope, style, self.label.clone()).text_color(ink))
            .children(ring);
        // The name takes another line where the bank is narrow.
        div()
            .max_w_full()
            .flex()
            .items_center()
            .gap(scope.px(10.))
            .child(toggle)
            .children(self.mark)
    }
}

/// The bank. The levers' numbers point at the legend's lines, so they are
/// printed only with it.
pub(crate) fn dip(scope: &Scope, on: &'static str, levers: Vec<Lever>) -> Div {
    let many = levers.len() > 1 && scope.manual;
    div()
        .relative()
        .flex()
        .flex_col()
        .items_start()
        .pt(scope.px(20.))
        .pb(scope.px(6.))
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(0.))
                .bottom(px(0.))
                .w(scope.px(BODY))
                .rounded(scope.px(3.))
                .bg(linear_gradient(
                    90.,
                    linear_color_stop(hex(0x2a_2b2e), 0.),
                    linear_color_stop(hex(0x15_1617), 1.),
                ))
                .shadow(vec![
                    drop_shadow(2., 3., 4., scope.palette.cast),
                    inset_shadow(1., 1., 0., WHITE.alpha(0.12)),
                    inset_shadow(-1., -1., 0., BLACK.alpha(0.5)),
                ])
                .child(
                    div()
                        .absolute()
                        .top(scope.px(5.))
                        .right(scope.px(6.))
                        .text_size(scope.type_size(9.))
                        .line_height(scope.type_size(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(hex(0xdc_dddd))
                        .child(print(on).quiet().one_line()),
                ),
        )
        .children(levers.into_iter().enumerate().map(|(index, mut lever)| {
            lever.number = many.then_some(index + 1);
            lever
        }))
}

/// The legend under a bank: a line per position, numbered like the levers,
/// saying what the position does now.
pub(crate) fn dip_legend(scope: &Scope, lines: Vec<SharedString>) -> Div {
    let many = lines.len() > 1;
    div()
        .flex()
        .flex_col()
        .gap(scope.px(6.))
        .children(lines.into_iter().enumerate().map(|(index, line)| {
            div()
                .flex()
                .items_start()
                .gap(scope.px(9.))
                .children(many.then(|| {
                    plain(scope, NUMBER, (index + 1).to_string())
                        .flex_none()
                        .w(scope.px(9.))
                        .pt(px(1.))
                }))
                .child(say(scope, FINE, line).flex_1())
        }))
}
