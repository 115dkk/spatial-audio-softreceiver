//! Parts more than one face carries: the LEVEL encoder and the output
//! kind's slide switch (status and profile), the rows of output devices and
//! discard outputs (status, settings, setup), and each output kind's upmix
//! switch (profile and upmix).

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Div, SharedString, div};
use screen_kit::FileKind;
use screen_model::entrance::capture_of;
use screen_model::format::{one_decimal, signed};
use screen_model::profile::{
    FileDialog, GAIN_MAX, GAIN_MIN, GAIN_STEP, KINDS, gain, kind_name, upmix_apply, use_blocked,
};
use ssr_types::app::{Intent, OutputChoice, Phase, ProfileKind, SetupStep, UpmixApply};

use crate::frame::open;
use crate::parts::{Cap as _, Encoder, FINE, KeyRow, LABEL, MKey, Slide, Stop, readout, say};
use crate::scope::Scope;

/// Marks an intent a knob sends when it is let go as offered by the face.
fn offers(scope: &Scope, intent: Intent) {
    let _ = scope.sends(intent);
}

/// The LEVEL encoder with its ring and the gain on a readout beside it. The
/// readout follows the knob while it turns; the gain is sent when it is let
/// go.
/// `ends` prints the scale's ends at the ring's.
pub(crate) fn level(scope: &Scope, width: f32, ends: bool) -> Div {
    let t = scope.t;
    let able = open(scope);
    let settled = gain(&scope.frame);
    let value = scope.held.gain.unwrap_or(settled);
    if able {
        offers(scope, Intent::SetGain(settled));
    }
    let said = format!("{} {}", one_decimal(value), t.profile.gain_unit);
    let (pedal, screen) = (scope.pedal.clone(), scope.screen.clone());
    let knob = Encoder {
        scope: scope.clone(),
        key: "gain",
        label: t.profile.gain_label.into(),
        about: scope.manual.then(|| t.pedal.gain_body.into()),
        min: GAIN_MIN,
        max: GAIN_MAX,
        step: GAIN_STEP,
        settled,
        turning: scope.held.gain,
        said: said.clone().into(),
        ring: 15,
        ends: ends.then(|| {
            [GAIN_MIN, GAIN_MAX].map(|end| signed(end).trim_end_matches(".0").to_owned().into())
        }),
        width,
        off: !able,
        locked: scope.busy(),
        busy: scope.is_sending(|it| matches!(it, Intent::SetGain(_))),
        turned: Rc::new(move |to, _, cx| {
            let _ = pedal.update(cx, |pedal, cx| {
                pedal.held.gain = to;
                cx.notify();
            });
        }),
        commit: Rc::new(move |to, _, cx| {
            screen.update(cx, |screen, cx| screen.send(Intent::SetGain(to), cx));
        }),
    };
    div()
        .flex()
        .items_center()
        .gap(scope.px(12.))
        // The ring's own margin, taken back so the knob stands on the column.
        .ml(scope.px(if ends { 4. } else { -8. }))
        .child(knob)
        .child(
            div()
                .flex()
                .flex_col()
                .gap(scope.px(7.))
                .child(say(scope, LABEL, t.status.volume))
                .child(readout(
                    scope,
                    (4, 30.),
                    &signed(value),
                    t.profile.gain_unit,
                    "",
                )),
        )
}

