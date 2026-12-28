//! The enclosure (법칙 3, 4 and 11): one cast box that fills the window. The
//! jacks stand on its top edge in the signal's order, left to right; the
//! face between the rails holds the open function's parts and runs on under
//! the rails when the window is short; the foot carries the face keys, the
//! nameplate, the indicators and the power footswitch, the same on every
//! face.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Bounds, ContentMask, Corners, Div, MouseButton, MouseMoveEvent, MouseUpEvent,
    Pixels, Role, ScrollHandle, Window, canvas, container_query, div, fill, linear_color_stop,
    linear_gradient,
};
use screen_kit::{design, px};
use screen_model::Tab;
use screen_model::power::ASIO_LANE;
use ssr_types::app::Phase;

use crate::materials::{box_bevel, box_edges, etched_flow, metal};
use crate::parts::{Cap as _, IKey, screw};
use crate::rails::{Switch, foot, strip, tab_name};
use crate::scope::Scope;
use crate::theme::Tint;
use crate::{Pedal, bands};

/// The box takes intents about the engine and the profile once the setup is
/// done.
pub(crate) fn open(scope: &Scope) -> bool {
    takes(&scope.snapshot.phase)
}

pub(crate) fn takes(phase: &Phase) -> bool {
    matches!(phase, Phase::Ready | Phase::Running | Phase::Faulted)
}

/// The columns the jacks and the status face share: the inputs, the map and
/// the output, with room between them for the flow's arrows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Columns {
    pub input: f32,
    pub gap: f32,
    /// From the last input to the map, and from the map to the output.
    pub flow: f32,
    pub map: f32,
    pub out: f32,
}

impl Columns {
    pub(crate) fn of(scope: &Scope) -> Self {
        Self::share(scope.width(), scope.wide())
    }

    fn share(width: f32, wide: bool) -> Self {
        if wide {
            // A ladder and its readout need their room; the arrows' gaps
            // give way first.
            let gap = 14.;
            let flow = (52. - (1180. - width) / 2.).clamp(36., 52.);
            let rest = width - 3. * gap - 2. * flow;
            let input = (rest / 8.9).max(116.);
            let stage = (rest - 4. * input) / 4.9;
            Self {
                input,
                gap,
                flow,
                map: stage * 2.5,
                out: stage * 2.4,
            }
        } else {
            let gap = 12.;
            let input = (width - 3. * gap) / 4.;
            Self {
                input,
                gap,
                flow: gap,
                map: input * 2. + gap,
                out: input * 2. + gap,
            }
        }
    }

    /// The width of the four inputs together.
    pub(crate) fn inputs(self) -> f32 {
        4. * self.input + 3. * self.gap
    }
}

/// Between the upper rail and the face.
pub(crate) const PAGE_TOP: f32 = 12.;

/// The open face between the rails.
pub(crate) struct Face {
    pub body: AnyElement,
    /// The face is one of the four tabs' pages.
    pub tab: Option<Tab>,
}

/// How far the rails' shadow reaches over the face.
const RAIL_SHADOW: f32 = 20.;

/// The rail's edge and the shadow it throws on parts that run under it.
fn rail(scope: &Scope, top: bool, shown: bool) -> Div {
    let palette = scope.palette;
    let clear = |tint: Tint| tint.alpha(0.);
    div()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .h(scope.px(RAIL_SHADOW))
        .map(|it| {
            if top {
                it.top(px(0.))
            } else {
                it.bottom(px(0.))
            }
        })
        .bg(linear_gradient(
            if top { 180. } else { 0. },
            linear_color_stop(palette.under, 0.),
            linear_color_stop(clear(palette.under), 1.),
        ))
        .map(|it| {
            if top {
                it.border_t(px(1.))
            } else {
                it.border_b(px(1.))
            }
        })
        .border_color(palette.rail_edge)
        .opacity(if shown { 1. } else { 0. })
}

/// The rails' shadow, for the lights that move: they are painted over the
/// page, the shadow [`rail`] lays on it included, and take it again here. (A
/// stage without the app's root view paints them in the page: twice.)
pub(crate) struct Overhang {
    page: ScrollHandle,
    tint: Tint,
    deep: Pixels,
}

impl Overhang {
    pub(crate) fn of(scope: &Scope) -> Self {
        Self {
            page: scope.page.clone(),
            tint: scope.palette.under,
            deep: scope.px(RAIL_SHADOW),
        }
    }

