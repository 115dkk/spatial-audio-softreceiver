//! The keys' drawings (법칙 3): bezels, rings of light, dished actuators and
//! machined keycaps.

use gpui_kit::BoxShadow;

use super::led::{holder, spill};
use crate::materials::{
    blur, centred, cornered, drop_shadow, inset_shadow, linear, radial, spread,
};
use crate::theme::{BLACK, Palette, Tone, WHITE, hex};

/// What a key's ring says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Ring {
    Lit,
    Dim,
    Dark,
}

/// The bezel and the ring, without the actuator.
pub(super) fn bezel_svg(palette: &'static Palette, tone: Tone, ring: Ring, small: bool) -> String {
    let d = if small { 24. } else { 36. };
    let bleed = if small { 9. } else { 14. };
    let r = d / 2.;
    let well = r * 0.74;
    let tint = tone.tint();
    let white = tone == Tone::White;
    // White light on silver shows only where there is a lot of it.
    let halo = if white && !palette.dark {
        0.8
    } else {
        palette.spill * 1.1
    };
    let (bezel_defs, bezel) = holder(palette, well, r);
    let (ring_defs, light, face) = match ring {
        Ring::Lit => (
            radial(
                "ring",
                0.,
                0.,
                well,
                &[
                    (0., WHITE),
                    (0.68, WHITE),
                    (0.84, tint.mix(0.62, WHITE)),
                    (1., tint),
                ],
            ) + &spill("spill", tint, halo, r, r + bleed)
                + &radial(
                    "bounce",
                    0.,
                    0.,
                    r,
                    &[
                        (well / r, tint.mix(0.4, WHITE).alpha(0.85)),
                        (
                            1.,
                            tint.mix(0.6, WHITE).alpha(if white { 0.55 } else { 0.2 }),
                        ),
                    ],
                ),
            format!(r##"<circle r="{}" fill="url(#spill)"/>"##, r + bleed),
            // The light on the bezel's inner slope, then the ring itself.
            format!(
                r##"<circle r="{r}" fill="url(#bounce)"/><circle r="{}" fill="{tint}" fill-opacity=".7" filter="url(#soft)"/><circle r="{well}" fill="url(#ring)"/>"##,
                well + 0.8
            ),
        ),
        Ring::Dim => (
            radial(
                "ring",
                0.,
                0.,
                well,
                &[
                    (0.5, tint.mix(0.4, hex(0xc9_cbce))),
                    (0.8, tint.mix(0.7, hex(0x8a_8c90))),
                    (1., tint.mix(0.72, hex(0x3a_3b3e))),
                ],
            ),
            String::new(),
            format!(r##"<circle r="{well}" fill="url(#ring)"/>"##),
        ),
        // Dark: a groove with a diffuser at its bottom, shaded by the bezel
        // on the side of the light.
        Ring::Dark => (
            linear(
                "ring",
                (-well * 0.7, -well * 0.7),
                (well * 0.7, well * 0.7),
                &[
                    (0., tint.mix(0.1, hex(0x0c_0d0e))),
                    (0.55, tint.mix(0.2, hex(0x26_2729))),
                    (1., tint.mix(0.26, hex(0x4a_4c4f))),
                ],
            ),
            String::new(),
            format!(r##"<circle r="{well}" fill="url(#ring)"/>"##),
        ),
    };
    let side = d + 2. * bleed;
    centred(
        side,
        side,
        &format!(
            r##"<defs>{bezel_defs}{ring_defs}{}{}</defs><circle cx="1.2" cy="2.1" r="{r}" fill="#000" fill-opacity="{}" filter="url(#cast)"/>{light}{bezel}{face}<circle r="{well}" fill="none" stroke="#000" stroke-opacity="{}" stroke-width=".7"/>"##,
            blur("cast", if small { 1.1 } else { 1.7 }),
            blur("soft", 0.8),
            palette.cast.a + 0.06,
            if ring == Ring::Lit { 0.22 } else { 0.55 },
        ),
    )
}

/// The actuator: dished, so it is shaded on the side of the light and
/// bright on the far one. Down, it stands lower and throws no shadow.
pub(super) fn actuator_svg(
    palette: &'static Palette,
    lit: bool,
    down: bool,
    small: bool,
) -> String {
    let d = if small { 24. } else { 36. };
    let r = d / 2. * if down { 0.53 } else { 0.56 };
    let (dark, middle, bright) = if down {
        (hex(0x7e_8184), hex(0xb4_b7ba), hex(0xc9_ccce))
    } else {
        (hex(0x9a_9ea1), hex(0xd6_d8da), hex(0xf6_f7f8))
    };
    let shadow = if down {
        String::new()
    } else {
        format!(
            r##"<circle cx=".7" cy="1.2" r="{r}" fill="#000" fill-opacity="{}" filter="url(#cast)"/>"##,
            if lit { 0.4 } else { 0.6 }
        )
    };
    centred(
        d,
        d,
        &format!(
            r##"<defs>{}{}{}</defs>{shadow}<circle r="{r}" fill="url(#dish)"/><g fill="none" stroke="#000" stroke-opacity=".07" stroke-width=".5"><circle r="{}"/><circle r="{}"/><circle r="{}"/></g><circle r="{}" fill="none" stroke="url(#rim)" stroke-width="{}"/><circle r="{r}" fill="none" stroke="#000" stroke-opacity=".42" stroke-width=".6"/>"##,
            blur("cast", 0.8),
            linear(
                "dish",
                (-r * 0.7, -r * 0.7),
                (r * 0.7, r * 0.7),
                &[(0., dark), (0.55, middle), (1., bright)],
            ),
            linear(
                "rim",
                (-r * 0.7, -r * 0.7),
                (r * 0.7, r * 0.7),
                &[
                    (0., WHITE.alpha(if down { 0.25 } else { 0.95 })),
                    (0.5, WHITE.alpha(0.2)),
                    (1., BLACK.alpha(if palette.dark { 0.4 } else { 0.28 })),
                ],
            ),
            r * 0.32,
            r * 0.55,
            r * 0.78,
            r - 1.,
            if small { 0.8 } else { 1.1 },
        ),
    )
}

/// The engraved arrow of a key that moves the plate.
pub(super) fn arrow_svg(up: bool) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-12 -12 24 24"><path transform="scale(1 {})" d="M0 -3.4L3.6 2.4H-3.6Z" fill="#15171a" fill-opacity=".82"/></svg>"##,
        if up { 1 } else { -1 }
    )
}

/// What is engraved on a keycap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Mark {
    /// Takes the card out.
    Eject,
    /// Back to what the factory set.
    Back,
    /// Away with it.
    Clear,
}

