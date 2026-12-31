//! What stands above a page's body: the errors, each with the supervisor's
//! sentence and its next step, the outputs no sound comes through with the way
//! back (ADR 0051), and under them the notes.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::ElementExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{Div, FontWeight, IntoElement, Role, SharedString, div, point};
use screen_kit::{Announce, design, print, px};
use screen_model::Band;
use screen_model::Tone;
use screen_model::banner::{self, BannerAction};
use screen_model::silent::{Silent, silent};

use crate::glyph::{Glyph, glyph};
use crate::theme::{self, CONTROL};
use crate::ui::{Ui, column, sized};

/// Between the errors and the page's first card: the part that stays with the
/// errors, their line under it, and the part that scrolls away.
pub const GAP: f32 = 16.;
const UNDER: f32 = 8.;
const LINE: f32 = 1.;
pub const REST: f32 = GAP - UNDER - LINE;

impl Ui {
    /// The errors, `None` when there are none. Ask for them after the body is
    /// made: a band leaves out an action the body offers.
    pub fn bands(&self) -> Option<Div> {
        let silent = silent(self.t, &self.snapshot);
        let bands = self.errors.iter().map(|band| self.band(band));
        (!self.errors.is_empty() || !silent.is_empty()).then(|| {
            column(8.)
                .children(bands)
                .children(silent.iter().map(|it| self.silent_band(it)))
        })
    }

    /// An output that Windows left without sound: why, and one button that
    /// puts its format back. It stays until the format is right again.
    fn silent_band(&self, it: &Silent) -> impl IntoElement {
        let c = self.c;
        let tone = c.tone(Tone::Warning);
        use gpui_kit::base::TestSupportExt as _;
        div()
            .id(SharedString::from(format!("silent-{}", it.endpoint)))
            .test_support()
            .role(Role::Alert)
            .aria_label(SharedString::from(it.title.clone()))
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(8.))
            .pl(px(16.))
            .pr(px(8.))
            .rounded(px(CONTROL))
            .border(px(1.))
            .border_color(tone.opacity(0.35))
            .bg(c.soft(Tone::Warning))
            .child(
                div()
                    .self_start()
                    .flex_none()
                    .pt(px(8.))
                    .child(glyph(Glyph::Alert, 16., tone)),
            )
            .child(
                column(2.)
                    .flex_1()
                    .py(px(4.))
                    .child(
                        sized(theme::BODY)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c.ink)
                            .child(print(it.title.clone()).announced(Announce::Assertive)),
                    )
                    .children(it.detail.map(|detail| {
                        self.muted()
                            .id("silent-detail")
                            .max_w(px(theme::MEASURE))
                            .child(print(detail).announced(Announce::Polite))
                    })),
            )
            .child(
                self.press(format!("silent-restore-{}", it.endpoint), it.action)
                    .small()
                    .waits()
                    .on_click(self.sends(it.intent())),
            )
    }

    /// The errors in their place between the bar and the page, which scrolls
    /// under neither: what refused a button at the page's foot is told in
    /// sight, and hides nothing the keyboard reaches.
    ///
    /// `lead` is how far under the bar the page's first card stood. A scrolled
    /// page moves on by what the errors take of it, so the button that was
    /// refused stays under the pointer.
    pub fn band_rail(&self, top: f32, lead: &Rc<Cell<f32>>) -> impl IntoElement {
        let bands = self.bands();
        // What is measured is inside the line.
        let rest = if bands.is_some() { LINE + REST } else { top };
        let scrolled = self.page.offset().y < px(0.);
        let line = if scrolled { self.c.line } else { self.c.ground };
        let (page, lead) = (self.page.clone(), lead.clone());
        div()
            .flex_none()
            .flex()
            .justify_center()
            .when_some(bands, |it, bands| {
                it.pt(px(GAP))
                    .pb(px(UNDER))
                    .border_b(px(1.))
                    .border_color(line)
                    .child(bands.flex_none().w(px(self.width)))
            })
            // Ahead of the page's own, which then takes the new offset.
            .on_prepaint(move |bounds, window, _| {
                let now = design(bounds.size.height) + rest;
                let more = now - lead.replace(now);
                let offset = page.offset();
                if more != 0. && offset.y < px(0.) {
                    page.set_offset(point(offset.x, (offset.y - px(more)).min(px(0.))));
                    window.request_animation_frame();
                }
            })
    }

    /// What the supervisor noted, as quiet lines.
    pub fn notes(&self) -> Option<Div> {
        let notes = &self.snapshot.notes;
        let lines = notes.iter().enumerate().map(|(at, note)| {
            // Known by its words, and by how often they came before: one that
            // stays is not told again when another comes or goes.
            let before = notes.iter().take(at).filter(|it| *it == note).count();
            self.muted()
                .id((SharedString::from(note.clone()), before))
                .child(print(note.clone()).announced(Announce::Polite))
        });
        (!notes.is_empty()).then(|| column(4.).children(lines))
    }

    fn band(&self, band: &Band) -> impl IntoElement {
        let c = self.c;
        let it = banner::band(self, band, |intent| self.offers(intent));
        let tone = c.tone(it.tone);
        // Two at once are told apart. A refusal takes the other handle when it
        // comes over the snapshot's error, which would be read out again under
        // a new one.
        let (region, key) = match !band.kept && self.errors.len() > 1 {
            true => ("error-band-1", "banner-1"),
            false => ("error-band", "banner-0"),
        };
        let close = |label| {
            let error = band.error.clone();
            self.press(key, label)
                .small()
                .on_click(self.does(move |screen, cx| screen.dismiss(&error, cx)))
        };
        let control = match it.action {
            BannerAction::Intent { intent, label } => Some(
                self.press(key, label)
                    .small()
                    .waits()
                    .on_click(self.sends(intent)),
            ),
            // The first run has its list of outputs on the page, or is not at it.
            // A refusal closes all the same.
            BannerAction::ChooseOutput { .. } if self.is_setup() => {
                it.dismissible.then(|| close(self.t.banner.dismiss))
            }
            BannerAction::ChooseOutput { label } => Some(
                self.press(key, label)
                    .small()
                    .on_click(self.does(|screen, cx| screen.choose_output(cx))),
            ),
            BannerAction::Dismiss { label } => Some(close(label)),
            BannerAction::Nothing => None,
        };
        use gpui_kit::base::TestSupportExt as _;
        div()
            .id(region)
            .test_support()
            .role(Role::Alert)
            .aria_label(SharedString::from(it.message.to_owned()))
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(8.))
            .pl(px(16.))
            .pr(px(8.))
            .min_h(px(48.))
            .rounded(px(CONTROL))
            .border(px(1.))
            .border_color(tone.opacity(0.35))
            .bg(c.soft(it.tone))
            .child(
                // Level with the first line, whatever the band's height.
                div()
                    .self_start()
                    .flex_none()
                    .pt(px(8.))
                    .child(glyph(Glyph::Alert, 16., tone)),
            )
            .child(
                column(0.)
                    .flex_1()
                    .py(px(4.))
                    .child(
                        sized(theme::BODY)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c.ink)
                            .child(print(it.message.to_owned()).announced(Announce::Assertive)),
                    )
                    .children(it.hint.map(|hint| {
                        self.muted()
                            .id("hint")
                            .max_w(px(theme::MEASURE))
                            .child(print(hint).balance().announced(Announce::Polite))
                    })),
            )
            .children(control)
    }
}
