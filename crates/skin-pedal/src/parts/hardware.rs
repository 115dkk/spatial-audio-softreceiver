//! The box's fixed hardware: jacks and their nuts, the footswitch, the
//! screws, the nameplate, and the arrow printed between the stages of the
//! signal's way.

use gpui_kit::prelude::*;
use gpui_kit::{Div, FontWeight, SharedString, div, linear_color_stop, linear_gradient};
use screen_kit::print;

use crate::materials::{
    blur, cast, centred, drawing, drop_shadow, fan, hexagon, inset_shadow, linear, radial, turned,
};
use crate::scope::{Room, Scope};
use crate::theme::{BLACK, Palette, Tint, WHITE, hex};

/// A shade of the palette's machined metal, from 0 (dark) to 1 (bright).
fn machined(palette: &Palette, light: f32) -> Tint {
    let [bright, middle, shade] = palette.nut;
    if light > 0.5 {
        bright.mix((light - 0.5) * 2., middle)
    } else {
        middle.mix(light * 2., shade)
    }
}

/// A hex nut of corner radius `r`: its flat top, and the chamfer that cuts
/// its corners into arcs.
fn nut(palette: &Palette, r: f32) -> (String, String) {
    let [bright, middle, shade] = palette.nut;
    let points = hexagon(r);
    let reach = r * 0.72;
    (
        linear(
            "side",
            (-reach, -reach),
            (reach, reach),
            &[
                (0., bright.mix(0.8, middle)),
                (0.5, middle.mix(0.7, shade)),
                (1., shade),
            ],
        ) + &linear(
            "top",
            (-reach, -reach),
            (reach, reach),
            &[(0., bright), (0.5, middle), (1., shade.mix(0.75, middle))],
        ) + &format!(r##"<clipPath id="hex"><polygon points="{points}"/></clipPath>"##),
        format!(
            r##"<polygon points="{points}" fill="url(#side)"/><g clip-path="url(#hex)"><circle r="{}" fill="url(#top)"/><circle r="{}" fill="none" stroke="#fff" stroke-opacity=".28" stroke-width="{}"/></g><polygon points="{points}" fill="none" stroke="#000" stroke-opacity=".4" stroke-width="{}"/>"##,
            r * 0.93,
            r * 0.92,
            r * 0.03,
            r * 0.035,
        ),
    )
}

/// A jack on the box's top edge, seen from above: nut, turned washer,
/// threaded barrel and the hole.
pub(crate) fn jack(scope: &Scope, width: f32) -> Div {
    let palette = scope.palette;
    let svg = drawing("jack", palette.dark, || {
        let (nut_defs, nut) = nut(palette, 18.6);
        let washer = fan(9., 14., 72, |angle| machined(palette, turned(angle)));
        let threads: String = [9.4, 10.6, 11.8]
            .into_iter()
            .map(|r| {
                format!(
                    r##"<circle r="{r}" fill="none" stroke="#000" stroke-opacity=".34" stroke-width=".7"/><circle r="{}" fill="none" stroke="#fff" stroke-opacity=".3" stroke-width=".45"/>"##,
                    r + 0.55
                )
            })
            .collect();
        centred(
            52.,
            52.,
            &format!(
                r##"<defs>{nut_defs}{}{}{}{}</defs><polygon transform="translate(1.8 2.8)" points="{}" fill="#000" fill-opacity="{}" filter="url(#cast)"/>{nut}<circle cx=".4" cy=".6" r="14.4" fill="#000" fill-opacity=".35" filter="url(#soft)"/><g filter="url(#blend)">{washer}</g>{threads}<circle r="8.5" fill="#0d0e0f"/><circle r="8.5" fill="none" stroke="url(#lip)" stroke-width="1"/><circle r="6.8" fill="#050506"/><circle cx="-.7" cy=".9" r="3.3" fill="#232527"/><circle cx="-1.1" cy=".4" r="2.4" fill="#111213"/>"##,
                blur("cast", 1.7),
                blur("soft", 0.7),
                blur("blend", 0.25),
                linear(
                    "lip",
                    (-6., -6.),
                    (6., 6.),
                    &[
                        (0., BLACK.alpha(0.8)),
                        (0.5, WHITE.alpha(0.05)),
                        (1., WHITE.alpha(0.5))
                    ],
                ),
                hexagon(18.6),
                palette.cast.a + 0.1,
            ),
        )
    });
    cast(scope, svg, (width, width), width * 0.15)
}

/// The footswitch: nut, washer and a domed chrome plunger that goes down
/// under the foot. It has no light of its own.
fn footswitch_svg(palette: &Palette, down: bool) -> String {
    let (nut_defs, nut) = nut(palette, 34.);
    let washer = fan(20., 26.5, 96, |angle| machined(palette, turned(angle)));
    let dome = if down { 19.2 } else { 20.4 };
    let fall = if down { 0.5 } else { 1. };
    centred(
        88.,
        88.,
        &format!(
            r##"<defs>{nut_defs}{}{}{}{}{}{}</defs><polygon transform="translate(3.2 5)" points="{}" fill="#000" fill-opacity="{}" filter="url(#cast)"/>{nut}<circle cx=".6" cy="1" r="27.2" fill="#000" fill-opacity=".35" filter="url(#soft)"/><g filter="url(#blend)">{washer}</g><circle r="26.5" fill="none" stroke="#000" stroke-opacity=".3" stroke-width=".7"/><circle r="22" fill="#000" fill-opacity=".45" filter="url(#soft)"/><circle cx="{}" cy="{}" r="{}" fill="#000" fill-opacity=".5" filter="url(#soft)"/><circle r="{dome}" fill="url(#dome)"/><circle r="{}" fill="none" stroke="url(#rim)" stroke-width="1.3"/><ellipse cx="-6.4" cy="-7.8" rx="7.4" ry="4.4" transform="rotate(-42 -6.4 -7.8)" fill="url(#spot)"/>"##,
            blur("cast", 3.2),
            blur("soft", 1.1),
            blur("blend", 0.4),
            // Chrome holds the room: sky above, a dark horizon low on the
            // dome, and the light plate again at its foot.
            radial(
                "dome",
                -5.,
                -6.,
                dome * 1.38,
                &[
                    (0., hex(0xff_ffff)),
                    (0.26, hex(0xe9_ebec)),
                    (0.52, hex(0xb4_b7ba)),
                    (0.72, hex(0x7c_7f82)),
                    (0.84, hex(0x8f_9295)),
                    (0.95, hex(0xd3_d5d7)),
                    (1., hex(0xb0_b3b5)),
                ],
            ),
            linear(
                "rim",
                (-14., -14.),
                (14., 14.),
                &[
                    (0., WHITE.alpha(0.9)),
                    (0.5, WHITE.alpha(0.1)),
                    (1., BLACK.alpha(0.5))
                ],
            ),
            radial(
                "spot",
                -6.4,
                -7.8,
                7.4,
                &[
                    (0., WHITE.alpha(0.95)),
                    (0.55, WHITE.alpha(0.6)),
                    (1., WHITE.alpha(0.))
                ],
            ),
            hexagon(34.),
            palette.cast.a + 0.05,
            1.4 * fall,
            2.2 * fall,
            dome + 0.6,
            dome - 0.6,
        ),
    )
}

/// The footswitch's drawing, up or down.
pub(crate) fn footswitch(scope: &Scope, width: f32, down: bool) -> Div {
    let palette = scope.palette;
    let svg = drawing("foot", (palette.dark, down), || {
        footswitch_svg(palette, down)
    });
    cast(scope, svg, (width, width), width / 9.)
}

/// A hex-socket screw that holds the plate.
pub(crate) fn screw(scope: &Scope) -> Div {
    let palette = scope.palette;
    let svg = drawing("screw", palette.dark, || {
        let [bright, middle, shade] = palette.nut;
        centred(
            20.,
            20.,
            &format!(
                r##"<defs>{}{}{}</defs><circle cx=".5" cy="1" r="6.2" fill="#000" fill-opacity="{}" filter="url(#cast)"/><circle r="6" fill="url(#head)" stroke="#000" stroke-opacity=".45" stroke-width=".5"/><circle r="4.7" fill="none" stroke="url(#ring)" stroke-width=".7"/><polygon points="{}" fill="#111214"/><polyline points="{}" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width=".6"/>"##,
                blur("cast", 0.9),
                linear(
                    "head",
                    (-4.3, -4.3),
                    (4.3, 4.3),
                    &[(0., bright), (0.55, middle), (1., shade)],
                ),
                linear(
                    "ring",
                    (-3.4, -3.4),
                    (3.4, 3.4),
                    &[
                        (0., WHITE.alpha(0.5)),
                        (0.5, WHITE.alpha(0.)),
                        (1., BLACK.alpha(0.35))
                    ],
                ),
                palette.cast.a,
                hexagon(2.7),
                "2.34,1.35 0,2.7 -2.34,1.35",
            ),
        )
    });
    cast(scope, svg, (12., 12.), 4.)
}

/// The nameplate: a separate plate in the box's opposite finish (법칙 8),
/// two rivets, the product's name engraved.
pub(crate) fn nameplate(scope: &Scope, name: &str, under: Option<&'static str>, room: Room) -> Div {
    let palette = scope.palette;
    let rivet = || {
        let svg = drawing("rivet", palette.dark, || {
            let [bright, middle, shade] = palette.nut;
            centred(
                12.,
                12.,
                &format!(
                    r##"<defs>{}{}</defs><circle cx=".4" cy=".8" r="3.4" fill="#000" fill-opacity=".5" filter="url(#cast)"/><circle r="3.1" fill="url(#head)" stroke="#000" stroke-opacity=".5" stroke-width=".4"/>"##,
                    blur("cast", 0.7),
                    radial(
                        "head",
                        -1.,
                        -1.2,
                        4.2,
                        &[(0., bright), (0.55, middle), (1., shade)],
                    ),
                ),
            )
        });
        cast(scope, svg, (6., 6.), 3.)
    };
    let (size, tracking, pad) = match room {
        Room::Wide => (14., 2.5, 30.),
        Room::Middle => (12., 1.6, 24.),
        Room::Narrow => (9.5, 0.5, 15.),
    };
    let tight = room == Room::Narrow;
    let [from, to] = palette.plate;
    div()
        .relative()
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .px(scope.px(pad))
        .py(scope.px(if tight { 6. } else { 8. }))
        .rounded(scope.px(4.))
        .bg(linear_gradient(
            135.,
            linear_color_stop(from, 0.),
            linear_color_stop(to, 1.),
        ))
        .shadow(vec![
            drop_shadow(1., 2., 4., palette.cast),
            inset_shadow(
                1.,
                1.,
                0.,
                WHITE.alpha(if palette.dark { 0.75 } else { 0.24 }),
            ),
            inset_shadow(-1., -1., 0., BLACK.alpha(0.4)),
        ])
        .child(
            div()
                .line_height(scope.type_size(size * 1.4))
                .text_size(scope.type_size(size))
                .font_weight(FontWeight::BOLD)
                .text_color(palette.plate_ink)
                .child(
                    print(SharedString::from(name.to_uppercase()))
                        .quiet()
                        .one_line()
                        .tracking(scope.type_size(tracking)),
                ),
        )
        .children(under.map(|under| {
            div()
                .line_height(scope.type_size(15.))
                .text_size(scope.type_size(if tight { 9.5 } else { 10.5 }))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.plate_ink_2)
                .child(
                    print(under)
                        .quiet()
                        .one_line()
                        .tracking(scope.type_size(1.)),
                )
        }))
        .child(
            div()
                .absolute()
                .inset_0()
                .px(scope.px(if tight { 5. } else { 10. }))
                .flex()
                .items_center()
                .justify_between()
                .child(rivet())
                .child(rivet()),
        )
}

/// The arrow printed between the stages of the signal's way.
pub(crate) fn flow_arrow(scope: &Scope) -> Div {
    let rule = scope.palette.rule;
    let svg = drawing("arrow", scope.palette.dark, || {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><path d="M2 8H21M15 2.5L21.5 8L15 13.5" fill="none" stroke="{rule}" stroke-opacity="{}" stroke-width="1.5"/></svg>"##,
            rule.a
        )
    });
    cast(scope, svg, (24., 16.), 0.)
}
