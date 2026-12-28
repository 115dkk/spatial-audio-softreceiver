//! The bar across the top: the mark, the four pages as tabs and, away from the
//! status page, the power state in one small word. The status page says it in
//! its own head, so it is never said twice at once.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::motion::{Transition, TransitionState};
use gpui_kit::base::{Button, ElementExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Div, FontWeight, IntoElement, Pixels, Role, SharedString, Window, canvas, div,
    fill, point, size,
};
use screen_kit::{art, print, px};
use screen_model::Tab;
use screen_model::power::power_state;

use crate::theme::{self, CONTROL};
use crate::ui::{Ui, row, sized};

pub const BAR: f32 = 56.;
const MARK: &str = include_str!("mark.svg");

/// The line under the open tab, which moves to the next one. The skin's view
/// keeps it, so it has somewhere to come from.
#[derive(Clone, Default)]
pub struct Underline {
    tabs: Rc<RefCell<[Bounds<Pixels>; Tab::ALL.len()]>>,
    moving: TransitionState<Bounds<Pixels>>,
}

impl std::fmt::Debug for Underline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Underline").finish_non_exhaustive()
    }
}

impl Ui {
    /// The product's mark and name.
    pub fn brand(&self) -> Div {
        row(12.)
            .flex_none()
            .child(art(MARK, px(24.), px(24.)))
            .child(
                sized(theme::BODY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(self.c.ink)
                    .child(print(self.t.names.product).one_line()),
            )
    }

    pub fn bar(
        &self,
        underline: &Underline,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let word = power_state(self.t, &self.snapshot, self.sending.as_deref());
        div()
            .flex_none()
            .w_full()
            .flex()
            .justify_center()
            .bg(self.c.surface)
            .border_b(px(1.))
            .border_color(self.c.line)
            .child(
                row(if self.narrow { 12. } else { 28. })
                    .w(px(self.width))
                    .h(px(BAR))
                    .child(self.brand())
                    .child(self.tabs(underline, window, cx))
                    .child(div().flex_1())
                    .when(self.view.tab != Tab::Status, |it| {
                        it.child(self.power_word(&word, theme::UI))
                    }),
            )
    }

    fn tabs(&self, underline: &Underline, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = self.c;
        let nav = &self.t.nav;
        let open = self.view.tab;
        let tabs = Tab::ALL.into_iter().enumerate().map(|(at, tab)| {
            let name = match tab {
                Tab::Status => nav.status,
                Tab::Profile => nav.profile,
                Tab::Upmix => nav.upmix,
                Tab::Settings => nav.settings,
            };
            let chosen = tab == open;
            let bounds = underline.tabs.clone();
            let focus = window
                .use_keyed_state(("nav-focus", at), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone();
            let ring = focus.is_focused(window) && window.last_input_was_keyboard();
            Button::new(SharedString::from(format!("nav-{}", tab.name())))
                .track_focus(&focus)
                .accessibility_label(name)
                .role(Role::Tab)
                .aria_selected(chosen)
                .h_full()
                .px(px(12.))
                .text_size(px(theme::BODY.0))
                .line_height(px(theme::BODY.1))
                .font_weight(if chosen {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if chosen { c.ink } else { c.muted })
                .hover(move |it| it.text_color(c.ink))
                .group("tab")
                .child(
                    // The ring and the hover ground hug the word, not the bar.
                    div()
                        .id("chip")
                        .px(px(8.))
                        .mx(px(-8.))
                        .py(px(4.))
                        .rounded(px(CONTROL))
                        .when(ring, |it| it.bg(c.surface).shadow(c.rim()))
                        .group_hover("tab", move |it| it.bg(c.sunk))
                        .group_active("tab", move |it| it.bg(c.pressed))
                        .child(print(name).quiet().one_line()),
                )
                .on_prepaint(move |at_bounds, _, _| bounds.borrow_mut()[at] = at_bounds)
                .on_click(self.sets(move |view| view.tab = tab))
        });
        row(0.)
            .id("nav")
            .role(Role::TabList)
            .aria_label(nav.label)
            .relative()
            .flex_none()
            .h_full()
            .children(tabs)
            .child(line(underline.clone(), open, c.mark))
    }
}

/// Painted over the tabs, whose places it reads after they are laid out.
fn line(underline: Underline, open: Tab, color: gpui_kit::Hsla) -> impl IntoElement {
    let at = Tab::ALL.iter().position(|&tab| tab == open).unwrap_or(0);
    canvas(
        move |nav, window, cx| {
            let tab = underline.tabs.borrow()[at];
            // Kept relative to the row, so a window that grows or moves does
            // not set it going.
            let to = Bounds::new(
                point(tab.left() - nav.left() + px(12.), px(0.)),
                size(tab.size.width - px(24.), px(2.)),
            );
            let policy = Transition::new(Duration::from_millis(180));
            underline.moving.sample(to, policy, window, cx).value
        },
        move |nav, line, window, _| {
            let origin = point(nav.left() + line.left(), nav.bottom() - px(2.));
            window.paint_quad(fill(Bounds::new(origin, line.size), color).corner_radii(px(1.)));
        },
    )
    .absolute()
    .inset_0()
}
