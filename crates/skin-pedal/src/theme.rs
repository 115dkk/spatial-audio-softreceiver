//! The pedal's colours (ADR 0046, 법칙 6 to 8). The two palettes are two
//! metals, not two paints: bead-blasted silver aluminium with black print and
//! brushed dark metal with white print. LEDs and segment readouts are the
//! same parts in both, and the only things with a colour.

use std::fmt;

use gpui_kit::{Background, Fill, Hsla, Rgba};

/// An sRGB colour that can be mixed, given to GPUI and written in an SVG.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tint {
    r: f32,
    g: f32,
    b: f32,
    pub a: f32,
}

/// `hex(0x121416)`.
pub(crate) const fn hex(rgb: u32) -> Tint {
    Tint {
        r: ((rgb >> 16) & 0xff) as f32 / 255.,
        g: ((rgb >> 8) & 0xff) as f32 / 255.,
        b: (rgb & 0xff) as f32 / 255.,
        a: 1.,
    }
}

pub(crate) const BLACK: Tint = hex(0x00_0000);
pub(crate) const WHITE: Tint = hex(0xff_ffff);

impl Tint {
    pub(crate) const fn alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    /// `share` of this colour and the rest of `other`, as `color-mix(in srgb)`.
    pub(crate) fn mix(self, share: f32, other: Self) -> Self {
        let of = |a: f32, b: f32| a * share + b * (1. - share);
        Self {
            r: of(self.r, other.r),
            g: of(self.g, other.g),
            b: of(self.b, other.b),
            a: of(self.a, other.a),
        }
    }

    pub(crate) fn bits(self) -> u32 {
        let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
        byte(self.r) << 24 | byte(self.g) << 16 | byte(self.b) << 8 | byte(self.a)
    }

    /// For contrast checks (WCAG 2.x).
    #[cfg(test)]
    pub(crate) fn luminance(self) -> f32 {
        let linear = |v: f32| {
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }
}

/// `rgb(…)`, for the colour attributes of an SVG. The alpha goes in the
/// matching opacity attribute; not every one of them takes it in the colour.
impl fmt::Display for Tint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:06x}", self.bits() >> 8)
    }
}

impl From<Tint> for Hsla {
    fn from(tint: Tint) -> Self {
        Rgba {
            r: tint.r,
            g: tint.g,
            b: tint.b,
            a: tint.a,
        }
        .into()
    }
}

impl From<Tint> for Background {
    fn from(tint: Tint) -> Self {
        Hsla::from(tint).into()
    }
}

impl From<Tint> for Fill {
    fn from(tint: Tint) -> Self {
        Hsla::from(tint).into()
    }
}

/// An LED's colour: a state, the white of a key, or an input's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    On,
    Wait,
    Fault,
    White,
    /// 0 game, 1 music, 2 PASS, 3 the ASIO input.
    Lane(u16),
}

impl Tone {
    /// The entrance colours keep apart from each other under protanopia and
    /// deuteranopia and from the three states; each also has its name printed
    /// (법칙 8).
    pub(crate) const fn tint(self) -> Tint {
        match self {
            Self::On => hex(0x3f_e474),
            Self::Wait => hex(0xff_ae22),
            Self::Fault => hex(0xff_3d32),
            Self::White => hex(0xf2_f5ff),
            Self::Lane(0) => hex(0x67_7afb),
            Self::Lane(1) => hex(0xfa_97d1),
            Self::Lane(2) => hex(0xde_fc3a),
            Self::Lane(_) => hex(0xb3_5598),
        }
    }

    /// For the raster cache's key.
    pub(crate) const fn code(self) -> u32 {
        match self {
            Self::On => 0,
            Self::Wait => 1,
            Self::Fault => 2,
            Self::White => 3,
            Self::Lane(lane) => 4 + lane as u32,
        }
    }
}

