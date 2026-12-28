//! The skin's colours, sizes and type, all in one place.
//!
//! Colour has three jobs and no others:
//! * Interactive emphasis (the primary button, the open tab, a switch that is
//!   on, a slider's fill, the focus ring) is ink in the light palette and the
//!   teal in the dark one, where it reads as emitted light. Neither ever tints
//!   an area.
//! * State: on (green), warning (amber), stopped or failed (red).
//! * Which input a sound came in through, on the map and its legend, which
//!   names each, so colour is never the only cue.

use gpui_kit::{BoxShadow, Hsla, rgb};
use screen_kit::{Scheme, px};
use screen_model::Tone;

/// Both palettes keep text at 4.5:1 or better on every ground it stands on,
/// and the edge of a control that must be seen to be found at 3:1.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// The window.
    pub ground: Hsla,
    /// Cards, the bar and what floats over them.
    pub surface: Hsla,
    /// Under a pointer, and set into a card.
    pub sunk: Hsla,
    /// Under a press.
    pub pressed: Hsla,
    pub ink: Hsla,
    pub muted: Hsla,
    pub line: Hsla,
    pub line_strong: Hsla,
    /// The edge of a control that has to be found: a switch, a select.
    pub edge: Hsla,

    pub mark: Hsla,
    pub mark_hover: Hsla,
    pub mark_pressed: Hsla,
    pub on_mark: Hsla,

    pub success: Hsla,
    pub warning: Hsla,
    pub warning_soft: Hsla,
    pub error: Hsla,
    pub error_soft: Hsla,

    /// Main, music and PASS: no hue shared with the teal or a state, checked
    /// for distance under the three common colour deficiencies.
    pub lanes: [Hsla; 3],

    shadow: Hsla,
}

impl Theme {
    pub fn of(scheme: Scheme) -> Self {
        let c = |hex: u32| Hsla::from(rgb(hex));
        match scheme {
            Scheme::Light => Self {
                ground: c(0xf6f6f5),
                surface: c(0xffffff),
                sunk: c(0xf1f1ef),
                pressed: c(0xe6e6e3),
                ink: c(0x1c1c1b),
                muted: c(0x5d5d59),
                line: c(0xe2e2df),
                line_strong: c(0xc9c9c5),
                edge: c(0x8a8a85),
                mark: c(0x1c1c1b),
                mark_hover: c(0x3b3b38),
                mark_pressed: c(0x4c4c48),
                on_mark: c(0xffffff),
                success: c(0x2e7d46),
                warning: c(0x8f5500),
                warning_soft: c(0xfbf1e2),
                error: c(0xb42d14),
                error_soft: c(0xfcece8),
                lanes: [c(0xcc50ad), c(0x687300), c(0x820a4b)],
                shadow: gpui_kit::black().opacity(0.16),
            },
            Scheme::Dark => Self {
                ground: c(0x0f1012),
                surface: c(0x17191c),
                sunk: c(0x202327),
                pressed: c(0x2a2e33),
                ink: c(0xe7e8ea),
                muted: c(0x9ea2a8),
                line: c(0x2a2d31),
                line_strong: c(0x3b3f45),
                edge: c(0x6f747c),
                mark: c(0x3bc9db),
                mark_hover: c(0x6bd8e6),
                mark_pressed: c(0x92e3ed),
                on_mark: c(0x06262b),
                success: c(0x63c27c),
                warning: c(0xe3a03a),
                warning_soft: c(0x2a2216),
                error: c(0xff7c62),
                error_soft: c(0x33191a),
                lanes: [c(0xfcaee5), c(0xc8d83c), c(0xe8528e)],
                shadow: gpui_kit::black().opacity(0.5),
            },
        }
    }

