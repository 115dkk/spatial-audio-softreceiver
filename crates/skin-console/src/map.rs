//! The sound positions from above: the layout's directions around the
//! listening place and, while the engine runs, the sounds as their input's
//! mark, so an input reads by shape as well as colour (law 4).

use std::rc::Rc;

use gpui_kit::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Font, FontWeight, Hsla, Pixels, Point, Role, ShapedLine, SharedString,
    TextAlign, TextRun, Window, canvas, div, font, point, px,
};
use screen_kit::{fonts, moving, print};
use screen_model::map::{
    CONSOLE_GEOMETRY, Height, MapGeometry, ObjectOrder, PlacedDirection, PlacedObject,
    direction_height, direction_vector, height_of, object_status, place_directions_with,
    place_objects, to_plane,
};
use ssr_types::DirectionView;
use ssr_types::status::SceneObject;

use crate::controls::Type;
use crate::draw::Draw;
use crate::glyph::{circle, fill, lane_mark, lane_outline, stroke};
use crate::status::{lane_title, lanes};
use crate::theme::{Palette, TINY};
use crate::tip::tip;

/// Where its panel is this wide, the map is large and its words stand beside
/// it.
const WIDE: f32 = 700.;
/// In a narrower one they do too beside a small map, while its names have
/// room there.
const FEW: usize = 16;

/// The map's panel. `item` is its place on the page.
pub(crate) fn panel(d: &Draw, item: usize, width: f32) -> AnyElement {
    let t = d.t;
    let p = &d.p;
    let engine = d.engine.as_ref().filter(|_| d.is_running());
    let directions: Rc<[DirectionView]> = engine
        .map_or(&d.snapshot.profile.directions, |engine| &engine.directions)
        .as_slice()
        .into();
    let scene: &[SceneObject] = engine.map_or(&[], |engine| &engine.scene);
    let below = directions
        .iter()
        .any(|direction| direction_height(direction) == Height::Down)
        || scene
            .iter()
            .any(|object| height_of(object.z) == Height::Down);
    let status = object_status(t, engine.is_some(), scene.len());
    let wide = width >= WIDE;
    let beside = wide || directions.len() <= FEW;
    let side = if wide {
        400.
    } else if !beside || width >= 560. {
        320.
    } else {
        256.
    };

    let entry = |mark: AnyElement, words: SharedString| {
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(mark)
            .child(div().min_w_0().child(print(words)))
            .into_any_element()
    };
    let inputs = lanes(&d.snapshot).into_iter().map(|lane| {
        entry(
            lane_mark(p, lane, px(12.)).into_any_element(),
            lane_title(d, lane).into(),
        )
    });
    let heights = [
        (Height::Flat, t.profile.legend_flat, true),
        (Height::Up, t.profile.legend_up, true),
        (Height::Down, t.profile.legend_down, below),
    ]
    .into_iter()
    .filter(|(.., shown)| *shown)
    .map(|(height, words, _)| entry(height_key(p, height), words.into()));
    let list = |entries: Vec<AnyElement>| {
        div()
            .flex()
            .caption()
            .text_color(p.text_2)
            .map(|this| {
                if beside {
                    this.flex_col().gap(px(6.))
                } else {
                    this.flex_wrap()
                        .justify_center()
                        .gap_x(px(16.))
                        .gap_y(px(4.))
                }
            })
            .children(entries)
    };
    let legend = div()
        .id("legend")
        .role(Role::Group)
        .aria_label(t.profile.legend_label)
        .flex()
        .flex_col()
        .gap(px(if beside { 12. } else { 4. }))
        .child(list(inputs.collect()))
        .child(list(heights.collect()));
    let about = |widest: f32| {
        div()
            .max_w(px(widest))
            .caption()
            .text_color(p.text_2)
            .child(print(t.profile.map_body).balance())
    };
    let words = div()
        .flex()
        .flex_col()
        .min_w_0()
        .map(|this| {
            if beside {
                this.flex_1().gap(px(if wide { 16. } else { 12. }))
            } else {
                this.items_center().text_center().gap(px(8.))
            }
        })
        .child(div().strong().child(print(status.clone())))
        .child(legend)
        .children((wide || !beside).then(|| about(400.)));
    let drawing = div()
        .id("map")
        .test_support()
        .role(Role::Image)
        .aria_label(t.profile.map_label)
        .aria_description(status)
        .relative()
        .flex_none()
        .size(px(side))
        // The names need less room above and below than at the sides.
        .my(px(-side * 0.04))
        .child(plan(p, directions.clone(), side))
        .child(sounds(d, directions.clone(), side))
        .children(hovers(d, &directions, side));
    d.panel("map", t.profile.map_title, item)
        .child(
            div()
                .flex()
                .items_center()
                .map(|this| {
                    if beside {
                        let (gap, pad) = if wide { (48., 24.) } else { (16., 0.) };
                        this.gap(px(gap)).px(px(pad))
                    } else {
                        this.flex_col().gap(px(8.))
                    }
                })
                .child(drawing)
                .child(words),
        )
        .children((beside && !wide).then(|| about(760.)))
        .draw()
}