/// The colours one palette's metal, print and hardware take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Palette {
    pub dark: bool,
    /// Behind the box.
    pub room: Tint,
    pub metal_1: Tint,
    pub metal_2: Tint,
    /// The lower lip of a hole cut in the plate, where it catches the light.
    pub edge: Tint,
    pub ink: Tint,
    pub ink_2: Tint,
    pub rule: Tint,
    pub rule_2: Tint,
    /// Letters left out of a printed block: the metal shows through.
    pub knockout: Tint,
    /// A part's shadow on the plate.
    pub cast: Tint,
    /// Machined hardware from its lit side to its shaded one.
    pub nut: [Tint; 3],
    /// A slot cut through the plate, top to bottom.
    pub slot: [Tint; 2],
    /// The actuator that runs in it.
    pub act: [Tint; 3],
    pub rib_dark: Tint,
    pub rib_light: Tint,
    /// A mark engraved on a keycap.
    pub cap_mark: Tint,
    /// The nameplate and the label tape are stuck on and run against the
    /// box's finish (법칙 8).
    pub plate: [Tint; 2],
    pub plate_ink: Tint,
    pub plate_ink_2: Tint,
    pub tape: Tint,
    pub tape_ink: Tint,
    /// A laser-etched line and the lip beside it (법칙 9).
    pub etch: Tint,
    pub etch_lip: Tint,
    /// The letters' one crisp lip and which way it stands (법칙 6).
    pub lip: Tint,
    pub lip_down: bool,
    /// A map LED that is dark.
    pub pinhole: Tint,
    pub pinhole_edge: Tint,
    /// How much of a lit LED's colour the metal round it takes.
    pub spill: f32,
    /// The rails' shadow on parts that run under them, and the rail's edge.
    pub under: Tint,
    pub rail_edge: Tint,
}

/// Bead-blasted silver aluminium: light, with light spread wide and soft,
/// thin bright edges and a pale shadow.
///
/// Contrast (WCAG 2.x): bare metal at its darkest is #c4c7c9 less the grain;
/// `ink` on it is over 10:1 and `ink_2` over 8:1.
pub(crate) const ALUMINIUM: Palette = Palette {
    dark: false,
    room: hex(0xd0_d0cd),
    metal_1: hex(0xe2_e4e5),
    metal_2: hex(0xc6_c9cb),
    edge: WHITE.alpha(0.9),
    ink: hex(0x12_1416),
    ink_2: hex(0x1f_2225),
    rule: hex(0x12_1416).alpha(0.5),
    rule_2: hex(0x12_1416).alpha(0.24),
    knockout: hex(0xe6_e8e9),
    cast: BLACK.alpha(0.32),
    nut: [hex(0xfb_fbfb), hex(0xb9_bcbe), hex(0x6f_7275)],
    slot: [hex(0x04_0405), hex(0x15_1617)],
    act: [hex(0xf5_f6f7), hex(0xb9_bcbf), hex(0x8a_8d90)],
    rib_dark: BLACK.alpha(0.42),
    rib_light: WHITE.alpha(0.6),
    cap_mark: hex(0x14_1618).alpha(0.72),
    plate: [hex(0x2c_2e31), hex(0x15_1618)],
    plate_ink: hex(0xe8_eaec),
    plate_ink_2: hex(0xc8_cbce),
    tape: hex(0x17_181a),
    tape_ink: hex(0xec_eded),
    etch: BLACK.alpha(0.1),
    etch_lip: WHITE.alpha(0.6),
    lip: WHITE.alpha(0.75),
    lip_down: true,
    pinhole: hex(0x84_878a),
    pinhole_edge: BLACK.alpha(0.3),
    spill: 0.4,
    under: BLACK.alpha(0.34),
    rail_edge: BLACK.alpha(0.4),
};

