use std::cell::{Cell, OnceCell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::accesskit::Live;
use gpui_kit::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId,
    LayoutId, Pixels, Role, ShapedLine, SharedString, Style, TextAlign, TextRun, TextStyle, Window,
    point, px, size,
};
use unicode_segmentation::UnicodeSegmentation as _;

thread_local! {
    /// Numbers the prints of one frame, so each has an id of its own in the
    /// accessibility tree without the caller naming every label.
    static NEXT: Cell<u64> = const { Cell::new(0) };
}

pub(crate) fn begin_frame() {
    NEXT.set(0);
}

/// Text in the surrounding text style (font, size, weight, colour and line
/// height come from the parent `div`).
///
/// GPUI's own text breaks a line after any Korean syllable. This one breaks
/// between words, as `word-break: keep-all` does in CSS, and inside a word
/// only when the word alone is wider than the line. Use it for all text that
/// is not a single short word.
pub fn print(text: impl Into<SharedString>) -> Print {
    let id = NEXT.get();
    NEXT.set(id + 1);
    Print {
        id: Some(ElementId::NamedInteger("print".into(), id)),
        text: text.into(),
        lines: None,
        balance: false,
        tracking: px(0.),
        lip: None,
        live: Live::Off,
    }
}

/// The edge of a letter cut into metal: the same glyphs, once more, one crisp
/// step away under the ink (ADR 0046, 법칙 6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lip {
    pub color: Hsla,
    /// Below the glyph when positive.
    pub offset: Pixels,
}

#[derive(Clone, Debug)]
pub struct Print {
    id: Option<ElementId>,
    text: SharedString,
    lines: Option<usize>,
    balance: bool,
    tracking: Pixels,
    lip: Option<Lip>,
    live: Live,
}

impl Print {
    /// Leaves it out of the accessibility tree: the text of a control that
    /// already carries it as its label, or decoration.
    pub fn quiet(mut self) -> Self {
        self.id = None;
        self
    }

    /// A screen reader says it as soon as it appears or changes: `Assertive`
    /// for an error, `Polite` for news that can wait for the end of a sentence.
    /// The role of what holds it (an alert, a status) does not do that.
    ///
    /// Put it alone in an element with an id of its own (a band's, a note's):
    /// that is what tells it from the last one. The other prints are numbered
    /// through the frame, and one more above would make this a new text.
    pub fn announced(mut self, live: Live) -> Self {
        self.id = Some(ElementId::Name("announced".into()));
        self.live = live;
        self
    }

    /// One line, cut with an ellipsis when it does not fit.
    pub fn one_line(self) -> Self {
        self.at_most(1)
    }

    /// At most `lines` lines; the last is cut with an ellipsis.
    pub fn at_most(mut self, lines: usize) -> Self {
        self.lines = Some(lines.max(1));
        self
    }

    /// Lines of about the same length, for headings and short notes.
    pub fn balance(mut self) -> Self {
        self.balance = true;
        self
    }

    /// Extra space after every letter. For short labels.
    pub fn tracking(mut self, tracking: impl Into<Pixels>) -> Self {
        self.tracking = tracking.into();
        self
    }

    pub fn lip(mut self, lip: Lip) -> Self {
        self.lip = Some(lip);
        self
    }

    pub fn maybe_lip(mut self, lip: Option<Lip>) -> Self {
        self.lip = lip;
        self
    }
}

/// Where a line may end after the byte before `index`.
fn ends_word(text: &str, index: usize) -> bool {
    matches!(
        text[..index].chars().next_back(),
        Some(' ' | '-' | '/' | '\\')
    )
}

/// The byte ranges between places where a line may end.
fn words(text: &str) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut start = 0;
    for (index, char) in text.char_indices() {
        // A run of spaces stays with the word before it.
        if index > start && char != ' ' && ends_word(text, index) {
            words.push(start..index);
            start = index;
        }
    }
    words.push(start..text.len());
    words
}

/// Shapes in one text style.
#[derive(Debug)]
struct Shaper {
    style: TextStyle,
    font_size: Pixels,
    tracking: Pixels,
}

impl Shaper {
    fn run(&self, len: usize, color: Option<Hsla>) -> TextRun {
        let mut run = self.style.to_run(len);
        if let Some(color) = color {
            run.color = color;
        }
        run
    }

