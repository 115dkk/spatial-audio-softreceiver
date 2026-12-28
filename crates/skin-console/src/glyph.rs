//! The console's drawings: icons, the glyph that says a state without its
//! colour, the inputs' shapes and the spinner. None of them is announced; the
//! words beside them are.

use std::f32::consts::TAU;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Hsla, PathBuilder, Pixels, Point, Window, canvas, div, point};
use screen_kit::{Art, art, design, px};
use screen_model::{Tab, Tone};

use crate::theme::{Palette, css};

fn stroked(path: &str, color: Hsla, width: f32, size: Pixels) -> Art {
    let color = css(color);
    art(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="{path}" fill="none" stroke="{color}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
        ),
        size,
        size,
    )
}

/// Line icons on a 16 px box.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Icon {
    Page(Tab),
    Setup,
    Menu,
    Search,
    Copy,
    Done,
    Info,
    Down,
    Up,
}

impl Icon {
    const fn path(self) -> &'static str {
        match self {
            Self::Page(Tab::Status) => "M1.5 9h3l2-5 2.5 9 2-6 1 2h2.5",
            Self::Page(Tab::Profile) => {
                "M3 10.5V8a5 5 0 0 1 10 0v2.5M3 10h1.75v4H3zM11.25 10H13v4h-1.75z"
            }
            Self::Page(Tab::Upmix) => "M8 2v12M4.5 5v6M11.5 5v6M1.5 7v2M14.5 7v2",
            Self::Page(Tab::Settings) | Self::Setup => {
                "M2 4.5h6.5M12 4.5h2M2 11.5h2M7.5 11.5H14M10.25 2.75v3.5M5.75 9.75v3.5"
            }
            Self::Menu => "M2.5 4.5h11M2.5 8h11M2.5 11.5h11",
            Self::Search => "M7 2.5a4.5 4.5 0 1 1 0 9a4.5 4.5 0 0 1 0-9zM10.4 10.4L14 14",
            Self::Copy => {
                "M6 5.5V3.25c0-.4.35-.75.75-.75h6c.4 0 .75.35.75.75v6c0 .4-.35.75-.75.75H10.5M3.25 5.5h6.5c.4 0 .75.35.75.75v6.5c0 .4-.35.75-.75.75h-6.5a.75.75 0 0 1-.75-.75v-6.5c0-.4.35-.75.75-.75Z"
            }
            Self::Done => "M3.5 8.5l3 3 6-7",
            Self::Info => "M8 2a6 6 0 1 1 0 12a6 6 0 0 1 0-12zM8 7.25v3.5M8 5.1v.05",
            Self::Down => "M4 6.25L8 10l4-3.75",
            Self::Up => "M4 9.75L8 6l4 3.75",
        }
    }

    pub(crate) fn draw(self, color: Hsla, size: Pixels) -> Art {
        stroked(self.path(), color, 1.5, size)
    }
}

/// A tick, a bang, a cross or a dash; what is under way spins.
pub(crate) fn tone_glyph(tone: Tone, color: Hsla, size: Pixels) -> AnyElement {
    let path = match tone {
        Tone::On => "M3.5 8.2l3 3 6-6.4",
        Tone::Warning => "M8 3.5v5.25M8 12.2v.1",
        Tone::Error => "M4.5 4.5l7 7M11.5 4.5l-7 7",
        Tone::Off => "M4.5 8h7",
        Tone::Busy => return spinner(color, size),
    };
    stroked(path, color, 2., size).into_any_element()
}

/// Each input's shape in a unit box: a circle, a triangle, a square, a
/// diamond, so its colour is never alone (law 4). Areas are about equal.
const SHAPES: [&str; 4] = [
    "M1 0A1 1 0 1 1-1 0A1 1 0 1 1 1 0Z",
    "M0-1.15L1.1 0.8H-1.1Z",
    "M-0.88-0.88H0.88V0.88H-0.88Z",
    "M0-1.2L1.2 0L0 1.2L-1.2 0Z",
];

