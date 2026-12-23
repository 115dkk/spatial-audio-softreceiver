//! The sound map (법칙 9): the listening place seen from above, printed on
//! the plate with the front at the top; a push button per direction of the
//! output's layout that plays the test signal from it, its name printed
//! beside it, a ring round those above the ears and a broken one round those
//! below; and a polar field of LEDs inside the plan, none under a button or
//! a name. While running, each sound of the last mixed block lights the LED
//! nearest to it in its input's colour.

use std::collections::HashSet;
use std::f64::consts::TAU;
use std::fmt::Write as _;

use gpui_kit::base::{Button, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Corners, Div, ElementId, IntoElement, MouseButton, Role, SharedString, Stateful,
    Window, div, point, size,
};
use screen_kit::{art, moving};
use screen_model::map::{
    Height, MapGeometry, ObjectOrder, PEDAL_FIELD, PEDAL_GEOMETRY, PlacedDirection, name_width,
    object_status, place_directions, place_objects,
};
use ssr_types::app::Intent;
use ssr_types::{DirectionId, DirectionView};

use crate::frame::Overhang;
use crate::materials::{blur, cast, centred, drawing, linear, radial};
use crate::parts::{
    FINE, LABEL, Type, focus_of, focus_ring, near, plain, say, say_centred, spill, travels,
};
use crate::scope::Scope;
use crate::theme::{BLACK, Palette, Tone, WHITE, hex};

const SIDE: f64 = PEDAL_GEOMETRY.size;
const CENTRE: f64 = SIDE / 2.;
/// More directions than this take smaller buttons and names.
pub(crate) const DENSE: usize = 16;
/// A button's width in the drawing's units, and the smallest one: buttons
/// that stand close get smaller rather than overlap.
const BUTTON: f64 = 17.;
const DENSE_BUTTON: f64 = 12.;
const SMALLEST: f64 = 8.;
/// The metal left between two buttons.
const BETWEEN: f64 = 1.5;
/// The rings of LEDs: where each sits as a share of the field, and how many
/// stand on it.
const RINGS: [(f64, usize); 6] = [
    (0.2, 8),
    (0.36, 16),
    (0.52, 24),
    (0.68, 32),
    (0.84, 48),
    (1., 64),
];
/// A button covers the LEDs this close to its middle.
const COVER: f64 = 11.;
/// How far an LED keeps from a printed name.
const NAME_CLEAR: f64 = 6.;
/// A lit LED's drawing, its spill included.
const LIGHT: f32 = 24.;

#[derive(Clone, Copy, Debug)]
struct Lens {
    ring: usize,
    index: usize,
    x: f64,
    y: f64,
}

/// A printed name's box, `clear` larger on every side.
fn name_box(placed: &PlacedDirection, em: f64, clear: f64) -> [f64; 4] {
    let half = name_width(&placed.direction.name) * em / 2. + clear;
    let tall = em * 0.45 + clear;
    [
        placed.x - half,
        placed.y - tall,
        placed.x + half,
        placed.y + tall,
    ]
}

/// The LEDs of the field: those a button covers or a name is printed over
/// are left out.
fn field(placed: &[PlacedDirection], em: f64) -> Vec<Lens> {
    let names: Vec<[f64; 4]> = placed
        .iter()
        .map(|it| name_box(it, em, NAME_CLEAR))
        .collect();
    let mut lenses = Vec::with_capacity(192);
    for (ring, (share, count)) in RINGS.into_iter().enumerate() {
        for index in 0..count {
            let (sin, cos) = (TAU * index as f64 / count as f64).sin_cos();
            let x = CENTRE + sin * share * PEDAL_FIELD.radius;
            let y = CENTRE - cos * share * PEDAL_FIELD.radius;
            let covered = placed.iter().any(|it| (it.cx - x).hypot(it.cy - y) < COVER)
                || names
                    .iter()
                    .any(|it| x > it[0] && x < it[2] && y > it[1] && y < it[3]);
            if !covered {
                lenses.push(Lens { ring, index, x, y });
            }
        }
    }
    lenses
}