/// The names keep their size whatever the map's.
fn geometry(side: f32) -> MapGeometry {
    let unit = f64::from(side) / CONSOLE_GEOMETRY.size;
    MapGeometry {
        em: f64::from(f32::from(TINY)) / unit,
        ..CONSOLE_GEOMETRY
    }
}

/// Over each direction, its angles.
fn hovers(d: &Draw, directions: &[DirectionView], side: f32) -> Vec<AnyElement> {
    let g = geometry(side);
    let unit = side / g.size as f32;
    directions
        .iter()
        .enumerate()
        .map(|(at, direction)| {
            let (x, y, _) = direction_vector(direction);
            let (cx, cy) = to_plane(g, x, y);
            let angles = (d.t.profile.angles)(
                &direction.azimuth_deg.round(),
                &direction.elevation_deg.round(),
            );
            div()
                .id(("direction", at))
                .absolute()
                .left(px(cx as f32 * unit - 9.))
                .top(px(cy as f32 * unit - 9.))
                .size(px(18.))
                .rounded_full()
                .tooltip(tip(&d.p, format!("{} · {angles}", direction.name)))
                .into_any_element()
        })
        .collect()
}

fn height_key(p: &Palette, height: Height) -> AnyElement {
    let (ink, inside) = (p.text_2, p.surface);
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            direction_mark(height, bounds.center(), 4.5, ink, inside, window);
        },
    )
    .flex_none()
    .size(px(12.))
    .into_any_element()
}

/// On the ear's plane a dot, above it a ring, below it a broken ring, as a
/// plan breaks the line of what lies under it.
fn direction_mark(
    height: Height,
    at: Point<Pixels>,
    radius: f32,
    ink: Hsla,
    inside: Hsla,
    window: &mut Window,
) {
    let outline = circle(at, radius);
    match height {
        Height::Flat => fill(&outline, ink, window),
        Height::Up => {
            fill(&outline, inside, window);
            stroke(&outline, true, 1.5, None, ink, window);
        }
        Height::Down => {
            fill(&outline, inside, window);
            let part = std::f32::consts::TAU * radius / 6.;
            stroke(
                &outline,
                true,
                2.,
                Some(&[part * 0.6, part * 0.4]),
                ink,
                window,
            );
        }
    }
}

/// What stays: the ground, the directions' points and the listener.
fn plan(p: &Rc<Palette>, directions: Rc<[DirectionView]>, side: f32) -> impl IntoElement {
    let p = p.clone();
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let map = Map::new(bounds, side, &p);
            map.ground(window);
            for direction in directions.iter() {
                let (x, y, _) = direction_vector(direction);
                let (cx, cy) = to_plane(map.g, x, y);
                direction_mark(
                    direction_height(direction),
                    map.at(cx, cy),
                    3.5,
                    p.text_3,
                    p.surface,
                    window,
                );
            }
            map.listener(window);
        },
    )
    .absolute()
    .size_full()
}