    pub fn tone(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Off => self.edge,
            Tone::On => self.success,
            Tone::Busy | Tone::Warning => self.warning,
            Tone::Error => self.error,
        }
    }

    pub fn soft(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Error => self.error_soft,
            _ => self.warning_soft,
        }
    }

    pub fn lane(&self, lane: u16) -> Hsla {
        self.lanes
            .get(usize::from(lane))
            .copied()
            .unwrap_or(self.muted)
    }

    /// The keyboard focus: two pixels of emphasis, two pixels off the control.
    /// `ground` is what the control stands on. A shadow keeps the control's own
    /// corners however far it spreads, so a round control takes [`halo`].
    ///
    /// [`halo`]: crate::controls::halo
    pub fn ring(&self, ground: Hsla) -> Vec<BoxShadow> {
        let step = |color, spread| BoxShadow::new(px(0.), px(0.), color).spread_radius(px(spread));
        vec![step(self.mark, 4.), step(ground, 2.)]
    }

    /// The same focus right at the edge, for what already keeps a distance from
    /// its word.
    pub fn rim(&self) -> Vec<BoxShadow> {
        vec![BoxShadow::new(px(0.), px(0.), self.mark).spread_radius(px(2.))]
    }

    /// What floats over the page: a select's list, a tip.
    pub fn lifted(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow::new(px(0.), px(8.), self.shadow).blur_radius(px(24.)),
            BoxShadow::new(px(0.), px(1.), self.shadow.opacity(0.5)).blur_radius(px(3.)),
        ]
    }
}

/// A corner of a card, and of a control.
pub const CARD: f32 = 10.;
pub const CONTROL: f32 = 6.;

/// Text sizes with their line heights: (size, line).
pub const TITLE: (f32, f32) = (24., 32.);
pub const STATE: (f32, f32) = (24., 32.);
pub const VALUE: (f32, f32) = (18., 26.);
pub const SECTION: (f32, f32) = (16., 24.);
pub const BODY: (f32, f32) = (15., 24.);
pub const UI: (f32, f32) = (14., 22.);
/// Tags, units and the ends of a scale, always in full ink.
pub const SMALL: (f32, f32) = (13., 20.);

/// The widest a paragraph gets: about seventy letters.
pub const MEASURE: f32 = 640.;

#[cfg(test)]
mod tests {
    use gpui_kit::Rgba;

    use super::*;

    fn luminance(color: Hsla) -> f32 {
        let linear = |part: f32| {
            if part <= 0.040_45 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        };
        let Rgba { r, g, b, .. } = Rgba::from(color);
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    }

    /// WCAG's contrast ratio.
    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn text_reads_and_what_must_be_found_is_seen() {
        for scheme in [Scheme::Light, Scheme::Dark] {
            let c = Theme::of(scheme);
            let least = |name: &str, color, grounds: &[Hsla], ratio: f32| {
                for ground in grounds {
                    let it = contrast(color, *ground);
                    assert!(it >= ratio, "{scheme:?}: {name} has {it:.2}, not {ratio}");
                }
            };
            let grounds = [c.ground, c.surface, c.sunk];
            least("ink", c.ink, &grounds, 7.);
            least("ink pressed", c.ink, &[c.pressed], 7.);
            least("ink on a band", c.ink, &[c.error_soft, c.warning_soft], 7.);
            least("muted", c.muted, &grounds, 4.5);
            least(
                "muted on a band",
                c.muted,
                &[c.error_soft, c.warning_soft],
                4.5,
            );
            let marks = [c.mark, c.mark_hover, c.mark_pressed];
            least("the main button", c.on_mark, &marks, 4.5);
            least("a warning", c.warning, &[c.surface, c.warning_soft], 4.5);
            least("an error", c.error, &[c.surface, c.error_soft], 4.5);
            // Not text: the edge of a control, a lamp, the focus, a sound.
            for (name, color) in [
                ("edge", c.edge),
                ("mark", c.mark),
                ("success", c.success),
                ("lane 0", c.lanes[0]),
                ("lane 1", c.lanes[1]),
                ("lane 2", c.lanes[2]),
            ] {
                least(name, color, &[c.ground, c.surface], 3.);
            }
        }
    }
}
