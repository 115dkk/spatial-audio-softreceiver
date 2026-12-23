//! The sound map: the listening place seen from above, the output's
//! directions around it and, while running, where the last mixed block's
//! sounds are. The drawing under it is made once per layout; thirty times a
//! second only the sounds and the names over them are painted again.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, BorderStyle, Bounds, Div, Font, FontWeight, Hsla, IntoElement, Pixels, Rgba, Role,
    ShapedLine, TextAlign, TextRun, Window, div, font, point, px, quad, size,
};
use screen_kit::{art, fonts, moving, print};
use screen_model::entrance::{CAPTURE_LANES, app_mode, lane_name};
use screen_model::map::{
    Height, MAP_GEOMETRY, MapGeometry, ObjectOrder, height_of, object_status,
    place_directions_with, place_objects,
};
use screen_model::status::{SHOWN_ENDPOINTS, endpoint_name};
use ssr_types::status::SceneObject;
use ssr_types::{DirectionId, DirectionView};

use crate::theme::Theme;
use crate::ui::{Ui, column, row};

/// The names' size on the screen, whatever the drawing's.
const NAME: f32 = 14.;
const LINE: f32 = 16.;
/// A sound's radius in drawing units, from the floor to full scale.
const SOUND: (f64, f64) = (3., 11.);

/// One direction, placed for the drawing's size.
#[derive(Clone, Debug)]
struct Mark {
    id: DirectionId,
    name: String,
    /// The point and the name's centre, in pixels from the drawing's corner.
    point: (f32, f32),
    label: (f32, f32),
    /// The name stands on the disc, not on the card.
    inside: bool,
}

#[derive(Debug)]
struct Laid {
    directions: Vec<DirectionView>,
    side: f32,
    light: Hsla,
    marks: Rc<[Mark]>,
    svg: String,
    /// Something is, or has been, below the ears: its line in the legend
    /// stays, so it does not blink with the sounds.
    below: bool,
}

/// The layout drawn last, which the skin's view keeps.
#[derive(Clone, Debug, Default)]
pub struct Drawn(Rc<RefCell<Option<Laid>>>);

impl Ui {
    /// The map's card; `side` is the drawing's. `lit` is a direction to point
    /// out.
    pub fn map(&self, drawn: &Drawn, side: f32, lit: Option<DirectionId>, window: &Window) -> Div {
        let p = &self.t.profile;
        let engine = self.engine.as_ref().filter(|_| self.is_running());
        // Running, the engine's layout; otherwise the profile's.
        let directions = engine.map_or(&self.snapshot.profile.directions, |it| &it.directions);
        let scene = engine.map_or(&[][..], |it| &it.scene);
        let c = self.c;

        let mut laid = drawn.0.borrow_mut();
        if laid.as_ref().is_none_or(|it| {
            it.side != side || it.light != c.surface || it.directions != *directions
        }) {
            *laid = Some(lay(directions, side, &c, window));
        }
        let laid = laid.as_mut().expect("laid out above");
        laid.below |= scene.iter().any(|it| height_of(it.z) == Height::Down);

        let pointed = laid
            .marks
            .iter()
            .find(|mark| lit == Some(mark.id))
            .map(|mark| mark.point);
        let drawing = div()
            .id("map")
            .test_support()
            .role(Role::Image)
            .aria_label(p.map_label)
            .relative()
            .flex_none()
            .size(px(side))
            .child(art(laid.svg.clone(), px(side), px(side)))
            .child({
                let marks = laid.marks.clone();
                moving(self, move |engine, bounds, window, cx| {
                    let scene = engine.map_or(&[][..], |it| &it.scene);
                    sounds(scene, side, pointed, c, bounds, window);
                    // Over the sounds, so none takes anything from a name.
                    names(&marks, lit, c, bounds, window, cx);
                })
            });

        self.card()
            .gap(px(12.))
            .child(
                column(4.)
                    .child(self.section(p.map_title))
                    .child(self.hint(p.map_body)),
            )
            .child(row(0.).justify_center().child(drawing))
            .child(
                self.value()
                    .text_center()
                    .font_weight(FontWeight::MEDIUM)
                    .child(print(object_status(self.t, self.is_running(), scene.len()))),
            )
            .child(self.legend(laid.below))
    }

