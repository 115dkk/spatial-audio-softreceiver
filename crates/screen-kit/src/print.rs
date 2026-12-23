use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId,
    LayoutId, Pixels, Role, ShapedLine, SharedString, Style, TextAlign, TextRun, TextStyle, Window,
    point, px, size,
};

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
}

impl Print {
    /// Leaves it out of the accessibility tree: the text of a control that
    /// already carries it as its label, or decoration.
    pub fn quiet(mut self) -> Self {
        self.id = None;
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
fn words(text: &str) -> Vec<std::ops::Range<usize>> {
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

    fn tracked(&self, text: &str) -> Pixels {
        self.tracking * text.chars().count() as f32
    }

    fn width(&self, text: &str, window: &Window) -> Pixels {
        let text = text.trim_end_matches(' ');
        self.shape(text, None, window).width() + self.tracked(text)
    }
}

/// Splits a paragraph into lines no wider than `limit`.
fn wrap(shaper: &Shaper, paragraph: &str, limit: Pixels, window: &Window) -> Vec<String> {
    // Half a pixel of grace: layout rounds the width it gives back.
    let limit = limit + px(0.5);
    if shaper.width(paragraph, window) <= limit {
        return vec![paragraph.trim_end_matches(' ').to_owned()];
    }
    let mut lines = Vec::new();
    let mut line = 0..0;
    for word in words(paragraph) {
        if shaper.width(&paragraph[line.start..word.end], window) <= limit {
            line.end = word.end;
            continue;
        }
        if !line.is_empty() {
            lines.push(paragraph[line.clone()].trim_end_matches(' ').to_owned());
        }
        line = word;
        // A word wider than the line breaks inside.
        while shaper.width(&paragraph[line.clone()], window) > limit {
            let mut fits = line.start;
            for (offset, char) in paragraph[line.clone()].char_indices() {
                let end = line.start + offset + char.len_utf8();
                if fits > line.start && shaper.width(&paragraph[line.start..end], window) > limit {
                    break;
                }
                fits = end;
            }
            if fits == line.end {
                break;
            }
            lines.push(paragraph[line.start..fits].to_owned());
            line.start = fits;
        }
    }
    if !line.is_empty() {
        lines.push(paragraph[line].trim_end_matches(' ').to_owned());
    }
    lines
}

/// Cuts `line` so that it ends with an ellipsis within `limit`.
fn ellipsis(shaper: &Shaper, line: &str, limit: Pixels, window: &Window) -> String {
    let mut kept = line.to_owned();
    loop {
        let cut = format!("{}…", kept.trim_end());
        if kept.pop().is_none() || shaper.width(&cut, window) <= limit + px(0.5) {
            return cut;
        }
    }
}

impl Print {
    fn lay(&self, shaper: &Shaper, limit: Option<Pixels>, window: &Window) -> Vec<String> {
        let paragraphs = || self.text.split('\n');
        let Some(limit) = limit else {
            return paragraphs()
                .map(|it| it.trim_end_matches(' ').to_owned())
                .collect();
        };
        let at = |limit: Pixels| -> Vec<String> {
            paragraphs()
                .flat_map(|it| wrap(shaper, it, limit, window))
                .collect()
        };
        let mut lines = at(limit);
        if self.balance && lines.len() > 1 && lines.len() < 6 {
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
        if let Some(most) = self.lines {
            if lines.len() > most {
                let rest = lines.split_off(most - 1).join(" ");
                lines.push(ellipsis(shaper, &rest, limit, window));
            } else if let Some(last) = lines.last_mut()
                && shaper.width(last, window) > limit + px(0.5)
            {
                *last = ellipsis(shaper, last, limit, window);
            }
        }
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
    shaper: Rc<Shaper>,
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
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, PrintLayout) {
        let style = window.text_style();
        let rem = window.rem_size();
        let font_size = style.font_size.to_pixels(rem);
        let line_height = window.pixel_snap(style.line_height.to_pixels(font_size.into(), rem));
        let shaper = Rc::new(Shaper {
            style,
            font_size,
            tracking: self.tracking,
        });
        let laid = Rc::new(RefCell::new(Laid::default()));
        let layout = PrintLayout {
            shaper: shaper.clone(),
            line_height,
            laid: laid.clone(),
        };
        let print = self.clone();
        let id =
            window.request_measured_layout(Style::default(), move |known, space, window, _| {
                let limit = known.width.or(match space.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MaxContent => None,
                    AvailableSpace::MinContent if print.lines.is_some() => Some(px(0.)),
                    AvailableSpace::MinContent => Some(
                        words(&print.text)
                            .into_iter()
                            .map(|word| shaper.width(&print.text[word], window))
                            .fold(px(0.), Pixels::max),
                    ),
                });
                let lines = print.lay(&shaper, limit, window);
                let width = lines
                    .iter()
                    .map(|line| shaper.width(line, window))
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
            *laid = Laid {
                limit: Some(width),
                lines: self.lay(&layout.shaper, Some(width), window),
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
        let shaper = &layout.shaper;
        let lip = self.lip.map(|lip| (lip.offset, Some(lip.color)));
        for (row, line) in layout.laid.borrow().lines.iter().enumerate() {
            let free = bounds.size.width - shaper.width(line, window);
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
                for char in line.chars() {
                    let shaped = shaper.shape(char.encode_utf8(&mut [0; 4]), color, window);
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
    use super::words;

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
