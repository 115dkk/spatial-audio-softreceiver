//! The brand (ADR 0047, 법칙 6): one loud gradient, and the console's paper
//! and ink with a breath of the same violet in it.
//!
//! The statuses and the inputs keep the console's colours, so a number reads
//! the same under the noise. White is 4.5:1 or more on every part of the
//! gradient, the tip's ink 7:1 on its strip, and each text of the console
//! 4.5:1 on the tinted paper; the tests below hold all of it.

use gpui_kit::{Background, BoxShadow, Hsla, Rgba, linear_color_stop, linear_gradient, rgb};
use screen_kit::{Scheme, px};
use skin_console::{Palette, Tint};

/// Violet, raspberry, ember.
const STOPS: [u32; 3] = [0x7c3aed, 0xcf2170, 0xc2410c];
/// The first two under the pointer. White stays at 4.5:1 on them.
const LIT: [u32; 2] = [0x8447ee, 0xdb2777];

/// Every colour the console does not have.
#[derive(Clone, Debug)]
pub(crate) struct Brand {
    /// The console's colours in this skin.
    pub p: Palette,
    pub stops: [Hsla; 3],
    /// Text on the gradient.
    pub on: Hsla,
    /// The tip strip, from its left end to its right.
    pub tip: [Hsla; 2],
    pub tip_line: Hsla,
    pub tip_ink: Hsla,
    pub env: Tint,
    /// A star that is given, from its top to its foot.
    pub gold: [Hsla; 2],
    /// Inside the outline of one that is not.
    pub star_off: Hsla,
    /// Under a dialog.
    pub float: Vec<BoxShadow>,
}

fn hex(value: u32) -> Hsla {
    rgb(value).into()
}

fn cast(y: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), color)
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

fn slope(angle: f32, from: Hsla, to: Hsla) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(from, 0.),
        linear_color_stop(to, 1.),
    )
}

impl Brand {
    pub(crate) fn of(scheme: Scheme) -> Self {
        let mut p = Palette::of(scheme);
        let stops = STOPS.map(hex);
        p.primary = slope(120., stops[0], stops[1]);
        p.primary_hover = slope(120., hex(LIT[0]), hex(LIT[1]));
        p.on_primary = gpui_kit::white();
        p.search_edge = slope(90., stops[0], stops[1]);
        match scheme {
            Scheme::Light => {
                p.bg = hex(0xf6f5fb);
                p.raised = hex(0xf1eff8);
                p.line = hex(0xe4e1ee);
                p.line_strong = hex(0xcac6d9);
                p.control = hex(0x8a8697);
                p.text = hex(0x17141f);
                p.text_2 = hex(0x55515f);
                p.text_3 = hex(0x6a6675);
                p.ink = p.text;
                p.here = hex(0xc0175f);
                p.off.fill = hex(0xeceaf2);
                p.shadow = vec![
                    cast(1., 2., 0., hex(0x2a1a55).opacity(0.05)),
                    cast(6., 20., -6., hex(0x2a1a55).opacity(0.07)),
                ];
                p.lift = vec![
                    cast(14., 36., 0., hex(0x2a1a55).opacity(0.18)),
                    cast(2., 6., 0., hex(0x2a1a55).opacity(0.08)),
                ];
                Self {
                    stops,
                    on: gpui_kit::white(),
                    tip: [hex(0xfff4c2), hex(0xffe3ef)],
                    tip_line: hex(0xf3dca0),
                    tip_ink: hex(0x4c1d75),
                    env: Tint {
                        ink: hex(0x9d174d),
                        fill: hex(0xfce7f3),
                    },
                    gold: [hex(0xfcc419), hex(0xe67700)],
                    star_off: hex(0xf1eff8),
                    float: vec![
                        cast(24., 60., -4., hex(0x2a1a55).opacity(0.30)),
                        cast(4., 12., 0., hex(0x2a1a55).opacity(0.10)),
                        cast(0., 0., 1., hex(0x2a1a55).opacity(0.06)),
                    ],
                    p,
                }
            }
            Scheme::Dark => {
                p.bg = hex(0x0e0c15);
                p.surface = hex(0x16131f);
                p.raised = hex(0x201c2c);
                p.line = hex(0x2a2538);
                p.line_strong = hex(0x3e3752);
                p.control = hex(0x736d86);
                p.text = hex(0xf1eff7);
                p.text_2 = hex(0xaca7b9);
                p.text_3 = hex(0x928da0);
                p.ink = p.text;
                p.on_ink = hex(0x120f19);
                p.here = hex(0xf472b6);
                p.off.fill = hex(0x272235);
                Self {
                    stops,
                    on: gpui_kit::white(),
                    tip: [hex(0x2a1640), hex(0x3a1436)],
                    tip_line: hex(0x4c2a63),
                    tip_ink: hex(0xf7d6ff),
                    env: Tint {
                        ink: hex(0xf9a8d4),
                        fill: hex(0x3b1028),
                    },
                    gold: [hex(0xffe066), hex(0xf59f00)],
                    star_off: hex(0x201c2c),
                    float: vec![
                        cast(24., 60., 0., gpui_kit::black().opacity(0.6)),
                        cast(0., 0., 1., gpui_kit::white().opacity(0.10)),
                    ],
                    p,
                }
            }
        }
    }