    /// Paints what lies under the rails, clear of their edges.
    pub(crate) fn under(&self, window: &mut Window, paint: impl FnOnce(&mut Window)) {
        let (up, down) = Pedal::reach(&self.page);
        let edge = |there: bool| px(if there { 1. } else { 0. });
        let mut bounds = self.page.bounds();
        bounds.origin.y += edge(up);
        bounds.size.height -= edge(up) + edge(down);
        window.with_content_mask(Some(ContentMask { bounds }), paint);
    }

    /// How dark it is at `y`.
    fn at(&self, y: Pixels) -> f32 {
        let (up, down) = Pedal::reach(&self.page);
        let shown = self.page.bounds();
        let depth = |there: bool, away: Pixels| {
            if there {
                1. - (away / self.deep).clamp(0., 1.)
            } else {
                0.
            }
        };
        let deepest = depth(up, y - shown.top()).max(depth(down, shown.bottom() - y));
        self.tint.a * deepest
    }

    /// The shadow on one light, which fills `bounds`.
    pub(crate) fn cast(&self, bounds: Bounds<Pixels>, round: Corners<Pixels>, window: &mut Window) {
        let (top, foot) = (self.at(bounds.top()), self.at(bounds.bottom()));
        if top > 0. || foot > 0. {
            let fall = linear_gradient(
                180.,
                linear_color_stop(self.tint.alpha(top), 0.),
                linear_color_stop(self.tint.alpha(foot), 1.),
            );
            window.paint_quad(fill(bounds, fall).corner_radii(round));
        }
    }
}

/// The whole box.
pub(crate) fn enclosure(scope: &Scope, pedal: &Pedal, power: Switch, face: Face) -> Div {
    let palette = scope.palette;
    let t = scope.t;
    let (left, right) = scope.margins();
    let radius = scope.px(if scope.wide() { 24. } else { 18. });
    let (top, refused) = bands::bands(scope);
    let page = &scope.page;
    let (up, down) = pedal.cues;
    let more = up || down;

    let view = scope.pedal.clone();
    let handle = page.clone();
    let take = scope.pedal.clone();
    let sheet = div()
        .id("page")
        .test_support()
        .size_full()
        // The face grows to the window's height and runs on past it.
        .flex()
        .flex_col()
        .overflow_y_scroll()
        .track_scroll(page)
        .track_focus(&pedal.plate)
        .pl(scope.px(left))
        .pr(scope.px(right))
        .pt(scope.px(PAGE_TOP))
        .pb(scope.px(8.))
        .map(|it| match face.tab {
            Some(tab) => it.role(Role::TabPanel).aria_label(tab_name(scope, tab)),
            None => it.role(Role::Main).aria_label(t.names.product),
        })
        .when(more, |it| {
            it.map(|it| {
                if pedal.taken.is_some() {
                    it.cursor_grabbing()
                } else {
                    it.cursor_grab()
                }
            })
            // Taking the plate by its bare metal. A part under the hand has
            // already claimed the press.
            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                if window.default_prevented() {
                    return;
                }
                let _ = take.update(cx, |pedal, cx| {
                    pedal.taken = Some((event.position.y, handle.offset().y));
                    pedal.glide = None;
                    cx.notify();
                });
            })
        })
        .child(face.body);
    let keys = scope.pedal.clone();

    let watch = {
        let page = page.clone();
        let (watching, seen) = (view.clone(), pedal.cues);
        canvas(
            move |_, window, _| {
                // The arrow keys stood in this frame as the last layout left
                // them; draw again when this one says otherwise.
                let now = Pedal::reach(&page);
                if now != seen {
                    window.on_next_frame(move |_, cx| {
                        let _ = watching.update(cx, |pedal, cx| {
                            pedal.cues = now;
                            cx.notify();
                        });
                    });
                }
            },
            {
                let page = scope.page.clone();
                let (moving, over) = (view.clone(), view);
                move |_, (), window, _| {
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                        if !phase.bubble() {
                            return;
                        }
                        let _ = moving.update(cx, |pedal, cx| {
                            let Some((from, start)) = pedal.taken else {
                                return;
                            };
                            let mut offset = page.offset();
                            let to = (start + event.position.y - from)
                                .clamp(-page.max_offset().y, px(0.));
                            if to != offset.y {
                                offset.y = to;
                                page.set_offset(offset);
                                cx.notify();
                            }
                        });
                    });
                    window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                        if phase.bubble() && event.button == MouseButton::Left {
                            let _ = over.update(cx, |pedal, cx| {
                                if pedal.taken.take().is_some() {
                                    cx.notify();
                                }
                            });
                        }
                    });
                }
            },
        )
        .absolute()
        .size_full()
    };
    let cue = |up: bool, on: bool| {
        let (key, label) = if up {
            ("face-up", t.pedal.scroll_up)
        } else {
            ("face-down", t.pedal.scroll_down)
        };
        div()
            .absolute()
            .right(scope.px(8.))
            .map(|it| {
                if up {
                    it.top(scope.px(10.))
                } else {
                    it.bottom(scope.px(10.))
                }
            })
            .child(
                IKey::new(scope, key, label)
                    .small()
                    .unnamed()
                    .arrow(up)
                    .lit(on)
                    .off(!on)
                    .focus(&pedal.arrows[usize::from(!up)])
                    .press(scope.turns_in(move |pedal, window, cx| pedal.turn(up, window, cx))),
            )
    };
    let window_ = div()
        .relative()
        .flex_1()
        .min_h(px(0.))
        .child(sheet)
        .child(watch)
        .child(rail(scope, true, up))
        .child(rail(scope, false, down))
        .when(more, |it| it.child(cue(true, up)).child(cue(false, down)));

    let corner = |x: bool, y: bool| {
        let at = scope.px(if scope.wide() { 13. } else { 6. });
        div()
            .absolute()
            .map(|it| if x { it.right(at) } else { it.left(at) })
            .map(|it| if y { it.bottom(at) } else { it.top(at) })
            .child(screw(scope))
    };
    let field = |it: Div, above: f32, below: f32| {
        it.flex_none()
            .pl(scope.px(left))
            .pr(scope.px(right))
            .pt(scope.px(above))
            .pb(scope.px(below))
    };
    div()
        .size_full()
        .on_key_down(move |event, window, cx| {
            let _ = keys.update(cx, |pedal, cx| pedal.key(event, window, cx));
        })
        .bg(palette.room)
        .font_family(screen_kit::fonts::PLEX)
        .text_color(palette.ink)
        .p(px(scope.inset() * scope.k.min(1.25)))
        .child(
            div()
                .relative()
                .size_full()
                .rounded(radius)
                .shadow(box_edges(palette))
                .child(metal(scope, radius))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .flex_col()
                        .child(strip(scope))
                        .children(top.map(|it| field(it, 10., 0.)))
                        .child(window_)
                        .children(refused.map(|it| field(it, 6., 2.)))
                        .child(foot(scope, power)),
                )
                // The edges catch the light over whatever runs up to them.
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(radius)
                        .shadow(box_bevel(palette)),
                )
                .child(corner(false, false))
                .child(corner(true, false))
                .child(corner(false, true))
                .child(corner(true, true)),
        )
}

