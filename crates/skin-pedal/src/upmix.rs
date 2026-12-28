//! The upmix face (ADR 0035): whether each output kind applies upmixing, then
//! a frame per input: what its upmixer is doing by its LED, which channels
//! it puts out on an indicator strip, the three upmixers as keys with the
//! chosen one lit, the delay it adds, and its VST plugin in one of two card
//! slots with the key that opens the plugin's editor.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, SharedString, Stateful, div, relative};
use screen_kit::px;
use screen_model::Tone as Meaning;
use screen_model::format::one_decimal;
use screen_model::profile::kind_name;
use screen_model::status::endpoint_name;
use screen_model::upmix::{
    choices, delay_hint, editor_open, format_name, pending_label, plugin_dialog, sending_for, state,
};
use ssr_types::app::{
    EndpointUpmixView, Intent, PluginChoice, ProfileKind, UpmixerChoice, UpmixerSetting,
};

use crate::controls::{picks, upmix_switch};
use crate::frame::etched_room;
use crate::output::strip;
use crate::parts::{
    Cap as _, Card, FINE, Glow, KeyRow, LABEL, LEAD, LedSize, MKey, Notes, SMALL, SlotOf, Stop,
    VALUE, blink, group, hairline, led, mark, readout, say, slot, spec,
};
use crate::scope::Scope;
use crate::theme::Tone;

/// The positions the output indicator prints, as a processor's panel does:
/// the 5.1 and 7.1 beds front to back, then the four heights. A channel with
/// another name gets a position of its own after them.
const BED: [&str; 10] = ["L", "C", "R", "LFE", "Ls", "Rs", "Lss", "Rss", "Lrs", "Rrs"];
const HEIGHTS: [&str; 4] = ["Tfl", "Tfr", "Trl", "Trr"];

const fn choice_key(choice: UpmixerChoice) -> &'static str {
    match choice {
        UpmixerChoice::FirstParty => "first_party",
        UpmixerChoice::Plugin => "plugin",
        UpmixerChoice::Off => "off",
    }
}

/// The input's short name, as by its jack.
fn lane_name(scope: &Scope, view: &EndpointUpmixView) -> SharedString {
    let lamps = scope.t.pedal.lamps;
    lamps.get(usize::from(view.endpoint)).map_or_else(
        || endpoint_name(scope.t, view.endpoint).into(),
        |it| (*it).into(),
    )
}

/// What the upmixer is doing: its LED and a short word. A sentence about it,
/// why the sound goes round it or why it stopped, is the legend plate's.
fn doing(scope: &Scope, view: &EndpointUpmixView, notes: &mut Notes) -> Div {
    let line = state(scope.t, &scope.snapshot, view);
    let (tone, glow) = match line.word.tone {
        Meaning::On => (Tone::On, Glow::On),
        Meaning::Off => (Tone::On, Glow::Off),
        Meaning::Busy | Meaning::Warning => (Tone::Wait, Glow::On),
        Meaning::Error => (Tone::Fault, Glow::On),
    };
    let told = matches!(line.word.tone, Meaning::Warning | Meaning::Error);
    let (word, note) = if told {
        (None, Some(line.word.label))
    } else {
        (Some(line.word.label), line.reason.map(str::to_owned))
    };
    let at = note.map(|note| notes.add(tone, glow, Some(lane_name(scope, view)), note));
    let light = led(scope, tone, glow, LedSize::Md);
    div()
        .flex()
        .items_center()
        .gap(scope.px(10.))
        .min_h(scope.px(20.))
        .child(if line.word.tone == Meaning::Busy {
            blink("starting", scope.still, false, light)
        } else {
            light.into_any_element()
        })
        .children(word.map(|word| say(scope, VALUE, word)))
        .children(at.map(|at| mark(scope, None, at)))
}

/// The channels the running upmixer puts out, lit at their positions.
fn outputs(scope: &Scope, view: &EndpointUpmixView) -> Option<Div> {
    let words = state(scope.t, &scope.snapshot, view).outputs?;
    let lit = |name: &str| view.outputs.iter().any(|it| it == name);
    let spots = |names: &[&'static str]| {
        strip(
            scope,
            names
                .iter()
                .map(|name| (SharedString::from(*name), lit(name)))
                .collect::<Vec<_>>(),
        )
    };
    let extra: Vec<_> = view
        .outputs
        .iter()
        .filter(|it| !BED.contains(&it.as_str()) && !HEIGHTS.contains(&it.as_str()))
        .map(|it| (SharedString::from(it.clone()), true))
        .collect();
    Some(
        div()
            .relative()
            .flex()
            .flex_col()
            .gap(scope.px(8.))
            .child(say(scope, LABEL, scope.t.status.output))
            .child(spots(&BED))
            .child(spots(&HEIGHTS))
            .children((!extra.is_empty()).then(|| strip(scope, extra)))
            .child(scope.spoken(words)),
    )
}

