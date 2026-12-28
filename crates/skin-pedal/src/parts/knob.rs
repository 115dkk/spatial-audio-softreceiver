//! Knobs (법칙 7, 12): black resin with a knurled skirt and a lathe-turned
//! aluminium cap whose pointer is a groove milled out to its edge. With a
//! ring of LEDs it is an encoder; between printed names, a rotary selector.

use gpui_kit::base::{A11yDisabledExt as _, Button, TestSupportExt as _, transition};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Div, ElementId, HitboxBehavior, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Role, ScrollEvent,
    SharedString, WeakEntity, Window, canvas, div, point,
};
use screen_kit::px;

use super::choice::{Rove, Stop, focus_of, focus_ring, near};
use super::led::spill;
use super::print::{Type, plain};
use super::slide::run;
use crate::Pedal;
use crate::materials::{LIGHT, blur, cast, centred, drawing, fan, linear, radial, turned};
use crate::scope::Scope;
use crate::theme::{BLACK, Palette, RESIN, Tone, WHITE, hex};
use crate::turn::Dial;

/// The ring and the pointer run from lower left to lower right.
const SWEEP: f32 = 270.;

/// The knob without its pointer, in a square of 100.
fn body_svg(palette: &'static Palette) -> String {
    let [high, middle, low] = RESIN;
    let cap = 33.;
    // The knurls on the side of the light catch it.
    let knurls: String = (0..60)
        .map(|index| {
            let angle = 6. * index as f32;
            let light = (0.5 + 0.5 * (angle - LIGHT).to_radians().cos()).powi(2);
            let (sin, cos) = angle.to_radians().sin_cos();
            format!(
                r##"<path d="M{:.2} {:.2}L{:.2} {:.2}" stroke="#fff" stroke-opacity="{:.3}"/>"##,
                40.5 * sin,
                -40.5 * cos,
                48.6 * sin,
                -48.6 * cos,
                0.05 + 0.3 * light
            )
        })
        .collect();
    let metal = fan(0., cap, 144, |angle| {
        let light = turned(angle);
        hex(0xff_ffff).mix(light, hex(0x6e_7275))
    });
    let grooves: String = (1..15)
        .map(|index| {
            let r = 2.1 * index as f32;
            format!(
                r##"<circle r="{r}" stroke="#000" stroke-opacity=".085"/><circle r="{}" stroke="#fff" stroke-opacity=".13"/>"##,
                r + 0.75
            )
        })
        .collect();
    centred(
        140.,
        140.,
        &format!(
            r##"<defs>{}{}{}{}{}{}{}<clipPath id="cap"><circle r="{cap}"/></clipPath></defs><circle cx="7" cy="11" r="48" fill="#000" fill-opacity="{}" filter="url(#far)"/><circle cx="2" cy="3.4" r="50" fill="#000" fill-opacity=".45" filter="url(#near)"/><circle r="50" fill="url(#skirt)"/><g stroke-width="1.7">{knurls}</g><circle r="49.2" fill="none" stroke="url(#rim)" stroke-width="1.6"/><circle r="39.6" fill="url(#shoulder)"/><circle cx=".9" cy="1.6" r="{}" fill="#000" fill-opacity=".7" filter="url(#soft)"/><g clip-path="url(#cap)"><g filter="url(#blend)">{metal}</g><g fill="none" stroke-width=".7">{grooves}</g></g><circle r="{}" fill="none" stroke="url(#edge)" stroke-width="1.8"/><circle r="{cap}" fill="none" stroke="#000" stroke-opacity=".55" stroke-width=".9"/>"##,
            blur("far", 6.),
            blur("near", 2.),
            blur("soft", 1.4),
            blur("blend", 0.7),
            radial(
                "skirt",
                -16.,
                -22.,
                78.,
                &[
                    (0., high.mix(0.8, WHITE)),
                    (0.3, high),
                    (0.62, middle),
                    (1., low)
                ],
            ),
            radial(
                "shoulder",
                -12.,
                -16.,
                52.,
                &[(0., high.mix(0.75, BLACK)), (0.6, middle), (1., low)],
            ),
            linear(
                "rim",
                (-35., -35.),
                (35., 35.),
                &[
                    (0., WHITE.alpha(0.42)),
                    (0.4, WHITE.alpha(0.05)),
                    (1., BLACK.alpha(0.6))
                ],
            ) + &linear(
                "edge",
                (-23., -23.),
                (23., 23.),
                &[
                    (0., WHITE.alpha(0.95)),
                    (0.5, WHITE.alpha(0.2)),
                    (1., BLACK.alpha(0.4))
                ],
            ),
            palette.cast.a + 0.08,
            cap + 1.,
            cap - 1.,
        ),
    )
}

