//! The console's colours and measures (ADR 0041, 콘솔의 법칙 4).
//!
//! Paper and ink: the page is achromatic, and a colour says only a status or
//! which input something belongs to, always beside a glyph or a shape. Every
//! text colour is 4.5:1 or more on `bg`, `surface` and `raised` in both
//! schemes, a status word is 4.5:1 on its own tint, and the borders of
//! controls and the input marks are 3:1 on `surface`. The four input colours
//! stay apart under protanopia, deuteranopia and tritanopia.

use gpui_kit::{Background, BoxShadow, Hsla, Pixels, Rgba, px, rgb, rgba};
use screen_kit::Scheme;
use screen_model::Tone;

/// Text a person reads or operates.
pub(crate) const BODY: Pixels = px(14.);
/// Captions and secondary facts.
pub(crate) const CAPTION: Pixels = px(13.);
/// A keyboard hint and the map's names.
pub(crate) const TINY: Pixels = px(12.);
/// A section's heading and the health sentence.
pub(crate) const HEAD: Pixels = px(16.);

/// The height of every control that stands in a row of others.
pub(crate) const CONTROL: Pixels = px(34.);
/// Corners: a panel, a table inside it, a control.
pub(crate) const PANEL: Pixels = px(12.);
pub(crate) const INNER: Pixels = px(10.);
pub(crate) const SOFT: Pixels = px(8.);

/// The widest a sentence runs: forty em of the body size.
pub(crate) const MEASURE: Pixels = px(560.);

/// A status colour on the page and behind its own word.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    pub ink: Hsla,
    pub fill: Hsla,
}

/// Every colour of the console. A skin over it may lay its own (`Trim`).
#[derive(Clone, Debug)]
pub struct Palette {
    pub scheme: Scheme,
    /// Behind everything.
    pub bg: Hsla,
    /// A panel, a control.
    pub surface: Hsla,
    /// A table's head, a control under the pointer.
    pub raised: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    /// The border of a control.
    pub control: Hsla,
    pub text: Hsla,
    pub text_2: Hsla,
    pub text_3: Hsla,
    /// Marks what is chosen or has the keyboard focus.
    pub ink: Hsla,
    pub on_ink: Hsla,
    /// The one primary action.
    pub primary: Background,
    pub primary_hover: Background,
    pub on_primary: Hsla,
    /// Around the command search in the top bar.
    pub search_edge: Background,
    /// The bar beside the page and the section on show.
    pub here: Hsla,
    pub good: Tint,
    pub warn: Tint,
    pub crit: Tint,
    pub off: Tint,
    /// The driver's three inputs and the ASIO input: blue, violet, raspberry,
    /// navy. None of them is a status hue.
    pub lanes: [Hsla; 4],
    /// Over the page behind a dialog.
    pub scrim: Hsla,
    /// Under a panel; none in the dark, where a shadow cannot be seen.
    pub shadow: Vec<BoxShadow>,
    /// Under what floats over the page.
    pub lift: Vec<BoxShadow>,
}

fn hex(value: u32) -> Hsla {
    rgb(value).into()
}

fn tint(ink: u32, fill: u32) -> Tint {
    Tint {
        ink: hex(ink),
        fill: hex(fill),
    }
}

fn shadow(y: f32, blur: f32, color: Rgba) -> BoxShadow {
    BoxShadow::new(px(0.), px(y), color.into()).blur_radius(px(blur))
}

