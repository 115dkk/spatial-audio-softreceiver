//! Printed type, frames, rules and plates (법칙 5 and 6). One typeface, IBM
//! Plex Sans KR in 500, 600 and 700 and never Regular, one ink, one crisp
//! lip; size, weight and place make the order.

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Bounds, Div, ElementId, FontWeight, Role, SharedString, Stateful, canvas, div,
    fill, linear_color_stop, linear_gradient, point, relative, size,
};
use screen_kit::{Announce, print, px};

use crate::materials::{drop_shadow, inset_shadow};
use crate::scope::Scope;
use crate::theme::{BLACK, Tint, WHITE};

/// One printed size.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Type {
    size: f32,
    weight: u16,
    leading: f32,
    quiet: bool,
}

impl Type {
    /// # Panics
    /// For a weight under Medium: printing ink is never thin.
    pub(crate) const fn new(size: f32, weight: u16) -> Self {
        assert!(weight >= 500, "printed type is Medium or heavier");
        Self {
            size,
            weight,
            leading: 1.4,
            quiet: false,
        }
    }

    /// In the second ink.
    pub(crate) const fn quiet(self) -> Self {
        Self {
            quiet: true,
            ..self
        }
    }

    pub(crate) const fn leading(self, leading: f32) -> Self {
        Self { leading, ..self }
    }

    pub(crate) const fn weight(self, weight: u16) -> Self {
        assert!(weight >= 500, "printed type is Medium or heavier");
        Self { weight, ..self }
    }

    /// The first ink where a state asks for it.
    pub(crate) const fn inked(self, inked: bool) -> Self {
        Self {
            quiet: self.quiet && !inked,
            ..self
        }
    }

    /// A box whose text is printed in this size.
    pub(crate) fn set(self, scope: &Scope) -> Div {
        let palette = scope.palette;
        div()
            .min_w(px(0.))
            .text_size(scope.type_size(self.size))
            .line_height(scope.type_size((self.size * self.leading).round()))
            .font_weight(FontWeight(f32::from(self.weight)))
            .text_color(if self.quiet {
                palette.ink_2
            } else {
                palette.ink
            })
    }
}

/// A part's short name.
pub(crate) const LABEL: Type = Type::new(11.5, 600).quiet();
/// A quieter line beside a part.
pub(crate) const SMALL: Type = Type::new(12., 500).quiet();
/// A fact's value.
pub(crate) const VALUE: Type = Type::new(13., 600);
/// A jack's name.
pub(crate) const NAME: Type = Type::new(15., 700);
/// A sentence of the manual or of the face.
pub(crate) const FINE: Type = Type::new(12., 500).quiet().leading(1.5);
/// The setup's sentences.
pub(crate) const BODY: Type = Type::new(14., 500).leading(1.6);
/// The first line of a page of the manual.
pub(crate) const LEAD: Type = Type::new(13.5, 500).leading(1.55);
/// The setup's heading.
pub(crate) const TITLE: Type = Type::new(21., 700).leading(1.3);

/// Words in the plate's print.
pub(crate) fn say(scope: &Scope, style: Type, words: impl Into<SharedString>) -> Div {
    style.set(scope).child(print(words).lip(scope.lip()))
}

/// Words a screen reader says by itself, once for as long as they stand
/// under this `id`, whatever is printed before them.
pub(crate) fn tell(
    scope: &Scope,
    style: Type,
    id: impl Into<ElementId>,
    words: impl Into<SharedString>,
    how: Announce,
) -> Stateful<Div> {
    let words = print(words).lip(scope.lip()).announced(how);
    style.set(scope).id(id).child(words)
}

/// Words in the middle of their place, in lines of about the same length.
pub(crate) fn say_centred(scope: &Scope, style: Type, words: impl Into<SharedString>) -> Div {
    let words = print(words).balance().lip(scope.lip());
    style.set(scope).text_center().child(words)
}

/// The print on a control that already says its name to a screen reader.
pub(crate) fn plain(scope: &Scope, style: Type, words: impl Into<SharedString>) -> Div {
    style
        .set(scope)
        .child(print(words).quiet().lip(scope.lip()))
}

