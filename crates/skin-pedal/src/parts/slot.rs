//! A card slot (법칙 2): a machined hood standing on the plate with a slit
//! in its lip. Pressing it puts something in: the shell's picker opens. What
//! is in it stands out of the slit as a card with its name on the label.

use std::rc::Rc;

use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, IntoElement, SharedString, Window,
    div, linear_color_stop, linear_gradient,
};
use screen_kit::{print, px};

use super::choice::{Press, focus_of, focus_ring, near};
use super::led::{Glow, LedSize, blink, led};
use super::print::{LABEL, plain};
use crate::materials::{blur, cast, cornered, drawing, drop_shadow, inset_shadow, linear};
use crate::scope::Scope;
use crate::theme::{BLACK, PAPER, PAPER_INK, Palette, RESIN, Tone, WHITE, hex};

const HOOD: (f32, f32) = (216., 24.);

/// The hood and its slit; `loaded`, the card's edge fills the slit.
fn hood_svg(palette: &'static Palette, width: f32, loaded: bool, off: bool) -> String {
    let [bright, middle, shade] = palette.nut;
    let h = HOOD.1;
    let slit = if loaded {
        linear(
            "slit",
            (0., h - 9.5),
            (0., h - 4.),
            &[
                (0., BLACK),
                (0.3, BLACK),
                (0.42, hex(0x44_4549)),
                (1., hex(0x23_2426)),
            ],
        )
    } else {
        linear(
            "slit",
            (0., h - 9.5),
            (0., h - 4.),
            &[(0., BLACK), (1., hex(0x18_191b))],
        )
    };
    let shut = if off { 0.82 } else { 1. };
    cornered(
        width,
        h,
        5.,
        &format!(
            r##"<defs>{}{}{}{slit}</defs><rect x="1.4" y="2.8" width="{width}" height="{h}" rx="4" fill="#000" fill-opacity="{}" filter="url(#cast)"/><rect width="{width}" height="{h}" rx="4" fill="url(#hood)" stroke="#000" stroke-opacity=".4" stroke-width=".6"/><rect width="{width}" height="{h}" rx="4" fill="url(#top)"/><rect x="1" y="1" width="{}" height="{}" rx="3.4" fill="none" stroke="#fff" stroke-opacity="{}" stroke-width=".8"/><rect x="9" y="{}" width="{}" height="5.5" rx="1.6" fill="url(#slit)"/><rect x="9.6" y="{}" width="{}" height=".9" fill="#fff" fill-opacity=".5"/>"##,
            blur("cast", 1.5),
            linear(
                "hood",
                (0., 0.),
                (width * 0.55, h * 2.2),
                &[
                    (0., bright.mix(shut, middle)),
                    (0.55, middle.mix(shut, shade)),
                    (1., shade.mix(0.8, middle)),
                ],
            ),
            linear(
                "top",
                (0., 0.),
                (0., h),
                &[
                    (0., WHITE.alpha(0.55)),
                    (0.4, WHITE.alpha(0.06)),
                    (0.8, BLACK.alpha(0.)),
                    (1., BLACK.alpha(0.3)),
                ],
            ),
            palette.cast.a + 0.05,
            width - 2.,
            h - 2.,
            if palette.dark { 0.3 } else { 0.6 },
            h - 9.5,
            width - 18.,
            h - 3.8,
            width - 19.2,
        ),
    )
}

/// What stands in a slot.
#[derive(Clone, Debug)]
pub(crate) struct Card {
    /// On the card's label.
    pub name: SharedString,
    /// The whole path: never printed, only said.
    pub path: SharedString,
}

/// The last name of a path, a folder's or a file's.
pub(crate) fn base_name(path: &str) -> &str {
    path.split(['\\', '/'])
        .rfind(|part| !part.is_empty())
        .unwrap_or(path)
}

impl Card {
    pub(crate) fn of(path: &str) -> Self {
        Self {
            name: base_name(path).to_owned().into(),
            path: path.to_owned().into(),
        }
    }
}

#[derive(IntoElement)]
struct Insert {
    scope: Scope,
    key: SharedString,
    label: SharedString,
    about: SharedString,
    card: Option<Card>,
    off: bool,
    locked: bool,
    press: Press,
}

