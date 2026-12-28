//! What a page is laid out with: panels, rows of label and control, tables
//! and the words that say a state.

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, Hsla, Role, SharedString, div};
use screen_kit::{print, px};
use screen_model::{Tone, Word};

use crate::controls::Type;
use crate::draw::Draw;
use crate::glyph::{lane_mark, tone_glyph};
use crate::theme::{CONTROL, HEAD, INNER, MEASURE, PANEL};

/// The children of a page's scroll area, in order. A section knows its place
/// among them, so the sidebar can scroll to it.
pub(crate) type Items = Vec<AnyElement>;

/// A panel with a heading the sidebar and the palette go to.
pub(crate) struct Panel<'d> {
    d: &'d Draw<'d>,
    id: &'static str,
    title: SharedString,
    lane: Option<u16>,
    beside: Option<AnyElement>,
    aside: Option<AnyElement>,
    lead: Option<SharedString>,
    children: Vec<AnyElement>,
}

impl<'d> Draw<'d> {
    /// `item` is the panel's place among the page's children.
    pub(crate) fn panel(
        &'d self,
        id: &'static str,
        title: impl Into<SharedString>,
        item: usize,
    ) -> Panel<'d> {
        let title = title.into();
        self.file_section(id, title.clone(), item);
        Panel {
            d: self,
            id,
            title,
            lane: None,
            beside: None,
            aside: None,
            lead: None,
            children: Vec::new(),
        }
    }

    pub(crate) fn hint(&self, words: impl Into<SharedString>) -> Div {
        div()
            .max_w(px(MEASURE))
            .caption()
            .text_color(self.p.text_2)
            .child(print(words))
    }

    pub(crate) fn warning(&self, words: impl Into<SharedString>) -> Div {
        self.hint(words).text_color(self.p.warn.ink)
    }

    pub(crate) fn para(&self, words: impl Into<SharedString>) -> Div {
        div().max_w(px(MEASURE)).child(print(words))
    }

    pub(crate) fn muted(&self, words: impl Into<SharedString>) -> Div {
        div().text_color(self.p.text_2).child(print(words))
    }

    pub(crate) fn heading(&self, words: impl Into<SharedString>) -> Div {
        div().strong().child(print(words).balance())
    }

    /// A state in words, with the glyph that says it without its colour.
    pub(crate) fn badge(&self, tone: Tone, words: impl Into<SharedString>) -> Div {
        let tint = self.p.tone(tone);
        pill(tint.ink, tint.fill)
            .child(tone_glyph(tone, tint.ink, px(14.)))
            .child(div().min_w_0().child(print(words)))
    }

    /// A state the supervisor or the model put in words. A sentence does not
    /// go in a pill; it stands beside its glyph.
    pub(crate) fn word(&self, word: &Word) -> Div {
        self.word_within(word, LONGEST)
    }

    /// The same in a narrow column, where a pill holds this many letters.
    pub(crate) fn word_within(&self, word: &Word, letters: usize) -> Div {
        if word.label.chars().count() <= letters {
            return self.badge(word.tone, word.label.clone());
        }
        let ink = match word.tone {
            Tone::Off | Tone::Busy => self.p.text_2,
            tone => self.p.tone(tone).ink,
        };
        div()
            .flex()
            .min_w_0()
            // A column that starts its lines at the left does not bound them.
            .max_w_full()
            .gap(px(4.))
            .caption()
            .text_color(ink)
            .child(
                div()
                    .flex_none()
                    .pt(px(2.5))
                    .child(tone_glyph(word.tone, ink, px(14.))),
            )
            .child(div().min_w_0().child(print(word.label.clone())))
    }

    /// A short note beside a name.
    pub(crate) fn tag(&self, words: impl Into<SharedString>) -> Div {
        div()
            .flex_none()
            .px(px(6.))
            .rounded(px(4.))
            .border(px(1.))
            .border_color(self.p.line_strong)
            .text_size(px(12.))
            .line_height(px(18.))
            .text_color(self.p.text_2)
            .child(print(words))
    }

    /// An input's mark and its name.
    pub(crate) fn lane_name(&self, lane: u16, name: impl Into<SharedString>) -> Div {
        div()
            .flex()
            .gap(px(8.))
            .child(
                div()
                    .flex_none()
                    .pt(px(4.5))
                    .child(lane_mark(&self.p, lane, px(12.))),
            )
            .child(div().min_w_0().child(print(name)))
    }
}

/// The letters of a state that is still read as a mark.
const LONGEST: usize = 28;

pub(crate) fn is_sentence(word: &Word) -> bool {
    word.label.chars().count() > LONGEST
}

