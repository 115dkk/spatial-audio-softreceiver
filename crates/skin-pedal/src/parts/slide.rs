//! A slide switch of two stops (법칙 12): a slot cut through the plate and a
//! ribbed actuator that runs along it to the chosen stop. The printed names
//! are the choices; pressing the slot moves the actuator to the other.

use std::time::Duration;

use gpui_kit::base::{Button, TestSupportExt as _, Transition, transition};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, ElementId, IntoElement, MouseButton, Role, SharedString, Window, div,
    linear_color_stop, linear_gradient,
};
use screen_kit::px;

use super::choice::{Rove, Stop, focus_ring, near};
use super::keyart::slot_shadows;
use super::print::{Type, plain};
use crate::materials::{blur, cast, cornered, drawing, linear};
use crate::scope::Scope;
use crate::theme::{BLACK, Palette, WHITE};

const NAME: Type = Type::new(13., 600).quiet().leading(1.3);
/// The slot, and how far the actuator travels in it.
const SLOT: (f32, f32) = (48., 24.);
const TRAVEL: f32 = 23.;
const ACTUATOR: (f32, f32) = (21., 20.);

/// How long a part takes to run to its stop.
pub(super) fn run() -> Transition {
    Transition::new(Duration::from_millis(140)).ease(gpui_kit::base::animation::ease_out_cubic)
}

/// The actuator: grip ribs across its travel, lit from the top left.
/// `held`, the running engine keeps it: it lies flat in its slot and its
/// ribs catch no light (법칙 3).
fn actuator_svg(palette: &'static Palette, held: bool) -> String {
    let (w, h) = ACTUATOR;
    let [bright, middle, shade] = palette.act;
    let ribs: String = (0..5)
        .map(|rib| {
            let x = w / 2. - 7. + 3.2 * rib as f32;
            if held {
                format!(
                    r##"<rect x="{x}" y="4" width="1" height="{}" fill="#000" fill-opacity=".22"/>"##,
                    h - 8.
                )
            } else {
                format!(
                    r##"<rect x="{x}" y="2.6" width="1.2" height="{height}" fill="{dark}" fill-opacity="{da}"/><rect x="{}" y="2.6" width=".9" height="{height}" fill="{light}" fill-opacity="{la}"/>"##,
                    x + 1.2,
                    height = h - 5.2,
                    dark = palette.rib_dark,
                    da = palette.rib_dark.a,
                    light = palette.rib_light,
                    la = palette.rib_light.a,
                )
            }
        })
        .collect();
    let body = if held {
        format!(
            r##"<rect x="1.2" y="1.2" width="{}" height="{}" rx="2.4" fill="url(#face)" stroke="#000" stroke-opacity=".5" stroke-width=".7"/>{ribs}"##,
            w - 2.4,
            h - 2.4
        )
    } else {
        format!(
            r##"<rect x="1.6" y="2.4" width="{w}" height="{h}" rx="2.6" fill="#000" fill-opacity=".7" filter="url(#cast)"/><rect width="{w}" height="{h}" rx="2.6" fill="url(#face)"/>{ribs}<rect x=".5" y=".5" width="{}" height="{}" rx="2.2" fill="none" stroke="url(#edge)"/>"##,
            w - 1.,
            h - 1.
        )
    };
    cornered(
        w,
        h,
        4.,
        &format!(
            r##"<defs>{}{}{}</defs>{body}"##,
            blur("cast", 1.2),
            if held {
                linear(
                    "face",
                    (0., 0.),
                    (0., h),
                    &[(0., middle.mix(0.7, shade)), (1., shade)],
                )
            } else {
                linear(
                    "face",
                    (0., 0.),
                    (w * 0.8, h),
                    &[(0., bright), (0.55, middle), (1., shade)],
                )
            },
            linear(
                "edge",
                (0., 0.),
                (0., h),
                &[
                    (0., WHITE.alpha(0.8)),
                    (0.35, WHITE.alpha(0.12)),
                    (1., BLACK.alpha(0.5))
                ],
            ),
        ),
    )
}

#[derive(IntoElement)]
pub(crate) struct Slide {
    scope: Scope,
    key: SharedString,
    label: SharedString,
    about: Option<SharedString>,
    stops: [Stop; 2],
    /// The slot stands in the middle of its row, so switches under each
    /// other line up whatever their names are.
    centred: bool,
    /// It cannot be moved: the running engine holds it.
    held: bool,
    locked: bool,
    busy: bool,
}