/// The three upmixers, the one the choice resolves to lit. With the manual
/// out, what it does is printed in a frame its leader runs down to.
fn upmixer(scope: &Scope, view: &EndpointUpmixView) -> Div {
    let t = scope.t;
    let endpoint = view.endpoint;
    let list = choices(&scope.frame, view);
    let chosen = list.iter().position(|it| it.checked).unwrap_or(0);
    let sending =
        scope.is_sending(|it| matches!(it, Intent::SetUpmixer(set) if set.endpoint == endpoint));
    let caption = list[chosen].body.clone();
    let mut row = KeyRow::new(
        scope,
        format!("upmixer-{endpoint}"),
        format!("{} {}", lane_name(scope, view), t.upmix.choice_label),
    )
    .thirds()
    .locked(scope.busy())
    .sending(sending.then_some(chosen))
    .about(Some(
        [Some(caption.clone()), delay_hint(t, view)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ")
            .into(),
    ));
    for (index, it) in list.into_iter().enumerate() {
        let detail = it
            .blocked
            .or_else(|| (view.choice.is_none() && index == chosen).then_some(t.upmix.default_note));
        let set = UpmixerSetting {
            endpoint,
            choice: it.choice,
        };
        row = row.stop(
            Stop::new(
                format!("upmixer-{endpoint}-{}", choice_key(it.choice)),
                it.name,
                it.checked,
            )
            .off(it.blocked.is_some())
            .about(Some(it.body))
            .press(scope.sends(Intent::SetUpmixer(set))),
            detail.map(Into::into),
        );
    }
    let palette = scope.palette;
    div()
        .flex()
        .flex_col()
        .gap(scope.px(10.))
        .child(say(scope, LABEL, t.upmix.choice_label))
        .child(row)
        .when(scope.manual, |it| {
            it.child(
                div()
                    .relative()
                    .mt(scope.px(8.))
                    .px(scope.px(12.))
                    .py(scope.px(9.))
                    .border(px(1.))
                    .border_color(palette.rule)
                    .rounded(scope.px(6.))
                    .child(say(scope, FINE, caption))
                    .child(
                        div()
                            .absolute()
                            .left(relative((chosen as f32 + 0.5) / 3.))
                            .top(-scope.px(12.))
                            .w(px(1.))
                            .h(scope.px(12.))
                            .bg(palette.rule)
                            .child(
                                div()
                                    .absolute()
                                    .left(-scope.px(2.))
                                    .top(-scope.px(2.))
                                    .size(scope.px(5.))
                                    .rounded_full()
                                    .bg(palette.ink_2),
                            ),
                    ),
            )
        })
}

/// The delay upmixing adds to this input.
fn delay(scope: &Scope, view: &EndpointUpmixView) -> Option<Div> {
    let said = delay_hint(scope.t, view)?;
    let ms = one_decimal(view.latency_ms?);
    Some(
        div()
            .relative()
            .flex()
            .items_center()
            .gap(scope.px(12.))
            .child(say(scope, LABEL, scope.t.status.latency))
            .child(readout(scope, (4, 18.), &ms, scope.t.meters.ms, said)),
    )
}

/// A plugin picked as one file. A `.vst3` path is taken for a bundle's
/// folder, the usual form of a VST 3.
fn is_file(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".dll")
}