/// The output kind in use as a slide switch. A stop that cannot be taken
/// stays reachable and says why; `why` prints the reason under the switch.
pub(crate) fn kind(scope: &Scope, why: bool) -> Div {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let able = open(scope);
    let sending = match scope.sending.as_deref() {
        Some(Intent::SetProfileKind(kind)) => Some(*kind),
        _ => None,
    };
    let at = sending.unwrap_or(snapshot.profile.kind);
    let blocked = |kind: ProfileKind| use_blocked(t, snapshot, kind);
    let stops = KINDS.map(|kind| {
        let key = match kind {
            ProfileKind::Headphones => "kind-headphones",
            ProfileKind::Speakers => "kind-speakers",
        };
        let stop = Stop::new(key, kind_name(t, kind), kind == at).about(blocked(kind));
        if able && blocked(kind).is_none() {
            stop.press(scope.sends(Intent::SetProfileKind(kind)))
        } else {
            stop
        }
    });
    if able {
        offers(scope, Intent::SetProfileKind(at));
    }
    // One sentence even when both stops are held by the same thing.
    let reason = (able && why)
        .then(|| KINDS.into_iter().find_map(blocked))
        .flatten();
    div()
        .flex()
        .flex_col()
        .gap(scope.px(8.))
        .child(
            Slide::new(scope, "kind", t.profile.output_title, stops)
                .held(!able)
                .locked(scope.busy())
                .busy(sending.is_some()),
        )
        .children(reason.map(|reason| say(scope, FINE, reason)))
}

fn device_row(
    scope: &Scope,
    region: &'static str,
    prefix: &str,
    label: &'static str,
    devices: &[OutputChoice],
    chosen: Option<&OutputChoice>,
    intent: impl Fn(&OutputChoice) -> Intent,
) -> KeyRow {
    let sending = devices
        .iter()
        .position(|it| scope.is_sending(|sent| *sent == intent(it)));
    let mut row = KeyRow::new(scope, region, label)
        .locked(scope.busy())
        .sending(sending);
    for (index, device) in devices.iter().enumerate() {
        let on = chosen.is_some_and(|it| it.id == device.id);
        row = row.stop(
            Stop::new(format!("{prefix}-{index}"), device.name.clone(), on)
                .press(scope.sends(intent(device))),
            None,
        );
    }
    row
}

fn recheck(scope: &Scope, prefix: &str) -> MKey {
    MKey::new(scope, format!("{prefix}-recheck"), scope.t.banner.recheck)
        .beside()
        .locked(scope.busy())
        .busy(scope.is_sending(|it| *it == Intent::Recheck))
        .press(scope.sends(Intent::Recheck))
}

/// The output devices as illuminated keys, the one in use lit
/// (`output-list`), in the `room` there is for them. With none, the sentence
/// and a recheck key.
pub(crate) fn output_row(scope: &Scope, prefix: &str, room: f32) -> Div {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let column = div().flex().flex_col().gap(scope.px(12.));
    if snapshot.outputs.is_empty() {
        return column
            .child(say(scope, FINE, t.wizard.no_outputs))
            .child(div().flex().child(recheck(scope, prefix)));
    }
    column.child(
        device_row(
            scope,
            "output-list",
            prefix,
            t.wizard.outputs_label,
            &snapshot.outputs,
            snapshot.chosen_output.as_ref(),
            |it| Intent::ChooseOutput(it.id.clone()),
        )
        .columns(room),
    )
}

/// The devices that can take the apps' own sound (ADR 0043), the one in use
/// lit (`discard-list`). With none, a recheck key in the setup, whose band
/// has the supervisor's sentence, and the sentence elsewhere. `held` says
/// why the keys cannot be pressed while the engine runs.
pub(crate) fn discard_row(
    scope: &Scope,
    prefix: &str,
    held: Option<&'static str>,
    room: f32,
) -> Div {
    let t = scope.t;
    let capture = capture_of(&scope.snapshot);
    let column = div().flex().flex_col().gap(scope.px(12.));
    if capture.discards.is_empty() {
        return if scope.snapshot.phase == Phase::Setup(SetupStep::ChooseDiscard) {
            column.child(div().flex().child(recheck(scope, prefix)))
        } else {
            column.child(say(scope, FINE, t.entrance.no_discard))
        };
    }
    column.child(
        device_row(
            scope,
            "discard-list",
            prefix,
            t.wizard.discards_label,
            &capture.discards,
            capture.discard.as_ref(),
            |it| Intent::ChooseDiscard(it.id.clone()),
        )
        .columns(room)
        // In use by the engine: the keys are dead and the lit one stays lit.
        .locked(scope.busy() || held.is_some())
        .about(held.map(Into::into)),
    )
}

