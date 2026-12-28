//! A choice of one from a list: the button that shows it, and the list in the
//! same material as a card.
//!
//! `gpui_kit::base::Select` owns the combo box's role, its opening and closing
//! by key and the focus; the list, the marker that the arrow keys move and the
//! choice itself are here.

use std::rc::Rc;

use gpui_kit::base::actions::{SelectDown, SelectUp};
use gpui_kit::base::{ElementExt as _, Popup, Select as Root, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, App, Bounds, Context, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton,
    Pixels, RenderOnce, Role, ScrollHandle, SharedString, Window, div,
};
use screen_kit::{design, print, px, viewport};

use crate::controls::Wait;
use crate::glyph::{Glyph, glyph};
use crate::theme::{self, CONTROL, Theme};
use crate::ui::{Ui, column, row, sized};

const ROW: f32 = 34.;
/// The list's padding.
const LIP: f32 = 4.;
/// Between the button and the list.
const GAP: f32 = 4.;
const TALLEST: f32 = 340.;

type Chosen = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(Clone, Debug)]
pub struct Item {
    /// The end of its handle: `<select>-<key>`.
    pub key: SharedString,
    pub label: SharedString,
    /// Why it cannot be chosen; it stays in the list and says so.
    pub blocked: Option<SharedString>,
}

impl Item {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            blocked: None,
        }
    }

    pub fn blocked(mut self, reason: Option<impl Into<SharedString>>) -> Self {
        self.blocked = reason.map(Into::into);
        self
    }
}

#[derive(IntoElement)]
pub struct Select {
    id: SharedString,
    label: SharedString,
    c: Theme,
    items: Vec<Item>,
    chosen: Option<usize>,
    /// Shown while nothing is chosen.
    empty: SharedString,
    wait: Wait,
    disabled: bool,
    sending: bool,
    width: Option<f32>,
    on_choose: Option<Chosen>,
}