    fn shape(&self, text: &str, color: Option<Hsla>, window: &Window) -> ShapedLine {
        let text = SharedString::from(text.to_owned());
        let run = self.run(text.len(), color);
        window
            .text_system()
            .shape_line(text, self.font_size, &[run], None)
    }

    fn width(&self, text: &str, window: &Window) -> Pixels {
        let text = text.trim_end_matches(' ');
        let letters = match self.tracking {
            Pixels::ZERO => 0,
            _ => text.graphemes(true).count(),
        };
        self.shape(text, None, window).width() + self.tracking * letters as f32
    }
}

/// A paragraph, shaped once however often it is laid out.
#[derive(Debug)]
struct Paragraph {
    /// Its place in the text.
    range: Range<usize>,
    /// Where each letter begins, in the text and on the line, and the end. A
    /// letter is what a reader takes for one: an accent or a joined emoji is
    /// never cut from its base.
    stops: Vec<(usize, Pixels)>,
}

impl Paragraph {
    fn new(shaper: &Shaper, text: &str, range: Range<usize>, window: &Window) -> Self {
        let part = &text[range.clone()];
        let line = shaper.shape(part, None, window);
        let mut glyphs: Vec<(usize, Pixels)> = line
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter().map(|it| (it.index, it.position.x)))
            .collect();
        glyphs.sort_by_key(|(index, _)| *index);
        let mut glyphs = glyphs.into_iter().peekable();
        let mut stops = Vec::with_capacity(part.len() + 1);
        for (index, _) in part.grapheme_indices(true) {
            while glyphs.next_if(|(at, _)| *at < index).is_some() {}
            let x = glyphs.peek().map_or(line.width(), |(_, x)| *x);
            stops.push((range.start + index, x));
        }
        stops.push((range.end, line.width()));
        for (letter, (_, x)) in stops.iter_mut().enumerate() {
            *x += shaper.tracking * letter as f32;
        }
        Self { range, stops }
    }

    fn stop(&self, index: usize) -> usize {
        self.stops
            .partition_point(|(at, _)| *at < index)
            .min(self.stops.len() - 1)
    }

    /// The width of a part of `text`, without the spaces it ends with.
    fn width(&self, text: &str, part: Range<usize>) -> Pixels {
        let end = part.start + text[part.clone()].trim_end_matches(' ').len();
        self.stops[self.stop(end)].1 - self.stops[self.stop(part.start)].1
    }

    /// The end of what fits of `part`, at least one letter.
    fn fits(&self, part: Range<usize>, limit: Pixels) -> usize {
        let from = self.stop(part.start);
        let start = self.stops[from].1;
        let more = self.stops[from + 1..].partition_point(|(_, x)| *x - start <= limit);
        self.stops[from + more.max(1)].0.min(part.end)
    }

    /// Adds its lines, each no wider than `limit`, until there are more than
    /// `most`.
    fn wrap(&self, text: &str, limit: Pixels, most: usize, lines: &mut Vec<Range<usize>>) {
        // Half a pixel of grace: layout rounds the width it gives back.
        let limit = limit + px(0.5);
        let mut line = self.range.start..self.range.start;
        for word in words(&text[self.range.clone()]) {
            let mut word = self.range.start + word.start..self.range.start + word.end;
            if self.width(text, line.start..word.end) <= limit {
                line.end = word.end;
                continue;
            }
            if !line.is_empty() {
                lines.push(line);
            }
            // A word wider than the line breaks inside.
            while lines.len() <= most && self.width(text, word.clone()) > limit {
                let fits = self.fits(word.clone(), limit);
                if fits == word.end {
                    break;
                }
                lines.push(word.start..fits);
                word.start = fits;
            }
            line = word;
            if lines.len() > most {
                return;
            }
        }
        lines.push(line);
    }
}

/// Cuts `line` so that it ends with an ellipsis within `limit`.
fn ellipsis(shaper: &Shaper, line: &str, limit: Pixels, window: &Window) -> String {
    let room = limit + px(0.5) - shaper.width("…", window);
    let whole = Paragraph::new(shaper, line, 0..line.len(), window);
    let kept = whole.stops.partition_point(|(_, x)| *x <= room);
    let end = whole.stops[kept.saturating_sub(1)].0;
    format!("{}…", line[..end].trim_end())
}

