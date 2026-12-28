//! LED segment readouts (법칙 5): numbers that change. The segments are
//! drawn, not set in a typeface; every segment of every cell is there, and a
//! dark one stays as a faint mark behind the smoked window.

use std::fmt::Write as _;

use gpui_kit::prelude::*;
use gpui_kit::{Div, SharedString, div, linear_color_stop, linear_gradient};
use screen_kit::{art, px};

use super::print::{Type, say};
use crate::materials::{blur, drawing, drop_shadow, inset_shadow, spread};
use crate::scope::Scope;
use crate::theme::{BLACK, DIGIT, WHITE, hex};

/// A cell's place in the drawing, and how far its raster reaches past it for
/// the slant and the glow. The cells stand far enough apart for the point to
/// be a dot of its own at the smallest size: 12.4 must not read as 124.
const CELL: (f32, f32) = (14.6, 18.);
const REACH: f32 = 3.;

/// One lit or dark cell of a readout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Cell {
    glyph: char,
    point: bool,
}

/// `value` on `cells` cells, right-aligned: a digit or a sign each, a point
/// riding on the cell before it. A plus, a comma or a unit has no segment.
pub(crate) fn cells(value: &str, cells: usize) -> Vec<Cell> {
    let mut list: Vec<Cell> = Vec::with_capacity(cells);
    for char in value.chars() {
        match char {
            '.' => match list.last_mut() {
                Some(last) => last.point = true,
                None => list.push(Cell {
                    glyph: ' ',
                    point: true,
                }),
            },
            '0'..='9' | ' ' => list.push(Cell {
                glyph: char,
                point: false,
            }),
            '-' | '−' => list.push(Cell {
                glyph: '-',
                point: false,
            }),
            _ => {}
        }
    }
    let blank = |glyph| Cell {
        glyph,
        point: false,
    };
    // Wider than the readout: every cell shows a dash, as a real one does.
    if list.len() > cells {
        return vec![blank('-'); cells];
    }
    let mut padded = vec![blank(' '); cells - list.len()];
    padded.append(&mut list);
    padded
}

/// The lit segments, from `a` at the top clockwise to `f`, and `g` across.
const fn segments(glyph: char) -> &'static str {
    match glyph {
        '0' => "abcdef",
        '1' => "bc",
        '2' => "abdeg",
        '3' => "abcdg",
        '4' => "bcfg",
        '5' => "acdfg",
        '6' => "acdefg",
        '7' => "abc",
        '8' => "abcdefg",
        '9' => "abcdfg",
        '-' => "g",
        _ => "",
    }
}

fn cell_svg(cell: Cell) -> String {
    let (left, right, top, middle, bottom) = (1.7, 9.5, 1.3, 9., 16.7);
    let (gap, half) = (0.32, 1.02);
    let across = |y: f32| {
        let (a, b) = (left + gap, right - gap);
        format!(
            "{a},{y} {},{} {},{} {b},{y} {},{} {},{}",
            a + half,
            y - half,
            b - half,
            y - half,
            b - half,
            y + half,
            a + half,
            y + half
        )
    };
    let down = |x: f32, from: f32, to: f32| {
        let (a, b) = (from + gap, to - gap);
        format!(
            "{x},{a} {},{} {},{} {x},{b} {},{} {},{}",
            x + half,
            a + half,
            x + half,
            b - half,
            x - half,
            b - half,
            x - half,
            a + half
        )
    };
    let shapes = [
        ('a', across(top)),
        ('b', down(right, top, middle)),
        ('c', down(right, middle, bottom)),
        ('d', across(bottom)),
        ('e', down(left, middle, bottom)),
        ('f', down(left, top, middle)),
        ('g', across(middle)),
    ];
    let lit = segments(cell.glyph);
    let (mut dark, mut on) = (String::new(), String::new());
    for (name, points) in &shapes {
        let to = if lit.contains(*name) {
            &mut on
        } else {
            &mut dark
        };
        let _ = write!(to, r##"<polygon points="{points}"/>"##);
    }
    let point = r##"<circle cx="13" cy="16.5" r="1.4"/>"##;
    if cell.point { &mut on } else { &mut dark }.push_str(point);
    let (width, height) = CELL;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}"><defs>{}{}</defs><g transform="translate(1.9 0) skewX(-7)"><g fill="#fff" fill-opacity=".055">{dark}</g><g fill="{glow}" fill-opacity=".55" filter="url(#wide)">{on}</g><g fill="{glow}" fill-opacity=".7" filter="url(#near)">{on}</g><g fill="{DIGIT}">{on}</g></g></svg>"##,
        -REACH,
        -REACH,
        width + 2. * REACH,
        height + 2. * REACH,
        blur("wide", 1.5),
        blur("near", 0.5),
        glow = hex(0xff_e2b4),
    )
}

