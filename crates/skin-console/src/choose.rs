//! A select: a control that says what is chosen and opens the list of what
//! else there is. Every option is also a command, "label: option" (law 5).

use std::rc::Rc;

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::actions::{SelectDown, SelectUp};
use gpui_kit::base::{Popup, Select, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Entity, FocusHandle, IntoElement, MouseButton, Role, ScrollHandle,
    SharedString, Window, div,
};
use screen_kit::{print, px};
use ssr_types::app::Intent;

use crate::console::OWN_KEYS;
use crate::controls::{Type, named};
use crate::draw::{Draw, Run};
use crate::glyph::{Icon, spinner};
use crate::theme::{CONTROL, INNER, Palette, SOFT};

/// One of a select's options.
pub(crate) struct Item {
    /// The end of the option's handle: `<select>-<value>`.
    pub value: SharedString,
    pub label: SharedString,
    /// Why it cannot be chosen; it is still listed.
    pub blocked: Option<SharedString>,
    pub intent: Intent,
}

pub(crate) struct Choice {
    pub key: SharedString,
    pub label: SharedString,
    /// What the label leaves to the row it stands in, for who hears it alone.
    pub about: Option<SharedString>,
    pub items: Vec<Item>,
    /// `None` shows `placeholder`: a value no option has.
    pub current: Option<usize>,
    pub placeholder: Option<&'static str>,
    pub locked: Option<SharedString>,
    /// Fills the cell of a table it stands in.
    pub fills: bool,
}

impl Draw<'_> {
    pub(crate) fn choose(&self, choice: Choice) -> AnyElement {
        let faint = self.is_faint(choice.locked.is_some(), true);
        let reason = self.lock(choice.locked);
        // A change in flight already stands where it goes.
        let sending = choice
            .items
            .iter()
            .position(|item| self.is_sending(|sent| *sent == item.intent));
        let current = sending.or(choice.current);
        let mut options = Vec::with_capacity(choice.items.len());
        for (at, item) in choice.items.into_iter().enumerate() {
            let here = current == Some(at);
            let run = self.sender(item.intent);
            let why = reason
                .clone()
                .or_else(|| item.blocked.clone())
                .or_else(|| here.then(|| self.t.profile.in_use.into()));
            self.command(
                format!("{}-{}", choice.key, item.value),
                format!("{}: {}", choice.label, item.label),
                None,
                why,
                run.clone(),
            );
            options.push(Opt {
                value: item.value,
                label: item.label,
                blocked: item.blocked,
                run,
            });
        }
        Drop {
            key: choice.key,
            label: named(choice.about.as_ref(), &choice.label),
            options,
            current,
            placeholder: choice.placeholder,
            fills: choice.fills,
            locked: reason.is_some(),
            busy: sending.is_some(),
            faint: faint && sending.is_none(),
            p: self.p.clone(),
        }
        .into_any_element()
    }
}

struct Opt {
    value: SharedString,
    label: SharedString,
    blocked: Option<SharedString>,
    run: Run,
}

#[derive(IntoElement)]
struct Drop {
    key: SharedString,
    label: SharedString,
    options: Vec<Opt>,
    current: Option<usize>,
    placeholder: Option<&'static str>,
    fills: bool,
    locked: bool,
    /// Its own change is in flight.
    busy: bool,
    faint: bool,
    p: Rc<Palette>,
}

/// The list's own state: whether it is open and which option Enter takes.
struct Menu {
    open: bool,
    at: usize,
    control: FocusHandle,
    list: FocusHandle,
    scroll: ScrollHandle,
}

impl Menu {
    fn open(&mut self, at: usize) {
        self.open = true;
        self.at = at;
        self.scroll.scroll_to_item(at);
    }
}

fn part(key: &SharedString, name: &str) -> SharedString {
    format!("{key}:{name}").into()
}

/// The next option that can be chosen, going `step` from `from`.
fn next(items: &[bool], from: usize, step: isize) -> usize {
    let count = items.len() as isize;
    (1..=count)
        .map(|n| (from as isize + step * n).rem_euclid(count) as usize)
        .find(|at| items[*at])
        .unwrap_or(from)
}

