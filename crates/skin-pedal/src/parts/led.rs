//! An LED in its holder (법칙 1): not a hole in the plate but a part seated
//! in it, a machined ring round a domed lens tinted with its colour even
//! when dark. Lit, the light fills the lens, catches the inside of the ring
//! and spills onto the metal round it. Dim, the lens glows and nothing
//! spills.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Animation, AnimationExt as _, AnyElement, Div, ElementId, div};

use crate::materials::{blur, cast, centred, drawing, linear, radial};
use crate::scope::Scope;
use crate::theme::{BLACK, Palette, Tint, Tone, WHITE, hex};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Glow {
    On,
    Dim,
    Off,
}

impl Glow {
    pub(crate) const fn lit(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LedSize {
    /// A channel indicator.
    Xs,
    Sm,
    Md,
    /// The indicators by the footswitch.
    Lg,
}

impl LedSize {
    /// The lens, the holder's rim round it, and how far the light spills.
    const fn measures(self) -> (f32, f32, f32) {
        match self {
            Self::Xs => (6., 1.5, 6.),
            Self::Sm => (7., 2., 8.),
            Self::Md => (9., 2.5, 10.),
            Self::Lg => (11., 2.5, 12.),
        }
    }

    /// The whole part's width.
    pub(crate) const fn width(self) -> f32 {
        let (lens, rim, _) = self.measures();
        lens + 2. * rim
    }
}

/// The light round a lit part of radius `from`, dying away by `to`.
pub(crate) fn spill(id: &str, tint: Tint, strength: f32, from: f32, to: f32) -> String {
    let start = from / to;
    let at = |share: f32| start + (1. - start) * share;
    radial(
        id,
        0.,
        0.,
        to,
        &[
            (0., tint.alpha(0.72)),
            (start * 0.94, tint.alpha(0.72)),
            (at(0.02), tint.alpha(strength * 1.25)),
            (at(0.25), tint.alpha(strength * 0.72)),
            (at(0.5), tint.alpha(strength * 0.34)),
            (at(0.75), tint.alpha(strength * 0.1)),
            (1., tint.alpha(0.)),
        ],
    )
}

/// A lens of radius `r` in `tint`.
fn lens(tint: Tint, glow: Glow, r: f32) -> (String, String) {
    let (defs, body) = match glow {
        Glow::On => (
            radial(
                "lens",
                -0.18 * r,
                -0.24 * r,
                1.25 * r,
                &[
                    (0., WHITE),
                    (0.14, WHITE),
                    (0.42, tint.mix(0.56, WHITE)),
                    (0.7, tint),
                    (1., tint),
                ],
            ),
            format!(r##"<circle r="{r}" fill="url(#lens)"/>"##),
        ),
        Glow::Dim => (
            radial(
                "lens",
                -0.16 * r,
                -0.2 * r,
                1.2 * r,
                &[
                    (0., tint.mix(0.55, WHITE)),
                    (0.22, tint.mix(0.75, WHITE)),
                    (0.6, tint.mix(0.7, hex(0x2a_2b2d))),
                    (1., tint.mix(0.4, hex(0x14_1516))),
                ],
            ),
            format!(r##"<circle r="{r}" fill="url(#lens)"/>"##),
        ),
        // Dark, the room's light goes through the dome and pools on its far
        // side: the lens shows its colour there.
        Glow::Off => (
            radial(
                "lens",
                0.2 * r,
                0.34 * r,
                1.25 * r,
                &[
                    (0., tint.mix(0.62, hex(0x55_5759))),
                    (0.4, tint.mix(0.42, hex(0x33_3436))),
                    (1., tint.mix(0.2, hex(0x0e_0f10))),
                ],
            ) + &radial(
                "spot",
                -0.34 * r,
                -0.4 * r,
                0.5 * r,
                &[
                    (0., WHITE.alpha(0.85)),
                    (0.35, WHITE.alpha(0.5)),
                    (1., WHITE.alpha(0.)),
                ],
            ),
            format!(r##"<circle r="{r}" fill="url(#lens)"/><circle r="{r}" fill="url(#spot)"/>"##),
        ),
    };
    (
        defs,
        format!(
            r##"{body}<circle r="{}" fill="none" stroke="#000" stroke-opacity="{}" stroke-width=".6"/>"##,
            r - 0.1,
            if glow == Glow::On && tint != Tone::White.tint() {
                0.16
            } else {
                0.5
            }
        ),
    )
}

/// A machined ring from the lens's edge out to `outer`, lit from the top left.
pub(crate) fn holder(palette: &Palette, inner: f32, outer: f32) -> (String, String) {
    let [bright, middle, shade] = palette.nut;
    let reach = outer * 0.72;
    let mid = (inner + outer) / 2.;
    (
        // The ring's outer chamfer faces the light, its inner one turns away.
        linear(
            "rim",
            (-reach, -reach),
            (reach, reach),
            &[(0., bright), (0.42, middle), (0.8, shade), (1., middle)],
        ) + &linear(
            "well",
            (-reach, -reach),
            (reach, reach),
            &[(0., shade.mix(0.8, BLACK)), (0.5, middle), (1., bright)],
        ),
        format!(
            r##"<circle r="{outer}" fill="url(#rim)" stroke="#000" stroke-opacity=".42" stroke-width=".5"/><circle r="{mid}" fill="url(#well)"/>"##
        ),
    )
}

fn led_svg(palette: &'static Palette, tone: Tone, glow: Glow, size: LedSize) -> String {
    let (lens_width, rim, reach) = size.measures();
    let r = lens_width / 2.;
    let outer = r + rim;
    let bleed = reach;
    let (ring_defs, ring) = holder(palette, r, outer);
    let (lens_defs, dome) = lens(tone.tint(), glow, r);
    let flood = tone.tint().mix(0.86, WHITE);
    // White light on silver shows only where there is a lot of it, and a
    // ring full of it would be lost: there it stays the line round the lens.
    let pale = tone == Tone::White && !palette.dark;
    let [near, half, rim_light] = match tone {
        Tone::White if pale => [0.; 3],
        Tone::White => [0.95, 0.82, 0.3],
        _ => [0.95, 0.82, 0.5],
    };
    let (light_defs, light, halo) = if glow == Glow::On {
        (
            spill(
                "spill",
                tone.tint(),
                if pale { 0.85 } else { palette.spill },
                outer,
                outer + reach,
            ) + &radial(
                "bounce",
                0.,
                0.,
                outer,
                &[
                    (r / outer, flood.alpha(near)),
                    ((r + rim * 0.55) / outer, flood.alpha(half)),
                    (1., flood.alpha(rim_light)),
                ],
            ),
            format!(r##"<circle r="{}" fill="url(#spill)"/>"##, outer + reach),
            // The light the lens throws on the ring: the slope it stands in
            // is full of it, the rim outside still shows as metal.
            format!(r##"<circle r="{outer}" fill="url(#bounce)"/>"##),
        )
    } else {
        (String::new(), String::new(), String::new())
    };
    let side = 2. * (outer + bleed);
    centred(
        side,
        side,
        &format!(
            r##"<defs>{ring_defs}{lens_defs}{light_defs}{}</defs><circle cx=".7" cy="1.1" r="{outer}" fill="#000" fill-opacity="{}" filter="url(#cast)"/>{light}{ring}{halo}{dome}"##,
            blur("cast", 0.8),
            palette.cast.a,
        ),
    )
}

pub(crate) fn led(scope: &Scope, tone: Tone, glow: Glow, size: LedSize) -> Div {
    let palette = scope.palette;
    let svg = drawing("led", (palette.dark, tone.code(), glow, size), || {
        led_svg(palette, tone, glow, size)
    });
    let (_, _, bleed) = size.measures();
    let width = size.width();
    cast(scope, svg, (width, width), bleed)
}

/// The light of a part whose intent is in flight blinks (법칙 10). With
/// reduced motion it stays, dimmer. `slow` is for what a part stands for
/// that is still to come, such as an app's sound.
pub(crate) fn blink(id: impl Into<ElementId>, still: bool, slow: bool, light: Div) -> AnyElement {
    if still {
        return light.opacity(0.55).into_any_element();
    }
    let period = Duration::from_millis(if slow { 1600 } else { 900 });
    div()
        .child(light)
        .with_animation(
            id,
            Animation::new(period).repeat_synced().with_steps(2),
            |light, phase| light.opacity(if phase < 0.5 { 1. } else { 0.25 }),
        )
        .into_any_element()
}