/// The room a column has over (법칙 11): the machine's signal flow is etched
/// in it, and nothing where it cannot be drawn whole. `gap` is the column's
/// own, taken back so that a face without the room is no longer for it.
pub(crate) fn etched_room(scope: &Scope, gap: f32) -> Div {
    let palette = scope.palette;
    let (k, svg) = (scope.k, etched_flow(palette));
    div().flex_1().min_h(px(0.)).mt(-scope.px(gap)).child(
        container_query(move |room, _, _| {
            let (width, height) = (design(room.width) / k, design(room.height) / k);
            // In steps, so a window being resized does not make a new raster
            // of every width.
            let wide = ((width.min(800.) / 40.).floor() * 40.).min((height - 24.) / 156. * 940.);
            let shown = wide >= 360.;
            div()
                .size_full()
                .flex()
                .justify_center()
                .pt(px((height - wide * 156. / 940.).clamp(0., 40.) * k))
                .when(shown, |it| {
                    let wide = (wide / 40.).floor() * 40.;
                    it.child(screen_kit::art(
                        svg,
                        px(wide * k),
                        px(wide * k * 156. / 940.),
                    ))
                })
        })
        .size_full(),
    )
}

/// The ASIO input's lane.
pub(crate) const ASIO: u16 = ASIO_LANE as u16;

#[cfg(test)]
mod tests {
    use super::Columns;

    #[test]
    fn the_three_stages_have_their_room_side_by_side() {
        // From a window 1180 wide on, less the box's margins.
        for width in 1080..1700 {
            let width = width as f32;
            let of = Columns::share(width, true);
            assert!(of.input >= 116. && of.flow >= 36., "{of:?}");
            assert!(of.map >= 240. && of.out >= 236., "{of:?}");
            let sum = of.inputs() + 2. * of.flow + of.map + of.out;
            assert!((sum - width).abs() < 0.01, "{of:?}");
        }
    }
}