/// The free LED nearest a place on the plan: its own ring by distance, then
/// by turn; where a button covers that one or a louder sound has it, the
/// nearest free one, so every sound lights an LED of its own.
fn nearest(lenses: &[Lens], taken: &HashSet<usize>, x: f64, y: f64) -> Option<usize> {
    let share = (x - CENTRE).hypot(y - CENTRE) / PEDAL_FIELD.radius;
    let ring = (0..RINGS.len())
        .min_by(|a, b| {
            let away = |ring: usize| (RINGS[ring].0 - share).abs();
            away(*a).total_cmp(&away(*b))
        })
        .unwrap_or(0);
    let count = RINGS[ring].1;
    let turn = (x - CENTRE).atan2(CENTRE - y) / TAU * count as f64;
    let index = (turn.round() as i64).rem_euclid(count as i64) as usize;
    lenses
        .iter()
        .position(|it| it.ring == ring && it.index == index)
        .filter(|at| !taken.contains(at))
        .or_else(|| {
            let away = |at: &usize| (lenses[*at].x - x).hypot(lenses[*at].y - y);
            (0..lenses.len())
                .filter(|at| !taken.contains(at))
                .min_by(|a, b| away(a).total_cmp(&away(b)))
        })
}

/// Everything printed on the plate and the dark LEDs, in the drawing's 300
/// units. The plan's lines break where a name is printed across them, as a
/// screen printer sets them.
fn plan_svg(
    palette: &'static Palette,
    placed: &[PlacedDirection],
    lenses: &[Lens],
    em: f64,
    reach: f64,
) -> String {
    let mut cuts = String::new();
    let mut marks = String::new();
    for it in placed {
        let [x0, y0, x1, y1] = name_box(it, em, 1.5);
        let _ = write!(
            cuts,
            r##"<rect x="{x0:.1}" y="{y0:.1}" width="{:.1}" height="{:.1}" fill="#000"/>"##,
            x1 - x0,
            y1 - y0
        );
        if it.height != Height::Flat {
            let _ = write!(
                marks,
                r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}"{}/>"##,
                it.cx,
                it.cy,
                reach + 3.5,
                if it.height == Height::Down {
                    r##" stroke-dasharray="3 2.5""##
                } else {
                    ""
                }
            );
        }
    }
    let holes = lenses.iter().fold(String::new(), |mut all, it| {
        let _ = write!(
            all,
            r##"<circle cx="{:.1}" cy="{:.1}" r="2.3"/>"##,
            it.x, it.y
        );
        all
    });
    let (rule, quiet) = (palette.rule, palette.rule_2);
    let (r, c) = (PEDAL_GEOMETRY.radius, CENTRE);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIDE} {SIDE}"><defs><mask id="cut" maskUnits="userSpaceOnUse" x="0" y="0" width="{SIDE}" height="{SIDE}"><rect width="{SIDE}" height="{SIDE}" fill="#fff"/>{cuts}</mask>{head}</defs><g mask="url(#cut)" fill="none"><g stroke="{quiet}" stroke-opacity="{qa}"><circle cx="{c}" cy="{c}" r="{inner}"/><path d="M{c} {top}V{foot}M{top} {c}H{foot}"/></g><g stroke="{rule}" stroke-opacity="{ra}" stroke-width="1.2"><circle cx="{c}" cy="{c}" r="{r}"/><g stroke-width="1">{marks}</g></g></g><g fill="{hole}" stroke="{edge}" stroke-opacity="{ea}" stroke-width=".7">{holes}</g><path d="M{l} {ny}L{c} {nt}L{rr} {ny}" fill="none" stroke="{rule}" stroke-opacity="{ra}" stroke-width="1.2"/><circle cx="{c}" cy="{c}" r="10" fill="url(#head)" stroke="{rule}" stroke-opacity="{ra}" stroke-width="1.2"/></svg>"##,
        qa = quiet.a,
        ra = rule.a,
        inner = PEDAL_FIELD.radius * 0.6,
        top = c - r,
        foot = c + r,
        hole = palette.pinhole,
        edge = palette.pinhole_edge,
        ea = palette.pinhole_edge.a,
        l = c - 4.,
        rr = c + 4.,
        ny = c - 9.4,
        nt = c - 15.,
        head = radial(
            "head",
            c as f32 - 3.,
            c as f32 - 3.,
            14.,
            &[
                (
                    0.,
                    WHITE.mix(if palette.dark { 0.12 } else { 0.7 }, palette.metal_1)
                ),
                (1., palette.metal_1),
            ],
        ),
    )
}