impl Ui {
    /// `label` is its name for a screen reader; what is chosen is its value.
    pub fn select(&self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Select {
        Select {
            id: id.into(),
            label: label.into(),
            c: self.c,
            items: Vec::new(),
            chosen: None,
            empty: SharedString::default(),
            wait: self.wait(),
            disabled: false,
            sending: false,
            width: None,
            on_choose: None,
        }
    }
}

impl Select {
    pub fn items(mut self, items: impl IntoIterator<Item = Item>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    pub fn chosen(mut self, chosen: Option<usize>) -> Self {
        self.chosen = chosen;
        self
    }

    pub fn empty(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// It sends an intent, so it waits for the one in flight.
    pub fn waits(mut self) -> Self {
        self.wait.waits = true;
        self
    }

    /// Its own choice is in flight: it already shows where it goes.
    pub fn sending(mut self, sending: bool) -> Self {
        self.sending = sending;
        self
    }

    /// Instead of as wide as its longest item needs.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Called with the item's place when another one than the chosen is taken.
    pub fn on_choose(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_choose = Some(Rc::new(handler));
        self
    }
}

/// What the open list needs between two frames.
struct Opened {
    open: bool,
    /// The key of the item the arrow keys are on and where it stood last: a
    /// snapshot may bring other items, or the same in another order.
    mark: Option<(SharedString, usize)>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    /// Where the button was drawn last, to open the list to the roomier side.
    button: Bounds<Pixels>,
}

impl Opened {
    fn set(&mut self, open: bool, cx: &mut Context<Self>) {
        self.open = open;
        cx.notify();
    }

    /// Puts the mark on the item at `at`. Says whether it was elsewhere.
    fn put(&mut self, items: &[Item], at: Option<usize>) -> bool {
        let Some((at, item)) = at.and_then(|at| Some((at, items.get(at)?))) else {
            return false;
        };
        let mark = Some((item.key.clone(), at));
        if self.mark == mark {
            return false;
        }
        self.mark = mark;
        self.scroll.scroll_to_item(at);
        true
    }

    /// Where the marked item is now; when it is gone, the nearest one that can
    /// be chosen.
    fn marked(&self, items: &[Item]) -> Option<usize> {
        let Some((key, stood)) = &self.mark else {
            return free(items).next();
        };
        items
            .iter()
            .position(|item| item.key == *key)
            .or_else(|| free(items).min_by_key(|at| at.abs_diff(*stood)))
    }
}

/// The places of the items that can be chosen.
fn free(items: &[Item]) -> impl DoubleEndedIterator<Item = usize> {
    items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.blocked.is_none())
        .map(|(at, _)| at)
}

/// The next item from `from` that can be chosen.
fn step(items: &[Item], from: usize, forward: bool) -> Option<usize> {
    if forward {
        free(items).find(|at| *at > from)
    } else {
        free(items).rfind(|at| *at < from)
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = self.c;
        let state = window.use_keyed_state(
            SharedString::from(format!("{}-state", self.id)),
            cx,
            |_, cx| Opened {
                open: false,
                mark: None,
                focus: cx.focus_handle(),
                scroll: ScrollHandle::new(),
                button: Bounds::default(),
            },
        );
        let (focus, button) = {
            let state = state.read(cx);
            (state.focus.clone(), state.button)
        };
        let off = self.disabled || self.sending || self.wait.off();
        let faint = !self.sending && (self.disabled || self.wait.faint());
        let focused = focus.is_focused(window);
        // A list whose button lost the focus or the use is a closed one, and
        // stays so when the focus comes back.
        let open = state.read(cx).open && focused && !off;
        if !open && state.read(cx).open {
            state.update(cx, |it, _| it.open = false);
        }
        let items: Rc<[Item]> = self.items.into();
        let active = state.read(cx).marked(&items);
        if open {
            state.update(cx, |it, _| it.put(&items, active));
        }
        let at = self.chosen.or_else(|| free(&items).next());
        let shown = self
            .chosen
            .and_then(|at| items.get(at))
            .map(|item| item.label.clone());

        let set_open = {
            let (state, items) = (state.clone(), items.clone());
            move |open: bool, cx: &mut App| {
                state.update(cx, |it, cx| {
                    if open {
                        it.mark = None;
                        it.put(&items, at);
                    }
                    it.set(open, cx);
                });
            }
        };
        let choose = Rc::new({
            let state = state.clone();
            let items = items.clone();
            let chosen = self.chosen;
            let on_choose = self.on_choose.clone();
            move |index: usize, window: &mut Window, cx: &mut App| {
                if items.get(index).is_none_or(|item| item.blocked.is_some()) {
                    return;
                }
                state.update(cx, |it, cx| it.set(false, cx));
                if Some(index) != chosen
                    && let Some(on_choose) = &on_choose
                {
                    on_choose(index, window, cx);
                }
            }
        });
        let mark = {
            let (state, items) = (state.clone(), items.clone());
            move |at: Option<usize>, cx: &mut App| {
                state.update(cx, |it, cx| {
                    if it.put(&items, at) {
                        cx.notify();
                    }
                });
            }
        };

        let ring = focused && window.last_input_was_keyboard();
        let button_face = row(8.)
            .id("face")
            .justify_between()
            .h(px(36.))
            .pl(px(12.))
            .pr(px(10.))
            .rounded(px(CONTROL))
            .border(px(1.))
            .border_color(if open { c.ink } else { c.edge })
            .bg(c.surface)
            .text_color(if shown.is_some() { c.ink } else { c.muted })
            .text_size(px(theme::BODY.0))
            .line_height(px(theme::BODY.1))
            .when_some(self.width, |it, width| it.w(px(width)))
            .max_w_full()
            .when(faint, |it| it.opacity(0.5))
            .when(ring, |it| it.shadow(c.ring(c.surface)))
            .when(!off, |it| {
                it.hover(|it| it.bg(c.sunk).border_color(c.ink))
                    .active(|it| it.bg(c.pressed))
                    .on_mouse_down(MouseButton::Left, {
                        let set_open = set_open.clone();
                        let focus = focus.clone();
                        move |_, window, cx| {
                            focus.focus(window, cx);
                            window.prevent_default();
                            // An open list has just closed itself: the press
                            // was outside it.
                            if !open {
                                set_open(true, cx);
                            }
                        }
                    })
            })
            .on_prepaint({
                let state = state.clone();
                move |bounds, _, cx| state.update(cx, |it, _| it.button = bounds)
            })
            .child(
                div().min_w_0().flex_1().child(
                    print(shown.clone().unwrap_or(self.empty))
                        .quiet()
                        .one_line(),
                ),
            )
            .child(glyph(Glyph::Down, 14., if open { c.ink } else { c.muted }));

        // To the side with room, and no taller than it.
        let window_height = viewport(window).height;
        let wanted = items
            .iter()
            .map(|item| {
                if item.blocked.is_some() {
                    ROW + 40.
                } else {
                    ROW
                }
            })
            .sum::<f32>()
            + 2. * LIP
            + 2.;
        let below = window_height - design(button.bottom()) - GAP - 8.;
        let above = design(button.top()) - GAP - 8.;
        let up = below < wanted.min(TALLEST) && above > below;
        let tallest = TALLEST.min(if up { above } else { below }).max(ROW * 2.);

        // On the window's right half its right edge is the button's, so a list
        // wider than its button stays over the page.
        let right = button.center().x > window.viewport_size().width / 2.;

        let list = open.then(|| {
            let options = items.iter().enumerate().map(|(index, item)| {
                let lit = Some(index) == active;
                let picked = self.chosen == Some(index);
                let choose = choose.clone();
                let mark = mark.clone();
                div()
                    .id(SharedString::from(format!("{}-{}", self.id, item.key)))
                    .test_support()
                    .role(Role::ListBoxOption)
                    .aria_label(item.label.clone())
                    .aria_selected(picked)
                    .aria_position_in_set(index)
                    .when_some(item.blocked.clone(), |it, reason| {
                        it.aria_description(reason)
                    })
                    .when(lit, |it| it.aria_active_descendant())
                    .flex()
                    .items_start()
                    .gap(px(8.))
                    .flex_none()
                    .min_h(px(ROW))
                    .py(px(5.))
                    .pl(px(8.))
                    .pr(px(12.))
                    .rounded(px(CONTROL - 1.))
                    .when(lit && item.blocked.is_none(), |it| it.bg(c.sunk))
                    .when(item.blocked.is_none(), |it| {
                        it.active(|it| it.bg(c.pressed))
                            .on_mouse_move(move |_, _, cx| mark(Some(index), cx))
                            .on_click(move |_, window, cx| choose(index, window, cx))
                    })
                    .child(
                        row(0.)
                            .size(px(16.))
                            .h(px(24.))
                            .flex_none()
                            .when(picked, |it| it.child(glyph(Glyph::Check, 16., c.mark))),
                    )
                    .child(
                        column(0.)
                            .flex_1()
                            .child(
                                sized(theme::BODY)
                                    .text_color(if item.blocked.is_some() {
                                        c.muted
                                    } else {
                                        c.ink
                                    })
                                    .when(picked, |it| it.font_weight(FontWeight::MEDIUM))
                                    .child(print(item.label.clone()).quiet()),
                            )
                            .children(item.blocked.clone().map(|reason| {
                                sized(theme::SMALL)
                                    .max_w(px(320.))
                                    .text_color(c.muted)
                                    .child(print(reason).quiet())
                            })),
                    )
            });
            div()
                .id("list")
                .role(Role::ListBox)
                .aria_label(self.label.clone())
                .aria_size_of_set(items.len())
                .on_mouse_down_out({
                    let set_open = set_open.clone();
                    move |_, _, cx| set_open(false, cx)
                })
                .overflow_y_scroll()
                .track_scroll(&state.read(cx).scroll)
                .flex()
                .flex_col()
                // The button was measured inside its border.
                .min_w(button.size.width + px(2.))
                .max_w(px(440.))
                .max_h(px(tallest))
                .p(px(LIP))
                .rounded(px(CONTROL + LIP - 1.))
                .border(px(1.))
                .border_color(c.line_strong)
                .bg(c.surface)
                .shadow(c.lifted())
                .children(options)
        });

        let popup = Popup::new("popup", button_face)
            .anchor(match (up, right) {
                (false, false) => Anchor::TopLeft,
                (false, true) => Anchor::TopRight,
                (true, false) => Anchor::BottomLeft,
                (true, true) => Anchor::BottomRight,
            })
            .offset(px(GAP));
        let popup = match list {
            Some(list) => popup.content(list),
            None => popup,
        };

        let root = Root::new(self.id)
            .open(open)
            .disabled(off)
            .focus_handle(&focus)
            .accessibility_label(self.label)
            .accessibility_value(shown.unwrap_or_default())
            .on_open_change({
                let set_open = set_open.clone();
                move |open, _, cx| set_open(open, cx)
            })
            .on_confirm({
                let choose = choose.clone();
                move |window, cx| {
                    if let Some(at) = active {
                        choose(at, window, cx);
                    }
                }
            })
            .child(popup);

        // The root hands the arrow keys on after it has opened the list with
        // the first one.
        div()
            .max_w_full()
            .min_w_0()
            .on_action({
                let (items, mark) = (items.clone(), mark.clone());
                move |_: &SelectDown, _, cx| {
                    if open {
                        mark(active.and_then(|at| step(&items, at, true)), cx);
                    }
                }
            })
            .on_action({
                let (items, mark) = (items.clone(), mark.clone());
                move |_: &SelectUp, _, cx| {
                    if open {
                        mark(active.and_then(|at| step(&items, at, false)), cx);
                    }
                }
            })
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                if !open || event.keystroke.modifiers.modified() {
                    return;
                }
                let to = match event.keystroke.key.as_str() {
                    "home" => free(&items).next(),
                    "end" => free(&items).next_back(),
                    key => {
                        // A letter goes to the next item that starts with it.
                        let starts = |at: &usize| {
                            items
                                .get(*at)
                                .is_some_and(|it| it.label.to_lowercase().starts_with(key))
                        };
                        let after = free(&items).filter(|at| Some(*at) > active);
                        match after.chain(free(&items)).find(starts) {
                            Some(at) if key.chars().count() == 1 => Some(at),
                            _ => return,
                        }
                    }
                };
                mark(to, cx);
                cx.stop_propagation();
            })
            .child(root)
    }
}