/// What moves: the sounds, and the names, which make way for them.
fn sounds(d: &Draw, directions: Rc<[DirectionView]>, side: f32) -> impl IntoElement {
    let p = d.p.clone();
    moving(d.frame, move |engine, bounds, window, cx| {
        let map = Map::new(bounds, side, &p);
        let names = Names::new();
        let placed = place_directions_with(&directions, map.g, |name| {
            f64::from(f32::from(names.shape(name, p.text_2, window).width())) / f64::from(map.unit)
        });
        let scene = engine.map_or(&[][..], |engine| &engine.scene);
        let objects = place_objects(scene, map.g, ObjectOrder::Scene);
        for object in &objects {
            map.sound(object, window);
        }
        for (direction, at) in placed
            .iter()
            .zip(map.places(&placed, &objects, &names, window))
        {
            map.name(&direction.direction.name, at, &names, window, cx);
        }
    })
}

struct Map<'a> {
    origin: Point<Pixels>,
    unit: f32,
    p: &'a Palette,
    g: MapGeometry,
}

/// A sound's mark in drawing units, from the quietest to the loudest.
const MARK: (f32, f32) = (3.5, 10.5);
const FAINTEST: f32 = 0.45;

impl<'a> Map<'a> {
    fn new(bounds: Bounds<Pixels>, side: f32, p: &'a Palette) -> Self {
        let g = geometry(side);
        Self {
            origin: bounds.origin,
            unit: side / g.size as f32,
            p,
            g,
        }
    }

    fn at(&self, x: f64, y: f64) -> Point<Pixels> {
        self.origin + point(px(x as f32 * self.unit), px(y as f32 * self.unit))
    }

    fn ground(&self, window: &mut Window) {
        let (p, g) = (self.p, self.g);
        let half = g.size / 2.;
        let centre = self.at(half, half);
        let radius = g.radius as f32 * self.unit;
        let disc = circle(centre, radius);
        fill(&disc, p.bg, window);
        let far = |x: f64, y: f64| self.at(half + x * g.radius, half + y * g.radius);
        stroke(
            &[far(0., -1.), far(0., 1.)],
            false,
            1.,
            None,
            p.line,
            window,
        );
        stroke(
            &[far(-1., 0.), far(1., 0.)],
            false,
            1.,
            None,
            p.line,
            window,
        );
        // Forty-five degrees above or below the ears.
        let middle = circle(centre, radius * std::f32::consts::FRAC_1_SQRT_2);
        stroke(&middle, true, 1., Some(&[3., 4.]), p.line_strong, window);
        stroke(&disc, true, 1., None, p.line_strong, window);
    }

    /// The listener looks to the front, which is up.
    fn listener(&self, window: &mut Window) {
        let (p, half) = (self.p, self.g.size / 2.);
        let at = |x: f64, y: f64| self.at(half + x, half + y);
        let nose = [at(-5.5, -5.), at(0., -16.), at(5.5, -5.)];
        let head = circle(at(0., 0.), 8. * self.unit);
        for outline in [&nose[..], &head[..]] {
            fill(outline, p.surface, window);
            stroke(outline, true, 1.5, None, p.text_2, window);
        }
    }

    fn mark(&self, object: &PlacedObject) -> f32 {
        (MARK.0 + object.strength as f32 * (MARK.1 - MARK.0)) * self.unit
    }

    /// The louder, the larger and the stronger.
    fn sound(&self, object: &PlacedObject, window: &mut Window) {
        let lane = u16::from(object.object.lane);
        let strength = FAINTEST + object.strength as f32 * (1. - FAINTEST);
        let ink = self.p.lane(lane).opacity(strength);
        let outline = lane_outline(lane, self.at(object.cx, object.cy), self.mark(object));
        match object.height {
            Height::Flat => fill(&outline, ink, window),
            Height::Up => {
                fill(&outline, self.p.surface.opacity(0.7), window);
                stroke(&outline, true, 2., None, ink, window);
            }
            Height::Down => {
                fill(&outline, self.p.surface.opacity(0.7), window);
                stroke(&outline, true, 2., Some(&[3., 2.]), ink, window);
            }
        }
    }

    /// The half width and height a name keeps free, and its centre.
    fn plate(
        &self,
        name: &str,
        at: Point<Pixels>,
        names: &Names,
        window: &Window,
    ) -> Bounds<Pixels> {
        let width = names.shape(name, self.p.text_2, window).width();
        let half = point(width * 0.5 + px(2.), TINY * 0.5 + px(1.));
        Bounds::from_corners(at - half, at + half)
    }