/// A lit LED of the field, [`LIGHT`] units wide. One below the ears lies
/// under the plan and is dimmer.
fn light(palette: &Palette, tone: Tone, below: bool) -> SharedString {
    drawing("map-light", (tone.code(), below, palette.dark), || {
        let tint = tone.tint();
        let (core, strength) = if below {
            (tint.mix(0.62, hex(0x2a_2b2d)), 0.28)
        } else {
            (tint, 0.75)
        };
        centred(
            LIGHT,
            LIGHT,
            &format!(
                r##"<defs>{}{}</defs><circle r="11" fill="url(#spill)"/><circle r="3.5" fill="url(#core)"/>"##,
                spill("spill", tint, strength, 3.4, 11.),
                radial(
                    "core",
                    -0.8,
                    -0.9,
                    4.6,
                    &[(0., core.mix(0.45, WHITE)), (0.5, core), (1., core)],
                ),
            ),
        )
    })
}

/// The LEDs the sounds of the last mixed block light.
fn lights(scope: &Scope, lenses: Vec<Lens>, unit: f32) -> impl IntoElement {
    let palette = scope.palette;
    let width = scope.px(LIGHT * unit);
    let corner = |at: f64| scope.px((at as f32 - LIGHT / 2.) * unit);
    let corners: Vec<_> = lenses
        .iter()
        .map(|it| point(corner(it.x), corner(it.y)))
        .collect();
    // The lens itself, where the rails' shadow falls on it.
    let (inset, lens) = (scope.px((LIGHT / 2. - 3.5) * unit), scope.px(7. * unit));
    let rails = Overhang::of(scope);
    moving(scope, move |engine, bounds, window, cx| {
        let scene = engine.map_or(&[][..], |engine| &engine.scene);
        let mut taken = HashSet::new();
        for object in place_objects(scene, PEDAL_FIELD, ObjectOrder::LoudestFirst) {
            let Some(at) = nearest(&lenses, &taken, object.cx, object.cy) else {
                return;
            };
            taken.insert(at);
            let lane = Tone::Lane(object.object.lane.into());
            let lit = light(palette, lane, object.height == Height::Down);
            let corner = bounds.origin + corners[at];
            rails.under(window, |window| {
                art(lit, width, width).paint_at(corner, window, cx);
                let core = Bounds::new(corner + point(inset, inset), size(lens, lens));
                rails.cast(core, Corners::all(lens * 0.5), window);
            });
        }
    })
}

/// A direction's push button: a washer and a dark cap that goes down.
fn button_svg(palette: &'static Palette, down: bool) -> String {
    let [bright, middle, shade] = palette.nut;
    let cap = if down { 5.6 } else { 6. };
    centred(
        24.,
        24.,
        &format!(
            r##"<defs>{}{}{}</defs><circle cx=".9" cy="1.4" r="8.6" fill="#000" fill-opacity="{}" filter="url(#cast)"/><circle r="8.5" fill="url(#washer)" stroke="#000" stroke-opacity=".4" stroke-width=".6"/><circle r="{cap}" fill="url(#cap)" stroke="#000" stroke-opacity=".6" stroke-width=".6"/>"##,
            blur("cast", 0.9),
            linear(
                "washer",
                (-6., -6.),
                (6., 6.),
                &[(0., bright), (0.55, middle), (1., shade)],
            ),
            radial(
                "cap",
                -2.4,
                -2.8,
                9.,
                &if down {
                    [(0., hex(0x1c_1d1f)), (1., BLACK)]
                } else {
                    [(0., hex(0x4c_4e52)), (1., hex(0x0c_0d0e))]
                },
            ),
            palette.cast.a,
        ),
    )
}

