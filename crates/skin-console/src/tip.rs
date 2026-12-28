//! Words that float beside what they explain.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AnyView, App, Context, Div, FontWeight, Render, SharedString, Window, div};
use screen_kit::{fonts, print, px};

use crate::controls::Type;
use crate::theme::{Palette, SOFT};

struct Tip {
    words: SharedString,
    p: Rc<Palette>,
}

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // The tooltip hangs from the pointer; the space keeps it off it.
        div()
            .pl(px(8.))
            .pt(px(8.))
            .child(plate(&self.p, self.words.clone()))
    }
}

/// Ink on paper turned round, so it is not taken for a part of the page.
pub(crate) fn plate(p: &Palette, words: SharedString) -> Div {
    div()
        .max_w(px(300.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(SOFT))
        .bg(p.ink)
        .text_color(p.on_ink)
        .font_family(fonts::PRETENDARD)
        .font_weight(FontWeight::MEDIUM)
        .caption()
        .shadow(p.lift.clone())
        .child(print(words).quiet())
}

/// For `.tooltip(...)`.
pub(crate) fn tip(
    p: &Rc<Palette>,
    words: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let (words, p) = (words.into(), p.clone());
    move |_, cx| {
        cx.new(|_| Tip {
            words: words.clone(),
            p: p.clone(),
        })
        .into()
    }
}