/// The pointer: a groove whose floor is dark and whose walls stand still
/// under the light however the knob turns, so its lip and its shade are the
/// same groove moved in the drawing before it is turned.
fn pointer_svg(degrees: i32) -> String {
    let groove = |dx: f32, dy: f32, fill: &str| {
        format!(
            r##"<g transform="translate({dx} {dy}) rotate({degrees})"><path d="M-1.9 -33V-13a1.9 1.9 0 0 0 3.8 0V-33Z" {fill}/></g>"##
        )
    };
    centred(
        100.,
        100.,
        &format!(
            r##"<defs><clipPath id="cap"><circle r="32.6"/></clipPath></defs><g clip-path="url(#cap)">{}{}{}</g>"##,
            groove(1.1, 1.3, r##"fill="#fff" fill-opacity=".9""##),
            groove(-0.8, -1., r##"fill="#000" fill-opacity=".4""##),
            groove(0., 0., r##"fill="#1b1d1f" fill-opacity=".94""##),
        ),
    )
}

/// The light a finger over a knob puts on its cap.
fn near_cap(group: &SharedString, width: f32, scope: &Scope) -> impl IntoElement {
    near(group, 0.18)
        .inset(scope.px(width * 0.17))
        .rounded_full()
}

/// A knob `width` wide pointing to `angle`, clockwise from twelve o'clock.
fn knob(scope: &Scope, width: f32, angle: f32) -> Div {
    let palette = scope.palette;
    let body = drawing("knob", palette.dark, || body_svg(palette));
    // In whole steps of three degrees: a turn makes a few rasters, not one
    // for every pixel the hand moves.
    let degrees = (angle / 3.).round() as i32 * 3;
    let pointer = drawing("pointer", degrees, || pointer_svg(degrees));
    cast(scope, body, (width, width), width * 0.2).child(
        cast(scope, pointer, (width, width), 0.)
            .absolute()
            .inset_0(),
    )
}

/// One LED of an encoder's ring, flush behind its diffuser.
fn ring_led(scope: &Scope, lit: bool) -> Div {
    let palette = scope.palette;
    let svg = drawing("ring-led", (palette.dark, lit), || {
        let white = Tone::White.tint();
        let body = if lit {
            format!(
                r##"<circle r="8" fill="url(#light)"/><circle r="3" fill="{WHITE}"/><circle r="3" fill="none" stroke="{white}" stroke-width=".8"/>"##
            )
        } else {
            format!(
                r##"<circle r="3.1" fill="url(#dark)"/><circle r="3.2" fill="none" stroke="#fff" stroke-opacity="{}" stroke-width=".5"/><path d="M-2.3 2.3A3.2 3.2 0 0 0 2.3 2.3" fill="none" stroke="#fff" stroke-opacity=".4" stroke-width=".7"/>"##,
                if palette.dark { 0.2 } else { 0. }
            )
        };
        centred(
            18.,
            18.,
            &format!(
                r##"<defs>{}{}</defs>{body}"##,
                spill("light", white, palette.spill * 1.3, 3., 8.),
                linear(
                    "dark",
                    (0., -3.),
                    (0., 3.),
                    &[(0., hex(0x0b_0c0d)), (1., hex(0x35_3739))],
                ),
            ),
        )
    });
    cast(scope, svg, (6., 6.), 6.)
}

// ---------------------------------------------------------------- the encoder

/// A knob that is turned to a value: by dragging, by the wheel and by the
/// keys. The box keeps the turn ([`crate::turn`]) and sends the value when
/// the knob is let go.
#[derive(IntoElement)]
pub(crate) struct Encoder {
    pub scope: Scope,
    pub dial: Dial,
    pub key: &'static str,
    pub label: SharedString,
    pub about: Option<SharedString>,
    /// The value in words.
    pub said: SharedString,
    /// How many LEDs stand round it; none for a plain knob.
    pub ring: usize,
    /// Printed where the ring starts and where it ends.
    pub ends: Option<[SharedString; 2]>,
    pub width: f32,
    pub off: bool,
    pub locked: bool,
    pub busy: bool,
}

impl RenderOnce for Encoder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.scope;
        let key = SharedString::new_static(self.key);
        let handle = focus_of(&key, window, cx);
        let (dial, pedal) = (self.dial, scope.pedal.clone());
        let turning = scope.held.turned(dial).is_some();
        // A turn that has begun goes on whatever is in flight.
        let live = !self.off && (!self.locked || turning);
        let value = scope.dialled(dial);
        let (min, max, step) = dial.scale();
        let share = (value - min) / (max - min);

        if turning && !handle.is_focused(window) {
            let pedal = pedal.clone();
            window.defer(cx, move |_, cx| {
                // The view may be gone by then.
                let _ = pedal.update(cx, |pedal, cx| pedal.unwatched(dial, cx));
            });
        }

        let margin = if self.ring > 0 { 18. } else { 6. };
        let side = self.width + 2. * margin;
        let centre = side / 2.;
        let reach = self.width / 2. + 11.;
        let lights = (0..self.ring).map(|index| {
            let turn = -SWEEP / 2. + SWEEP * index as f32 / (self.ring - 1) as f32;
            let (sin, cos) = turn.to_radians().sin_cos();
            let lit = !self.off && index as f32 <= share * (self.ring - 1) as f32 + 1e-4;
            ring_led(scope, lit)
                .absolute()
                .left(scope.px(centre + reach * sin - 3.))
                .top(scope.px(centre - reach * cos - 3.))
                .when(self.busy, |it| it.opacity(0.55))
        });
        let ring = focus_ring(scope, &handle, 0., scope.px(centre), window);

        let turns = |key: &str| Dial::KEYS.contains(&key);
        let by_key = {
            let pedal = pedal.clone();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let key = event.keystroke.key.as_str();
                if !turns(key) {
                    return;
                }
                cx.stop_propagation();
                window.prevent_default();
                let _ = pedal.update(cx, |pedal, cx| pedal.press(dial, key, cx));
            }
        };
        let key_up = {
            let pedal = pedal.clone();
            move |event: &KeyUpEvent, _: &mut Window, cx: &mut App| {
                if turns(&event.keystroke.key) {
                    let _ = pedal.update(cx, |pedal, cx| pedal.finish(dial, cx));
                }
            }
        };
        let by_wheel = {
            let pedal = pedal.clone();
            move |event: &ScrollEvent, _: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                let _ = pedal.update(cx, |pedal, cx| pedal.roll(dial, event.delta, cx));
            }
        };
        let hand = hand(pedal, dial, live);

        let group = SharedString::from(format!("{key}-knob"));
        let ends = self.ends.clone().into_iter().flatten().enumerate();
        let ends = ends.map(|(index, end)| {
            // Outside the ring, so the keyboard's ring does not cross them.
            let away = scope.px(centre + reach * 0.707 + 6.);
            plain(scope, END, end)
                .absolute()
                .top(scope.px(centre + reach * 0.707 + 2.))
                .w(scope.px(32.))
                .map(|it| {
                    if index == 0 {
                        it.right(away).text_right()
                    } else {
                        it.left(away)
                    }
                })
        });
        let root = div()
            .id(ElementId::Name(key))
            .test_support()
            .group(group.clone())
            .role(Role::Slider)
            .aria_label(self.label.clone())
            .aria_numeric_value(value.into())
            .aria_min_numeric_value(min.into())
            .aria_max_numeric_value(max.into())
            .aria_numeric_value_step(step.into())
            .aria_value(self.said.clone())
            .when_some(self.about.clone(), |it, about| it.aria_description(about))
            .track_focus(&handle.clone().tab_stop(live))
            .relative()
            .flex_none()
            .size(scope.px(side))
            .rounded_full()
            .children(lights)
            .child(
                knob(scope, self.width, -SWEEP / 2. + SWEEP * share)
                    .children(live.then(|| near_cap(&group, self.width, scope)))
                    .absolute()
                    .left(scope.px(margin))
                    .top(scope.px(margin)),
            )
            .children(ends)
            .children(ring)
            .child(hand)
            .when(live, |it| {
                it.cursor_grab()
                    .on_key_down(by_key)
                    .on_key_up(key_up)
                    .on_scroll(by_wheel)
            });
        root.a11y_disabled(!live)
    }
}

