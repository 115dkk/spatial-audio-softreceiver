//! The playground's drawings. None of them is announced.

use std::fmt::Write as _;

use gpui_kit::prelude::*;
use gpui_kit::{Div, Hsla, Pixels, div, linear_color_stop, linear_gradient, px, relative};
use screen_kit::{Art, art};

use crate::theme::{Brand, css};

/// All three colours of the brand over the parent, which must be `relative`.
pub(crate) fn wash(b: &Brand, radius: Pixels) -> Div {
    poured(b, radius, radius)
}

/// The same, with square upper corners: the foot of a card.
pub(crate) fn wash_foot(b: &Brand, radius: Pixels) -> Div {
    poured(b, px(0.), radius)
}

/// A gradient of GPUI has two stops, so the second half lies over the first.
fn poured(b: &Brand, top: Pixels, foot: Pixels) -> Div {
    let half = |from: Hsla, to: Hsla, end: f32| {
        linear_gradient(90., linear_color_stop(from, 0.), linear_color_stop(to, end))
    };
    div()
        .absolute()
        .inset_0()
        .rounded_t(top)
        .rounded_b(foot)
        .bg(half(b.stops[0], b.stops[1], 0.5))
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(relative(0.5))
                .rounded_tr(top)
                .rounded_br(foot)
                .bg(half(b.stops[1], b.stops[2], 1.)),
        )
}

fn line(path: &str, color: Hsla, width: f32, size: Pixels) -> Art {
    let color = css(color);
    art(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="{path}" fill="none" stroke="{color}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
        ),
        size,
        size,
    )
}

/// Up and down: there would be others to choose from.
pub(crate) fn chooser(color: Hsla) -> Art {
    line(
        "M5 6.25L8 3.25L11 6.25M5 9.75L8 12.75L11 9.75",
        color,
        1.5,
        px(16.),
    )
}

pub(crate) fn cross(color: Hsla) -> Art {
    line(
        "M4.25 4.25l7.5 7.5M11.75 4.25l-7.5 7.5",
        color,
        1.75,
        px(16.),
    )
}

const STAR: &str =
    "M12 2.9l2.75 5.75 6.3.85-4.6 4.4 1.15 6.25L12 17.1l-5.6 3.05 1.15-6.25-4.6-4.4 6.3-.85z";

/// A star to give: an outline, gold once it is lit.
pub(crate) fn star(b: &Brand, lit: bool, size: Pixels) -> Art {
    let ([top, foot], edge, width) = if lit {
        (b.gold.map(css), "url(#g)".to_owned(), 2.)
    } else {
        ([css(b.star_off), css(b.star_off)], css(b.p.control), 1.25)
    };
    art(
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><linearGradient id="g" x1="0" y1="0" x2="0" y2="1"><stop stop-color="{top}"/><stop offset="1" stop-color="{foot}"/></linearGradient><path d="{STAR}" fill="url(#g)" stroke="{edge}" stroke-width="{width}" stroke-linejoin="round"/></svg>"##
        ),
        size,
        size,
    )
}

/// The road sign of a warning. The two typefaces the warning may stand in do
/// not both have the character, so it is drawn.
pub(crate) fn warning_sign(size: Pixels) -> Art {
    art(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><path d="M16 5L28.5 26.5H3.5z" fill="#ffd21f" stroke="#17181a" stroke-width="3" stroke-linejoin="round"/><path d="M16 12.5v6.25" stroke="#17181a" stroke-width="3" stroke-linecap="round"/><circle cx="16" cy="22.75" r="1.75" fill="#17181a"/></svg>"##,
        size,
        size,
    )
}

/// Black and yellow, across the top of a card with these corners.
pub(crate) fn hazard(width: f32, height: f32, radius: f32) -> Art {
    let clip = top_corners(width, height, radius);
    let mut bands = String::new();
    let step = 28.;
    let mut x = -height;
    while x < width + height {
        // Leaning right, as on a barrier.
        let _ = write!(
            bands,
            "M{x} {height}h{half}l{height} -{height}h-{half}z",
            half = step / 2.
        );
        x += step;
    }
    art(
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}"><clipPath id="c"><path d="{clip}"/></clipPath><g clip-path="url(#c)"><rect width="{width}" height="{height}" fill="#ffd21f"/><path d="{bands}" fill="#17181a"/></g></svg>"##
        ),
        px(width),
        px(height),
    )
}

/// A box whose upper corners are rounded, or as much of the corners as a box
/// lower than they are has.
fn top_corners(width: f32, height: f32, radius: f32) -> String {
    let foot = height.max(radius);
    let clear = width - radius;
    format!(
        "M0 {foot}V{radius}A{radius} {radius} 0 0 1 {radius} 0H{clear}A{radius} {radius} 0 0 1 {width} {radius}V{foot}Z"
    )
}

/// What flies about in a dialog's head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flying {
    Sparkles,
    Stars,
    Confetti,
}

/// Where things fly: x and y as parts of the area, a size, a turn.
const SPOTS: [(f32, f32, f32, f32); 16] = [
    (0.06, 0.24, 0.55, 20.),
    (0.13, 0.78, 0.35, 70.),
    (0.24, 0.18, 0.40, 130.),
    (0.31, 0.62, 0.70, 35.),
    (0.38, 0.30, 0.30, 100.),
    (0.45, 0.80, 0.45, 160.),
    (0.50, 0.16, 0.60, 55.),
    (0.56, 0.52, 0.35, 15.),
    (0.62, 0.26, 0.85, 80.),
    (0.67, 0.74, 0.40, 145.),
    (0.73, 0.44, 0.55, 30.),
    (0.78, 0.14, 0.35, 110.),
    (0.82, 0.70, 0.95, 65.),
    (0.88, 0.36, 0.40, 5.),
    (0.93, 0.80, 0.50, 125.),
    (0.96, 0.54, 0.30, 40.),
];

