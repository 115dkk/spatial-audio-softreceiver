//! Knobs (법칙 7, 12): black resin with a knurled skirt and a lathe-turned
//! aluminium cap whose pointer is a groove milled out to its edge. With a
//! ring of LEDs it is an encoder; between printed names, a rotary selector.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{A11yDisabledExt as _, Button, TestSupportExt as _, transition};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Div, ElementId, Entity, HitboxBehavior, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Role, ScrollDelta,
    ScrollEvent, SharedString, Task, Window, canvas, div, point, px,
};

use super::choice::{Rove, Stop, focus_of, focus_ring, near};
use super::led::spill;
use super::print::{Type, plain};
use super::slide::run;
use crate::materials::{LIGHT, blur, cast, centred, drawing, fan, linear, radial, turned};
use crate::scope::Scope;
use crate::theme::{BLACK, Palette, RESIN, Tone, WHITE, hex};

/// The ring and the pointer run from lower left to lower right.
const SWEEP: f32 = 270.;
/// How long after the last notch of the wheel the value is sent.
const WHEEL_REST: Duration = Duration::from_millis(450);
/// What the wheel has to run for a step, in lines and in pixels. A mouse's
/// notch is more than one of them and turns one step; a touchpad sends the
/// same way in many small pieces, and a step for each would run the volume
/// off.
const NOTCH: (f32, f32) = (1., 20.);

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

/// How far the wheel ran, in steps, from its last piece and what was over
/// from those before it. Gives the step to turn, and what is over now.
fn wheel(over: f32, delta: ScrollDelta) -> (f32, f32) {
    let run = match delta {
        ScrollDelta::Lines(by) => by.y / NOTCH.0,
        ScrollDelta::Pixels(by) => f32::from(by.y) / NOTCH.1,
    };
    // A turn the other way starts afresh.
    let run = if run * over < 0. { run } else { over + run };
    if run.abs() < 1. {
        (0., run)
    } else {
        (run.signum(), 0.)
    }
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

/// What the encoder keeps between frames beside its value.
#[derive(Default)]
struct Grip {
    /// Where the hand took hold, and the value there.
    from: Option<(Point<Pixels>, f32)>,
    /// Sends once the wheel rests.
    rest: Option<Task<()>>,
    /// What the wheel ran since the last step.
    run: f32,
}

type Turned = Rc<dyn Fn(Option<f32>, &mut Window, &mut App)>;
type Commit = Rc<dyn Fn(f32, &mut Window, &mut App)>;

/// A knob that is turned to a value: by dragging, by the wheel and by the
/// keys. The value is sent when it is let go.
#[derive(IntoElement)]
pub(crate) struct Encoder {
    pub scope: Scope,
    pub key: &'static str,
    pub label: SharedString,
    pub about: Option<SharedString>,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    /// The snapshot's value, or the one in flight.
    pub settled: f32,
    /// What it shows while it turns.
    pub turning: Option<f32>,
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
    /// Every step of a turn, and `None` when it is over.
    pub turned: Turned,
    pub commit: Commit,
}

impl Encoder {
    fn snap(&self) -> impl Fn(f32) -> f32 + Clone + 'static {
        let (min, max, step) = (self.min, self.max, self.step);
        move |value| ((value / step).round() * step).clamp(min, max)
    }

    /// Ends a turn: sends the value once if it is not the one that stands.
    fn finish(&self) -> impl Fn(&mut Window, &mut App) + Clone + 'static {
        let (turned, commit) = (self.turned.clone(), self.commit.clone());
        let (settled, turning) = (self.settled, self.turning);
        move |window, cx| {
            let Some(value) = turning else { return };
            turned(None, window, cx);
            if value != settled {
                commit(value, window, cx);
            }
        }
    }
}