    /// The colours by input on the left, the shapes by height on the right.
    fn legend(&self, below: bool) -> impl IntoElement {
        let (t, c) = (self.t, self.c);
        let p = &t.profile;
        let line = |swatch: Div, name: String| {
            self.muted()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(swatch.flex_none().size(px(10.)).rounded_full())
                .child(div().min_w_0().child(print(name)))
        };
        let lanes: Vec<(u16, String)> = if app_mode(&self.snapshot) {
            CAPTURE_LANES.map(|lane| (lane, lane_name(t, lane))).into()
        } else {
            (0..SHOWN_ENDPOINTS as u16)
                .map(|lane| (lane, endpoint_name(t, lane)))
                .collect()
        };
        let ring = || div().border_2().border_color(c.muted);
        div()
            .id("map-legend")
            .role(Role::Group)
            .aria_label(p.legend_label)
            .flex()
            .justify_between()
            .gap(px(16.))
            .pt(px(12.))
            .border_t_1()
            .border_color(c.line)
            .child(
                column(2.).flex_1().children(
                    lanes
                        .into_iter()
                        .map(|(lane, name)| line(div().bg(c.lane(lane)), name)),
                ),
            )
            .child(
                column(2.)
                    .flex_none()
                    .child(line(div().bg(c.muted), p.legend_flat.to_owned()))
                    .child(line(ring(), p.legend_up.to_owned()))
                    .when(below, |it| {
                        it.child(line(ring().border_dashed(), p.legend_down.to_owned()))
                    }),
            )
    }
}

fn lay(directions: &[DirectionView], side: f32, c: &Theme, window: &Window) -> Laid {
    let scale = side / MAP_GEOMETRY.size as f32;
    let geometry = MapGeometry {
        em: f64::from(NAME / scale),
        ..MAP_GEOMETRY
    };
    let mut face = font(fonts::PLEX);
    // As wide as the name gets when it is pointed out.
    face.weight = FontWeight::SEMIBOLD;
    let wide = |name: &str| f64::from(shape(name, face.clone(), c.ink, window).width() / px(scale));
    let placed = place_directions_with(directions, geometry, wide);

    let center = geometry.size / 2.;
    let radius = geometry.radius;
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}"><g fill="none" stroke-width="1"><circle cx="{center}" cy="{center}" r="{radius}" fill="{sunk}" stroke="{strong}"/><circle cx="{center}" cy="{center}" r="{high:.1}" stroke="{strong}" stroke-dasharray="3 4"/><path d="M{center} {near}V{far}M{near} {center}H{far}" stroke="{line}"/></g><path d="M{l} {n}L{center} {tip}L{r} {n}Z" fill="{muted}"/><circle cx="{center}" cy="{center}" r="9" fill="{surface}" stroke="{muted}" stroke-width="1.5"/>"##,
        size = geometry.size,
        high = radius * std::f64::consts::FRAC_1_SQRT_2,
        near = center - radius,
        far = center + radius,
        l = center - 6.,
        r = center + 6.,
        n = center - 5.,
        tip = center - 19.,
        sunk = hex(c.sunk),
        strong = hex(c.line_strong),
        line = hex(c.line),
        muted = hex(c.muted),
        surface = hex(c.surface),
    );
    // On the ear plane a dot, above it a ring, below it a broken ring: what a
    // plan draws dashed lies under it.
    for it in &placed {
        let (cx, cy) = (it.cx, it.cy);
        let _ = match it.height {
            Height::Flat => write!(
                svg,
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="3.5" fill="{}"/>"##,
                hex(c.muted)
            ),
            Height::Up => write!(
                svg,
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="3.5" fill="{}" stroke="{}" stroke-width="1.5"/>"##,
                hex(c.sunk),
                hex(c.muted)
            ),
            Height::Down => write!(
                svg,
                r##"<circle cx="{cx:.1}" cy="{cy:.1}" r="4.5" fill="{}" stroke="{}" stroke-width="1.8" stroke-dasharray="2.83 1.88"/>"##,
                hex(c.sunk),
                hex(c.muted)
            ),
        };
    }
    svg.push_str("</svg>");

    let on_screen = |x: f64, y: f64| (x as f32 * scale, y as f32 * scale);
    let marks = placed
        .iter()
        .map(|it| Mark {
            id: it.direction.id,
            name: it.direction.name.clone(),
            point: on_screen(it.cx, it.cy),
            label: on_screen(it.x, it.y),
            inside: (it.x - center).hypot(it.y - center) < radius,
        })
        .collect();
    Laid {
        directions: directions.to_vec(),
        side,
        light: c.surface,
        marks,
        svg,
        below: placed.iter().any(|it| it.height == Height::Down),
    }
}

