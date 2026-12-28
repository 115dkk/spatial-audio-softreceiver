//! The setup face and the closing one (법칙 3). A row of step LEDs with the
//! steps' names, the step's sentences in a printed box with its name on the
//! tab, its facts on spec plates, and its actions as keys. The first step
//! prints both entrances (ADR 0043) with what each receives and needs. The
//! supervisor decides the step; the face explains it and offers the intent
//! that moves it on. After quitting the face prints the closing sentences
//! and every light of the box is dark.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, Role, SharedString, Stateful, div};
use screen_kit::px;
use screen_model::entrance::{
    ENTRANCE_KINDS, entrance_blocked, entrance_gets, entrance_key, entrance_name, entrance_needs,
    entrance_of, step_index, step_labels, switch_target,
};
use screen_model::facts::{driver_rows, platform_rows};
use screen_model::status::endpoint_name;
use ssr_types::app::{EntranceKind, Intent, SetupStep};
use ssr_types::ports::DriverState;

use crate::controls::{discard_row, output_row};
use crate::frame::etched_room;
use crate::parts::{
    BODY, Cap as _, FINE, Glow, LedSize, MKey, SMALL, TITLE, group, hairline, led, rule, say,
    say_centred, spec, spec_long, spec_named, tag,
};
use crate::scope::Scope;
use crate::theme::Tone;

/// The steps: done green, the one at hand white, those ahead dark.
fn steps(scope: &Scope, labels: &[&'static str], at: usize) -> Stateful<Div> {
    let t = scope.t;
    div()
        .id("steps")
        .role(Role::List)
        .aria_label(t.wizard.steps_label)
        .flex()
        .flex_wrap()
        .gap_x(scope.px(30.))
        .gap_y(scope.px(10.))
        .children(labels.iter().enumerate().map(|(index, label)| {
            let (tone, glow) = match index.cmp(&at) {
                std::cmp::Ordering::Less => (Tone::On, Glow::On),
                std::cmp::Ordering::Equal => (Tone::White, Glow::On),
                std::cmp::Ordering::Greater => (Tone::White, Glow::Off),
            };
            let now = index == at;
            div()
                .id(("step", index))
                .role(Role::ListItem)
                .aria_label(*label)
                .when(index < at, |it| it.aria_value(t.wizard.step_done))
                .aria_selected(now)
                .flex()
                .items_center()
                .gap(scope.px(11.))
                .child(led(scope, tone, glow, LedSize::Md))
                .child(crate::parts::plain(
                    scope,
                    SMALL.weight(if now { 700 } else { 500 }).inked(now),
                    *label,
                ))
        }))
}

/// The step's sentences in their box, a hairline between them.
fn legend(scope: &Scope, label: &'static str, sentences: &[&'static str]) -> AnyElement {
    let lines = sentences.iter().enumerate().flat_map(|(index, sentence)| {
        let line = say(scope, BODY, *sentence);
        [(index > 0).then(|| hairline(scope)), Some(line)]
    });
    group(scope, label)
        .children(lines.flatten())
        .into_any_element()
}

/// A momentary key with what it does beside it.
fn key(scope: &Scope, handle: &'static str, label: &'static str, intent: Intent) -> MKey {
    let busy = scope.is_sending(|it| *it == intent);
    MKey::new(scope, handle, label)
        .beside()
        .locked(scope.busy())
        .busy(busy)
        .press(scope.sends(intent))
}

fn keyed(key: MKey) -> AnyElement {
    div().flex().child(key).into_any_element()
}

/// The key that chooses an entrance; one this PC cannot run has its reason
/// in its place.
fn choose(scope: &Scope, kind: EntranceKind, label: &'static str) -> AnyElement {
    match entrance_blocked(scope.t, &scope.snapshot, kind) {
        Some(why) => say(scope, FINE, why).into_any_element(),
        None => keyed(key(
            scope,
            entrance_key(kind),
            label,
            Intent::ChooseEntrance(kind),
        )),
    }
}

/// An entrance at the first step.
fn entrance(scope: &Scope, kind: EntranceKind) -> Stateful<Div> {
    let e = &scope.t.entrance;
    let blocked = entrance_blocked(scope.t, &scope.snapshot, kind).is_some();
    let needs = entrance_needs(scope.t, kind, &scope.snapshot)
        .into_iter()
        .map(SharedString::from)
        .collect();
    group(scope, entrance_name(scope.t, kind))
        .gap(scope.px(16.))
        .children(blocked.then(|| div().flex().child(tag(scope, e.unavailable))))
        .child(spec_long(
            scope,
            [
                (e.gets.into(), vec![entrance_gets(scope.t, kind).into()]),
                (e.needs.into(), needs),
            ],
        ))
        .child(div().flex_1())
        .child(choose(
            scope,
            kind,
            match kind {
                EntranceKind::Driver => e.choose_driver,
                EntranceKind::AppSound => e.choose_app_sound,
            },
        ))
}

fn platform(scope: &Scope) -> Option<AnyElement> {
    let platform = scope.snapshot.platform.as_ref()?;
    Some(facts_plate(
        scope,
        platform_rows(scope.t, platform)
            .into_iter()
            .map(|(name, value)| (name.into(), value.into())),
    ))
}

/// A spec plate of a readable width.
fn facts_plate(
    scope: &Scope,
    rows: impl IntoIterator<Item = (SharedString, SharedString)>,
) -> AnyElement {
    spec(scope, rows).max_w(scope.px(560.)).into_any_element()
}