/// Brushed dark metal: heavy, hairlines running one way, a narrow
/// reflection across them, thick lit edges and a deep shadow.
///
/// Contrast: white print reads worst where the metal is lightest, #434549 in
/// the reflection; `ink` on it is over 8:1 and `ink_2` over 7:1.
pub(crate) const DARK_METAL: Palette = Palette {
    dark: true,
    room: hex(0x0d_0e0f),
    metal_1: hex(0x31_3437),
    metal_2: hex(0x1b_1d20),
    edge: WHITE.alpha(0.2),
    ink: hex(0xf5_f3ee),
    ink_2: hex(0xe9_e7e2),
    rule: hex(0xf5_f3ee).alpha(0.46),
    rule_2: hex(0xf5_f3ee).alpha(0.2),
    knockout: hex(0x26_292c),
    cast: BLACK.alpha(0.6),
    nut: [hex(0xdf_e1e3), hex(0x8d_9093), hex(0x3f_4245)],
    slot: [hex(0x8c_8f93), hex(0xcf_d1d4)],
    act: [hex(0x62_666b), hex(0x2c_2f33), hex(0x15_1719)],
    rib_dark: BLACK.alpha(0.6),
    rib_light: WHITE.alpha(0.26),
    cap_mark: WHITE.alpha(0.66),
    plate: [hex(0xdf_e2e5), hex(0xa4_a8ac)],
    plate_ink: hex(0x0f_1112),
    plate_ink_2: hex(0x17_191b),
    tape: hex(0xdd_dfe0),
    tape_ink: hex(0x16_181a),
    etch: BLACK.alpha(0.42),
    etch_lip: WHITE.alpha(0.09),
    lip: BLACK.alpha(0.75),
    lip_down: false,
    pinhole: hex(0x0c_0d0f),
    pinhole_edge: WHITE.alpha(0.18),
    spill: 0.46,
    under: BLACK.alpha(0.62),
    rail_edge: WHITE.alpha(0.18),
};

/// Black resin parts: knob skirts, the DIP body, the bar graph's housing.
pub(crate) const RESIN: [Tint; 3] = [hex(0x4b_4c4f), hex(0x1d_1e20), hex(0x0c_0c0d)];
/// Warm white digits behind smoked acrylic.
pub(crate) const DIGIT: Tint = hex(0xfb_f6ea);
/// A card's paper label.
pub(crate) const PAPER: [Tint; 2] = [hex(0xf4_f2ec), hex(0xe1_dfd7)];
pub(crate) const PAPER_INK: Tint = hex(0x14_1516);

#[cfg(test)]
mod tests {
    use super::*;

    fn contrast(a: Tint, b: Tint) -> f32 {
        let (a, b) = (a.luminance() + 0.05, b.luminance() + 0.05);
        if a > b { a / b } else { b / a }
    }

    /// The print reads at 7:1 or more on bare metal at its worst (법칙 6).
    #[test]
    fn print_reads_on_both_metals() {
        let worst = [
            (ALUMINIUM, BLACK.mix(0.06, ALUMINIUM.metal_2)),
            (DARK_METAL, WHITE.mix(0.1, DARK_METAL.metal_1)),
        ];
        for (palette, metal) in worst {
            assert!(contrast(palette.ink, metal) >= 7., "{palette:?}");
            assert!(contrast(palette.ink_2, metal) >= 7., "{palette:?}");
        }
        assert!(contrast(ALUMINIUM.knockout, ALUMINIUM.ink) >= 7.);
        assert!(contrast(DARK_METAL.knockout, DARK_METAL.ink) >= 7.);
    }

    #[test]
    fn plates_and_tape_read_on_their_own_finish() {
        for palette in [ALUMINIUM, DARK_METAL] {
            for field in palette.plate {
                assert!(contrast(palette.plate_ink, field) >= 7.);
                assert!(contrast(palette.plate_ink_2, field) >= 7.);
            }
            assert!(contrast(palette.tape_ink, palette.tape) >= 7.);
        }
        assert!(contrast(PAPER_INK, PAPER[1]) >= 7.);
    }
}
