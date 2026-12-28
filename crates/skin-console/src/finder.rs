//! The command palette (law 5): every action the frame offers and every place
//! to go to, found by name. A command that cannot run is listed with why.
//!
//! The field is GPUI Kit's, so an input method composes in it as in any
//! other. The list follows the frame while the palette is open; what was
//! typed and which command is marked are the window's own.

use std::rc::Rc;

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::input::{InputEvent, InputState};
use gpui_kit::base::{Dialog, DialogChangeReason, Input};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, Role, ScrollHandle, SharedString, Subscription,
    Window, div,
};
use screen_kit::{print, px, viewport};
use screen_model::Text;

use crate::console::{Console, scrollbar};
use crate::controls::Type;
use crate::draw::Command;
use crate::glyph::Icon;
use crate::theme::{PANEL, Palette, SOFT};

pub(crate) struct Finder {
    input: Entity<InputState>,
    /// The command marked, by its name: the list may change under it.
    marked: Option<SharedString>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    /// Has the keyboard again once the palette closes.
    pub came_from: Option<FocusHandle>,
    _typing: Subscription,
}

/// Lower case and without spaces, so 출력장치 finds 출력 장치.
fn fold(words: &str) -> String {
    words
        .chars()
        .filter(|char| !char.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Every word typed is in the command's label or its group.
fn matches(command: &Command, typed: &str) -> bool {
    let group = command.group.as_deref().unwrap_or_default();
    let words = fold(&format!("{} {group}", command.label));
    typed
        .split_whitespace()
        .all(|word| words.contains(&fold(word)))
}

impl Finder {
    pub(crate) fn new(t: &'static Text, window: &mut Window, cx: &mut Context<Console>) -> Self {
        let came_from = window.focused(cx);
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t.console.palette_input));
        input.update(cx, |input, cx| input.focus(window, cx));
        let typing = cx.subscribe(&input, |console: &mut Console, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                console.typed(cx);
            }
        });
        Self {
            input,
            marked: None,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            came_from,
            _typing: typing,
        }
    }

    pub(crate) fn is_composing(&self, cx: &App) -> bool {
        self.input.read(cx).is_composing()
    }

    /// Something else was typed: the first match is marked.
    fn restart(&mut self) {
        self.marked = None;
        self.scroll.scroll_to_item(0);
    }

    fn found<'a>(&self, commands: &'a [Command], cx: &App) -> Vec<&'a Command> {
        let typed = self.input.read(cx).value();
        commands
            .iter()
            .filter(|command| matches(command, &typed))
            .collect()
    }

    fn at(&self, found: &[&Command]) -> usize {
        self.marked
            .as_ref()
            .and_then(|id| found.iter().position(|command| command.id == *id))
            .unwrap_or(0)
    }

    pub(crate) fn step(&mut self, commands: &[Command], step: isize, cx: &App) {
        let found = self.found(commands, cx);
        if found.is_empty() {
            return;
        }
        let at = (self.at(&found) as isize + step).rem_euclid(found.len() as isize) as usize;
        self.marked = Some(found[at].id.clone());
        self.scroll.scroll_to_item(at);
    }

    pub(crate) fn marked(&self, commands: &[Command], cx: &App) -> Option<Command> {
        let found = self.found(commands, cx);
        found.get(self.at(&found)).map(|command| (*command).clone())
    }

    pub(crate) fn draw(
        &mut self,
        t: &'static Text,
        p: &Rc<Palette>,
        commands: &[Command],
        window: &Window,
        cx: &mut Context<Console>,
    ) -> AnyElement {
        let c = &t.console;
        let height = viewport(window).height;
        let top = (height * 0.1).clamp(16., 72.);
        let found = self.found(commands, cx);
        let at = self.at(&found);
        let count = found.len();
        let options = found
            .into_iter()
            .enumerate()
            .map(|(index, command)| option(command, index, count, index == at, p, cx));
        let options: Vec<AnyElement> = options.collect();
        let console = cx.entity();
        let list = div()
            .id("cn-palette-list")
            .role(Role::ListBox)
            .aria_label(c.palette_title)
            .flex()
            .flex_col()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .p(px(6.))
            .children(options)
            .when(count == 0, |this| {
                this.child(
                    div()
                        .px(px(10.))
                        .py(px(14.))
                        .text_color(p.text_2)
                        .child(print(c.palette_empty)),
                )
            });
        // Tall enough for what is found, up to eight or so, and never past the
        // window's foot with the field and the hint around it.
        let most = (height - top - 108.).clamp(80., 340.);
        let tall = if count == 0 {
            62.
        } else {
            (count as f32 * 38. + 12.).min(most)
        };
        let popup = div()
            .id("cn-finder")
            .test_support()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(640.))
            .occlude()
            .rounded(px(PANEL))
            .border(px(1.))
            .border_color(p.line_strong)
            .bg(p.surface)
            .shadow(p.lift.clone())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .h(px(52.))
                    .px(px(16.))
                    .border_b(px(1.))
                    .border_color(p.line)
                    .child(Icon::Search.draw(p.text_2, px(16.)))
                    .child(
                        div()
                            .id("cn-palette-input")
                            .test_support()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(16.))
                            .line_height(px(24.))
                            .child(Input::new(&self.input)),
                    )
                    .child(key(p, "Esc")),
            )
            .child(
                div()
                    .relative()
                    .h(px(tall))
                    .min_h_0()
                    .child(list)
                    .child(scrollbar(&self.scroll, p)),
            )
            .child(
                div()
                    .px(px(16.))
                    .py(px(8.))
                    .border_t(px(1.))
                    .border_color(p.line)
                    .caption()
                    .text_color(p.text_2)
                    .child(print(c.palette_hint)),
            );
        Dialog::new(cx)
            .focus_handle(self.focus.clone())
            .accessibility_label(c.palette_title)
            .items_start()
            .pt(px(top))
            .px(px(16.))
            .backdrop(div().size_full().bg(p.scrim))
            .popup(popup)
            .on_open_change(move |open, reason, window, cx| {
                // Enter is the marked command's, not the dialog's.
                if open || reason == DialogChangeReason::Confirm {
                    return;
                }
                console.update(cx, |console, cx| console.close_finder(window, cx));
            })
            .into_any_element()
    }
}