/// A readout of `count` digits, `height` tall, in its smoked window.
pub(crate) fn segment(scope: &Scope, count: usize, height: f32, value: &str) -> Div {
    let unit = height / CELL.1;
    let (width, reach) = (CELL.0 * unit, REACH * unit);
    let digits = cells(value, count).into_iter().map(|cell| {
        let svg = drawing("cell", cell, || cell_svg(cell));
        div()
            .relative()
            .flex_none()
            .w(scope.px(width))
            .h(scope.px(height))
            .child(
                div()
                    .absolute()
                    .left(-scope.px(reach))
                    .top(-scope.px(reach))
                    .child(art(
                        svg,
                        scope.px(width + 2. * reach),
                        scope.px(height + 2. * reach),
                    )),
            )
    });
    let pad = (height * 0.24).clamp(4., 7.);
    let radius = scope.px(if height > 24. { 5. } else { 4. });
    div()
        .relative()
        .flex_none()
        .flex()
        .py(scope.px(pad))
        .pl(scope.px(pad))
        .pr(scope.px(pad + 2.))
        .rounded(radius)
        .bg(linear_gradient(
            180.,
            linear_color_stop(hex(0x07_0809), 0.),
            linear_color_stop(hex(0x15_1618), 1.),
        ))
        .shadow(vec![
            spread(drop_shadow(0., 1., 0., scope.palette.edge), 1.),
            spread(drop_shadow(0., 0., 0., BLACK.alpha(0.6)), 1.),
            inset_shadow(0., 2., 5., BLACK.alpha(0.9)),
        ])
        .children(digits)
        // The room in the acrylic: a faint sheen on its upper half.
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(radius)
                .bg(linear_gradient(
                    168.,
                    linear_color_stop(WHITE.alpha(0.075), 0.),
                    linear_color_stop(WHITE.alpha(0.), 0.46),
                )),
        )
}

const UNIT: Type = Type::new(11., 600).quiet();

/// A readout with its unit printed beside it. `said` is the value in words
/// for a screen reader, which does not see segments.
pub(crate) fn readout(
    scope: &Scope,
    (count, height): (usize, f32),
    value: &str,
    unit: &'static str,
    said: impl Into<SharedString>,
) -> Div {
    let said = said.into();
    div()
        .flex()
        .items_end()
        .gap(scope.px(6.))
        .child(segment(scope, count, height, value))
        .children((!unit.is_empty()).then(|| say(scope, UNIT, unit).pb(px(1.))))
        .children((!said.is_empty()).then(|| scope.spoken(said)))
}

#[cfg(test)]
mod tests {
    use super::cells;

    fn read(value: &str, count: usize) -> String {
        cells(value, count)
            .into_iter()
            .map(|cell| format!("{}{}", cell.glyph, if cell.point { "." } else { "" }))
            .collect::<Vec<_>>()
            .join("|")
    }

    #[test]
    fn a_cell_shows_a_digit_or_a_sign_and_carries_the_point_after_it() {
        assert_eq!(read("−6.0", 4), " |-|6.|0");
        assert_eq!(read("1,204", 4), "1|2|0|4");
        assert_eq!(read("+2.0", 4), " | |2.|0");
        assert_eq!(read("", 2), " | ");
    }

    #[test]
    fn a_number_too_wide_shows_dashes() {
        assert_eq!(read("123456", 4), "-|-|-|-");
    }
}