impl Mark {
    /// Round the middle of the cap.
    pub(crate) const fn path(self) -> &'static str {
        match self {
            Self::Eject => {
                r##"<path stroke="none" d="M0 -4.6l4.2 5h-8.4z"/><rect stroke="none" x="-4.2" y="2.2" width="8.4" height="1.6"/>"##
            }
            Self::Back => {
                r##"<path fill="none" stroke-width="1.5" d="M-1.4 3.4H1.4A3 3 0 0 0 1.4 -2.6H-3.6"/><path stroke="none" d="M-5.6 -2.6l3.6 -2.7v5.4z"/>"##
            }
            Self::Clear => r##"<path fill="none" stroke-width="1.6" d="M-3 -3L3 3M3 -3L-3 3"/>"##,
        }
    }
}

/// The edges of a hole cut through the plate: its upper wall in shade, its
/// lower lip in the light.
pub(crate) fn slot_shadows(palette: &Palette) -> Vec<BoxShadow> {
    vec![
        spread(drop_shadow(0., 1., 0., palette.edge), 1.),
        spread(drop_shadow(0., 0., 0., BLACK.alpha(0.5)), 1.),
        inset_shadow(
            1.5,
            3.,
            4.,
            BLACK.alpha(if palette.dark { 0.6 } else { 0.8 }),
        ),
    ]
}

/// A machined keycap filling a slot of `width` by `height`.
pub(super) fn cap_svg(
    palette: &'static Palette,
    (width, height): (f32, f32),
    down: bool,
    off: bool,
    mark: Option<Mark>,
) -> String {
    let [bright, middle, shade] = palette.act;
    let (first, second, third) = if off || down {
        (middle.mix(0.9, shade), middle.mix(0.75, shade), shade)
    } else {
        (bright, middle, shade)
    };
    let inset = if down { 3.4 } else { 2.6 };
    let (w, h) = (width - 2. * inset, height - 2. * inset);
    let fall = if down { 0.3 } else { 1. };
    let mark = mark.map_or_else(String::new, |mark| {
        format!(
            r##"<g transform="translate({} {})" fill="{tint}" stroke="{tint}" opacity="{}">{}</g>"##,
            width / 2.,
            height / 2.,
            palette.cap_mark.a,
            mark.path(),
            tint = palette.cap_mark,
        )
    });
    let grain: String = (0..(w / 3.) as usize)
        .map(|line| {
            format!(
                r##"<rect x="{}" y="{inset}" width=".7" height="{h}" fill="#000" fill-opacity=".045"/>"##,
                inset + 1. + 3. * line as f32
            )
        })
        .collect();
    cornered(
        width,
        height,
        0.,
        &format!(
            r##"<defs>{}{}{}</defs><rect x="{}" y="{}" width="{w}" height="{h}" rx="2.4" fill="#000" fill-opacity="{}" filter="url(#cast)"/><rect x="{inset}" y="{inset}" width="{w}" height="{h}" rx="2.4" fill="url(#face)"/>{grain}<rect x="{}" y="{}" width="{}" height="{}" rx="2" fill="none" stroke="url(#edge)" stroke-width="1"/>{mark}"##,
            blur("cast", 1.1),
            linear(
                "face",
                (inset, inset),
                (inset + w * 0.7, inset + h),
                &[(0., first), (0.55, second), (1., third)],
            ),
            linear(
                "edge",
                (0., inset),
                (0., height - inset),
                &[
                    (0., WHITE.alpha(if down { 0.3 } else { 0.75 })),
                    (0.4, WHITE.alpha(0.1)),
                    (1., BLACK.alpha(0.45)),
                ],
            ),
            inset + 1. * fall,
            inset + 1.8 * fall,
            0.7 * fall,
            inset + 0.5,
            inset + 0.5,
            w - 1.,
            h - 1.,
        ),
    )
}