impl RenderOnce for Insert {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = &self.scope;
        let palette = scope.palette;
        let handle = focus_of(&self.key, window, cx);
        let live = !self.off && !self.locked;
        let loaded = self.card.is_some();
        let (width, height) = HOOD;
        let svg = drawing("hood", (palette.dark, loaded, self.off), || {
            hood_svg(palette, width, loaded, self.off)
        });
        let hood = cast(scope, svg, (width, height), 5.);
        let card = self.card.as_ref().map(|card| {
            div()
                .absolute()
                .left(scope.px(13.))
                .right(scope.px(13.))
                .top(scope.px(17.))
                .bottom(px(0.))
                .rounded_b(scope.px(3.))
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(RESIN[2], 0.2),
                    linear_color_stop(hex(0x2c_2d30), 1.),
                ))
                .shadow(vec![
                    drop_shadow(1., 2.5, 3., palette.cast),
                    inset_shadow(1., -1., 0., WHITE.alpha(0.13)),
                ])
                .flex()
                .items_end()
                .p(scope.px(6.))
                .child(
                    div()
                        .w_full()
                        .px(scope.px(7.))
                        .py(scope.px(2.))
                        .rounded(scope.px(1.5))
                        .bg(linear_gradient(
                            180.,
                            linear_color_stop(PAPER[0], 0.),
                            linear_color_stop(PAPER[1], 1.),
                        ))
                        .text_size(scope.type_size(11.5))
                        .line_height(scope.type_size(17.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(PAPER_INK)
                        .child(print(card.name.clone()).quiet().one_line()),
                )
        });
        let said = match &self.card {
            Some(card) => format!("{}, {}", self.label, card.name).into(),
            None => self.label.clone(),
        };
        let about = match &self.card {
            Some(card) => format!("{} {}", card.path, self.about).into(),
            None => self.about.clone(),
        };
        let group = SharedString::from(format!("{}-group", self.key));
        let ring = focus_ring(scope, &handle, 3., scope.px(4.), window);
        let press = self.press.clone();
        Button::new(ElementId::Name(self.key.clone()))
            .relative()
            .group(group.clone())
            .flex_none()
            .items_start()
            .w(scope.px(width))
            .h(scope.px(if loaded { 60. } else { height }))
            .map(|it| {
                if live {
                    it.cursor_pointer()
                } else {
                    it.cursor_default()
                }
            })
            .accessibility_label(said)
            .aria_description(about)
            .track_focus(&handle)
            .disabled(!live)
            .when(live, |it| {
                it.on_click(move |event, window, cx| press(event, window, cx))
            })
            // The card first: the hood stands over the edge that is in it.
            .children(card)
            .child(hood)
            .when(live, |it| {
                let light = if palette.dark { 0.12 } else { 0.3 };
                it.child(
                    near(&group, light)
                        .bottom_auto()
                        .h(scope.px(height - 10.))
                        .rounded_t(scope.px(4.)),
                )
            })
            .children(ring)
    }
}

/// One slot's settings.
pub(crate) struct SlotOf {
    pub key: SharedString,
    /// What goes in it, printed above it.
    pub label: SharedString,
    /// What to put in and why it is shut, for a screen reader.
    pub about: SharedString,
    pub card: Option<Card>,
    /// Nothing goes in now.
    pub off: bool,
    /// What was picked is being sent: its LED blinks.
    pub busy: bool,
    /// The key that takes the card out, where it can be taken out.
    pub eject: Option<AnyElement>,
}

/// The slot with its name printed above it and its LED beside it.
pub(crate) fn slot(
    scope: &Scope,
    of: SlotOf,
    press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let light = led(scope, Tone::Wait, Glow::lit(of.busy), LedSize::Sm);
    let light = if of.busy {
        blink(format!("{}-light", of.key), scope.still, false, light)
    } else {
        light.into_any_element()
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(scope.px(8.))
        .child(plain(scope, LABEL, of.label.clone()))
        .child(
            div()
                .flex()
                .items_start()
                .gap(scope.px(12.))
                .child(Insert {
                    scope: scope.clone(),
                    key: of.key,
                    label: of.label,
                    about: of.about,
                    card: of.card,
                    off: of.off,
                    locked: scope.busy(),
                    press: Rc::new(press),
                })
                .child(div().pt(scope.px(6.)).child(light))
                .children(of.eject),
        )
}

#[cfg(test)]
mod tests {
    use super::base_name;

    #[test]
    fn a_card_is_named_after_the_end_of_its_path() {
        assert_eq!(base_name(r"C:\sets\living-room"), "living-room");
        assert_eq!(base_name(r"C:\sets\living-room\"), "living-room");
        assert_eq!(base_name("/a/b.wav"), "b.wav");
        assert_eq!(base_name("b.wav"), "b.wav");
    }
}