impl RenderOnce for Drop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            key,
            label,
            options,
            current,
            placeholder,
            fills,
            locked,
            busy,
            faint,
            p,
        } = self;
        let menu = window.use_keyed_state(key.clone(), cx, |_, cx| Menu {
            open: false,
            at: 0,
            control: cx.focus_handle(),
            list: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        });
        let (open, at, control, list, scroll) = {
            let menu = menu.read(cx);
            (
                menu.open && !locked,
                menu.at,
                menu.control.clone(),
                menu.list.clone(),
                menu.scroll.clone(),
            )
        };
        let shown: SharedString = match current {
            Some(at) => options[at].label.clone(),
            None => placeholder.unwrap_or("-").into(),
        };
        let start = current.unwrap_or(0);
        // Locked by what it sent itself, it keeps the keyboard, which would
        // otherwise be nowhere until the answer comes.
        let kept = locked && control.is_focused(window);

        let face = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .h(px(CONTROL))
            .pl(px(12.))
            .pr(px(8.))
            .rounded(px(SOFT))
            .border(px(1.))
            .border_color(if open { p.ink } else { p.control })
            .bg(p.surface)
            .when(faint, |this| this.opacity(0.5))
            .when(!locked, |this| this.hover(|style| style.bg(p.raised)))
            .child(
                div()
                    .flex_grow(1.)
                    .min_w_0()
                    .when(current.is_none(), |this| this.text_color(p.text_2))
                    .child(print(shown.clone()).one_line().quiet()),
            )
            .child(if busy {
                spinner(p.text_2, px(14.))
            } else {
                Icon::Down.draw(p.text_2, px(16.)).into_any_element()
            })
            .when(!locked, |this| {
                let menu = menu.clone();
                // A press outside the open list has closed it by now, so a
                // press on the control leaves it closed.
                this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if open {
                        return;
                    }
                    let list = menu.update(cx, |menu, cx| {
                        menu.open(start);
                        cx.notify();
                        menu.list.clone()
                    });
                    window.focus(&list, cx);
                    window.prevent_default();
                    cx.stop_propagation();
                })
            });

        let popup = Popup::new(part(&key, "popup"), face)
            .offset(px(4.))
            .w_full()
            .when(open, |this| {
                this.content(menu_list(
                    &key, &label, &options, current, &p, &menu, at, &list, &scroll,
                ))
            });

        Select::new(key)
            .open(open)
            .disabled(locked && !kept)
            .focus_handle(&control)
            .map(|this| {
                if kept {
                    this
                } else {
                    this.content_focus_handle(&list)
                }
            })
            .accessibility_label(label)
            .accessibility_value(shown)
            .on_open_change({
                let menu = menu.clone();
                move |open, _, cx| {
                    if locked {
                        return;
                    }
                    menu.update(cx, |menu, cx| {
                        if open {
                            menu.open(start);
                        } else {
                            menu.open = false;
                        }
                        cx.notify();
                    });
                }
            })
            .on_confirm({
                let menu = menu.clone();
                let runs = runs(&options);
                move |window, cx| {
                    if !locked {
                        take(&menu, &runs, current, window, cx);
                    }
                }
            })
            .rounded(px(SOFT))
            .cursor_pointer()
            .map(|this| {
                if fills {
                    this.w_full().max_w(px(320.))
                } else {
                    this.min_w(px(240.)).max_w_full()
                }
            })
            .when(
                control.is_focused(window) && window.last_input_was_keyboard(),
                |this| this.shadow(p.ring()),
            )
            .child(popup)
    }
}

/// Closes the list and chooses the option marked, unless it is chosen
/// already.
fn take(
    menu: &Entity<Menu>,
    runs: &[Option<Run>],
    current: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) {
    let at = menu.read(cx).at;
    let Some(Some(run)) = runs.get(at) else {
        return;
    };
    let control = menu.update(cx, |menu, cx| {
        menu.open = false;
        cx.notify();
        menu.control.clone()
    });
    // The select puts the keyboard in the list once this returns.
    window.defer(cx, move |window, cx| window.focus(&control, cx));
    if current != Some(at) {
        run(window, cx);
    }
}

