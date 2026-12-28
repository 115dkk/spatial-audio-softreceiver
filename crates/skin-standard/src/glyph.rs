//! The few marks the skin draws itself: strokes in one weight, in the colour
//! of what they stand next to. The typeface has none of them.

use std::f32::consts::TAU;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt as _, Bounds, Canvas, ElementId, Hsla, PathBuilder, Pixels, Point,
    Window, canvas, div, fill, point, size,
};
use screen_kit::px;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Down,
    Up,
    Check,
    /// A circled i: there is a line of help here.
    Info,
    /// A circled exclamation mark: something is wrong.
    Alert,
}

const STROKE: f32 = 1.5;

/// `glyph` in a square of `side`.
pub fn glyph(glyph: Glyph, side: f32, color: Hsla) -> Canvas<()> {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            // Drawn on a 16-unit square.
            let unit = bounds.size.width / 16.;
            let at = |x: f32, y: f32| bounds.origin + point(unit * x, unit * y);
            match glyph {
                Glyph::Down => line(&[at(4., 6.25), at(8., 10.25), at(12., 6.25)], color, window),
                Glyph::Up => line(&[at(4., 9.75), at(8., 5.75), at(12., 9.75)], color, window),
                Glyph::Check => line(&[at(3.5, 8.5), at(6.5, 11.5), at(12.5, 4.5)], color, window),
                Glyph::Info => {
                    arc(bounds, 6.5, 0., 1., color, window);
                    dot(at(8., 5.1), unit * 2., color, window);
                    line(&[at(8., 7.6), at(8., 11.3)], color, window);
                }
                Glyph::Alert => {
                    arc(bounds, 6.5, 0., 1., color, window);
                    line(&[at(8., 4.7), at(8., 8.4)], color, window);
                    dot(at(8., 10.9), unit * 2., color, window);
                }
            }
        },
    )
    .flex_none()
    .size(px(side))
}

/// Work under way. It stands still when the system asks for less motion.
pub fn spinner(id: impl Into<ElementId>, side: f32, color: Hsla) -> impl IntoElement {
    let turned = move |turn: f32| {
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                arc(bounds, 6.5, 0., 1., color.opacity(0.25), window);
                arc(bounds, 6.5, turn, 0.28, color, window);
            },
        )
        .size_full()
    };
    div().flex_none().size(px(side)).with_animation(
        id,
        Animation::new(Duration::from_millis(900)).repeat(),
        move |this, turn| this.child(turned(turn)),
    )
}

fn line(points: &[Point<Pixels>], color: Hsla, window: &mut Window) {
    let mut path = PathBuilder::stroke(px(STROKE));
    path.move_to(points[0]);
    for &to in &points[1..] {
        path.line_to(to);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn dot(center: Point<Pixels>, side: Pixels, color: Hsla, window: &mut Window) {
    let bounds = Bounds::centered_at(center, size(side, side));
    window.paint_quad(fill(bounds, color).corner_radii(side / 2.));
}

/// Part of a circle: `from` and `part` in whole turns from the top, the
/// radius on the 16-unit square.
fn arc(
    bounds: Bounds<Pixels>,
    radius: f32,
    from: f32,
    part: f32,
    color: Hsla,
    window: &mut Window,
) {
    let center = bounds.center();
    let radius = bounds.size.width / 16. * radius;
    let at = |turn: f32| {
        let (sin, cos) = (turn * TAU).sin_cos();
        center + point(radius * sin, radius * -cos)
    };
    let mut path = PathBuilder::stroke(px(STROKE));
    path.move_to(at(from));
    // A single arc cannot close on itself, so a circle takes several.
    let steps = (part * 4.).ceil().max(1.);
    for step in 1..=steps as u32 {
        let to = from + part * step as f32 / steps;
        path.arc_to(point(radius, radius), px(0.), false, true, at(to));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