/// A text in one style and its paragraphs, shaped when first asked for.
#[derive(Debug)]
struct Shaped {
    shaper: Shaper,
    print: Print,
    paragraphs: OnceCell<Vec<Paragraph>>,
}

impl Shaped {
    fn paragraphs(&self, window: &Window) -> &[Paragraph] {
        self.paragraphs.get_or_init(|| {
            let text = &self.print.text;
            let mut start = 0;
            text.split('\n')
                .map(|it| {
                    let range = start..start + it.len();
                    start = range.end + 1;
                    Paragraph::new(&self.shaper, text, range, window)
                })
                .collect()
        })
    }

    /// The width under which a word would break.
    fn widest_word(&self, window: &Window) -> Pixels {
        let text = &self.print.text;
        self.paragraphs(window)
            .iter()
            .flat_map(|it| {
                words(&text[it.range.clone()]).into_iter().map(|word| {
                    it.width(text, it.range.start + word.start..it.range.start + word.end)
                })
            })
            .fold(px(0.), Pixels::max)
    }

    fn lay(&self, limit: Option<Pixels>, window: &Window) -> Vec<String> {
        let text: &str = &self.print.text;
        let words_of = |part: Range<usize>| text[part].trim_end_matches(' ').to_owned();
        let Some(limit) = limit else {
            return text
                .split('\n')
                .map(|it| it.trim_end_matches(' ').to_owned())
                .collect();
        };
        let paragraphs = self.paragraphs(window);
        let most = self.print.lines.unwrap_or(usize::MAX);
        let at = |limit: Pixels| {
            let mut lines = Vec::new();
            for paragraph in paragraphs {
                if lines.len() <= most {
                    paragraph.wrap(text, limit, most, &mut lines);
                }
            }
            lines
        };
        let mut lines = at(limit);
        if self.print.balance && (2..6).contains(&lines.len()) && lines.len() <= most {
            // The narrowest width that still makes as many lines.
            let (mut low, mut high) = (limit * 0.5, limit);
            while high - low > px(2.) {
                let middle = (low + high) * 0.5;
                if at(middle).len() > lines.len() {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            lines = at(high);
        }
        let mut cut = None;
        if lines.len() > most {
            cut = Some(text[lines[most - 1].start..].replace('\n', " "));
            lines.truncate(most - 1);
        }
        let mut lines: Vec<String> = lines.into_iter().map(words_of).collect();
        if self.print.lines.is_some() {
            // One letter alone may be wider than the line.
            cut =
                cut.or_else(|| lines.pop_if(|it| self.shaper.width(it, window) > limit + px(0.5)));
        }
        lines.extend(cut.map(|it| ellipsis(&self.shaper, &it, limit, window)));
        lines
    }
}

#[derive(Debug, Default)]
struct Laid {
    limit: Option<Pixels>,
    lines: Vec<String>,
}

/// What `request_layout` hands on: the style it saw and the last measure.
#[derive(Debug)]
pub struct PrintLayout {
    shaped: Rc<Shaped>,
    line_height: Pixels,
    laid: Rc<RefCell<Laid>>,
}

impl Element for Print {
    type RequestLayoutState = PrintLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn a11y_role(&self) -> Option<Role> {
        self.id.is_some().then_some(Role::Label)
    }

    fn write_a11y_info(&self, node: &mut gpui_kit::accesskit::Node) {
        node.set_value(self.text.to_string());
        if self.live != Live::Off {
            node.set_live(self.live);
        }
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, PrintLayout) {
        let mut style = window.text_style();
        style.font_features = crate::fonts::kerned(&style.font_features);
        let rem = window.rem_size();
        let font_size = style.font_size.to_pixels(rem);
        let line_height = window.pixel_snap(style.line_height.to_pixels(font_size.into(), rem));
        let shaped = Rc::new(Shaped {
            shaper: Shaper {
                style,
                font_size,
                tracking: self.tracking,
            },
            print: self.clone(),
            paragraphs: OnceCell::new(),
        });
        let laid = Rc::new(RefCell::new(Laid::default()));
        let layout = PrintLayout {
            shaped: shaped.clone(),
            line_height,
            laid: laid.clone(),
        };
        let id =
            window.request_measured_layout(Style::default(), move |known, space, window, _| {
                let limit = known.width.or(match space.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MaxContent => None,
                    AvailableSpace::MinContent if shaped.print.lines.is_some() => Some(px(0.)),
                    AvailableSpace::MinContent => Some(shaped.widest_word(window)),
                });
                let lines = shaped.lay(limit, window);
                let width = lines
                    .iter()
                    .map(|line| shaped.shaper.width(line, window))
                    .fold(px(0.), Pixels::max);
                let measured = size(
                    known.width.unwrap_or(width.ceil()),
                    line_height * lines.len() as f32,
                );
                *laid.borrow_mut() = Laid { limit, lines };
                measured
            });
        (id, layout)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut PrintLayout,
        window: &mut Window,
        _: &mut App,
    ) {
        let mut laid = layout.laid.borrow_mut();
        // Taffy may give another width than the last one it asked about.
        let width = bounds.size.width;
        if laid.limit != Some(width) {
            let mut lines = layout.shaped.lay(Some(width), window);
            // It rounds that width too, by less than a pixel. What fitted
            // before must not take a line more than there is room for.
            let rows = (bounds.size.height / layout.line_height).round() as usize;
            if lines.len() > rows {
                let before = layout.shaped.lay(Some(width + px(1.)), window);
                if before.len() <= rows {
                    lines = before;
                }
            }
            *laid = Laid {
                limit: Some(width),
                lines,
            };
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut PrintLayout,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let shaper = &layout.shaped.shaper;
        let lip = self.lip.map(|lip| (lip.offset, Some(lip.color)));
        for (row, line) in layout.laid.borrow().lines.iter().enumerate() {
            let free = (bounds.size.width - shaper.width(line, window)).max(px(0.));
            let left = match shaper.style.text_align {
                TextAlign::Left => px(0.),
                TextAlign::Center => free * 0.5,
                TextAlign::Right => free,
            };
            let origin = bounds.origin + point(left, layout.line_height * row as f32);
            // The lip first, so the ink lies over it.
            for (offset, color) in lip.into_iter().chain([(px(0.), None)]) {
                let origin = origin + point(px(0.), offset);
                if self.tracking == px(0.) {
                    let shaped = shaper.shape(line, color, window);
                    // A glyph the atlas has no room for is left out.
                    let _ = shaped.paint(
                        origin,
                        layout.line_height,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                    continue;
                }
                let mut x = px(0.);
                for letter in line.graphemes(true) {
                    let shaped = shaper.shape(letter, color, window);
                    let _ = shaped.paint(
                        origin + point(x, px(0.)),
                        layout.line_height,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                    x += shaped.width() + self.tracking;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::accesskit::{Live, Node, Role};
    use gpui_kit::prelude::*;

    use super::{begin_frame, print, words};

    #[test]
    fn only_what_is_announced_is_live_and_it_stays_the_same_text() {
        let node = |print: &super::Print| {
            let mut node = Node::new(Role::Label);
            print.write_a11y_info(&mut node);
            node
        };
        begin_frame();
        let error = print("끊김").announced(Live::Assertive);
        let _one_more_above = print("알림");
        let again = print("끊김").announced(Live::Assertive);
        assert_eq!(node(&error).live(), Some(Live::Assertive));
        assert_eq!(error.id(), again.id());
        assert_eq!(node(&print("상태")).live(), None);
        assert_ne!(print("상태").id(), print("상태").id());
    }

    #[test]
    fn a_line_ends_between_korean_words() {
        let text = "이 채널 수에  맞는 Hi-Fi C:\\a";
        let words: Vec<_> = words(text).into_iter().map(|word| &text[word]).collect();
        assert_eq!(
            words,
            ["이 ", "채널 ", "수에  ", "맞는 ", "Hi-", "Fi ", "C:\\", "a"]
        );
    }

    #[test]
    fn a_no_break_space_holds_a_number_and_its_unit() {
        let text = "지연 12.4\u{a0}ms";
        assert_eq!(words(text).len(), 2);
    }

    #[test]
    fn an_empty_text_is_one_empty_line() {
        assert_eq!(words("").len(), 1);
    }
}