    /// The short gradient, for what is not much wider than high.
    pub(crate) fn dab(&self) -> Background {
        self.p.primary
    }

    pub(crate) fn dab_lit(&self) -> Background {
        self.p.primary_hover
    }

    pub(crate) fn tip_ground(&self) -> Background {
        slope(90., self.tip[0], self.tip[1])
    }

    /// Glass over the gradient: light along the upper edge and just under it.
    pub(crate) fn glass(&self) -> Vec<BoxShadow> {
        vec![
            cast(1., 0., 0., self.on.opacity(0.35)).inset(),
            cast(10., 16., -8., self.on.opacity(0.22)).inset(),
        ]
    }

    /// The same, and the glow the thing throws on what it lies on. It fades
    /// within the 12 px that the sidebar leaves around its cards.
    pub(crate) fn glowing_glass(&self) -> Vec<BoxShadow> {
        let mut shadows = vec![cast(6., 16., -5., self.stops[1].opacity(0.45))];
        shadows.extend(self.glass());
        shadows
    }

    /// Under a toast. It falls short of the toast above, which would look
    /// soiled by it.
    pub(crate) fn toast_shadow(&self) -> Vec<BoxShadow> {
        let (cast_on, edge) = match self.p.scheme {
            Scheme::Light => (hex(0x2a1a55).opacity(0.34), hex(0x2a1a55).opacity(0.06)),
            Scheme::Dark => (
                gpui_kit::black().opacity(0.7),
                gpui_kit::white().opacity(0.08),
            ),
        };
        vec![cast(14., 24., -8., cast_on), cast(0., 0., 1., edge)]
    }

    /// The keyboard focus, in the brand's violet.
    pub(crate) fn ring(&self) -> Vec<BoxShadow> {
        let violet = match self.p.scheme {
            Scheme::Light => self.stops[0],
            Scheme::Dark => hex(0xb794ff),
        };
        vec![cast(0., 0., 4., violet), cast(0., 0., 2., self.p.surface)]
    }
}

/// `#rrggbb` for an SVG.
pub(crate) fn css(color: Hsla) -> String {
    let color = Rgba::from(color);
    let part = |value: f32| (value * 255.).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        part(color.r),
        part(color.g),
        part(color.b)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Hsla) -> f32 {
        let color = Rgba::from(color);
        let part = |value: f32| {
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(color.r) + 0.7152 * part(color.g) + 0.0722 * part(color.b)
    }

    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    fn between(from: Hsla, to: Hsla, at: f32) -> Hsla {
        let (from, to) = (Rgba::from(from), Rgba::from(to));
        let mix = |a: f32, b: f32| a + (b - a) * at;
        Rgba {
            r: mix(from.r, to.r),
            g: mix(from.g, to.g),
            b: mix(from.b, to.b),
            a: 1.,
        }
        .into()
    }

    #[test]
    fn white_reads_on_every_part_of_the_gradient() {
        let brand = Brand::of(Scheme::Light);
        let lit = LIT.map(hex);
        for (from, to) in [
            (brand.stops[0], brand.stops[1]),
            (brand.stops[1], brand.stops[2]),
            (lit[0], lit[1]),
        ] {
            for step in 0..=10 {
                let ground = between(from, to, step as f32 / 10.);
                assert!(contrast(brand.on, ground) >= 4.5, "{ground:?}");
            }
        }
    }

    #[test]
    fn text_reads_on_the_tinted_paper() {
        for scheme in [Scheme::Light, Scheme::Dark] {
            let brand = Brand::of(scheme);
            let p = &brand.p;
            for ground in [p.bg, p.surface, p.raised] {
                for ink in [
                    p.text, p.text_2, p.text_3, p.good.ink, p.warn.ink, p.crit.ink,
                ] {
                    assert!(contrast(ink, ground) >= 4.5, "{scheme:?} {ink:?}");
                }
                for mark in [p.control, p.here].iter().chain(&p.lanes) {
                    assert!(contrast(*mark, ground) >= 3., "{scheme:?} {mark:?}");
                }
            }
            assert!(contrast(p.off.ink, p.off.fill) >= 4.5, "{scheme:?}");
            assert!(contrast(brand.env.ink, brand.env.fill) >= 4.5, "{scheme:?}");
            for ground in brand.tip {
                assert!(contrast(brand.tip_ink, ground) >= 7., "{scheme:?}");
            }
        }
    }
}
