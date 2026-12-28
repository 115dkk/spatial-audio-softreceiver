#![forbid(unsafe_code)]

//! The window's content: the skin the snapshot names, and another one as soon
//! as it names another (ADR 0041, 0048). The app and the gallery show this.

use gpui_kit::prelude::*;
use gpui_kit::{AnyView, App, Context, Entity, FocusHandle, Render, StyleRefinement, Window, div};
use screen_kit::{Frame, Screen, follow_text_size};
use ssr_types::app::Skin;

/// The root view over `screen`. Close its window and open another at will:
/// all that must last is in `screen`.
pub fn view(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> Entity<Shown> {
    // Keys go to what has the keyboard, so something always has it; a skin may
    // give it to a part of its own.
    let focus = cx.focus_handle();
    window.focus(&focus, cx);
    let skin = screen.read(cx).controller().skin();
    let view = skin_view(skin, screen.clone(), window, cx);
    cx.new(|cx| {
        cx.observe_in(&screen, window, |this: &mut Shown, screen, window, cx| {
            let skin = screen.read(cx).controller().skin();
            if skin != this.skin {
                this.skin = skin;
                this.view = skin_view(skin, screen, window, cx);
            }
            cx.notify();
        })
        .detach();
        // The page and what lies over it, whatever was kept of their drawing.
        cx.observe_window_appearance(window, |_, window, _| window.refresh())
            .detach();
        // A control that goes while it has the keyboard leaves it to what it
        // stood in, at the latest to this view, or Tab would lead nowhere.
        cx.on_focus_lost(window, |_, window, cx| {
            if let Some(to) = window.focus_lost_restore_target(cx) {
                window.focus(&to, cx);
            }
        })
        .detach();
        Shown {
            screen,
            skin,
            view,
            focus,
        }
    })
}

fn skin_view(skin: Skin, screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    match skin {
        Skin::Standard => skin_standard::view(screen, window, cx),
        Skin::Pedal => skin_pedal::view(screen, window, cx),
        Skin::Console => skin_console::view(screen, window, cx),
        Skin::Playground => skin_playground::view(screen, window, cx),
    }
}

/// See [`view`].
#[derive(Debug)]
pub struct Shown {
    screen: Entity<Screen>,
    skin: Skin,
    view: AnyView,
    focus: FocusHandle,
}

impl Render for Shown {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        follow_text_size(&self.screen, window, cx);
        let frame = Frame::beside(&self.screen, window, cx);
        // The page keeps its drawing until the screen or the page itself has
        // something new, while the sounds move over it. GPUI leaves a kept
        // drawing out of the accessibility tree, so with a screen reader the
        // page is drawn every time.
        let read = window.is_a11y_active();
        let live = self.screen.read(cx).live().clone();
        live.update(cx, |live, _| live.over(read));
        let page = if read {
            self.view.clone().into_any_element()
        } else {
            let whole = StyleRefinement::default().size_full();
            self.view.clone().cached(whole).into_any_element()
        };
        div()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .child(page)
            .child(live)
            .children(skin_playground::warning(&frame, window, cx))
    }
}