pub(crate) fn pill(ink: Hsla, fill: Hsla) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .max_w_full()
        .pl(px(6.))
        .pr(px(9.))
        .py(px(1.))
        .rounded(px(11.))
        .bg(fill)
        .text_color(ink)
        .caption()
        .line_height(px(20.))
}

impl Panel<'_> {
    /// The mark of the input the panel is about.
    pub(crate) fn lane(mut self, lane: u16) -> Self {
        self.lane = Some(lane);
        self
    }

    /// Right after the heading's words.
    pub(crate) fn beside(mut self, beside: impl IntoElement) -> Self {
        self.beside = Some(beside.into_any_element());
        self
    }

    /// At the right of the heading.
    pub(crate) fn aside(mut self, aside: Option<impl IntoElement>) -> Self {
        self.aside = aside.map(IntoElement::into_any_element);
        self
    }

    /// A line under the heading that says what the panel shows.
    pub(crate) fn lead(mut self, lead: impl Into<SharedString>) -> Self {
        self.lead = Some(lead.into());
        self
    }

    pub(crate) fn draw(self) -> AnyElement {
        let d = self.d;
        let p = &d.p;
        let id: SharedString = format!("cn-sec-{}", self.id).into();
        let focus = d.state.section_focus.get(&id).cloned();
        let title = div()
            .id(SharedString::from(format!("{id}:title")))
            .role(Role::Heading)
            .aria_level(2)
            .aria_label(self.title.clone())
            .when_some(focus, |this, focus| this.track_focus(&focus))
            .flex()
            .items_center()
            .min_w_0()
            .gap(px(8.))
            .text_size(px(HEAD))
            .line_height(px(24.))
            .strong()
            .children(self.lane.map(|lane| lane_mark(p, lane, px(14.))))
            .child(div().min_w_0().child(print(self.title).quiet()));
        let head = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .min_h(px(28.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .min_w_0()
                    .gap(px(8.))
                    .child(title)
                    .children(self.beside),
            )
            .children(self.aside);
        div()
            .id(id)
            .test_support()
            .flex()
            .flex_col()
            // As tall as the panel beside it, if there is one.
            .flex_grow(1.)
            .min_w_0()
            .px(px(16.))
            .pt(px(14.))
            .pb(px(16.))
            .gap(px(12.))
            .rounded(px(PANEL))
            .border(px(1.))
            .border_color(p.line)
            .bg(p.surface)
            .shadow(p.shadow.clone())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(head)
                    .children(self.lead.map(|lead| {
                        div()
                            .max_w(px(760.))
                            .caption()
                            .text_color(p.text_2)
                            .child(print(lead).balance())
                    })),
            )
            .children(self.children)
            .into_any_element()
    }
}

impl ParentElement for Panel<'_> {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Rows of a label and what it names, with a line between them.
pub(crate) struct Rows<'d> {
    d: &'d Draw<'d>,
    /// The height of a row's first line, which its label is centred on.
    lead: f32,
    pad: f32,
    label: f32,
    stacked: bool,
    rows: Vec<AnyElement>,
}

impl<'d> Draw<'d> {
    /// A form: controls beside their labels.
    pub(crate) fn form(&'d self) -> Rows<'d> {
        Rows {
            d: self,
            lead: CONTROL,
            pad: 14.,
            label: 190.,
            stacked: !self.room.has_label_column(),
            rows: Vec::new(),
        }
    }

    /// Facts: values beside their labels.
    pub(crate) fn facts(&'d self) -> Rows<'d> {
        Rows {
            lead: 21.,
            pad: 8.,
            label: 160.,
            stacked: false,
            ..self.form()
        }
    }
}

impl Rows<'_> {
    pub(crate) fn row<E: IntoElement>(
        self,
        label: impl Into<SharedString>,
        controls: impl IntoIterator<Item = E>,
    ) -> Self {
        let lead = self.lead;
        self.row_led(label, lead, controls)
    }

    /// A row that begins with something as tall as `lead`: words, not a
    /// control.
    pub(crate) fn row_led<E: IntoElement>(
        mut self,
        label: impl Into<SharedString>,
        lead: f32,
        controls: impl IntoIterator<Item = E>,
    ) -> Self {
        let p = &self.d.p;
        let first = self.rows.is_empty();
        let label = div()
            .flex()
            .items_center()
            .text_color(p.text_2)
            .child(div().min_w_0().child(print(label)));
        let controls = div()
            .flex()
            .flex_col()
            .items_start()
            .min_w_0()
            .gap(px(8.))
            .children(controls);
        let row = div()
            .flex()
            .pt(px(if first { 0. } else { self.pad }))
            .pb(px(self.pad))
            .when(!first, |this| this.border_t(px(1.)).border_color(p.line));
        let row = if self.stacked {
            row.flex_col()
                .gap(px(6.))
                .child(label)
                .child(controls.w_full())
        } else {
            row.gap(px(20.))
                .child(
                    label
                        .flex_none()
                        .w(px(self.label))
                        .min_h(px(lead))
                        .self_start(),
                )
                .child(controls.flex_1())
        };
        self.rows.push(row.into_any_element());
        self
    }

    pub(crate) fn draw(self) -> Div {
        let pad = self.pad;
        // The last row's own space belongs to the panel.
        div().flex().flex_col().mb(px(-pad)).children(self.rows)
    }
}

/// How wide a table's column is. The columns of every row are laid out by
/// themselves, so a column's width never comes from what a cell says.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Col {
    Fixed(f32),
    /// Takes this much of what the fixed columns leave.
    Share(f32),
    /// For figures, which stand at the right.
    Figures(f32),
}

