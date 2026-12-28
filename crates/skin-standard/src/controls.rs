//! The skin's buttons, switches, lamps and tags.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::motion::{Transition, transition};
use gpui_kit::base::{Button, Switch, SwitchThumb, SwitchTrack};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, App, ClickEvent, Div, FocusHandle, FontWeight, Hsla, IntoElement, RenderOnce,
    SharedString, Window, div,
};
use screen_kit::{Announce, print, px};
use screen_model::{Tone, Word};

use crate::glyph::{Glyph, glyph, spinner};
use crate::theme::{self, CONTROL, Theme};
use crate::ui::{Ui, column, row, sized};

type Click = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Hover = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type Tip = Rc<dyn Fn(&mut Window, &mut App) -> AnyView>;

/// How a control that sends an intent waits for the one in flight. It takes no
/// press at once, but looks it only when the answer is slow: most come within
/// a frame or two, and a page that dims and clears at every press flickers.
#[derive(Clone, Copy, Debug)]
pub struct Wait {
    pub waits: bool,
    busy: bool,
    slow: bool,
}

impl Wait {
    pub fn off(self) -> bool {
        self.waits && self.busy
    }

    pub fn faint(self) -> bool {
        self.off() && self.slow
    }
}

impl Ui {
    pub fn wait(&self) -> Wait {
        Wait {
            waits: false,
            busy: self.busy(),
            slow: self.slow,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The page's one main action: filled.
    Primary,
    Secondary,
    /// No edge until the pointer is on it, for what stands beside a line.
    Quiet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Size {
    /// In a row of text or a table.
    Small,
    Regular,
    /// The power switch.
    Large,
}

/// A button in the skin's look. It answers the press itself, at once: the
/// pressed colour comes with the button going down, not with the reply.
#[derive(IntoElement)]
pub struct Press {
    id: SharedString,
    label: SharedString,
    c: Theme,
    kind: Kind,
    size: Size,
    wait: Wait,
    disabled: bool,
    /// What it says instead while its own intent is in flight.
    pending: Option<SharedString>,
    /// Turns a spinner over the label instead of changing it, so the button
    /// keeps its width.
    spins: bool,
    /// Fills its cell instead of fitting its label.
    fills: bool,
    /// Its ink instead of the kind's: a count that is a warning.
    ink: Option<Hsla>,
    glyph: Option<Glyph>,
    about: Option<SharedString>,
    row: Option<SharedString>,
    expanded: Option<bool>,
    focus: Option<FocusHandle>,
    on_click: Option<Click>,
    on_hover: Option<Hover>,
    tip: Option<Tip>,
}

impl Ui {
    pub fn press(&self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Press {
        Press {
            id: id.into(),
            label: label.into(),
            c: self.c,
            kind: Kind::Secondary,
            size: Size::Regular,
            wait: self.wait(),
            disabled: false,
            pending: None,
            spins: false,
            fills: false,
            ink: None,
            glyph: None,
            about: None,
            row: None,
            expanded: None,
            focus: None,
            on_click: None,
            on_hover: None,
            tip: None,
        }
    }
}

impl Press {
    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    pub fn quiet(mut self) -> Self {
        self.kind = Kind::Quiet;
        self
    }

    pub fn small(mut self) -> Self {
        self.size = Size::Small;
        self
    }

    pub fn large(mut self) -> Self {
        self.size = Size::Large;
        self
    }

    pub fn fills(mut self) -> Self {
        self.fills = true;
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

    /// Its own intent is in flight: it says `words`, beside a spinner, until
    /// the answer.
    pub fn sending(mut self, sending: bool, words: impl Into<SharedString>) -> Self {
        self.pending = sending.then(|| words.into());
        self
    }

    /// While sending, turns a spinner and tells `words` to a screen reader.
    pub fn spinning(mut self, sending: bool, words: impl Into<SharedString>) -> Self {
        self.spins = true;
        self.sending(sending, words)
    }

    pub fn ink(mut self, ink: Hsla) -> Self {
        self.ink = Some(ink);
        self
    }

    /// A mark after the label.
    pub fn glyph(mut self, glyph: Glyph) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// The line that explains it, for a screen reader.
    pub fn about(mut self, about: Option<impl Into<SharedString>>) -> Self {
        self.about = about.map(Into::into);
        self
    }

    /// What the label leaves to the row it stands in, for who hears it alone.
    pub fn of(mut self, row: impl Into<SharedString>) -> Self {
        self.row = Some(row.into());
        self
    }

    /// It opens and closes something.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// A focus the page keeps, to know when the keyboard is on it.
    pub fn focus(mut self, focus: FocusHandle) -> Self {
        self.focus = Some(focus);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn on_hover(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Rc::new(handler));
        self
    }

    pub fn tip(mut self, tip: impl Fn(&mut Window, &mut App) -> AnyView + 'static) -> Self {
        self.tip = Some(Rc::new(tip));
        self
    }
}

impl RenderOnce for Press {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let c = self.c;
        let busy = self.pending.is_some();
        let off = self.disabled || busy || self.wait.off();
        let faint = !busy && (self.disabled || self.wait.faint());
        // The one being sent keeps its fill; another one that cannot be used
        // now is an outline, so a dimmed fill never reads as a tinted area.
        let filled = self.kind == Kind::Primary && !faint;
        let ink = self.ink.unwrap_or(if filled { c.on_mark } else { c.ink });
        let (height, padding, text) = match self.size {
            Size::Small => (32., 12., theme::UI),
            Size::Regular => (36., 16., theme::BODY),
            Size::Large => (48., 24., theme::SECTION),
        };
        // A cell has little to spare for a long name.
        let padding = if self.fills { 4. } else { padding };
        let shown = match (&self.pending, self.spins) {
            (Some(words), false) => words.clone(),
            _ => self.label.clone(),
        };
        let mut spoken = self.pending.clone().unwrap_or_else(|| self.label.clone());
        if let Some(row) = &self.row {
            spoken = format!("{row}: {spoken}").into();
        }
        // The power switch turns at once: starting takes its time. Of the
        // others most are answered before a spinner could be made out.
        let at_once = self.size == Size::Large;
        let slow = busy && (at_once || self.wait.slow);
        let spins = slow && self.spins;
        // The words that took the label's place have room of their own.
        let turns = slow && !self.spins;

        Button::new(self.id.clone())
            .accessibility_label(spoken)
            .disabled(off)
            .flex_none()
            .when(self.fills, |it| it.w_full())
            .when(self.size == Size::Large, |it| it.min_w(px(112.)))
            .h(px(height))
            .px(px(padding))
            .gap(px(6.))
            .rounded(px(CONTROL))
            .border(px(1.))
            .text_size(px(text.0))
            .line_height(px(text.1))
            .font_weight(if self.size == Size::Large {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .text_color(ink)
            .map(|it| match (self.kind, filled) {
                (_, true) => it.bg(c.mark).border_color(c.mark),
                (Kind::Quiet, _) => it.border_color(gpui_kit::transparent_black()),
                (Kind::Primary, _) => it.bg(c.surface).border_color(c.edge),
                (Kind::Secondary, _) => it.bg(c.surface).border_color(c.line_strong),
            })
            .when(faint, |it| it.opacity(0.5))
            .hover(move |it| {
                if filled {
                    it.bg(c.mark_hover).border_color(c.mark_hover)
                } else {
                    it.bg(c.sunk).border_color(c.edge)
                }
            })
            .active(move |it| {
                if filled {
                    it.bg(c.mark_pressed).border_color(c.mark_pressed)
                } else {
                    it.bg(c.pressed).border_color(c.edge)
                }
            })
            .focus_visible(move |it| it.shadow(c.ring(c.surface)))
            .when_some(self.focus, |it, focus| it.track_focus(&focus))
            .when_some(self.about, |it, about| it.aria_description(about))
            .when_some(self.expanded, |it, expanded| it.aria_expanded(expanded))
            .when_some(self.on_hover, |it, on_hover| {
                it.on_hover(move |over, window, cx| on_hover(over, window, cx))
            })
            .when_some(self.tip, |it, tip| {
                it.tooltip(move |window, cx| tip(window, cx))
            })
            .when_some(self.on_click, |it, on_click| {
                it.on_click(move |event, window, cx| on_click(event, window, cx))
            })
            .relative()
            .child(
                div()
                    .when(spins, |it| it.invisible())
                    .child(print(shown).quiet().one_line()),
            )
            .when(turns, |it| it.child(spinner("turn", 14., ink)))
            .children(self.glyph.map(|mark| glyph(mark, 14., ink)))
            .when(spins, |it| {
                it.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(spinner("turn", 18., ink)),
                )
            })
    }
}

/// The keyboard focus around a round control: [`Theme::ring`]'s two pixels at
/// the same distance, on corners that follow the control's. The control's last
/// child: `border` is its own, `ground` what it stands on.
pub fn halo(c: &Theme, ground: Hsla, border: f32) -> Div {
    let round = || div().rounded_full().border(px(2.));
    round()
        .absolute()
        .inset(px(-4. - border))
        .border_color(c.mark)
        .child(round().size_full().border_color(ground))
}

/// Off is a ring and every other state is filled, so the two differ in more
/// than colour.
pub fn lamp(c: &Theme, tone: Tone, side: f32) -> Div {
    let round = div().flex_none().size(px(side)).rounded_full();
    match tone {
        Tone::Off => round.border(px(1.5)).border_color(c.edge),
        _ => round.bg(c.tone(tone)),
    }
}

impl Ui {
    /// A state: its lamp and its word on one line, or on a few with the lamp
    /// at the first.
    pub fn word(&self, word: &Word, size: (f32, f32)) -> Div {
        self.beside_lamp(word.tone, size, print(word.label.clone()))
    }

    /// The same for whether it is on.
    pub fn power_word(&self, word: &Word, size: (f32, f32)) -> Div {
        self.beside_lamp(word.tone, size, PowerWord::new(&word.label))
    }

    fn beside_lamp(&self, tone: Tone, size: (f32, f32), text: impl IntoElement) -> Div {
        div()
            .flex()
            .items_start()
            .gap(px(8.))
            .min_w_0()
            .text_color(self.c.ink)
            .child(
                row(0.)
                    .flex_none()
                    .h(px(size.1))
                    .child(lamp(&self.c, tone, 8.)),
            )
            .child(sized(size).min_w_0().child(text))
    }

    /// A small mark beside a name: an outline and full ink, never a tint.
    pub fn tag(&self, text: impl Into<SharedString>) -> Div {
        sized(theme::SMALL)
            .flex_none()
            .h(px(22.))
            .px(px(8.))
            .rounded_full()
            .border(px(1.))
            .border_color(self.c.line_strong)
            .text_color(self.c.ink)
            .font_weight(FontWeight::MEDIUM)
            .child(print(text).one_line())
    }

    /// A sentence on the soft ground of its tone: why something cannot play.
    pub fn alarm(&self, tone: Tone, text: impl Into<SharedString>) -> Div {
        sized(theme::UI)
            .px(px(12.))
            .py(px(6.))
            .rounded(px(CONTROL))
            .bg(self.c.soft(tone))
            .text_color(self.c.tone(tone))
            .font_weight(FontWeight::MEDIUM)
            .child(print(text).balance())
    }
}

/// The word for whether it is on. A screen reader says it when it changes
/// where it stands; a page that opens with it has nothing new to tell.
#[derive(IntoElement)]
pub struct PowerWord {
    text: SharedString,
    one_line: bool,
}

impl PowerWord {
    pub fn new(word: &str) -> Self {
        Self {
            text: word.to_owned().into(),
            one_line: false,
        }
    }

    pub fn one_line(mut self) -> Self {
        self.one_line = true;
        self
    }
}

impl RenderOnce for PowerWord {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let first = window.use_keyed_state("power-word", cx, |_, _| Some(self.text.clone()));
        let live = first.update(cx, |first, _| news(first, &self.text));
        div().id("power-word").child(
            print(self.text)
                .announced(live)
                .map(|it| if self.one_line { it.one_line() } else { it }),
        )
    }
}

/// How `now` is told on a page that opened with the word `first`. That is
/// forgotten at the first change, so coming back to it is news as well.
fn news(first: &mut Option<SharedString>, now: &SharedString) -> Announce {
    if first.as_ref() != Some(now) {
        *first = None;
    }
    match first {
        Some(_) => Announce::Off,
        None => Announce::Polite,
    }
}

/// An on/off setting: the words on the left, the switch at the row's end, and
/// the whole row to press.
#[derive(IntoElement)]
pub struct Toggle {
    id: SharedString,
    label: SharedString,
    c: Theme,
    locked: Option<SharedString>,
    hints: Vec<SharedString>,
    on: bool,
    wait: Wait,
    disabled: bool,
    sending: bool,
    on_change: Option<Change>,
}

type Change = Rc<dyn Fn(bool, &mut Window, &mut App)>;

impl Ui {
    pub fn toggle(&self, id: impl Into<SharedString>, label: impl Into<SharedString>) -> Toggle {
        Toggle {
            id: id.into(),
            label: label.into(),
            c: self.c,
            locked: None,
            hints: Vec::new(),
            on: false,
            wait: self.wait(),
            disabled: false,
            sending: false,
            on_change: None,
        }
    }
}

impl Toggle {
    /// It cannot be used, and this is why: the first line, in full ink.
    pub fn locked(mut self, why: Option<impl Into<SharedString>>) -> Self {
        self.locked = why.map(Into::into);
        self.disabled |= self.locked.is_some();
        self
    }

    /// A line under the label.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hints.push(hint.into());
        self
    }

    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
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

    /// Its own change is in flight: it already stands where it goes.
    pub fn sending(mut self, sending: bool) -> Self {
        self.sending = sending;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = self.c;
        let on = self.on;
        let off = self.disabled || self.sending || self.wait.off();
        let faint = !self.sending && (self.disabled || self.wait.faint());
        let key = SharedString::from(format!("{}-focus", self.id));
        let focus = window
            .use_keyed_state(key, cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ring = focus.is_focused(window) && window.last_input_was_keyboard();
        let slide = transition(
            SharedString::from(format!("{}-slide", self.id)),
            if on { 20_f32 } else { 0. },
            Transition::new(Duration::from_millis(120)),
            window,
            cx,
        );
        let on_change = self.on_change;
        Switch::new(self.id)
            .track_focus(&focus)
            .checked(on)
            .disabled(off)
            .accessibility_label(self.label.clone())
            .aria_description(
                (self.locked.iter().chain(&self.hints))
                    .map(SharedString::as_ref)
                    .collect::<Vec<_>>()
                    .join(" "),
            )
            .on_change(move |on, _, window, cx| {
                if let Some(on_change) = &on_change {
                    on_change(on, window, cx);
                }
            })
            .group("toggle")
            .flex()
            .items_start()
            .justify_between()
            .gap(px(24.))
            .child(
                column(2.)
                    .flex_1()
                    .child(
                        sized(theme::BODY)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c.ink)
                            .when(faint, |it| it.opacity(0.5))
                            .child(print(self.label).quiet()),
                    )
                    .children(
                        self.locked
                            .into_iter()
                            .map(|why| (why, c.ink))
                            .chain(self.hints.into_iter().map(|hint| (hint, c.muted)))
                            .map(|(line, ink)| {
                                sized(theme::UI)
                                    .max_w(px(theme::MEASURE))
                                    .text_color(ink)
                                    .child(print(line).quiet().balance())
                            }),
                    ),
            )
            .child(
                SwitchTrack::new("track")
                    .checked(on)
                    .disabled(off)
                    .relative()
                    .mt(px(2.))
                    .flex_none()
                    .w(px(40.))
                    .h(px(20.))
                    .rounded_full()
                    .border(px(1.))
                    .border_color(if on { c.mark } else { c.edge })
                    .bg(if on { c.mark } else { c.surface })
                    .when(faint, |it| it.opacity(0.5))
                    .when(!off, |it| {
                        it.group_hover("toggle", move |it| {
                            if on {
                                it.bg(c.mark_hover).border_color(c.mark_hover)
                            } else {
                                it.bg(c.sunk).border_color(c.ink)
                            }
                        })
                        .group_active("toggle", move |it| {
                            if on {
                                it.bg(c.mark_pressed)
                            } else {
                                it.bg(c.pressed)
                            }
                        })
                    })
                    .child(
                        SwitchThumb::new(on)
                            .absolute()
                            .top(px(2.))
                            .left(px(2. + slide))
                            .size(px(14.))
                            .rounded_full()
                            .bg(if on { c.on_mark } else { c.muted }),
                    )
                    .when(ring, |it| it.child(halo(&c, c.surface, 1.))),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{Announce, news};

    #[test]
    fn the_word_a_page_opens_with_is_not_news_and_every_change_is() {
        let mut first = Some("꺼짐".into());
        for (now, live) in [
            ("꺼짐", Announce::Off),
            ("켜짐", Announce::Polite),
            ("켜짐", Announce::Polite),
            ("꺼짐", Announce::Polite),
        ] {
            assert_eq!(news(&mut first, &now.into()), live, "{now}");
        }
    }
}