impl Palette {
    pub fn of(scheme: Scheme) -> Self {
        match scheme {
            Scheme::Light => Self {
                scheme,
                bg: hex(0xf4f4f3),
                surface: hex(0xffffff),
                raised: hex(0xf0f0ef),
                line: hex(0xe2e2e0),
                line_strong: hex(0xc8c8c5),
                control: hex(0x8a8a86),
                text: hex(0x161616),
                text_2: hex(0x545452),
                text_3: hex(0x6a6a67),
                ink: hex(0x161616),
                on_ink: hex(0xffffff),
                primary: hex(0x161616).into(),
                primary_hover: hex(0x343433).into(),
                on_primary: hex(0xffffff),
                search_edge: hex(0x8a8a86).into(),
                here: hex(0x161616),
                good: tint(0x1b7636, 0xe7f3e9),
                warn: tint(0x9a5b00, 0xf9efdf),
                crit: tint(0xc22f2a, 0xfbe8e6),
                off: tint(0x64645f, 0xececea),
                lanes: [0x3d73ea, 0x6b2bbd, 0xc3508f, 0x28306e].map(hex),
                scrim: rgba(0x1616165c).into(),
                shadow: vec![shadow(1., 2., rgba(0x1616160f))],
                lift: vec![
                    shadow(12., 32., rgba(0x16161626)),
                    shadow(2., 6., rgba(0x16161614)),
                ],
            },
            Scheme::Dark => Self {
                scheme,
                bg: hex(0x0f0f0f),
                surface: hex(0x161616),
                raised: hex(0x1f1f1f),
                line: hex(0x282828),
                line_strong: hex(0x3a3a3a),
                control: hex(0x6e6e6b),
                text: hex(0xefefed),
                text_2: hex(0xa9a9a6),
                text_3: hex(0x8c8c89),
                ink: hex(0xefefed),
                on_ink: hex(0x111111),
                primary: hex(0xefefed).into(),
                primary_hover: hex(0xd4d4d1).into(),
                on_primary: hex(0x111111),
                search_edge: hex(0x6e6e6b).into(),
                here: hex(0xefefed),
                good: tint(0x4dc46b, 0x16291b),
                warn: tint(0xf2a93b, 0x2e2414),
                crit: tint(0xff6b61, 0x351b19),
                off: tint(0x9a9a97, 0x252525),
                lanes: [0x6f98ff, 0x8a55e6, 0xe48ac0, 0xd8d4ff].map(hex),
                scrim: rgba(0x0000008c).into(),
                shadow: Vec::new(),
                lift: vec![shadow(12., 32., rgba(0x00000080))],
            },
        }
    }

    /// The colour of a state.
    pub fn tone(&self, tone: Tone) -> Tint {
        match tone {
            Tone::On => self.good,
            Tone::Warning => self.warn,
            Tone::Error => self.crit,
            Tone::Off | Tone::Busy => self.off,
        }
    }

    pub(crate) fn lane(&self, lane: u16) -> Hsla {
        self.lanes[usize::from(lane).min(self.lanes.len() - 1)]
    }

    /// The keyboard focus: a ring of ink around a gap, over what is behind.
    pub(crate) fn ring(&self) -> Vec<BoxShadow> {
        let ring = |spread, color| BoxShadow::new(px(0.), px(0.), color).spread_radius(px(spread));
        vec![ring(4., self.ink), ring(2., self.surface)]
    }

    /// The same without the gap, where another edge stands close.
    pub(crate) fn near_ring(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(0.), self.ink).spread_radius(px(2.))]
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
            if value <= 0.040_45 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(color.r) + 0.7152 * part(color.g) + 0.0722 * part(color.b)
    }

    fn contrast(one: Hsla, other: Hsla) -> f32 {
        let (one, other) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    #[test]
    fn words_and_marks_stand_out_from_what_is_behind_them() {
        for scheme in [Scheme::Light, Scheme::Dark] {
            let p = Palette::of(scheme);
            let tints = [p.good, p.warn, p.crit, p.off];
            let mut pairs = vec![("on ink", p.on_ink, p.ink, 4.5)];
            for behind in [p.bg, p.surface, p.raised] {
                pairs.extend([
                    ("text", p.text, behind, 7.),
                    ("text 2", p.text_2, behind, 4.5),
                    ("text 3", p.text_3, behind, 4.5),
                ]);
            }
            pairs.extend(tints.map(|tint| ("a state", tint.ink, tint.fill, 4.5)));
            // A state that is a sentence, a warning, a count of errors.
            for behind in [p.surface, p.raised] {
                pairs.extend(
                    [p.good, p.warn, p.crit].map(|it| ("words of a state", it.ink, behind, 4.5)),
                );
            }
            // An error's band is its tint, with words of both inks on it.
            pairs.extend([p.warn, p.crit].map(|tint| ("a band's hint", p.text_2, tint.fill, 4.5)));
            // What only has to be seen: a control's edge, a state's bar, an
            // input's mark.
            pairs.push(("an edge", p.control, p.surface, 3.));
            pairs.extend(tints.map(|tint| ("a bar", tint.ink, p.surface, 3.)));
            pairs.extend(p.lanes.map(|lane| ("an input", lane, p.surface, 3.)));
            for (what, ink, behind, least) in pairs {
                let has = contrast(ink, behind);
                assert!(
                    has >= least,
                    "{scheme:?} {what}: {has:.2} of {least} ({} on {})",
                    css(ink),
                    css(behind)
                );
            }
        }
    }
}
