//! The toasts in the lower right corner: congratulations on having pressed a
//! button. They lie over a dialog's scrim too, so the first favour asked for
//! does not hide the praise that came with it. They go by themselves, or when
//! pressed.

use std::time::Duration;

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::TOP_PRIORITY;
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, ElementId, Entity, FontWeight, Pixels, Role,
    deferred, div, ease_out_quint, px,
};
use screen_kit::{Announce, print};
use ssr_i18n::screen::Own;

use crate::emoji;
use crate::hype::{Hype, Mood, Toast};
use crate::paint::{confetti, wash};
use crate::theme::Brand;

const WIDTH: f32 = 372.;
/// The corner of a toast that is full of paper; its title keeps out of it.
const CONFETTI: f32 = 84.;
const RISES: Duration = Duration::from_millis(220);

/// `on_top` of an open dialog too, where they would not lie on its buttons.
pub(crate) fn toasts(
    b: &Brand,
    own: &'static Own,
    hype: &Entity<Hype>,
    toasts: &[Toast],
    window: Pixels,
    on_top: bool,
) -> Option<AnyElement> {
    if toasts.is_empty() {
        return None;
    }
    let width = px(WIDTH).min(window - px(32.));
    let stack = div()
        .id("playground-toasts")
        .test_support()
        .role(Role::Status)
        .aria_label(own.toasts_label)
        .absolute()
        .right(px(16.))
        .bottom(px(16.))
        .w(width)
        .flex()
        .flex_col()
        .gap(px(8.))
        .children(toasts.iter().map(|toast| draw(b, hype, toast)));
    Some(
        deferred(stack)
            .with_priority(if on_top { TOP_PRIORITY } else { 0 })
            .into_any_element(),
    )
}

fn draw(b: &Brand, hype: &Entity<Hype>, toast: &Toast) -> impl IntoElement {
    let p = &b.p;
    let serial = toast.serial;
    let hype = hype.clone();
    let (sign, title) = emoji::split(&toast.title);
    let (sign, title) = (sign.map(str::to_owned), title.to_owned());
    let festive = toast.mood == Mood::Festive;
    // A card of the page's paper in an edge of the brand's gradient.
    let card = div()
        .relative()
        .flex()
        .items_center()
        .gap(px(12.))
        .m(px(1.5))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(12.5))
        .bg(p.surface)
        .children(festive.then(|| {
            div()
                .absolute()
                .top(px(2.))
                .right(px(4.))
                .child(confetti(CONFETTI, 44.))
        }))
        .children(sign.map(|sign| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(40.))
                .rounded(px(11.))
                .bg(p.raised)
                .text_size(px(22.))
                .line_height(px(28.))
                .child(print(sign).quiet())
        }))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(1.))
                .child(
                    div()
                        .when(festive, |this| this.pr(px(CONFETTI - 24.)))
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .child(
                            print(emoji::hold(&title))
                                .balance()
                                .announced(Announce::Polite),
                        ),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .line_height(px(19.))
                        .text_color(p.text_2)
                        .child(print(emoji::hold(&toast.body))),
                ),
        );
    div()
        .id(("playground-toast", serial))
        .occlude()
        .relative()
        .rounded(px(14.))
        .shadow(b.toast_shadow())
        .cursor_pointer()
        .on_click(move |_, _, cx| {
            hype.update(cx, |hype, cx| hype.drop_toast(serial, cx));
        })
        .child(wash(b, px(14.)))
        .child(card)
        .with_animation(
            ElementId::NamedInteger("playground-toast-rises".into(), serial),
            Animation::new(RISES).with_easing(ease_out_quint()),
            |this, at| this.opacity(at).top(px(10. * (1. - at))),
        )
}