/// The mark of an input, in its colour.
pub(crate) fn lane_mark(palette: &Palette, lane: u16, size: Pixels) -> Art {
    let shape = SHAPES[usize::from(lane).min(SHAPES.len() - 1)];
    let color = css(palette.lane(lane));
    art(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1.35 -1.35 2.7 2.7"><path d="{shape}" fill="{color}"/></svg>"#
        ),
        size,
        size,
    )
}

/// The outline of an input's shape around `center`, for the map, whose marks
/// change size thirty times a second.
pub(crate) fn lane_outline(lane: u16, center: Point<Pixels>, size: f32) -> Vec<Point<Pixels>> {
    let at = |x: f32, y: f32| center + point(px(x * size), px(y * size));
    match lane {
        1 => vec![at(0., -1.15), at(1.1, 0.8), at(-1.1, 0.8)],
        2 => vec![
            at(-0.88, -0.88),
            at(0.88, -0.88),
            at(0.88, 0.88),
            at(-0.88, 0.88),
        ],
        3 => vec![at(0., -1.2), at(1.2, 0.), at(0., 1.2), at(-1.2, 0.)],
        _ => circle(center, size),
    }
}

/// A circle as a polygon fine enough for the sizes the map uses.
pub(crate) fn circle(center: Point<Pixels>, radius: f32) -> Vec<Point<Pixels>> {
    let sides = (radius * 2.).clamp(16., 96.) as usize;
    (0..sides)
        .map(|side| {
            let (sin, cos) = (TAU * side as f32 / sides as f32).sin_cos();
            center + point(px(cos * radius), px(sin * radius))
        })
        .collect()
}

pub(crate) fn fill(points: &[Point<Pixels>], color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    path.add_polygon(points, true);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub(crate) fn stroke(
    points: &[Point<Pixels>],
    closed: bool,
    width: f32,
    dash: Option<&[f32]>,
    color: Hsla,
    window: &mut Window,
) {
    let mut path = PathBuilder::stroke(px(width));
    if let Some(dash) = dash {
        let dash: Vec<Pixels> = dash.iter().copied().map(px).collect();
        path = path.dash_array(&dash);
    }
    path.add_polygon(points, closed);
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

const TURN: Duration = Duration::from_millis(800);

/// What waits: a ring with a gap that turns, or stands still where motion is
/// not wanted.
pub(crate) fn spinner(color: Hsla, size: Pixels) -> AnyElement {
    div()
        .flex_none()
        .size(size)
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, (), window, cx| {
                    let turned = if cx.reduce_motion() {
                        0.
                    } else {
                        window.request_animation_frame();
                        let now = cx.background_executor().now();
                        phase(now.duration_since(started(cx)), TURN)
                    };
                    let radius = design(size) / 2. - 1.;
                    let arc: Vec<_> = (0..=24)
                        .map(|step| {
                            let angle = TAU * (turned + step as f32 / 24. * 0.72);
                            let (sin, cos) = angle.sin_cos();
                            bounds.center() + point(px(cos * radius), px(sin * radius))
                        })
                        .collect();
                    stroke(&arc, false, 2., None, color, window);
                },
            )
            .size_full(),
        )
        .into_any_element()
}

struct Started(std::time::Instant);

impl gpui_kit::Global for Started {}

/// When the first movement began. Every movement is a function of the time
/// since, so a redraw goes on where the last one was.
pub(crate) fn started(cx: &mut gpui_kit::App) -> std::time::Instant {
    if !cx.has_global::<Started>() {
        let now = cx.background_executor().now();
        cx.set_global(Started(now));
    }
    cx.global::<Started>().0
}

/// How far through `period` the time `since` is, from 0 to 1.
pub(crate) fn phase(since: Duration, period: Duration) -> f32 {
    (since.as_secs_f64() / period.as_secs_f64()).fract() as f32
}