fn hex(color: Hsla) -> String {
    let Rgba { r, g, b, .. } = Rgba::from(color);
    let byte = |part: f32| (part * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b))
}

/// The sounds of one block: the colour is the input, the size and strength the
/// level, the outline the height.
fn sounds(
    scene: &[SceneObject],
    side: f32,
    pointed: Option<(f32, f32)>,
    c: Theme,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let scale = side / MAP_GEOMETRY.size as f32;
    let mut circle = |at: (f32, f32), radius: f32, fill: Hsla, edge: Hsla, width: f32, style| {
        let center = bounds.origin + point(px(at.0), px(at.1));
        let round = Bounds::centered_at(center, size(px(radius * 2.), px(radius * 2.)));
        window.paint_quad(quad(round, px(radius), fill, px(width), edge, style));
    };
    if let Some(at) = pointed {
        let none = gpui_kit::transparent_black();
        circle(at, 9., none, c.mark, 2., BorderStyle::Solid);
    }
    for it in place_objects(scene, MAP_GEOMETRY, ObjectOrder::Scene) {
        let at = (it.cx as f32 * scale, it.cy as f32 * scale);
        let radius = (SOUND.0 + it.strength * (SOUND.1 - SOUND.0)) as f32 * scale;
        let lane = c.lane(u16::from(it.object.lane));
        let strength = 0.35 + 0.65 * it.strength as f32;
        let (fill, edge, width, style) = match it.height {
            Height::Flat => (lane, c.sunk, 1.5, BorderStyle::Solid),
            Height::Up => (tint(lane, c.sunk), lane, 2.5, BorderStyle::Solid),
            Height::Down => (tint(lane, c.sunk), lane, 2.5, BorderStyle::Dashed),
        };
        circle(
            at,
            radius,
            fill.opacity(strength),
            edge.opacity(strength),
            width,
            style,
        );
    }
}

/// The directions' names, in a thin halo of the ground they stand on, so a
/// sound or a ring under a name takes nothing from it.
fn names(
    marks: &[Mark],
    lit: Option<DirectionId>,
    c: Theme,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    for mark in marks {
        let on = lit == Some(mark.id);
        let line = |color: Hsla, window: &Window| {
            let mut face = font(fonts::PLEX);
            face.weight = if on {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            };
            shape(&mark.name, face, color, window)
        };
        let ink = line(if on { c.ink } else { c.muted }, window);
        let ground = line(if mark.inside { c.sunk } else { c.surface }, window);
        let corner = bounds.origin
            + point(
                px(mark.label.0) - ink.width() / 2.,
                px(mark.label.1 - LINE / 2.),
            );
        let around = [-1., 0., 1.]
            .into_iter()
            .flat_map(|x| [-1., 0., 1.].map(|y| (&ground, point(px(x), px(y)))));
        for (line, by) in around.chain([(&ink, point(px(0.), px(0.)))]) {
            // A glyph the atlas has no room for is left out.
            let _ = line.paint(corner + by, px(LINE), TextAlign::Left, None, window, cx);
        }
    }
}

fn shape(name: &str, face: Font, color: Hsla, window: &Window) -> ShapedLine {
    let run = TextRun {
        len: name.len(),
        font: face,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(name.to_owned().into(), px(NAME), &[run], None)
}

fn tint(color: Hsla, ground: Hsla) -> Hsla {
    ground.blend(color.opacity(0.2))
}