/// Takes the knob by the pointer, which may leave the knob while it holds it.
fn hand(pedal: WeakEntity<Pedal>, dial: Dial, live: bool) -> impl IntoElement {
    canvas(
        |bounds: Bounds<Pixels>, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            let held = pedal.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.bubble()
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                let grab = |pedal: &mut Pedal, cx: &mut Context<Pedal>| {
                    pedal.grab(dial, event.position, cx)
                };
                if !live || !held.update(cx, grab).unwrap_or(false) {
                    // A dead knob is still a part: it does not move the plate.
                    cx.stop_propagation();
                }
            });
            let held = pedal.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase.bubble() {
                    let _ = held.update(cx, |pedal, cx| pedal.pull(dial, event.position, cx));
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase.bubble() && event.button == MouseButton::Left {
                    let _ = pedal.update(cx, |pedal, cx| pedal.release(dial, cx));
                }
            });
        },
    )
    .absolute()
    .size_full()
}

// ---------------------------------------------------------------- the rotary selector

/// A pointer knob with its positions printed round its right side, a tick
/// and a name at each. Pressing the knob turns it one position on, as a
/// detented selector does.
#[derive(IntoElement)]
pub(crate) struct Rotary {
    pub scope: Scope,
    pub key: &'static str,
    pub label: SharedString,
    pub about: Option<SharedString>,
    pub stops: Vec<Stop>,
    pub locked: bool,
    pub busy: bool,
}