    /// Where the names stand: each at its place, but one a sound is on steps
    /// to another side of its point while there is room.
    fn places(
        &self,
        placed: &[PlacedDirection],
        objects: &[PlacedObject],
        names: &Names,
        window: &Window,
    ) -> Vec<Point<Pixels>> {
        let around = |x: f64, y: f64, radius: f32| {
            let (at, reach) = (self.at(x, y), point(px(radius), px(radius)));
            Bounds::from_corners(at - reach, at + reach)
        };
        // As large as a mark can be: a name that made way for the size of
        // one now would jump with the music.
        let sounds: Vec<_> = objects
            .iter()
            .map(|object| around(object.cx, object.cy, MARK.1 * self.unit))
            .collect();
        let mut plates: Vec<_> = placed
            .iter()
            .map(|it| self.plate(&it.direction.name, self.at(it.x, it.y), names, window))
            .collect();
        for (own, it) in placed.iter().enumerate() {
            // A mark may touch a name; it may not lie on it.
            let covered = |plate: &Bounds<Pixels>| {
                sounds.iter().any(|on| {
                    let over = on.intersect(plate).size;
                    over.width > plate.size.width * 0.25 && over.height > plate.size.height * 0.25
                })
            };
            if !covered(&plates[own]) {
                continue;
            }
            // Round its point, the nearest side to its own first.
            let point_at = self.at(it.cx, it.cy);
            let half = plates[own].size.map(|side| side * 0.5);
            let side = (it.y - it.cy).atan2(it.x - it.cx) as f32;
            let free = [1., -1., 2., -2., 3., -3., 4., -4., 5., -5., 6.]
                .into_iter()
                .map(|turn: f32| {
                    let (sin, cos) = (side + turn * std::f32::consts::FRAC_PI_6).sin_cos();
                    let edge = |half: Pixels, along: f32| f32::from(half) / along.abs().max(1e-3);
                    let reach = edge(half.width, cos).min(edge(half.height, sin)) + 7.;
                    let at = point_at + point(px(cos * reach), px(sin * reach));
                    Bounds::from_corners(
                        at - point(half.width, half.height),
                        at + point(half.width, half.height),
                    )
                })
                .find(|plate| {
                    !covered(plate)
                        && plates
                            .iter()
                            .enumerate()
                            .all(|(other, taken)| other == own || !taken.intersects(plate))
                        && placed
                            .iter()
                            .all(|point| !around(point.cx, point.cy, 5.).intersects(plate))
                });
            if let Some(plate) = free {
                plates[own] = plate;
            }
        }
        plates.iter().map(Bounds::center).collect()
    }

    /// A direction's name. The paper shows around its letters, so what is
    /// under them does not run into them.
    fn name(
        &self,
        words: &str,
        centre: Point<Pixels>,
        names: &Names,
        window: &mut Window,
        cx: &mut App,
    ) {
        let height = px(16.);
        let paper = names.shape(words, self.p.bg, window);
        let origin = centre - point(paper.width() * 0.5, height * 0.5);
        for (x, y) in [
            (-1.5, 0.),
            (1.5, 0.),
            (0., -1.5),
            (0., 1.5),
            (-1., -1.),
            (1., -1.),
            (-1., 1.),
            (1., 1.),
        ] {
            let at = origin + point(px(x), px(y));
            // A glyph the atlas has no room for is left out.
            let _ = paper.paint(at, height, TextAlign::Left, None, window, cx);
        }
        let ink = names.shape(words, self.p.text_2, window);
        let _ = ink.paint(origin, height, TextAlign::Left, None, window, cx);
    }
}

struct Names(Font);

impl Names {
    fn new() -> Self {
        let mut font = font(fonts::PRETENDARD);
        font.weight = FontWeight::MEDIUM;
        Self(font)
    }

    fn shape(&self, name: &str, ink: Hsla, window: &Window) -> ShapedLine {
        let run = TextRun {
            len: name.len(),
            font: self.0.clone(),
            color: ink,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window
            .text_system()
            .shape_line(SharedString::from(name.to_owned()), TINY, &[run], None)
    }
}
