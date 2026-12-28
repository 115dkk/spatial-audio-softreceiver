//! The buttons of the dialogs. The one that pleases the playground is loud;
//! the way out is always there, and always smaller (법칙 10).

use std::rc::Rc;

use gpui_kit::base::Button;
use gpui_kit::base::actions::Confirm;
use gpui_kit::prelude::*;
use gpui_kit::{App, FontWeight, Window, div};
use screen_kit::{print, px};

use crate::theme::Brand;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    /// The gradient, with a glow.
    Loud,
    Plain,
    /// Small grey words with a line under them.
    Faint,
}

pub(crate) fn button(
    b: &Brand,
    id: &'static str,
    label: &'static str,
    look: Look,
    run: impl Fn(&mut Window, &mut App) + 'static,
) -> Button {
    let p = &b.p;
    let ring = b.ring();
    let words = || div().text_center().child(print(label).quiet());
    let button = bare(id, label, run)
        .rounded(px(10.))
        .text_size(px(14.))
        .line_height(px(20.))
        .font_weight(FontWeight::BOLD);
    match look {
        Look::Loud => button
            .min_h(px(44.))
            .px(px(12.))
            .py(px(6.))
            .bg(b.dab())
            .text_color(b.on)
            .shadow(b.glowing_glass())
            .hover(|style| style.bg(b.dab_lit()))
            .active(|style| style.opacity(0.9))
            .focus_visible(|style| style.shadow(ring))
            .child(words()),
        Look::Plain => button
            .min_h(px(44.))
            .px(px(12.))
            .py(px(6.))
            .border(px(1.))
            .border_color(p.control)
            .bg(p.surface)
            .text_color(p.text)
            .hover(|style| style.bg(p.raised))
            .active(|style| style.bg(p.line))
            .focus_visible(|style| style.shadow(ring))
            .child(words()),
        Look::Faint => button
            .min_h(px(32.))
            .px(px(12.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.text_2)
            .underline()
            .text_decoration_color(p.control)
            .hover(|style| style.text_color(p.text).bg(p.raised))
            .active(|style| style.bg(p.line))
            .focus_visible(|style| style.shadow(ring))
            .child(words()),
    }
}

/// A button without a look that works inside a dialog: there Enter is the
/// dialog's Confirm, which would reach the dialog and not the button that has
/// the keyboard.
pub(crate) fn bare(
    id: &'static str,
    label: impl Into<gpui_kit::SharedString>,
    run: impl Fn(&mut Window, &mut App) + 'static,
) -> Button {
    let run = Rc::new(run);
    let confirm = run.clone();
    Button::new(id)
        .accessibility_label(label)
        .cursor_pointer()
        .on_click(move |_, window, cx| run(window, cx))
        .on_action(move |_: &Confirm, window, cx| confirm(window, cx))
}