/// A short word printed in a thin frame.
pub(crate) fn tag(scope: &Scope, words: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .px(scope.px(4.))
        .py(px(1.))
        .border(px(1.))
        .border_color(scope.palette.rule)
        .rounded(scope.px(3.))
        .child(say(scope, Type::new(10.5, 700), words))
}

/// A printed rule across the face.
pub(crate) fn rule(scope: &Scope) -> Div {
    div().flex_none().w_full().h(px(1.)).bg(scope.palette.rule)
}

/// The hairline between the sections of a group, a heavier tick at its left
/// end.
pub(crate) fn hairline(scope: &Scope) -> Div {
    div()
        .relative()
        .flex_none()
        .w_full()
        .h(px(1.))
        .bg(scope.palette.rule_2)
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(-1.))
                .w(scope.px(14.))
                .h(px(2.))
                .bg(scope.palette.rule),
        )
}

/// A group's name on a knocked-out tab: the ink is the block and the metal
/// shows through the letters, so the letters carry no lip.
fn tab(scope: &Scope, title: impl Into<SharedString>) -> Div {
    div()
        .absolute()
        .left(scope.px(14.))
        .top(-scope.px(10.))
        .px(scope.px(8.))
        .h(scope.px(20.))
        .flex()
        .items_center()
        .rounded(scope.px(3.))
        .bg(scope.palette.ink)
        .text_size(scope.type_size(11.5))
        .line_height(scope.type_size(16.))
        .font_weight(FontWeight::BOLD)
        .text_color(scope.palette.knockout)
        .child(
            print(title)
                .quiet()
                .one_line()
                .tracking(scope.type_size(0.3)),
        )
}

/// A group of parts inside a printed frame, its name on the frame's tab.
pub(crate) fn group(scope: &Scope, title: impl Into<SharedString>) -> Stateful<Div> {
    framed(scope, title.into(), scope.palette.rule)
}

/// A group within a group: the same frame, printed lighter.
pub(crate) fn sub_group(scope: &Scope, title: impl Into<SharedString>) -> Stateful<Div> {
    framed(scope, title.into(), scope.palette.rule_2)
}

fn framed(scope: &Scope, title: SharedString, line: Tint) -> Stateful<Div> {
    div()
        .id(ElementId::Name(title.clone()))
        .role(Role::Group)
        .aria_label(title.clone())
        .relative()
        .flex()
        .flex_col()
        .min_w(px(0.))
        .gap(scope.px(12.))
        .px(scope.px(16.))
        .pt(scope.px(24.))
        .pb(scope.px(16.))
        // Under the tab: an element's own border is painted over its
        // children, and would run through the letters.
        .child(
            div()
                .absolute()
                .inset_0()
                .border(px(1.))
                .border_color(line)
                .rounded(scope.px(12.)),
        )
        .child(tab(scope, title))
}

/// Printed facts in two columns, the names in the narrower.
pub(crate) fn facts(
    scope: &Scope,
    names: f32,
    rows: impl IntoIterator<Item = (SharedString, AnyElement)>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(scope.px(6.))
        .children(rows.into_iter().map(|(name, value)| {
            div()
                .flex()
                .items_start()
                .gap(scope.px(12.))
                .child(
                    say(scope, LABEL, name)
                        .flex_none()
                        .w(scope.px(names))
                        .pt(px(1.)),
                )
                .child(VALUE.set(scope).flex_1().child(value))
        }))
}

/// The dotted leader between a row's name and its value.
fn leader(scope: &Scope) -> Div {
    let tint = scope.palette.rule;
    let dot = scope.px(1.);
    div().flex_1().min_w(scope.px(10.)).h(scope.px(4.)).child(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let mut x = bounds.left();
                // On the window's grid, so leaders under each other line up.
                let step = dot * 3.;
                x = step * (x / step).ceil();
                while x + dot <= bounds.right() {
                    let at = point(x, bounds.top());
                    window.paint_quad(fill(Bounds::new(at, size(dot, dot)), tint));
                    x += step;
                }
            },
        )
        .size_full(),
    )
}

