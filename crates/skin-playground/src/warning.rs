//! The warning before another skin changes to the playground (법칙 9). It lies
//! over a skin that is not this one, so it borrows no skin's colours; only the
//! typeface is the one the page has. It comes every time: a warning has no
//! "don't show this again".

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::{Dialog, DialogChangeReason};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Background, BoxShadow, FocusHandle, FontWeight, Hsla, Window, div,
    linear_color_stop, linear_gradient, rgb,
};
use screen_kit::{Frame, Scheme, fonts, print, px};
use screen_model::SkinQuestion;
use ssr_types::app::Skin;

use crate::button::bare;
use crate::emoji;
use crate::paint::{hazard, warning_sign};

const WIDTH: f32 = 420.;
const CORNER: f32 = 16.;

struct Colors {
    surface: Hsla,
    text: Hsla,
    text_2: Hsla,
    edge: Hsla,
    raised: Hsla,
    line: Hsla,
    go: Background,
    go_lit: Background,
}

impl Colors {
    fn of(scheme: Scheme) -> Self {
        let hex = |value: u32| -> Hsla { rgb(value).into() };
        let slope = |from: u32, to: u32| {
            linear_gradient(
                135.,
                linear_color_stop(hex(from), 0.),
                linear_color_stop(hex(to), 1.),
            )
        };
        let [surface, text, text_2, edge, raised, line] = match scheme {
            Scheme::Light => [0xffffff, 0x1a1a1a, 0x4a4a48, 0x8a8a86, 0xf0f0ef, 0xe0e0de],
            Scheme::Dark => [0x1d1d1f, 0xf2f2f0, 0xc4c4c0, 0x7c7c78, 0x2a2a2c, 0x363638],
        }
        .map(hex);
        Self {
            surface,
            text,
            text_2,
            edge,
            raised,
            line,
            go: slope(0xe11d48, 0xbe185d),
            go_lit: slope(0xe5264f, 0xca1f67),
        }
    }
}

/// The keyboard while the warning is up.
struct Keys {
    dialog: FocusHandle,
    no: FocusHandle,
    came_from: Option<FocusHandle>,
}

/// The warning before the playground, over whichever skin asked for it.
/// `None` while nothing is asked.
pub fn warning(frame: &Frame, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    if frame.view.skin_question != Some(SkinQuestion::Enter) {
        return None;
    }
    // Kept from the first frame it is up to the last.
    let keys = window.use_keyed_state("playground-warning-keys", cx, |window, cx| {
        let keys = Keys {
            dialog: cx.focus_handle(),
            no: cx.focus_handle(),
            came_from: window.focused(cx),
        };
        let no = keys.no.clone();
        window.defer(cx, move |window, cx| window.focus(&no, cx));
        keys
    });
    let (dialog, no, came_from) = {
        let keys = keys.read(cx);
        (keys.dialog.clone(), keys.no.clone(), keys.came_from.clone())
    };
    let answer = {
        let screen = frame.screen.clone();
        move |yes: bool, window: &mut Window, cx: &mut App| {
            screen.update(cx, |screen, cx| screen.answer(yes, cx));
            if let Some(came_from) = &came_from {
                window.focus(came_from, cx);
            }
        }
    };
    let c = Colors::of(frame.scheme);
    let own = &ssr_i18n::playground_text(frame.snapshot.language).warning;
    let (_, title) = emoji::split(own.title);
    // The statement by itself, and the question under it.
    let sentences = own.body.split_inclusive(". ").map(str::trim_end);
    let ring =
        |spread: f32, color: Hsla| BoxShadow::new(px(0.), px(0.), color).spread_radius(px(spread));
    let focused = vec![ring(4., c.text), ring(2., c.surface)];
    let decide = |id: &'static str, label: &'static str, yes: bool| {
        let answer = answer.clone();
        bare(id, label, move |window, cx| answer(yes, window, cx))
            .flex_1()
            .flex_basis(px(0.))
            .min_w_0()
            .min_h(px(44.))
            .px(px(12.))
            .py(px(6.))
            .rounded(px(10.))
            .font_weight(FontWeight::BOLD)
            .line_height(px(20.))
            .focus_visible(|style| style.shadow(focused.clone()))
            .child(div().text_center().child(print(label).quiet()))
    };
    let popup = div()
        .id("playground-warning")
        .test_support()
        .occlude()
        .flex()
        .flex_col()
        .w(px(WIDTH))
        .rounded(px(CORNER))
        .bg(c.surface)
        .text_color(c.text)
        .shadow(vec![
            BoxShadow::new(px(0.), px(24.), gpui_kit::black().opacity(0.35)).blur_radius(px(60.)),
            ring(1., c.text.opacity(0.12)),
        ])
        .child(hazard(WIDTH, 14., CORNER))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .px(px(24.))
                .pt(px(20.))
                .pb(px(24.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .text_size(px(20.))
                        .line_height(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .child(warning_sign(px(28.)))
                        .child(print(title.to_owned())),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .text_color(c.text_2)
                        .line_height(px(24.))
                        .children(sentences.map(print)),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(10.))
                        .pt(px(12.))
                        .child(
                            decide("skin-warning-no", own.no, false)
                                .track_focus(&no)
                                .border(px(1.))
                                .border_color(c.edge)
                                .hover(|style| style.bg(c.raised))
                                .active(|style| style.bg(c.line)),
                        )
                        .child(
                            decide("skin-warning-yes", own.yes, true)
                                .bg(c.go)
                                .text_color(gpui_kit::white())
                                .hover(|style| style.bg(c.go_lit))
                                .active(|style| style.opacity(0.9)),
                        ),
                ),
        );
    let family = match frame.snapshot.skin {
        Skin::Standard | Skin::Pedal => fonts::PLEX,
        Skin::Console | Skin::Playground => fonts::PRETENDARD,
    };
    Some(
        div()
            .absolute()
            .inset_0()
            .font_family(family)
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(15.))
            .child(
                Dialog::new(cx)
                    // Over whatever the other skin has open.
                    .layer(2, true)
                    .focus_handle(dialog)
                    .accessibility_label(own.title)
                    .accessibility_description(own.body)
                    .backdrop(div().size_full().bg(gpui_kit::black().opacity(0.5)))
                    .popup(popup)
                    .on_open_change(move |open, reason, window, cx| {
                        // Enter belongs to the button that has the keyboard.
                        if !open && reason != DialogChangeReason::Confirm {
                            answer(false, window, cx);
                        }
                    }),
            )
            .into_any_element(),
    )
}
