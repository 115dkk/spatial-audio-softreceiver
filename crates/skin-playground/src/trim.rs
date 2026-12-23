//! Where the playground's parts go on the console.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Pixels, Window, div, px};
use screen_kit::{Frame, Scheme};
use skin_console::{Palette, Trim};
use ssr_types::app::{Language, Phase};

use crate::card::{self, Fit};
use crate::features::wears_pro;
use crate::hype::{Hype, own};
use crate::paint::{GLOW, glow, wash};
use crate::theme::Brand;
use crate::{modal, tip, toast};

pub(crate) struct Playground {
    pub hype: Entity<Hype>,
}

/// Lower than this, the console's sidebar has no room for whole cards.
const SHORT: f32 = 900.;
/// Lower than this, it keeps the begging button alone.
const LOW: f32 = 700.;
/// Narrower than this, the console puts its sidebar away.
const NARROW: f32 = 900.;
/// The bar at the top has room for everything.
const ROOMY: f32 = 1080.;

/// The closing screen is the console's: nobody is left to sell to.
fn over(frame: &Frame) -> bool {
    frame.snapshot.phase == Phase::Quit
}

impl Trim for Playground {
    fn palette(&self, scheme: Scheme) -> Palette {
        Brand::of(scheme).p
    }

    fn under_brand(&self, frame: &Frame, window: &mut Window, _: &mut App) -> Option<AnyElement> {
        if over(frame) {
            return None;
        }
        let short = f32::from(window.viewport_size().height) < SHORT;
        let b = Brand::of(frame.scheme);
        Some(card::workspace(&b, own(frame), &self.hype, short))
    }

    fn over_engine_card(
        &self,
        frame: &Frame,
        short: bool,
        window: &mut Window,
        _: &mut App,
    ) -> Option<AnyElement> {
        if over(frame) {
            return None;
        }
        let fit = if !short {
            Fit::Whole
        } else if f32::from(window.viewport_size().height) >= LOW {
            Fit::Compact
        } else {
            Fit::Low
        };
        let b = Brand::of(frame.scheme);
        Some(card::begging(&b, own(frame), frame, fit))
    }

    fn header_extras(&self, frame: &Frame, window: &mut Window, _: &mut App) -> Option<AnyElement> {
        if over(frame) {
            return None;
        }
        let b = Brand::of(frame.scheme);
        let own = own(frame);
        let roomy = f32::from(window.viewport_size().width) >= ROOMY;
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(12.))
                .children(roomy.then(|| card::environment(&b, own)))
                .child(card::avatar(&b, own, &self.hype))
                .into_any_element(),
        )
    }

    fn under_header(&self, frame: &Frame, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        if over(frame) {
            return None;
        }
        let shown = self.hype.read(cx).tip;
        let narrow = f32::from(window.viewport_size().width) < NARROW;
        let b = Brand::of(frame.scheme);
        Some(tip::strip(&b, own(frame), &self.hype, shown, narrow))
    }

    fn behind_page(&self, frame: &Frame) -> Option<AnyElement> {
        if over(frame) {
            return None;
        }
        let strength = if frame.dark() { 0.28 } else { 0.17 };
        Some(
            div()
                .absolute()
                .top_0()
                .right_0()
                .w(px(GLOW.0))
                .h(px(GLOW.1))
                .child(glow(strength))
                .into_any_element(),
        )
    }

    /// Its words are the joke, so they are shown whole.
    fn search_width(&self, frame: &Frame) -> Pixels {
        match frame.snapshot.language {
            Language::Ko => px(292.),
            Language::En => px(256.),
        }
    }

    fn search_edge(&self, frame: &Frame) -> Option<AnyElement> {
        Some(wash(&Brand::of(frame.scheme), px(8.)).into_any_element())
    }

    fn chip(&self, handle: &str, frame: &Frame) -> Option<AnyElement> {
        wears_pro(handle).then(|| card::pro(&Brand::of(frame.scheme), own(frame), handle))
    }

    fn overlay(&self, frame: &Frame, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        if over(frame) {
            return None;
        }
        let b = Brand::of(frame.scheme);
        let own = own(frame);
        let dialog = modal::dialog(&b, own, frame, &self.hype, window, cx);
        let view = window.viewport_size();
        // In a low window the two would meet.
        let on_top = dialog.is_none() || f32::from(view.height) >= modal::LOW;
        let shown = &self.hype.read(cx).toasts;
        let toasts = toast::toasts(&b, own, &self.hype, shown, view.width, on_top);
        Some(
            div()
                .absolute()
                .inset_0()
                .children(dialog)
                .children(toasts)
                .into_any_element(),
        )
    }

    fn is_asking(&self, cx: &App) -> bool {
        self.hype.read(cx).asking.is_some()
    }
}
