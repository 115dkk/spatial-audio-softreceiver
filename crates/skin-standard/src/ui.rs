//! What every page is drawn with: the frame, the palette, how wide the column
//! is, and the handful of text styles.

use std::cell::Cell;
use std::ops::Deref;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClickEvent, Context, Div, Entity, FontWeight, Role, SharedString, Stateful, Window, div,
};
use screen_kit::{Frame, print, px, viewport};
use ssr_types::DirectionId;
use ssr_types::app::Intent;

use crate::glyph::spinner;
use crate::theme::{self, CARD, Theme};
use crate::{Kept, Standard};

/// The column's widest, and the window that has room for things side by side.
const PAGE: f32 = 1040.;
const ROOMY: f32 = 880.;
/// The margin beside the column, in a narrow window and in a roomy one.
const GUTTERS: (f32, f32) = (16., 32.);

/// One render's drawing context. Cheap to clone into handlers.
#[derive(Clone)]
pub struct Ui {
    frame: Frame,
    pub c: Theme,
    /// The page's column, inside the window's gutters.
    pub width: f32,
    /// A window close to its smallest: tighter padding, stacked rows.
    pub narrow: bool,
    /// What the skin's view keeps between renders.
    pub kept: Kept,
    /// The intent in flight has been so for a while.
    pub slow: bool,
    /// How many headings this render has made.
    headings: Rc<Cell<usize>>,
    view: Entity<Standard>,
}

impl Deref for Ui {
    type Target = Frame;

    fn deref(&self) -> &Frame {
        &self.frame
    }
}

impl Ui {
    pub fn new(
        frame: Frame,
        kept: Kept,
        slow: bool,
        view: Entity<Standard>,
        window: &Window,
    ) -> Self {
        let window = viewport(window).width;
        let (least, most) = GUTTERS;
        // The margin grows out of the room a wider window brings, so the
        // column never gets narrower as the window gets wider.
        let gutter = (most - (ROOMY - window) / 2.).clamp(least, most);
        Self {
            c: Theme::of(frame.scheme),
            frame,
            width: (window - 2. * gutter).min(PAGE),
            narrow: window < ROOMY,
            kept,
            slow,
            headings: Rc::default(),
            view,
        }
    }

    /// A card's padding.
    pub fn pad(&self) -> f32 {
        if self.narrow { 20. } else { 24. }
    }

    /// The room inside a card as wide as the page.
    pub fn inner(&self) -> f32 {
        self.width - 2. * self.pad() - 2.
    }

    /// Changes what the skin's own view keeps, which is never the
    /// supervisor's (ADR 0001).
    pub fn keeps<F>(
        &self,
        change: F,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<F>
    where
        F: Fn(&mut Kept) + 'static,
    {
        let view = self.view.clone();
        move |_, _, cx| {
            view.update(cx, |view: &mut Standard, cx: &mut Context<Standard>| {
                change(&mut view.kept);
                cx.notify();
            });
        }
    }

    /// A switch's handler: the intent `make` gives for where it goes.
    pub fn switches<F>(&self, make: F) -> impl Fn(bool, &mut Window, &mut App) + 'static + use<F>
    where
        F: Fn(bool) -> Intent + 'static,
    {
        let screen = self.screen.clone();
        move |on, _, cx| {
            let intent = make(on);
            screen.update(cx, |screen, cx| screen.send(intent, cx));
        }
    }

    /// A select's handler: the intent `make` gives for the place taken.
    pub fn chooses<T: 'static, F>(
        &self,
        items: T,
        make: F,
    ) -> impl Fn(usize, &mut Window, &mut App) + 'static + use<T, F>
    where
        F: Fn(&T, usize) -> Intent + 'static,
    {
        let screen = self.screen.clone();
        move |at, _, cx| {
            let intent = make(&items, at);
            screen.update(cx, |screen, cx| screen.send(intent, cx));
        }
    }

