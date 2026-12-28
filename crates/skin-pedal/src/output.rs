//! The status face's output: the LEVEL encoder, the output kind's switch, and
//! what plays where.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, SharedString, div};
use screen_kit::{print, px};
use screen_model::entrance::app_mode;
use screen_model::format::{describe_output_format, describe_output_mode, describe_rate};
use ssr_types::app::{Language, Phase, ProfileKind};
use ssr_types::status::EngineStatus;

use crate::controls::{kind, level};
use crate::parts::{Cap as _, FINE, Glow, IKey, LABEL, LedSize, Type, facts, led, say};
use crate::scope::Scope;
use crate::theme::Tone;

/// What the output in use is called: the BRIR set, the layout or the
/// correction, or profile.toml's name.
fn profile_fact(scope: &Scope) -> (SharedString, AnyElement) {
    let p = &scope.t.profile;
    let profile = &scope.snapshot.profile;
    let name = if profile.from_file {
        p.from_file_tag
    } else if profile.kind == ProfileKind::Headphones {
        p.brir
    } else if profile.speakers.correction.is_some() {
        p.correction_title
    } else {
        p.layout
    };
    (name.into(), words(scope, profile.name.clone()))
}

fn words(scope: &Scope, words: impl Into<SharedString>) -> AnyElement {
    print(words).lip(scope.lip()).into_any_element()
}

/// The device's channels as a strip of indicators: an LED and a printed name
/// per channel, lit for those the output carries. The speakers' in device
/// order, the two ears for headphones; one past those by its number.
fn output_channels(scope: &Scope, engine: &EngineStatus) -> Div {
    let profile = &scope.snapshot.profile;
    let mut names: Vec<SharedString> = if profile.kind == ProfileKind::Speakers {
        let mut channels: Vec<_> = profile.speakers.channels.iter().collect();
        channels.sort_by_key(|it| it.channel);
        channels
            .into_iter()
            .map(|it| it.name.clone().into())
            .collect()
    } else {
        vec!["L".into(), "R".into()]
    };
    for index in names.len()..usize::from(engine.output_channels) {
        names.push((index + 1).to_string().into());
    }
    let carried = if engine.output_rate == 0 {
        0
    } else {
        usize::from(engine.output_channels)
    };
    strip(
        scope,
        names
            .into_iter()
            .enumerate()
            .map(|(index, name)| (name, index < carried)),
    )
}

const SPOT: Type = Type::new(10., 600).quiet().leading(1.2);

/// A channel indicator strip, the kind on a processor's front panel.
pub(crate) fn strip(scope: &Scope, spots: impl IntoIterator<Item = (SharedString, bool)>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .gap_x(scope.px(2.))
        .gap_y(scope.px(8.))
        .children(spots.into_iter().map(|(name, lit)| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(scope.px(4.))
                .min_w(scope.px(22.))
                .child(led(scope, Tone::On, Glow::lit(lit), LedSize::Xs))
                .child(crate::parts::plain(
                    scope,
                    SPOT.weight(if lit { 700 } else { 600 }).inked(lit),
                    name,
                ))
        }))
}

/// The output: the LEVEL encoder, the output kind's switch, and what plays
/// where.
pub(crate) fn output(scope: &Scope, engine: Option<&EngineStatus>, brief: bool) -> Div {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let device: SharedString = snapshot
        .chosen_output
        .as_ref()
        .map_or_else(|| t.status.no_output.into(), |it| it.name.clone().into());
    let names = if t.language == Language::En { 92. } else { 60. };
    let mut rows = vec![profile_fact(scope)];
    if let Some(engine) = engine {
        let rate = if engine.output_rate == 0 {
            "-".to_owned()
        } else {
            describe_rate(engine.output_rate)
        };
        rows.push((t.pedal.device.into(), words(scope, device)));
        rows.push((
            t.meters.output.into(),
            div()
                .relative()
                .flex()
                .flex_col()
                .gap(scope.px(7.))
                .child(print(rate).quiet().lip(scope.lip()))
                .child(output_channels(scope, engine))
                .child(scope.spoken(describe_output_format(t, engine)))
                .into_any_element(),
        ));
        rows.push((
            t.meters.output_mode.into(),
            words(scope, describe_output_mode(t, engine)),
        ));
    }
    let standby = engine.is_none().then(|| plays(scope));
    // A small window shows first where it will play.
    let (first, then) = if brief {
        (standby, None)
    } else {
        (None, standby)
    };
    div()
        .flex()
        .flex_col()
        .min_w(px(0.))
        // Off, where it will play stands here too.
        .gap(scope.px(if engine.is_some() { 16. } else { 12. }))
        .children(first)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(scope.px(8.))
                .child(level(scope, 74., false))
                .child(kind(scope, true)),
        )
        .children(then)
        .child(facts(scope, names, rows))
        .children(
            (engine.is_some() && snapshot.roles_taken && !app_mode(snapshot))
                .then(|| say(scope, FINE, t.status.roles_taken)),
        )
}

const DEVICE: Type = Type::new(17., 700).leading(1.3);

/// Off: the device it will play on, and the key that opens the others.
fn plays(scope: &Scope) -> Div {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let chosen = snapshot.chosen_output.as_ref();
    let open = scope.view.outputs_open;
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(scope.px(5.))
        .child(say(scope, LABEL, t.pedal.standby_device))
        .child(
            DEVICE.inked(chosen.is_some()).set(scope).child(
                print(chosen.map_or_else(
                    || SharedString::from(t.status.no_output),
                    |it| it.name.clone().into(),
                ))
                .lip(scope.lip()),
            ),
        )
        // The device can only be changed while the engine is off, not after
        // it stopped by itself.
        .when(snapshot.phase == Phase::Ready, |it| {
            it.child(
                div().pt(scope.px(6.)).flex().child(
                    IKey::new(scope, "outputs-toggle", t.wizard.outputs_label)
                        .beside()
                        .lit(open)
                        .opens(open)
                        .press(scope.sets(move |view| view.outputs_open = !open)),
                ),
            )
        })
}