pub(crate) struct Grid {
    pub id: &'static str,
    pub label: SharedString,
    pub cols: Vec<Col>,
    pub head: Vec<SharedString>,
    pub rows: Vec<Line>,
}

/// A table's row.
pub(crate) struct Line {
    pub cells: Vec<AnyElement>,
    /// The row at work or in use.
    pub marked: bool,
}

impl Line {
    pub(crate) fn of(cells: impl IntoIterator<Item = AnyElement>) -> Self {
        Self {
            cells: cells.into_iter().collect(),
            marked: false,
        }
    }

    pub(crate) fn marked(mut self, marked: bool) -> Self {
        self.marked = marked;
        self
    }
}

impl Col {
    fn size<E: Styled>(self, cell: E) -> E {
        match self {
            Self::Fixed(width) => cell.flex_none().w(px(width)),
            Self::Figures(width) => cell.flex_none().w(px(width)).text_right().figures(),
            Self::Share(share) => cell.flex_basis(px(0.)).flex_grow(share).min_w_0(),
        }
    }
}

impl Draw<'_> {
    /// Things of the same kind stand in a table, not in cards (law 6).
    pub(crate) fn grid(&self, grid: Grid) -> AnyElement {
        let p = &self.p;
        let count = grid.rows.len();
        let cols = grid.cols;
        let radius = px(INNER) - px(1.);
        let head = TableHeader::new("head").child(
            TableRow::new("titles", 1)
                .flex()
                .rounded_t(radius)
                .bg(p.raised)
                .caption()
                .strong()
                .text_color(p.text_2)
                .children(grid.head.into_iter().zip(&cols).enumerate().map(
                    |(at, (words, col))| {
                        col.size(TableHead::new(("title", at), at + 1))
                            .px(px(12.))
                            .py(px(8.))
                            .child(print(words))
                    },
                )),
        );
        let rows =
            grid.rows.into_iter().enumerate().map(|(at, line)| {
                TableRow::new(("row", at), at + 2)
                    .flex()
                    .border_t(px(1.))
                    .border_color(p.line)
                    .when(line.marked, |this| {
                        this.bg(p.raised)
                            .when(at + 1 == count, |this| this.rounded_b(radius))
                    })
                    .children(line.cells.into_iter().zip(&cols).enumerate().map(
                        |(at, (cell, col))| {
                            col.size(TableCell::new(("cell", at), at + 1))
                                .px(px(12.))
                                .py(px(9.))
                                .child(cell)
                        },
                    ))
            });
        Table::new(grid.id)
            .accessibility_label(grid.label)
            .row_count(count + 1)
            .column_count(cols.len())
            .rounded(px(INNER))
            .border(px(1.))
            .border_color(p.line)
            .child(head)
            .child(TableBody::new("body").children(rows))
            .into_any_element()
    }
}

/// A cell of plain words.
pub(crate) fn cell(words: impl Into<SharedString>) -> AnyElement {
    // As tall as a badge, so a row's words stand on one line with it.
    div().min_h(px(22.)).child(print(words)).into_any_element()
}

impl Draw<'_> {
    /// A cell with nothing to say steps back from those that say something.
    pub(crate) fn blank(&self, words: impl Into<SharedString>) -> AnyElement {
        div()
            .text_color(self.p.text_2)
            .child(cell(words))
            .into_any_element()
    }

    /// A value, or a dash for none.
    pub(crate) fn maybe(&self, words: Option<impl Into<SharedString>>) -> AnyElement {
        words.map_or_else(|| self.blank("-"), cell)
    }
}

/// Lines one under another in one cell.
pub(crate) fn stack(lines: impl IntoIterator<Item = AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(2.))
        .children(lines.into_iter().map(|line| div().max_w_full().child(line)))
        .into_any_element()
}