/// The ends of an encoder's scale.
const END: Type = Type::new(10.5, 600).quiet().leading(1.2);
const POSITION: Type = Type::new(12.5, 600).quiet().leading(1.25);
const SELECTOR: f32 = 46.;

impl RenderOnce for Rotary {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.scope;
        let rove = Rove::new(&self.stops, self.locked, window, cx);
        let count = self.stops.len();
        let chosen = self.stops.iter().position(|stop| stop.chosen).unwrap_or(0);
        // The names stand on even lines; the ticks run to them from the knob.
        let pitch = 25.;
        let height = (pitch * count as f32).max(SELECTOR + 16.);
        let (cx_, cy) = (SELECTOR / 2. + 8., height / 2.);
        let names_at = SELECTOR + 30.;
        let line = |index: usize| cy + pitch * (index as f32 - (count as f32 - 1.) / 2.);
        let angle = |index: usize| {
            let spread = if count == 2 {
                56.
            } else {
                32. * (count as f32 - 1.)
            };
            90. - spread / 2. + spread * index as f32 / (count as f32 - 1.).max(1.)
        };
        let turned = transition(
            SharedString::from(format!("{}-turn", self.key)),
            angle(chosen),
            run(),
            window,
            cx,
        );
        let rule = scope.palette.rule;
        let marks: Vec<[(f32, f32); 3]> = (0..count)
            .map(|index| {
                let (sin, cos) = angle(index).to_radians().sin_cos();
                let at = |r: f32| (cx_ + r * sin, cy - r * cos);
                let near = at(SELECTOR / 2. + 5.);
                let far = at(SELECTOR / 2. + 13.);
                [near, far, (names_at - 5., line(index))]
            })
            .collect();
        let k = |v: f32| scope.px(v);
        let marks: Vec<[Point<Pixels>; 3]> = marks
            .into_iter()
            .map(|mark| mark.map(|(x, y)| point(k(x), k(y))))
            .collect();
        let width = px((1.2 * scope.k).max(1.));
        let ticks = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                for [near, far, name] in marks {
                    let mut path = gpui_kit::PathBuilder::stroke(width);
                    path.move_to(bounds.origin + near);
                    path.line_to(bounds.origin + far);
                    path.line_to(bounds.origin + name);
                    if let Ok(path) = path.build() {
                        window.paint_path(path, rule);
                    }
                }
            },
        )
        .absolute()
        .size_full();
        let ink = scope.palette.ink;
        let names = self.stops.iter().enumerate().map(|(index, stop)| {
            let live = !self.locked && !stop.off;
            let style = POSITION
                .weight(if stop.chosen { 700 } else { 600 })
                .inked(stop.chosen);
            let ring = focus_ring(scope, rove.handle(index), 1., k(3.), window);
            let button = Button::new(ElementId::Name(stop.key.clone()))
                .absolute()
                .left(k(names_at))
                .top(k(line(index) - pitch / 2.))
                .h(k(pitch))
                .pr(k(2.))
                .max_w(gpui_kit::relative(1.))
                .map(|it| {
                    if live {
                        it.cursor_pointer()
                    } else {
                        it.cursor_default()
                    }
                })
                .child(
                    plain(scope, style, stop.label.clone())
                        .id("name")
                        .when(live, |it| it.hover(move |it| it.text_color(ink))),
                )
                .children(ring);
            rove.bind(button, index, stop)
        });
        let next = &self.stops[(chosen + 1) % count];
        let press = (!self.locked && !next.off && count > 1)
            .then(|| next.press.clone())
            .flatten();
        let group = SharedString::from(format!("{}-knob", self.key));
        let body = knob(scope, SELECTOR, turned)
            .children(press.is_some().then(|| near_cap(&group, SELECTOR, scope)));
        let row = div()
            .id(self.key)
            .test_support()
            .role(Role::RadioGroup)
            .aria_label(self.label.clone())
            .on_key_down(rove.keys())
            .relative()
            .w_full()
            .h(k(height))
            .child(ticks)
            .child(
                body.absolute()
                    .left(k(cx_ - SELECTOR / 2.))
                    .top(k(cy - SELECTOR / 2.))
                    .id("knob")
                    .group(group)
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                    .when(self.busy, |it| it.opacity(0.8))
                    .when_some(press, |it, press| {
                        it.cursor_pointer()
                            .on_click(move |event, window, cx| press(event, window, cx))
                    }),
            )
            .children(names);
        match self.about.clone() {
            Some(about) => row.aria_description(about),
            None => row,
        }
    }
}
