//! Errors and notes on the face (법칙 5): a printed warning field with a red
//! LED, amber for a warning while running, the sentence from Rust and its
//! action as a momentary key. The snapshot's error stands near the top of
//! the face, a refused intent's at its foot. Notes are printed lines, an
//! amber LED by each.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, ElementId, Role, SharedString, div, px};
use screen_kit::model::Band;
use screen_model::Tone as Meaning;
use screen_model::banner::{BannerAction, band};
use ssr_types::app::Phase;

use crate::parts::{Cap as _, FINE, Glow, LedSize, MKey, SMALL, VALUE, led, say};
use crate::scope::Scope;
use crate::theme::Tone;

/// What stands above the face and what stands at its foot. Call it after the
/// face and the box are built: a band leaves out an action they already
/// offer.
pub(crate) fn bands(scope: &Scope) -> (Option<Div>, Option<Div>) {
    let (mut top, mut refused) = (Vec::new(), Vec::new());
    for (index, entry) in scope.errors.iter().enumerate() {
        let field = field(scope, entry, index);
        if entry.kept { &mut top } else { &mut refused }.push(field);
    }
    if !scope.snapshot.notes.is_empty() {
        top.push(notes(scope));
    }
    let stack = |list: Vec<AnyElement>| {
        (!list.is_empty()).then(|| div().flex().flex_col().gap(scope.px(8.)).children(list))
    };
    (stack(top), stack(refused))
}

fn field(scope: &Scope, entry: &Band, index: usize) -> AnyElement {
    let shown = band(&scope.frame, entry, |intent| scope.offers(intent));
    let key: SharedString = format!("banner-{index}").into();
    let control = match shown.action {
        BannerAction::Intent { intent, label } => {
            let busy = scope
                .is_sending(|it| std::mem::discriminant(it) == std::mem::discriminant(&intent));
            Some(
                MKey::new(scope, key, label)
                    .beside()
                    .locked(scope.busy())
                    .busy(busy)
                    .press(scope.sends(intent)),
            )
        }
        // The setup draws no list for this key to open: its own step is the
        // list, or says what else to do.
        BannerAction::ChooseOutput { .. } if matches!(scope.snapshot.phase, Phase::Setup(_)) => {
            None
        }
        BannerAction::ChooseOutput { label } => Some(
            MKey::new(scope, key, label)
                .beside()
                .press(scope.does(|screen, cx| screen.choose_output(cx))),
        ),
        BannerAction::Dismiss { label } => {
            let error = entry.error.clone();
            Some(
                MKey::new(scope, key, label)
                    .beside()
                    .press(scope.does(move |screen, cx| screen.dismiss(&error, cx))),
            )
        }
        BannerAction::Nothing => None,
    };
    let tone = if shown.tone == Meaning::Warning {
        Tone::Wait
    } else {
        Tone::Fault
    };
    // A second one at the same time needs a handle of its own.
    let handle = if index == 0 {
        ElementId::Name("error-band".into())
    } else {
        ElementId::Name(format!("error-band-{index}").into())
    };
    div()
        .id(handle)
        .test_support()
        .role(Role::Alert)
        .aria_label(shown.message.to_owned())
        .flex()
        .items_center()
        .gap(scope.px(14.))
        .pl(scope.px(16.))
        .pr(scope.px(14.))
        .py(scope.px(10.))
        .border_1()
        .border_color(scope.palette.rule)
        .rounded(scope.px(10.))
        .child(led(scope, tone, Glow::On, LedSize::Md))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(scope.px(2.))
                .child(say(scope, VALUE.leading(1.5), shown.message.to_owned()))
                .children(shown.hint.map(|hint| say(scope, FINE, hint))),
        )
        .children(control)
        .into_any_element()
}

fn notes(scope: &Scope) -> AnyElement {
    div()
        .id("notes")
        .test_support()
        .role(Role::List)
        .aria_label(scope.t.banner.notes_label)
        .flex()
        .flex_col()
        .gap(scope.px(6.))
        .children(scope.snapshot.notes.iter().map(|note| {
            div()
                .flex()
                .items_center()
                .gap(scope.px(10.))
                .child(led(scope, Tone::Wait, Glow::On, LedSize::Sm))
                .child(say(scope, SMALL, note.clone()))
        }))
        .into_any_element()
}