/// Whether this output kind applies the upmixers (ADR 0035); only while some
/// input's upmixer is on.
pub(crate) fn upmix_switch(
    scope: &Scope,
    kind: ProfileKind,
    label: impl Into<SharedString>,
) -> Option<Div> {
    let t = scope.t;
    let on = upmix_apply(&scope.frame, kind)?;
    let (key, off_key, on_key) = match kind {
        ProfileKind::Headphones => (
            "upmix-apply-headphones",
            "upmix-apply-headphones-off",
            "upmix-apply-headphones-on",
        ),
        ProfileKind::Speakers => (
            "upmix-apply-speakers",
            "upmix-apply-speakers-off",
            "upmix-apply-speakers-on",
        ),
    };
    let label = label.into();
    let stop = |key: &'static str, name: &'static str, to: bool| {
        Stop::new(key, name, on == to)
            .press(scope.sends(Intent::SetUpmixApply(UpmixApply { kind, on: to })))
    };
    let stops = [
        stop(off_key, t.facts.off, false),
        stop(on_key, t.facts.on, true),
    ];
    Some(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(scope.px(14.))
            .child(say(scope, LABEL, label.clone()).min_w(scope.px(44.)))
            .child(
                Slide::new(scope, key, label, stops)
                    .about(Some(t.profile.upmix_apply_hint))
                    .locked(scope.busy())
                    .busy(scope.is_sending(
                        |it| matches!(it, Intent::SetUpmixApply(change) if change.kind == kind),
                    )),
            ),
    )
}

/// Layout names in lines of one family each: ear level only, with heights,
/// the wide 9.1 family, then thirteen channels and more. A family of one
/// joins the line before it, and the names keep their order.
pub(crate) fn families<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<usize> {
    let family = |name: &str| {
        let mut parts = name.split('.');
        let bed: u32 = parts.next().and_then(|it| it.parse().ok()).unwrap_or(0);
        match bed {
            13.. => 3,
            9.. => 2,
            _ => i32::from(parts.count() > 1),
        }
    };
    let mut lines: Vec<(i32, usize)> = Vec::new();
    for name in names {
        match lines.last_mut() {
            Some((last, size)) if *last == family(name) => *size += 1,
            _ => lines.push((family(name), 1)),
        }
    }
    let mut merged: Vec<usize> = Vec::new();
    for (_, size) in lines {
        match merged.last_mut() {
            Some(last) if size == 1 => *last += 1,
            _ => merged.push(size),
        }
    }
    merged
}

/// Asks the shell for a folder or a file and sends what `intent` makes of it.
pub(crate) fn picks(
    scope: &Scope,
    dialog: FileDialog,
    intent: impl Fn(std::path::PathBuf) -> Intent + Clone + 'static,
) -> impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static {
    offers(scope, intent(std::path::PathBuf::new()));
    scope.does(move |screen, cx| {
        let intent = intent.clone();
        match dialog.filter {
            Some(name) => screen.pick_file(
                dialog.title.into(),
                FileKind {
                    name: name.into(),
                    extensions: dialog.extensions,
                },
                intent,
                cx,
            ),
            None => screen.pick_folder(dialog.title.into(), intent, cx),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::families;
    use ssr_types::app::{AsioLayout, SpeakerLayout};

    #[test]
    fn layouts_stand_a_family_a_line() {
        assert_eq!(
            families(SpeakerLayout::ALL.map(SpeakerLayout::name)),
            [5, 4, 3, 4]
        );
        assert_eq!(families(AsioLayout::ALL.map(AsioLayout::name)), [4, 3, 4]);
    }
}