/// What choosing each option does; nothing for one that cannot be chosen.
fn runs(options: &[Opt]) -> Rc<[Option<Run>]> {
    options
        .iter()
        .map(|item| item.blocked.is_none().then(|| item.run.clone()))
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn menu_list(
    key: &SharedString,
    label: &SharedString,
    options: &[Opt],
    current: Option<usize>,
    p: &Rc<Palette>,
    menu: &Entity<Menu>,
    at: usize,
    list: &FocusHandle,
    scroll: &ScrollHandle,
) -> AnyElement {
    let free: Rc<[bool]> = options.iter().map(|item| item.blocked.is_none()).collect();
    let steps = |to: isize| {
        let (menu, free) = (menu.clone(), free.clone());
        move |cx: &mut App| {
            menu.update(cx, |menu, cx| {
                menu.at = next(&free, menu.at, to);
                menu.scroll.scroll_to_item(menu.at);
                cx.notify();
            });
        }
    };
    let (up, down) = (steps(-1), steps(1));
    let runs = runs(options);
    let items =
        options.iter().enumerate().map(|(index, item)| {
            let marked = index == at;
            let blocked = item.blocked.is_some();
            div()
                .id(SharedString::from(format!("{key}-{}", item.value)))
                .test_support()
                .role(Role::ListBoxOption)
                .aria_label(item.label.clone())
                .aria_selected(current == Some(index))
                .aria_position_in_set(index + 1)
                .aria_size_of_set(options.len())
                .when_some(item.blocked.clone(), |this, why| this.aria_description(why))
                .when(marked, |this| this.aria_active_descendant().bg(p.raised))
                .flex()
                .flex_none()
                .gap(px(8.))
                .px(px(8.))
                .py(px(6.))
                .rounded(px(6.))
                .child(
                    div().flex_none().size(px(14.)).mt(px(3.)).children(
                        (current == Some(index)).then(|| Icon::Done.draw(p.text, px(14.))),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(
                            div()
                                .when(blocked, |this| this.text_color(p.text_3))
                                .child(print(item.label.clone()).quiet()),
                        )
                        .children(item.blocked.clone().map(|reason| {
                            div()
                                .caption()
                                .text_color(p.text_2)
                                .child(print(reason).quiet())
                        })),
                )
                .map(|this| {
                    if blocked {
                        return this.cursor_not_allowed();
                    }
                    let (over, runs, chosen) = (menu.clone(), runs.clone(), menu.clone());
                    this.cursor_pointer()
                        .on_mouse_move(move |_, _, cx| {
                            if over.read(cx).at != index {
                                over.update(cx, |menu, cx| {
                                    menu.at = index;
                                    cx.notify();
                                });
                            }
                        })
                        .on_click(move |_, window, cx| {
                            chosen.update(cx, |menu, _| menu.at = index);
                            take(&chosen, &runs, current, window, cx);
                        })
                })
        });
    let away = menu.clone();
    div()
        .id(part(key, "list"))
        .role(Role::ListBox)
        .aria_label(label.clone())
        .key_context(OWN_KEYS)
        .track_focus(list)
        .track_scroll(scroll)
        .occlude()
        .on_action(move |_: &SelectUp, _, cx| up(cx))
        .on_action(move |_: &SelectDown, _, cx| down(cx))
        .on_mouse_down_out(move |_, _, cx| {
            away.update(cx, |menu, cx| {
                menu.open = false;
                cx.notify();
            });
        })
        .v_flex()
        .min_w(px(240.))
        .max_w(px(400.))
        .max_h(px(320.))
        .overflow_y_scroll()
        .p(px(4.))
        .rounded(px(INNER))
        .border(px(1.))
        .border_color(p.line_strong)
        .bg(p.surface)
        .shadow(p.lift.clone())
        .children(items)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::next;

    #[test]
    fn the_arrows_pass_over_what_cannot_be_chosen() {
        let items = [true, false, true];
        assert_eq!(next(&items, 0, 1), 2);
        assert_eq!(next(&items, 2, 1), 0);
        assert_eq!(next(&items, 0, -1), 2);
        assert_eq!(next(&[false], 0, 1), 0);
    }
}
