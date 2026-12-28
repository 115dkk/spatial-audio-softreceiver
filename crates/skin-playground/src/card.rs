//! What the console's law 7 forbids and this skin has on purpose (법칙 6): the
//! workspace there is one of, the account there is none of, the environment
//! badge, the PRO chip and the card that begs. Pressing one says so.

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, Entity, FontWeight, Role, SharedString, div, relative};
use screen_kit::{Frame, Link, print, px};
use ssr_i18n::screen::Own;

use crate::hype::{Hype, Mood};
use crate::paint::{chooser, wash, wash_foot};
use crate::theme::Brand;

/// How far the month's meals have come, in percent. Invented, and the entry
/// warning says as much (법칙 9).
const MEALS: u8 = 23;

/// How much of a sidebar card there is room for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    Whole,
    /// Without its paragraph.
    Compact,
    /// The button alone.
    Low,
}

pub(crate) fn workspace(
    b: &Brand,
    own: &'static Own,
    hype: &Entity<Hype>,
    short: bool,
) -> AnyElement {
    let p = &b.p;
    let it = &own.workspace;
    let hype = hype.clone();
    let initial: String = it.name.chars().take(1).collect();
    Button::new("pg-workspace")
        .accessibility_label(format!("{}, {}", it.label, it.name))
        .on_click(move |_, _, cx| {
            hype.update(cx, |hype, cx| {
                hype.toast(it.toast_title, it.toast_body, Mood::Sober, cx);
            });
        })
        .flex_none()
        .flex_col()
        .items_stretch()
        .rounded(px(12.))
        .border(px(1.))
        .border_color(p.line)
        .bg(p.surface)
        .shadow(p.shadow.clone())
        .line_height(px(18.))
        .cursor_pointer()
        .hover(|style| style.bg(p.raised))
        .active(|style| style.bg(p.line))
        .focus_visible(|style| style.shadow(b.ring()))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(8.))
                .py(px(if short { 4. } else { 8. }))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(32.))
                        .rounded(px(9.))
                        .bg(b.dab())
                        .shadow(b.glass())
                        .text_color(b.on)
                        .font_weight(FontWeight::BOLD)
                        .child(print(initial).quiet()),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .child(print(it.name).one_line().quiet()),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .line_height(px(16.))
                                .text_color(p.text_2)
                                .child(print(it.kind).one_line().quiet()),
                        ),
                )
                .child(chooser(p.text_2)),
        )
        .when(!short, |this| this.child(plan(b, own)))
        .into_any_element()
}

/// The plan the workspace is on, along the card's foot.
fn plan(b: &Brand, own: &'static Own) -> Div {
    div()
        .relative()
        .h(px(24.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::BOLD)
        .text_color(b.on)
        .child(wash_foot(b, px(11.)))
        .child(div().relative().child(print(own.brand_chip).quiet()))
}

/// The gradient chip on the control with this handle, which is "PRO".
pub(crate) fn pro(b: &Brand, own: &'static Own, handle: &str) -> AnyElement {
    div()
        .id(SharedString::from(format!("pro-{handle}")))
        .test_support()
        .relative()
        .flex_none()
        .px(px(6.))
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight::BOLD)
        .text_color(b.on)
        .child(wash(b, px(5.)))
        .child(
            div()
                .relative()
                .child(print(own.pro).tracking(px(0.4)).quiet()),
        )
        .into_any_element()
}

pub(crate) fn environment(b: &Brand, own: &'static Own) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .h(px(24.))
        .px(px(10.))
        .rounded_full()
        .bg(b.env.fill)
        .text_color(b.env.ink)
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::BOLD)
        .child(div().size(px(6.)).rounded_full().bg(b.env.ink))
        .child(print(own.env))
}

pub(crate) fn avatar(b: &Brand, own: &'static Own, hype: &Entity<Hype>) -> Button {
    let hype = hype.clone();
    Button::new("pg-account")
        .accessibility_label(own.avatar_label)
        .on_click(move |_, _, cx| {
            hype.update(cx, |hype, cx| {
                let it = &own.account;
                hype.toast(it.toast_title, it.toast_body, Mood::Sober, cx);
            });
        })
        .flex_none()
        .size(px(34.))
        .rounded_full()
        .bg(b.dab())
        .shadow(b.glass())
        .text_color(b.on)
        .text_size(px(13.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .hover(|style| style.bg(b.dab_lit()))
        .active(|style| style.opacity(0.9))
        .focus_visible(|style| style.shadow(b.ring()))
        .child(print(own.avatar).quiet())
}

/// The card that asks for the developer's dinner. The button leads to the
/// sponsors' page (법칙 4).
pub(crate) fn begging(b: &Brand, own: &'static Own, frame: &Frame, fit: Fit) -> AnyElement {
    let it = &own.beg;
    let give = frame.does(|screen, cx| screen.open_link(Link::Sponsors, cx));
    let button = Button::new("pg-beg")
        .accessibility_label(it.action)
        .on_click(give)
        .flex_none()
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .active(|style| style.opacity(0.9))
        .focus_visible(|style| style.shadow(b.ring()))
        .child(print(it.action).quiet());
    if fit == Fit::Low {
        return button
            .h(px(36.))
            .rounded(px(10.))
            .bg(b.dab())
            .hover(|style| style.bg(b.dab_lit()))
            .shadow(b.glowing_glass())
            .text_color(b.on)
            .into_any_element();
    }
    let paper = gpui_kit::rgb(0x5b21b6);
    div()
        .id("pg-begging")
        .role(Role::Region)
        .aria_label(it.title)
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(if fit == Fit::Whole { 10. } else { 8. }))
        .p(px(12.))
        .rounded(px(14.))
        .bg(b.dab())
        .shadow(b.glowing_glass())
        .text_color(b.on)
        .text_size(px(13.))
        .line_height(px(19.))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .child(print(it.title).balance()),
        )
        .when(fit == Fit::Whole, |this| this.child(print(it.body)))
        .child(meter(b, own))
        .child(
            button
                .h(px(34.))
                .rounded(px(9.))
                .bg(b.on)
                .hover(|style| style.bg(gpui_kit::rgb(0xf3edff)))
                .text_color(paper),
        )
        .into_any_element()
}

fn meter(b: &Brand, own: &'static Own) -> AnyElement {
    let said = format!("{MEALS}%");
    div()
        .id("pg-meals")
        .test_support()
        .role(Role::Meter)
        .aria_label(own.beg.meter)
        .aria_value(said.clone())
        .aria_numeric_value(f64::from(MEALS))
        .aria_min_numeric_value(0.)
        .aria_max_numeric_value(100.)
        .flex()
        .flex_col()
        .gap(px(4.))
        .text_size(px(12.))
        .line_height(px(16.))
        .child(
            div()
                .flex()
                .justify_between()
                .child(print(own.beg.meter).quiet())
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .child(print(said).quiet()),
                ),
        )
        .child(
            div().h(px(6.)).rounded_full().bg(b.on.opacity(0.28)).child(
                div()
                    .h_full()
                    .w(relative(f32::from(MEALS) / 100.))
                    .rounded_full()
                    .bg(b.on),
            ),
        )
        .into_any_element()
}