fn body(scope: &Scope, step: SetupStep, label: &'static str) -> (&'static str, Vec<AnyElement>) {
    let t = scope.t;
    let w = &t.wizard;
    let snapshot = &scope.snapshot;
    let recheck = || keyed(key(scope, "recheck", t.banner.recheck, Intent::Recheck));
    let target = switch_target(t, snapshot);
    let to_apps = || {
        (target == Some(EntranceKind::AppSound))
            .then(|| choose(scope, EntranceKind::AppSound, w.switch_to_app_sound))
    };
    match step {
        SetupStep::Welcome => {
            let blocks =
                ENTRANCE_KINDS.map(|kind| entrance(scope, kind).flex_1().min_w(scope.px(280.)));
            (
                w.welcome_title,
                vec![
                    legend(scope, label, w.welcome_body),
                    div()
                        .id("entrances")
                        .role(Role::Group)
                        .aria_label(t.entrance.label)
                        .flex()
                        .flex_wrap()
                        .items_stretch()
                        .pt(scope.px(8.))
                        .gap(scope.px(20.))
                        .children(blocks)
                        .into_any_element(),
                ],
            )
        }
        SetupStep::Unsupported if target == Some(EntranceKind::Driver) => {
            let mut parts = vec![legend(scope, label, &[w.app_unsupported_body])];
            parts.extend(platform(scope));
            parts.push(choose(scope, EntranceKind::Driver, w.switch_to_driver));
            (w.app_unsupported_title, parts)
        }
        SetupStep::Unsupported => {
            let mut parts = vec![legend(scope, label, &[w.unsupported_body])];
            parts.extend(platform(scope));
            parts.extend(to_apps());
            (w.unsupported_title, parts)
        }
        SetupStep::NotTestSigning => {
            let mut parts = vec![legend(scope, label, &[w.test_signing_body])];
            parts.extend(platform(scope));
            parts.push(recheck());
            if let Some(key) = to_apps() {
                parts.push(hairline(scope).into_any_element());
                parts.push(say(scope, BODY, w.test_signing_other).into_any_element());
                parts.push(key);
            }
            (w.test_signing_title, parts)
        }
        SetupStep::Driver => {
            let again = snapshot.error.is_some()
                || matches!(snapshot.driver, Some(DriverState::Installed { .. }));
            let busy = scope.is_sending(|it| *it == Intent::InstallDriver);
            let name = if again {
                w.driver_reinstall
            } else {
                w.driver_install
            };
            let install = key(scope, "install", name, Intent::InstallDriver)
                .about(Some(w.driver_admin_hint))
                .prints(if busy { w.driver_installing } else { name });
            // The endpoints the driver adds: the name Windows shows, and
            // what each is for.
            let endpoints = spec_named(
                scope,
                t.endpoints
                    .iter()
                    .enumerate()
                    .map(|(index, it)| (endpoint_name(t, index as u16).into(), it.purpose.into())),
            )
            .max_w(scope.px(560.))
            .into_any_element();
            let mut parts = vec![legend(scope, label, &[w.driver_body]), endpoints];
            parts.extend(snapshot.driver.as_ref().map(|driver| {
                facts_plate(
                    scope,
                    driver_rows(t, driver)
                        .into_iter()
                        .map(|(name, value)| (name.into(), value.into())),
                )
            }));
            parts.push(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(scope.px(10.))
                    .child(install)
                    .child(say(scope, FINE, w.driver_admin_hint))
                    .into_any_element(),
            );
            (w.driver_title, parts)
        }
        SetupStep::RebootRequired => (
            w.reboot_title,
            vec![legend(scope, label, &[w.reboot_body]), recheck()],
        ),
        SetupStep::ChooseOutput => (
            w.output_title,
            vec![
                legend(scope, label, &[w.output_body]),
                output_row(scope, "output", scope.width())
                    .pt(scope.px(6.))
                    .into_any_element(),
            ],
        ),
        SetupStep::ChooseDiscard => (
            w.discard_title,
            vec![
                legend(scope, label, &[w.discard_body]),
                discard_row(scope, "discard", None, scope.width())
                    .pt(scope.px(6.))
                    .into_any_element(),
            ],
        ),
    }
}

/// Between the parts of a step.
const GAP: f32 = 16.;

/// The setup page for the supervisor's step.
pub(crate) fn setup(scope: &Scope, step: SetupStep) -> AnyElement {
    let entrance = entrance_of(&scope.snapshot);
    let labels = step_labels(scope.t, entrance);
    let at = step_index(step, entrance);
    let label = labels
        .get(at)
        .copied()
        .unwrap_or(scope.t.wizard.steps_label);
    let (title, parts) = body(scope, step, label);
    div()
        .id("setup")
        .flex_grow_1()
        .flex_shrink_0()
        .pt(scope.px(4.))
        .flex()
        .flex_col()
        .gap(scope.px(GAP))
        .child(steps(scope, labels, at))
        .child(rule(scope))
        .child(
            say(scope, TITLE, title)
                .id("setup-title")
                .role(Role::Heading)
                .pb(scope.px(4.)),
        )
        .children(parts)
        .child(etched_room(scope, GAP))
        .into_any_element()
}

/// After quitting: the closing sentences in the middle of the plate, the
/// signal flow etched under them.
pub(crate) fn quit(scope: &Scope) -> AnyElement {
    let w = &scope.t.wizard;
    div()
        .id("quit")
        .flex_grow_1()
        .flex()
        .flex_col()
        .child(div().flex_1().min_h(px(0.)))
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .items_center()
                .gap(scope.px(12.))
                .text_center()
                .child(say(scope, TITLE, w.quit_title))
                .child(say_centred(scope, BODY, w.quit_body).max_w(scope.px(560.))),
        )
        .child(etched_room(scope, 0.))
        .into_any_element()
}