/// The VST upmixer's plugin in the slot of its kind, its facts on a spec
/// plate and the key that opens its editor.
fn plugin(scope: &Scope, view: &EndpointUpmixView) -> Vec<Div> {
    let t = scope.t;
    let endpoint = view.endpoint;
    let chosen = view.plugin.as_ref();
    let picked = match scope.sending.as_deref() {
        Some(Intent::ChoosePlugin(choice)) if choice.endpoint == endpoint => {
            Some(is_file(&choice.path.to_string_lossy()))
        }
        _ => None,
    };
    let about: SharedString = [
        chosen
            .is_none()
            .then(|| ssr_i18n::supervisor::choose_plugin_first(t.language)),
        chosen.is_none().then_some(t.upmix.plugin_body),
        picked.is_some().then_some(t.upmix.scanning),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
    .into();
    let one = |key: &'static str, folder: bool| {
        let dialog = plugin_dialog(t, folder);
        slot(
            scope,
            SlotOf {
                key: format!("{key}-{endpoint}").into(),
                label: dialog.title.into(),
                about: about.clone(),
                card: chosen
                    .filter(|it| is_file(&it.path) != folder)
                    .map(|it| Card {
                        name: it.name.clone().into(),
                        path: it.path.clone().into(),
                    }),
                off: false,
                busy: picked == Some(!folder),
                eject: None,
            },
            picks(scope, dialog, move |path| {
                Intent::ChoosePlugin(PluginChoice { endpoint, path })
            }),
        )
    };
    let mut parts = vec![
        say(scope, LABEL, t.upmix.plugin_title),
        div()
            .flex()
            .flex_wrap()
            .gap_x(scope.px(24.))
            .gap_y(scope.px(14.))
            .child(one("plugin-folder", true))
            .child(one("plugin-file", false)),
    ];
    let Some(chosen) = chosen else {
        return parts;
    };
    let mut rows: Vec<(SharedString, SharedString)> = vec![
        (t.upmix.plugin_vendor.into(), chosen.vendor.clone().into()),
        (
            t.upmix.plugin_format.into(),
            format_name(t, chosen.format).into(),
        ),
    ];
    if !view.inputs.is_empty() {
        rows.push((t.upmix.plugin_inputs.into(), view.inputs.join(" ").into()));
    }
    parts.push(spec(scope, rows));
    let open = editor_open(view);
    let busy = sending_for(scope.sending.as_deref()) == Some(endpoint)
        && scope.is_sending(|it| matches!(it, Intent::OpenPluginEditor(_)));
    let label = pending_label(&scope.frame, endpoint)
        .filter(|_| busy)
        .unwrap_or(t.upmix.open_editor);
    let key = MKey::new(scope, format!("plugin-editor-{endpoint}"), label)
        .beside()
        .off(!open)
        .locked(scope.busy())
        .busy(busy)
        .about((!open).then_some(t.upmix.editor_hint));
    parts.push(
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(scope.px(8.))
            .child(if open {
                key.press(scope.sends(Intent::OpenPluginEditor(endpoint)))
            } else {
                key
            })
            .children((!open && scope.manual).then(|| say(scope, FINE, t.upmix.editor_hint))),
    );
    parts
}

fn input(scope: &Scope, view: &EndpointUpmixView, notes: &mut Notes) -> Stateful<Div> {
    let t = scope.t;
    // On two lines in every frame: on one, only the longest would turn and
    // push its frame's parts out of line with the others'.
    let purpose = t.endpoints.get(usize::from(view.endpoint));
    let delay = delay(scope, view);
    group(scope, lane_name(scope, view))
        .gap(scope.px(14.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(scope.px(2.))
                .child(say(scope, VALUE, endpoint_name(t, view.endpoint)))
                .children(purpose.map(|it| say(scope, SMALL, it.purpose))),
        )
        .child(doing(scope, view, notes))
        .children(outputs(scope, view))
        .child(hairline(scope))
        .child(upmixer(scope, view))
        .children(delay.into_iter().flat_map(|delay| [hairline(scope), delay]))
        .when(view.effective == UpmixerChoice::Plugin, |it| {
            it.child(hairline(scope)).children(plugin(scope, view))
        })
}

/// The upmix page.
pub(crate) fn upmix(scope: &Scope) -> AnyElement {
    let t = scope.t;
    let kinds: Vec<Div> = [ProfileKind::Headphones, ProfileKind::Speakers]
        .into_iter()
        .filter_map(|kind| upmix_switch(scope, kind, kind_name(t, kind)))
        .collect();
    let mut notes = Notes::default();
    let gap = 18.;
    let across = if scope.width() < 780. { 2. } else { 3. };
    let column = (scope.width() - gap * (across - 1.)) / across;
    let inputs: Vec<_> = scope
        .snapshot
        .upmix
        .endpoints
        .iter()
        .map(|view| {
            input(scope, view, &mut notes)
                .flex_none()
                .w(scope.px(column.floor()))
        })
        .collect();
    let about = scope.manual.then(|| {
        group(scope, t.upmix.title)
            .child(say(scope, LEAD, t.upmix.intro))
            .child(hairline(scope))
            .child(
                div()
                    .flex()
                    .gap(scope.px(12.))
                    .child(say(scope, LABEL, t.upmix.info_label).flex_none())
                    .child(say(scope, FINE, t.upmix.info_tip)),
            )
    });
    let apply = (!kinds.is_empty()).then(|| {
        group(scope, t.profile.upmix_apply)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_x(scope.px(48.))
                    .gap_y(scope.px(12.))
                    .children(kinds),
            )
            .children(
                scope
                    .manual
                    .then(|| say(scope, FINE, t.profile.upmix_apply_hint)),
            )
    });
    let plate = notes.plate(scope);
    div()
        .id("upmix")
        .flex_grow_1()
        .flex_shrink_0()
        .pt(scope.px(10.))
        .flex()
        .flex_col()
        .gap(scope.px(26.))
        .children(about)
        .children(apply)
        .children(plate)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap_x(scope.px(gap))
                .gap_y(scope.px(26.))
                .children(inputs),
        )
        .child(etched_room(scope, 26.))
        .into_any_element()
}