#[derive(IntoElement)]
struct Point {
    scope: Scope,
    id: DirectionId,
    label: SharedString,
    /// Its middle and its width, in the design's lengths.
    at: (f32, f32),
    width: f32,
    live: bool,
    busy: bool,
}

impl RenderOnce for Point {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.scope;
        let palette = scope.palette;
        let key = SharedString::from(format!("map-direction-{}", self.id.0));
        let handle = focus_of(&key, window, cx);
        let group = SharedString::from(format!("{key}-group"));
        let width = self.width;
        let live = self.live;
        let ring = focus_ring(scope, &handle, 1., scope.px(width), window);
        let part = |down: bool| {
            let svg = drawing("map-button", (palette.dark, down), || {
                button_svg(palette, down)
            });
            cast(scope, svg, (width, width), width * 3.5 / 17.).absolute()
        };
        Button::new(ElementId::Name(key))
            .absolute()
            .left(scope.px(self.at.0 - width / 2.))
            .top(scope.px(self.at.1 - width / 2.))
            .size(scope.px(width))
            .group(group.clone())
            .rounded_full()
            .accessibility_label(self.label)
            .track_focus(&handle)
            .disabled(!live)
            .map(|it| {
                if live {
                    it.cursor_pointer()
                } else {
                    it.cursor_default()
                }
            })
            .when(live, |it| {
                it.on_click(scope.sends(Intent::TestDirection(self.id)))
            })
            .child(travels(part(self.busy), &group, live, false))
            .when(live, |it| {
                it.child(travels(part(true), &group, live, true)).child(
                    // Still darker than the washer: a grey cap looks dead.
                    near(&group, 0.2).rounded_full(),
                )
            })
            .children(ring)
    }
}

/// A direction said in full: its name and where it is.
pub(crate) fn said(scope: &Scope, direction: &DirectionView) -> SharedString {
    format!("{}, {}", direction.name, angles(scope, direction)).into()
}

pub(crate) fn angles(scope: &Scope, direction: &DirectionView) -> String {
    (scope.t.profile.angles)(&direction.azimuth_deg, &direction.elevation_deg)
}

/// The directions the map shows now: the engine's while it runs.
pub(crate) fn directions(scope: &Scope) -> Vec<DirectionView> {
    match scope.engine.as_deref().filter(|_| scope.is_running()) {
        Some(engine) => engine.directions.clone(),
        None => scope.snapshot.profile.directions.clone(),
    }
}

/// The map, `side` wide, with its state and its legend printed under it.
pub(crate) fn sound_map(scope: &Scope, side: f32, below_seen: bool) -> Div {
    let t = scope.t;
    let running = scope.is_running();
    let directions = directions(scope);
    let sounds = scope
        .engine
        .as_deref()
        .filter(|_| running)
        .map_or(0, |engine| engine.scene.len());
    let geometry: MapGeometry = PEDAL_GEOMETRY;
    let dense = directions.len() > DENSE;
    let em = if dense { 11. } else { geometry.em };
    let placed = place_directions(&directions, geometry);
    let closest = placed
        .iter()
        .enumerate()
        .fold(f64::INFINITY, |least, (index, a)| {
            placed[index + 1..].iter().fold(least, |least, b| {
                least.min((a.cx - b.cx).hypot(a.cy - b.cy))
            })
        });
    let button = (closest - BETWEEN)
        .max(SMALLEST)
        .min(if dense { DENSE_BUTTON } else { BUTTON });
    let lenses = field(&placed, em);
    let unit = side / SIDE as f32;
    let names: Vec<(&str, u32, u32)> = directions
        .iter()
        .map(|it| {
            (
                it.name.as_str(),
                it.azimuth_deg.to_bits(),
                it.elevation_deg.to_bits(),
            )
        })
        .collect();
    let plan = drawing("plan", (scope.palette.dark, &names), || {
        plan_svg(scope.palette, &placed, &lenses, em, (button / 2.).max(6.))
    });

    let name = Type::new((em as f32 * unit).max(9.5), 600)
        .quiet()
        .leading(1.2);
    let labels = placed.iter().map(|it| {
        let (w, h) = (64., name.height());
        plain(scope, name, it.direction.name.clone())
            .absolute()
            .left(scope.px(it.x as f32 * unit - w / 2.))
            .top(scope.px(it.y as f32 * unit - h / 2.))
            .w(scope.px(w))
            .text_center()
    });
    let buttons = placed.iter().map(|it| Point {
        scope: scope.clone(),
        id: it.direction.id,
        label: said(scope, it.direction),
        at: (it.cx as f32 * unit, it.cy as f32 * unit),
        width: button as f32 * unit,
        live: running && !scope.busy(),
        busy: scope.is_sending(|sent| *sent == Intent::TestDirection(it.direction.id)),
    });
    let below = below_seen || placed.iter().any(|it| it.height == Height::Down);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(scope.px(6.))
        .child(
            div()
                .id("map")
                .test_support()
                .role(Role::Group)
                .aria_label(t.profile.map_label)
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .cursor_default()
                .relative()
                .flex_none()
                .size(scope.px(side))
                .child(cast(scope, plan, (side, side), 0.).absolute())
                .children(labels)
                .children(buttons)
                .child(lights(scope, lenses, unit)),
        )
        .child(say_centred(scope, FINE, object_status(t, running, sounds)))
        .child(legend(scope, below))
}

