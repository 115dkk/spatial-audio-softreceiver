//! One of several: what the rows of keys, the slide switches and the rotary
//! selectors have in common. The row is one tab stop; the arrow keys, Home
//! and End move the focus along it and choose nothing, since choosing sends
//! an intent. Enter, Space or a click chooses.

use std::rc::Rc;

use gpui_kit::accesskit::Toggled;
use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClickEvent, Div, FocusHandle, KeyDownEvent, Pixels, Role, SharedString, Stateful, Window,
    canvas, div,
};
use screen_kit::px;

use crate::scope::Scope;
use crate::theme::WHITE;

pub(crate) type Press = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One of the choices.
pub(crate) struct Stop {
    /// Its handle.
    pub key: SharedString,
    /// Its printed name.
    pub label: SharedString,
    pub chosen: bool,
    /// Cannot be chosen now.
    pub off: bool,
    /// Why, or what choosing it means, for a screen reader.
    pub about: Option<SharedString>,
    /// Without one it can be reached and read but not chosen.
    pub press: Option<Press>,
}

impl Stop {
    pub(crate) fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        chosen: bool,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            chosen,
            off: false,
            about: None,
            press: None,
        }
    }

    pub(crate) fn off(mut self, off: bool) -> Self {
        self.off = off;
        self
    }

    pub(crate) fn about(mut self, about: Option<impl Into<SharedString>>) -> Self {
        self.about = about.map(Into::into);
        self
    }

    pub(crate) fn press(
        mut self,
        press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.press = Some(Rc::new(press));
        self
    }
}

/// The focus handle that lives with the control `key`.
pub(crate) fn focus_of(key: &SharedString, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(SharedString::from(format!("{key}-focus")), cx, |_, cx| {
            cx.focus_handle()
        })
        .read(cx)
        .clone()
}

/// The roving focus of one row.
pub(crate) struct Rove {
    handles: Rc<[FocusHandle]>,
    open: Rc<[bool]>,
    stop: Option<usize>,
}

impl Rove {
    /// `locked` while nothing in the row can be pressed.
    pub(crate) fn new<'a>(
        stops: impl IntoIterator<Item = &'a Stop>,
        locked: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let (mut handles, mut open, mut chosen) = (Vec::new(), Vec::new(), None);
        for (index, stop) in stops.into_iter().enumerate() {
            handles.push(focus_of(&stop.key, window, cx));
            open.push(!locked && !stop.off);
            if stop.chosen {
                chosen = Some(index);
            }
        }
        let reachable = |index: &usize| open[*index];
        let stop = handles
            .iter()
            .position(|handle| handle.is_focused(window))
            .filter(reachable)
            .or(chosen.filter(reachable))
            .or_else(|| open.iter().position(|open| *open));
        Self {
            handles: handles.into(),
            open: open.into(),
            stop,
        }
    }

    pub(crate) fn handle(&self, index: usize) -> &FocusHandle {
        &self.handles[index]
    }

    /// Binds the row's focus and one stop's meaning to its button.
    pub(crate) fn bind(&self, button: Button, index: usize, stop: &Stop) -> Button {
        let button = button
            .role(Role::RadioButton)
            .aria_toggled(if stop.chosen {
                Toggled::True
            } else {
                Toggled::False
            })
            .aria_selected(stop.chosen)
            .aria_position_in_set(index)
            .aria_size_of_set(self.handles.len())
            .accessibility_label(stop.label.clone())
            .track_focus(self.handle(index))
            .tab_stop(self.stop == Some(index))
            .disabled(!self.open[index]);
        let button = match &stop.about {
            Some(about) => button.aria_description(about.clone()),
            None => button,
        };
        match &stop.press {
            Some(press) if !stop.chosen => {
                let press = press.clone();
                button.on_click(move |event, window, cx| press(event, window, cx))
            }
            _ => button,
        }
    }

    /// The row's keys, for the element round it.
    pub(crate) fn keys(&self) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
        let (handles, open) = (self.handles.clone(), self.open.clone());
        move |event, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            let ways: Vec<usize> = (0..open.len()).filter(|index| open[*index]).collect();
            let Some(at) = ways
                .iter()
                .position(|index| handles[*index].is_focused(window))
            else {
                return;
            };
            let to = match event.keystroke.key.as_str() {
                "down" | "right" => (at + 1) % ways.len(),
                "up" | "left" => (at + ways.len() - 1) % ways.len(),
                "home" => 0,
                "end" => ways.len() - 1,
                _ => return,
            };
            cx.stop_propagation();
            window.focus(&handles[ways[to]], cx);
            window.refresh();
        }
    }
}

/// One of the two pictures of a part that travels: `down` stands in for the
/// other while the button of `group` is held.
///
/// gpui gives an element a hitbox, and so tells it of a press, for a hover
/// style but not for an active one alone; hence the empty hover style.
pub(crate) fn travels(part: Div, group: &SharedString, live: bool, down: bool) -> Stateful<Div> {
    let shown = |shown: bool| if shown { 1. } else { 0. };
    part.id(if down { "down" } else { "up" })
        .opacity(shown(!down))
        .when(live, |it| {
            it.group_hover(group.clone(), |it| it)
                .group_active(group.clone(), |it| it.opacity(shown(down)))
        })
}

/// A finger over the control of `group`: the part it would move takes a
/// little more light. It lies over that part; where and how round is the
/// caller's.
pub(crate) fn near(group: &SharedString, light: f32) -> Stateful<Div> {
    div()
        .id("near")
        .absolute()
        .inset(px(0.))
        .bg(WHITE)
        .opacity(0.)
        .group_hover(group.clone(), move |it| it.opacity(light))
}

/// The ring round a control the keyboard is on, `clear` of it. The parent is
/// `relative`. A control that comes under the keyboard while it lies outside
/// the face's window is brought into it.
pub(crate) fn focus_ring(
    scope: &Scope,
    handle: &FocusHandle,
    clear: f32,
    radius: Pixels,
    window: &Window,
) -> Option<Div> {
    (handle.is_focused(window) && window.last_input_was_keyboard()).then(|| {
        let (scope, handle) = (scope.clone(), handle.clone());
        let margin = scope.px(28.);
        div()
            .absolute()
            .inset(-scope.px(clear + 2.))
            .rounded(radius + px(clear + 2.))
            .border(px(2.))
            .border_color(scope.palette.ink)
            .child(
                canvas(
                    move |bounds, window, cx| scope.reveal(&handle, bounds, margin, window, cx),
                    |_, (), _, _| {},
                )
                .absolute()
                .size_full(),
            )
    })
}
