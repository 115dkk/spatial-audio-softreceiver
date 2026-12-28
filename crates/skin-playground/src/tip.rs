//! The strip of "pro tips" under the top bar (법칙 5): one of fifty, true and
//! useless. Closing it brings another.

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Entity, FontFeatures, FontWeight, Role, div};
use screen_kit::{print, px};
use ssr_i18n::screen::Own;

use crate::hype::Hype;
use crate::paint::wash;
use crate::theme::Brand;

/// As high as two lines, so the page stays where it is whichever tip comes.
const HEIGHT: f32 = 48.;

pub(crate) fn strip(
    b: &Brand,
    own: &'static Own,
    hype: &Entity<Hype>,
    shown: usize,
    narrow: bool,
) -> AnyElement {
    let total = own.tips.len();
    let shown = shown % total;
    let next = hype.clone();
    let tnum = FontFeatures(std::sync::Arc::new(vec![("tnum".to_owned(), 1)]));
    div()
        .id("tip")
        .test_support()
        .role(Role::Complementary)
        .aria_label(own.tip_label)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.))
        .h(px(HEIGHT))
        .px(px(if narrow { 16. } else { 24. }))
        .border_b(px(1.))
        .border_color(b.tip_line)
        .bg(b.tip_ground())
        .text_color(b.tip_ink)
        .text_size(px(13.))
        .line_height(px(19.))
        .child(
            div()
                .relative()
                .flex_none()
                .px(px(10.))
                .text_size(px(12.))
                .line_height(px(22.))
                .font_weight(FontWeight::BOLD)
                .text_color(b.on)
                .child(wash(b, px(11.)))
                .child(div().relative().child(print(own.tip_badge).quiet())),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_weight(FontWeight::BOLD)
                .child(print(own.tips[shown]).balance().at_most(2)),
        )
        .child(
            div()
                .flex_none()
                .font_features(tnum)
                .text_size(px(12.))
                .child(print((own.tip_count)(&(shown + 1), &total)).quiet()),
        )
        .child(
            Button::new("pg-tip-next")
                .accessibility_label(own.tip_next)
                .on_click(move |_, _, cx| next.update(cx, |hype, cx| hype.next_tip(cx)))
                .flex_none()
                .h(px(28.))
                .px(px(12.))
                .rounded(px(8.))
                .border(px(1.))
                .border_color(b.tip_ink.opacity(0.55))
                .line_height(px(18.))
                .cursor_pointer()
                .hover(|style| style.bg(b.tip_ink.opacity(0.10)))
                .active(|style| style.bg(b.tip_ink.opacity(0.18)))
                .focus_visible(|style| style.shadow(b.ring()))
                .child(print(own.tip_next).quiet()),
        )
        .into_any_element()
}