/// What the marks round the buttons mean.
fn legend(scope: &Scope, below: bool) -> Stateful<Div> {
    let p = &scope.t.profile;
    let ink = scope.palette.ink_2;
    let rule = scope.palette.rule;
    let swatch = |height: Height| {
        let svg = drawing("swatch", (scope.palette.dark, height as u8), || {
            let ring = match height {
                Height::Flat => String::new(),
                Height::Up => format!(
                    r##"<circle r="6.8" fill="none" stroke="{rule}" stroke-opacity="{}"/>"##,
                    rule.a
                ),
                Height::Down => format!(
                    r##"<circle r="6.8" fill="none" stroke="{rule}" stroke-opacity="{}" stroke-dasharray="2.6 2"/>"##,
                    rule.a
                ),
            };
            centred(
                16.,
                16.,
                &format!(r##"<circle r="3.8" fill="{ink}"/>{ring}"##),
            )
        });
        cast(scope, svg, (16., 16.), 0.)
    };
    let entry = |height: Height, words: &'static str| {
        div()
            .flex()
            .items_center()
            .gap(scope.px(4.))
            .child(swatch(height))
            .child(say(scope, LABEL, words))
    };
    div()
        .id("map-legend")
        .role(Role::List)
        .aria_label(p.legend_label)
        .flex()
        .flex_wrap()
        .justify_center()
        .gap(scope.px(12.))
        .child(entry(Height::Flat, p.legend_flat))
        .child(entry(Height::Up, p.legend_up))
        .when(below, |it| it.child(entry(Height::Down, p.legend_down)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout() -> Vec<DirectionView> {
        [("FL", 30.), ("FR", -30.), ("FC", 0.)]
            .into_iter()
            .enumerate()
            .map(|(index, (name, azimuth_deg))| DirectionView {
                id: DirectionId(index as u16),
                name: name.into(),
                azimuth_deg,
                elevation_deg: 0.,
            })
            .collect()
    }

    #[test]
    fn no_led_lies_under_a_button_or_a_name() {
        let directions = layout();
        let placed = place_directions(&directions, PEDAL_GEOMETRY);
        let lenses = field(&placed, 12.);
        assert!(lenses.len() > 150);
        for lens in &lenses {
            for it in &placed {
                assert!((it.cx - lens.x).hypot(it.cy - lens.y) >= COVER);
            }
        }
    }

    #[test]
    fn two_sounds_in_one_place_light_two_leds() {
        let lenses = field(&[], 12.);
        let mut taken = HashSet::new();
        let first = nearest(&lenses, &taken, 200., 100.).unwrap();
        taken.insert(first);
        let second = nearest(&lenses, &taken, 200., 100.).unwrap();
        assert_ne!(first, second);
        let away = (lenses[first].x - lenses[second].x).hypot(lenses[first].y - lenses[second].y);
        assert!(away < 20.);
    }
}
