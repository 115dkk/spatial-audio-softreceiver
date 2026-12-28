//! Numbered notes and their legend plate (법칙 5). A part's caution or error
//! does not stand beside the part as a sentence: the part has its state's
//! LED and a printed number, and the sentence is printed on the face's plate
//! by the same number, as an equipment panel prints what its lamps mean.

use gpui_kit::prelude::*;
use gpui_kit::{Div, FontWeight, SharedString, Stateful, div};
use screen_kit::{print, px};

use super::led::{Glow, LedSize, led};
use super::print::{FINE, LABEL, Type, VALUE, group, say};
use crate::scope::Scope;
use crate::theme::Tone;

#[derive(Clone, Debug, PartialEq)]
struct Note {
    tone: Tone,
    glow: Glow,
    source: Option<SharedString>,
    sentence: SharedString,
}

/// The notes of one face, numbered in the order its parts take them, which
/// is the order they are read in. Two parts with the same note share its
/// number and its line.
#[derive(Debug, Default)]
pub(crate) struct Notes(Vec<Note>);

impl Notes {
    /// The number of this note. `source` names the part it belongs to.
    pub(crate) fn add(
        &mut self,
        tone: Tone,
        glow: Glow,
        source: Option<SharedString>,
        sentence: impl Into<SharedString>,
    ) -> usize {
        let note = Note {
            tone,
            glow,
            source,
            sentence: sentence.into(),
        };
        let at = self.0.iter().position(|it| *it == note).unwrap_or_else(|| {
            self.0.push(note);
            self.0.len() - 1
        });
        at + 1
    }

    /// The legend plate, or nothing while there is no note.
    pub(crate) fn plate(self, scope: &Scope) -> Option<Stateful<Div>> {
        if self.0.is_empty() {
            return None;
        }
        let rule = scope.palette.rule_2;
        let rows = self.0.into_iter().enumerate().map(|(index, note)| {
            div()
                .flex()
                .items_start()
                .gap(scope.px(10.))
                .py(scope.px(7.))
                .when(index > 0, |it| it.border_t(px(1.)).border_color(rule))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(scope.px(9.))
                        .h(scope.px(18.))
                        .child(number(scope, index + 1))
                        .child(led(scope, note.tone, note.glow, LedSize::Sm)),
                )
                .children(note.source.map(|source| {
                    say(scope, VALUE.leading(1.4), source)
                        .flex_none()
                        .min_w(scope.px(44.))
                }))
                .child(say(scope, FINE, note.sentence).flex_1())
        });
        Some(
            group(scope, scope.t.banner.notes_label)
                .gap(px(0.))
                .pt(scope.px(16.))
                .pb(scope.px(8.))
                .children(rows),
        )
    }
}

const NUMBER: Type = Type::new(10.5, 700);

/// A note's number in its printed ring.
fn number(scope: &Scope, number: usize) -> Div {
    let ink = scope.palette.ink;
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .min_w(scope.px(17.))
        .h(scope.px(17.))
        .px(scope.px(4.))
        .rounded(scope.px(9.))
        .border(px(1.))
        .border_color(ink)
        .child(
            NUMBER
                .leading(1.)
                .set(scope)
                .child(print(number.to_string()).quiet()),
        )
}

/// By the part: its LED, unless its own stands there already, and the
/// number.
pub(crate) fn mark(scope: &Scope, light: Option<(Tone, Glow)>, at: usize) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(scope.px(7.))
        .children(light.map(|(tone, glow)| led(scope, tone, glow, LedSize::Sm)))
        .child(number(scope, at))
}

/// The lamp by a switch that cannot be moved while the engine runs (법칙 3):
/// lit while it is locked, its number pointing at the sentence that says
/// what to turn off.
pub(crate) fn lock_lamp(scope: &Scope, note: Option<usize>) -> Div {
    let lit = note.is_some();
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(scope.px(8.))
        .child(led(scope, Tone::Wait, Glow::lit(lit), LedSize::Sm))
        .child(say(scope, LABEL, scope.t.pedal.lock).font_weight(FontWeight::BOLD))
        .children(note.map(|at| number(scope, at)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_note_is_numbered_once() {
        let mut notes = Notes::default();
        let mut add = |source: Option<&'static str>, words: &'static str| {
            notes.add(Tone::Wait, Glow::On, source.map(Into::into), words)
        };
        assert_eq!(add(None, "first"), 1);
        assert_eq!(add(None, "second"), 2);
        assert_eq!(add(None, "first"), 1);
        // The same words about another part are another note.
        assert_eq!(add(Some("PASS"), "first"), 3);
        assert_eq!(notes.0.len(), 3);
    }
}