fn spec_frame(scope: &Scope, rows: Vec<Div>) -> Div {
    let palette = scope.palette;
    div()
        .flex()
        .flex_col()
        .border_t(px(1.))
        .border_b(px(1.))
        .border_color(palette.rule)
        .children(rows.into_iter().enumerate().map(|(index, row)| {
            row.when(index > 0, |row| {
                row.border_t(px(1.)).border_color(palette.rule_2)
            })
        }))
}

/// A spec plate: ruled rows, the name left, the value right, a dotted leader
/// printed between.
pub(crate) fn spec(
    scope: &Scope,
    rows: impl IntoIterator<Item = (SharedString, SharedString)>,
) -> Div {
    spec_in(scope, (LABEL, VALUE), rows)
}

/// A spec plate of things by name, what each is for in the quieter print.
pub(crate) fn spec_named(
    scope: &Scope,
    rows: impl IntoIterator<Item = (SharedString, SharedString)>,
) -> Div {
    spec_in(scope, (VALUE, SMALL), rows)
}

fn spec_in(
    scope: &Scope,
    (names, values): (Type, Type),
    rows: impl IntoIterator<Item = (SharedString, SharedString)>,
) -> Div {
    let rows = rows
        .into_iter()
        .map(|(name, value)| {
            div()
                .flex()
                .items_center()
                .gap(scope.px(6.))
                .py(scope.px(5.))
                // A long name turns the line; the value stands whole, up to
                // most of the row.
                .child(say(scope, names, name).flex_initial().min_w(px(0.)))
                .child(leader(scope).mt(scope.px(6.)))
                .child(
                    say(scope, values, value)
                        .flex_none()
                        .max_w(relative(0.7))
                        .text_right(),
                )
        })
        .collect();
    spec_frame(scope, rows)
}

/// A spec plate whose values are sentences, each under its name.
pub(crate) fn spec_long(
    scope: &Scope,
    rows: impl IntoIterator<Item = (SharedString, Vec<SharedString>)>,
) -> Div {
    let rows = rows
        .into_iter()
        .map(|(name, lines)| {
            div()
                .flex()
                .flex_col()
                .gap(scope.px(4.))
                .py(scope.px(8.))
                .child(say(scope, LABEL, name))
                .children(
                    lines
                        .into_iter()
                        .map(|line| say(scope, FINE.inked(true), line)),
                )
        })
        .collect();
    spec_frame(scope, rows)
}

impl Type {
    /// A line's height in the design's lengths.
    pub(crate) const fn height(self) -> f32 {
        self.size * self.leading
    }
}

/// A strip of label-maker tape stuck on the plate, its letters pressed up
/// out of it: for the names this PC gives, not the factory's print.
pub(crate) fn tape(scope: &Scope, words: impl Into<SharedString>) -> Div {
    let palette = scope.palette;
    div()
        .max_w_full()
        .px(scope.px(8.))
        .py(scope.px(3.))
        .rounded(scope.px(2.))
        .bg(linear_gradient(
            180.,
            linear_color_stop(WHITE.mix(0.13, palette.tape), 0.),
            linear_color_stop(BLACK.mix(0.12, palette.tape), 1.),
        ))
        .shadow(vec![
            drop_shadow(0.5, 1.5, 2., palette.cast),
            inset_shadow(
                0.,
                1.,
                0.,
                WHITE.alpha(if palette.dark { 0.7 } else { 0.16 }),
            ),
        ])
        .text_size(scope.type_size(11.5))
        .line_height(scope.type_size(16.))
        .font_weight(FontWeight::BOLD)
        .text_color(palette.tape_ink)
        .child(
            print(words)
                .one_line()
                .tracking(scope.type_size(0.7))
                .lip(screen_kit::Lip {
                    color: if palette.dark { WHITE } else { BLACK }.into(),
                    offset: px(1.),
                }),
        )
}