impl RenderOnce for Encoder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.scope;
        let key = SharedString::new_static(self.key);
        let handle = focus_of(&key, window, cx);
        let grip: Entity<Grip> =
            window.use_keyed_state(SharedString::from(format!("{key}-grip")), cx, |_, _| {
                Grip::default()
            });
        let live = !self.off && !self.locked;
        let value = self.turning.unwrap_or(self.settled);
        let share = (value - self.min) / (self.max - self.min);
        let finish = self.finish();
        let snap = self.snap();

        // A turn whose keyboard focus left without a key coming up ends here.
        let idle = grip.read(cx).from.is_none() && grip.read(cx).rest.is_none();
        if self.turning.is_some() && idle && !handle.is_focused(window) {
            let finish = finish.clone();
            window.on_next_frame(move |window, cx| finish(window, cx));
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

        let turned = self.turned.clone();
        let by_key = {
            let (turned, snap, step) = (turned.clone(), snap.clone(), self.step);
            let (min, max) = (self.min, self.max);
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let to = match event.keystroke.key.as_str() {
                    "up" | "right" => value + step,
                    "down" | "left" => value - step,
                    "pageup" => value + 10. * step,
                    "pagedown" => value - 10. * step,
                    "home" => min,
                    "end" => max,
                    _ => return,
                };
                cx.stop_propagation();
                window.prevent_default();
                turned(Some(snap(to)), window, cx);
            }
        };
        let key_up = {
            let finish = finish.clone();
            move |event: &KeyUpEvent, window: &mut Window, cx: &mut App| {
                if matches!(
                    event.keystroke.key.as_str(),
                    "up" | "down" | "left" | "right" | "pageup" | "pagedown" | "home" | "end"
                ) {
                    finish(window, cx);
                }
            }
        };
        let by_wheel = {
            let (turned, snap, step) = (turned.clone(), snap.clone(), self.step);
            let (settled, commit, grip) = (self.settled, self.commit.clone(), grip.clone());
            move |event: &ScrollEvent, window: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                let by = grip.update(cx, |grip, _| {
                    let (by, over) = wheel(grip.run, event.delta);
                    grip.run = over;
                    by
                });
                if by == 0. {
                    return;
                }
                let to = snap(value + by * step);
                turned(Some(to), window, cx);
                let (turned, commit, held) = (turned.clone(), commit.clone(), grip.downgrade());
                let rest = window.spawn(cx, async move |cx| {
                    cx.background_executor().timer(WHEEL_REST).await;
                    // The window may be gone by then.
                    let _ = cx.update(|window, cx| {
                        let _ = held.update(cx, |grip, _| grip.rest.take().map(Task::detach));
                        turned(None, window, cx);
                        if to != settled {
                            commit(to, window, cx);
                        }
                    });
                });
                grip.update(cx, |grip, _| grip.rest = Some(rest));
            }
        };
        let hand = hand(grip.clone(), value, self.step, snap, turned, finish, live);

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
            .aria_min_numeric_value(self.min.into())
            .aria_max_numeric_value(self.max.into())
            .aria_numeric_value_step(self.step.into())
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

/// Takes the knob by the pointer. Up or right turns it up, a step every four
/// pixels; the hand may leave the knob while it holds it.
fn hand(
    grip: Entity<Grip>,
    value: f32,
    step: f32,
    snap: impl Fn(f32) -> f32 + Clone + 'static,
    turned: Turned,
    finish: impl Fn(&mut Window, &mut App) + Clone + 'static,
    live: bool,
) -> impl IntoElement {
    canvas(
        |bounds: Bounds<Pixels>, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |_, hitbox, window, _| {
            let held = grip.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.bubble()
                    || event.button != MouseButton::Left
                    || !hitbox.is_hovered(window)
                {
                    return;
                }
                if live {
                    held.update(cx, |grip, _| {
                        grip.rest = None;
                        grip.from = Some((event.position, value));
                    });
                } else {
                    // A dead knob is still a part: it does not move the plate.
                    cx.stop_propagation();
                }
            });
            let held = grip.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                let Some((from, start)) = held.read(cx).from else {
                    return;
                };
                if !phase.bubble() {
                    return;
                }
                let moved = event.position - from;
                let steps = f32::from(moved.x - moved.y) / 4.;
                let to = snap(start + steps * step);
                if to != value {
                    turned(Some(to), window, cx);
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase.bubble()
                    && event.button == MouseButton::Left
                    && grip.update(cx, |grip, _| grip.from.take().is_some())
                {
                    finish(window, cx);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notch_is_a_step_and_a_touchpads_pieces_add_up_to_one() {
        let lines = |y: f32| ScrollDelta::Lines(point(0., y));
        assert_eq!(wheel(0., lines(3.)), (1., 0.));
        assert_eq!(wheel(0., lines(-3.)), (-1., 0.));
        let (mut turned, mut over) = (0., 0.);
        for _ in 0..40 {
            let (by, left) = wheel(over, lines(0.075));
            turned += by;
            over = left;
        }
        assert_eq!(turned, 2.);
        // The other way, what was over is forgotten.
        assert_eq!(wheel(0.9, lines(-0.2)), (0., -0.2));
        let pixels = |y: f32| ScrollDelta::Pixels(point(px(0.), px(y)));
        assert_eq!(wheel(0., pixels(4.)), (0., 0.2));
    }
}