fn key(p: &Palette, name: &'static str) -> impl IntoElement {
    div()
        .flex_none()
        .px(px(6.))
        .rounded(px(5.))
        .border(px(1.))
        .border_color(p.line_strong)
        .bg(p.raised)
        .text_color(p.text_2)
        .text_size(px(12.))
        .line_height(px(20.))
        .child(print(name).quiet())
}

fn option(
    command: &Command,
    index: usize,
    count: usize,
    marked: bool,
    p: &Rc<Palette>,
    cx: &mut Context<Console>,
) -> AnyElement {
    let off = command.reason.is_some();
    // Why it cannot run, or what it does where the label does not say.
    let under = command.reason.clone().or_else(|| command.action.clone());
    let said = [
        Some(command.label.clone()),
        command.group.clone(),
        under.clone(),
    ];
    let said: Vec<String> = said
        .into_iter()
        .flatten()
        .map(|words| words.to_string())
        .collect();
    let (run, over) = (command.clone(), command.id.clone());
    div()
        .id(SharedString::from(format!("cmd-{}", command.id)))
        .test_support()
        .role(Role::ListBoxOption)
        .aria_label(said.join(", "))
        .aria_selected(marked)
        .aria_position_in_set(index + 1)
        .aria_size_of_set(count)
        .when(marked, |this| this.aria_active_descendant().bg(p.raised))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.))
        .min_h(px(38.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(SOFT))
        .when(!off, |this| this.cursor_pointer())
        .on_mouse_move(cx.listener(move |console, _, _, cx| console.mark(&over, cx)))
        .on_click(cx.listener(move |console, _, window, cx| {
            console.run(run.clone(), window, cx);
        }))
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .when(off, |this| this.text_color(p.text_2))
                        .child(print(command.label.clone()).quiet()),
                )
                .children(command.reason.clone().map(|reason| {
                    div()
                        .caption()
                        .text_color(p.text_2)
                        .child(print(reason).quiet())
                })),
        )
        .children(
            command
                .group
                .clone()
                .into_iter()
                .chain(command.action.clone().filter(|_| !off))
                .map(|words| {
                    div()
                        .flex_none()
                        .max_w(px(220.))
                        .caption()
                        .text_color(p.text_2)
                        .child(print(words).one_line().quiet())
                }),
        )
        .into_any_element()
}

impl Console {
    fn typed(&mut self, cx: &mut Context<Self>) {
        if let Some(finder) = &mut self.finder {
            finder.restart();
            cx.notify();
        }
    }

    fn mark(&mut self, id: &SharedString, cx: &mut Context<Self>) {
        if let Some(finder) = &mut self.finder
            && finder.marked.as_ref() != Some(id)
        {
            finder.marked = Some(id.clone());
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(label: &'static str, group: Option<&'static str>) -> Command {
        Command {
            id: label.into(),
            label: label.into(),
            group: group.map(Into::into),
            action: None,
            reason: None,
            run: Rc::new(|_, _| {}),
        }
    }

    #[test]
    fn a_command_is_found_by_its_words_and_its_group_whatever_the_spaces() {
        let device = command("출력 장치 선택", Some("출력"));
        assert!(matches(&device, "출력장치"));
        assert!(matches(&device, "선택 출력"));
        assert!(matches(&device, ""));
        assert!(!matches(&device, "프로필"));
        assert!(matches(&command("Turn on", Some("Engine")), "engine TURN"));
    }
}