impl Slide {
    pub(crate) fn new(
        scope: &Scope,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        stops: [Stop; 2],
    ) -> Self {
        Self {
            scope: scope.clone(),
            key: key.into(),
            label: label.into(),
            about: None,
            stops,
            centred: false,
            held: false,
            locked: false,
            busy: false,
        }
    }

    pub(crate) fn about(mut self, about: Option<impl Into<SharedString>>) -> Self {
        self.about = about.map(Into::into);
        self
    }

    pub(crate) fn centred(mut self) -> Self {
        self.centred = true;
        self
    }

    pub(crate) fn held(mut self, held: bool) -> Self {
        self.held = held;
        self
    }

    pub(crate) fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    /// Its intent is in flight.
    pub(crate) fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// The slot and its actuator, which takes the light of a finger over
    /// `group`.
    fn hole(&self, at: f32, group: Option<&SharedString>) -> Div {
        let scope = &self.scope;
        let palette = scope.palette;
        let [top, foot] = palette.slot;
        let held = self.held;
        let svg = drawing("actuator-slide", (palette.dark, held), || {
            actuator_svg(palette, held)
        });
        let actuator = cast(scope, svg, ACTUATOR, 4.).children(group.map(|group| {
            let light = if palette.dark { 0.16 } else { 0.4 };
            near(group, light).rounded(scope.px(2.6))
        }));
        let actuator = div()
            .absolute()
            .left(scope.px(2.) + scope.px(TRAVEL) * at)
            .top(scope.px((SLOT.1 - ACTUATOR.1) / 2.))
            .child(if self.busy {
                super::led::blink("moving", scope.still, false, actuator)
            } else {
                actuator.into_any_element()
            });
        div()
            .relative()
            .flex_none()
            .w(scope.px(SLOT.0))
            .h(scope.px(SLOT.1))
            .rounded(scope.px(4.))
            .bg(linear_gradient(
                180.,
                linear_color_stop(top, 0.),
                linear_color_stop(foot, 1.),
            ))
            .shadow(slot_shadows(palette))
            .child(actuator)
    }
}

impl RenderOnce for Slide {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.scope;
        let locked = self.held || self.locked;
        let rove = Rove::new(&self.stops, locked, window, cx);
        let chosen = usize::from(self.stops[1].chosen);
        let at = transition(
            SharedString::from(format!("{}-at", self.key)),
            chosen as f32,
            run(),
            window,
            cx,
        );
        let ink = scope.palette.ink;
        let mut names = self.stops.iter().enumerate().map(|(index, stop)| {
            let live = !locked && !stop.off;
            let style = NAME
                .weight(if stop.chosen { 700 } else { 600 })
                .inked(stop.chosen && !self.held);
            let ring = focus_ring(scope, rove.handle(index), 3., scope.px(3.), window);
            let button = Button::new(ElementId::Name(stop.key.clone()))
                .relative()
                .min_w(px(0.))
                .map(|it| match (self.centred, index) {
                    (true, 0) => it.flex_1().justify_end(),
                    (true, _) => it.flex_1().justify_start(),
                    (false, _) => it.flex_initial(),
                })
                .py(scope.px(4.))
                .map(|it| {
                    if live {
                        it.cursor_pointer()
                    } else {
                        it.cursor_default()
                    }
                })
                .child(
                    plain(scope, style, stop.label.clone())
                        .when(index == 0, |it| it.text_right())
                        .id("name")
                        .when(live, |it| it.hover(move |it| it.text_color(ink))),
                )
                .children(ring);
            rove.bind(button, index, stop)
        });
        let (first, second) = (names.next(), names.next());
        // The slot moves the actuator over, unless the other stop is shut.
        let other = &self.stops[1 - chosen];
        let press = (!locked && !other.off)
            .then(|| other.press.clone())
            .flatten();
        let group = SharedString::from(format!("{}-row", self.key));
        let hole = self
            .hole(at, press.is_some().then_some(&group))
            .id("slot")
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .when_some(press, |it, press| {
                it.cursor_pointer()
                    .on_click(move |event, window, cx| press(event, window, cx))
            });
        let row = div()
            .id(ElementId::Name(self.key.clone()))
            .test_support()
            .role(Role::RadioGroup)
            .aria_label(self.label.clone())
            .on_key_down(rove.keys())
            .group(group)
            .flex()
            .items_center()
            .max_w_full()
            .when(self.centred, |it| it.w_full())
            .gap(scope.px(11.))
            .children(first)
            .child(hole)
            .children(second);
        match self.about.clone() {
            Some(about) => row.aria_description(about),
            None => row,
        }
    }
}