    /// Points a direction out on the map, or stops.
    pub fn points(&self) -> impl Fn(Option<DirectionId>, &mut App) + 'static + use<> {
        let view = self.view.clone();
        move |tone, cx| {
            view.update(cx, |view: &mut Standard, cx: &mut Context<Standard>| {
                view.kept.tone = tone;
                cx.notify();
            });
        }
    }

    pub fn card(&self) -> Div {
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .p(px(self.pad()))
            .rounded(px(CARD))
            .border(px(1.))
            .border_color(self.c.line)
            .bg(self.c.surface)
    }

    /// A hairline between two parts of a card.
    pub fn rule(&self) -> Div {
        div().w_full().h(px(1.)).flex_none().bg(self.c.line)
    }

    /// A page's title.
    pub fn title(&self, text: impl Into<SharedString>) -> Stateful<Div> {
        self.heading(text, 1, theme::TITLE)
    }

    /// A card's title.
    pub fn section(&self, text: impl Into<SharedString>) -> Stateful<Div> {
        self.heading(text, 2, theme::SECTION)
    }

    /// The title of a part of a card.
    pub fn part(&self, text: impl Into<SharedString>) -> Stateful<Div> {
        self.heading(text, 3, theme::BODY)
    }

    fn heading(
        &self,
        text: impl Into<SharedString>,
        level: usize,
        size: (f32, f32),
    ) -> Stateful<Div> {
        let text = text.into();
        // The same words may head two cards; a screen reader tells them apart.
        let number = self.headings.get();
        self.headings.set(number + 1);
        sized(size)
            .id(("heading", number))
            .role(Role::Heading)
            .aria_level(level)
            .aria_label(text.clone())
            .min_w_0()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(self.c.ink)
            .child(print(text).quiet().balance())
    }

    /// A paragraph to be read.
    pub fn body(&self, text: impl Into<SharedString>) -> Div {
        sized(theme::BODY)
            .max_w(px(theme::MEASURE))
            .text_color(self.c.ink)
            .child(print(text).balance())
    }

    /// A quiet line that explains what is next to it. Where it takes several,
    /// none is left with a single word.
    pub fn hint(&self, text: impl Into<SharedString>) -> Div {
        self.muted()
            .max_w(px(theme::MEASURE))
            .child(print(text).balance())
    }

    /// Secondary text.
    pub fn muted(&self) -> Div {
        sized(theme::UI).text_color(self.c.muted)
    }

    /// Facts as rows: a name, `names` wide, and its value.
    pub fn lines(&self, rows: &[(&'static str, String)], names: f32) -> Div {
        let last = rows.len().saturating_sub(1);
        column(0.).children(rows.iter().enumerate().map(|(at, (name, value))| {
            div()
                .flex()
                .items_start()
                .gap(px(16.))
                .py(px(7.))
                .when(at < last, |it| {
                    it.border_b(px(1.)).border_color(self.c.line)
                })
                .child(self.muted().flex_none().w(px(names)).child(print(*name)))
                .child(self.value().flex_1().min_w_0().child(print(value.clone())))
        }))
    }

    /// Buttons side by side, wrapping where they must.
    pub fn actions(&self) -> Div {
        row(12.).flex_wrap()
    }

    /// Something of the page's own under way, beside or under its control,
    /// once it has taken long enough to be told.
    pub fn working(&self, words: &'static str) -> Option<Div> {
        self.slow.then(|| {
            row(8.)
                .child(spinner("working", 16., self.c.mark))
                .child(self.value().child(print(words).one_line()))
        })
    }

    /// Text that is a value, not a sentence.
    pub fn value(&self) -> Div {
        sized(theme::UI).text_color(self.c.ink)
    }
}

/// A box whose text has this size and line height.
pub fn sized((size, line): (f32, f32)) -> Div {
    div().text_size(px(size)).line_height(px(line))
}

/// A row of things side by side, centred on each other.
pub fn row(gap: f32) -> Div {
    div().flex().items_center().gap(px(gap))
}

/// A column of things.
pub fn column(gap: f32) -> Div {
    div().flex().flex_col().min_w_0().gap(px(gap))
}