/// A star with four points, as on every button that says AI.
const SPARKLE: &str = "M0-10C1-3 3-1 10 0C3 1 1 3 0 10C-1 3-3 1-10 0C-3-1-1-3 0-10Z";
const PAPER: [&str; 5] = ["#ffffff", "#ffe066", "#7dd3fc", "#fbcfe8", "#bbf7d0"];

fn flying(what: Flying, width: f32, height: f32) -> String {
    let mut drawn = String::new();
    for (at, (x, y, size, turn)) in SPOTS.into_iter().enumerate() {
        let (x, y) = (x * width, y * height);
        // Nothing behind the cross in the corner.
        if (x - (width - 28.)).hypot(y - 28.) < 30. {
            continue;
        }
        let _ = match what {
            Flying::Sparkles if at % 2 == 0 => write!(
                drawn,
                r##"<path transform="translate({x} {y})scale({size})" d="{SPARKLE}" fill="#fff" fill-opacity="{size}"/>"##
            ),
            Flying::Stars if at % 2 == 0 => write!(
                drawn,
                r##"<path transform="translate({x} {y})rotate({turn})scale({size})translate(-12 -12)" d="{STAR}" fill="#ffe066" stroke="#ffe066" stroke-width="2" stroke-linejoin="round"/>"##
            ),
            Flying::Confetti => write!(
                drawn,
                r#"<rect transform="translate({x} {y})rotate({turn})" x="-4" y="-2" width="8" height="4" rx="1" fill="{}"/>"#,
                PAPER[at % PAPER.len()]
            ),
            Flying::Sparkles | Flying::Stars => Ok(()),
        };
    }
    drawn
}

/// The head of a dialog: the brand under soft lights, its upper corners
/// rounded like the dialog's.
pub(crate) fn aurora(b: &Brand, what: Flying, width: f32, height: f32, radius: f32) -> Art {
    let clip = top_corners(width, height, radius);
    let [violet, berry, ember] = b.stops.map(css);
    let flying = flying(what, width, height);
    let (cx, half) = (width * 0.5, height * 0.5);
    art(
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}"><defs><clipPath id="c"><path d="{clip}"/></clipPath><linearGradient id="g" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="{width}" y2="{height}"><stop stop-color="{violet}"/><stop offset=".55" stop-color="{berry}"/><stop offset="1" stop-color="{ember}"/></linearGradient><filter id="b" filterUnits="userSpaceOnUse" x="-100" y="-100" width="{wide}" height="{tall}"><feGaussianBlur stdDeviation="26"/></filter></defs><g clip-path="url(#c)"><rect width="{width}" height="{height}" fill="url(#g)"/><g filter="url(#b)"><ellipse cx="{x1}" cy="0" rx="90" ry="44" fill="#a78bfa" fill-opacity=".85"/><ellipse cx="{cx}" cy="{height}" rx="110" ry="{half}" fill="#ec4899" fill-opacity=".7"/><ellipse cx="{x3}" cy="6" rx="80" ry="46" fill="#fb923c" fill-opacity=".8"/></g>{flying}</g></svg>"##,
            wide = width + 200.,
            tall = height + 200.,
            x1 = width * 0.2,
            x3 = width * 0.88,
        ),
        px(width),
        px(height),
    )
}

/// A handful of paper over the corner of a toast.
pub(crate) fn confetti(width: f32, height: f32) -> Art {
    let colors = ["#7c3aed", "#ec4899", "#f59e0b", "#0ea5e9", "#22c55e"];
    let mut drawn = String::new();
    for (at, (x, y, size, turn)) in SPOTS.into_iter().enumerate() {
        // Thicker towards the corner.
        let (x, y) = (1. - (1. - x) * (1. - x * 0.35), y * (0.35 + x * 0.65));
        let _ = write!(
            drawn,
            r#"<rect transform="translate({} {})rotate({turn})" x="-3" y="-1.5" width="6" height="3" rx=".75" fill="{}" fill-opacity="{}"/>"#,
            x * width,
            y * height,
            colors[at % colors.len()],
            (0.35 + size * 0.6).min(0.9) * (0.25 + x * 0.75),
        );
    }
    art(
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}">{drawn}</svg>"#
        ),
        px(width),
        px(height),
    )
}

/// The size of [`glow`].
pub(crate) const GLOW: (f32, f32) = (760., 300.);

/// Light behind the top of the page, gone before its own edges.
pub(crate) fn glow(strength: f32) -> Art {
    let (width, height) = GLOW;
    // Lighter than the brand's own colours, which turn to mud on paper. It
    // falls off as a blur does: straight slopes meet in a visible point.
    let light = |id: &str, color: &str, strength: f32| {
        let mut stops = String::new();
        for step in 0..=8 {
            let at = step as f32 / 8.;
            let left = (1. - at * at).powi(2) * strength;
            let _ = write!(
                stops,
                r#"<stop offset="{at}" stop-color="{color}" stop-opacity="{left}"/>"#
            );
        }
        format!(r#"<radialGradient id="{id}">{stops}</radialGradient>"#)
    };
    art(
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}"><defs>{}{}{}</defs><ellipse cx="230" cy="0" rx="230" ry="220" fill="url(#v)"/><ellipse cx="400" cy="0" rx="240" ry="290" fill="url(#p)"/><ellipse cx="575" cy="0" rx="180" ry="240" fill="url(#e)"/></svg>"##,
            light("v", "#8b5cf6", strength),
            light("p", "#ec4899", strength),
            light("e", "#fb923c", strength * 0.6),
        ),
        px(width),
        px(height),
    )
}
