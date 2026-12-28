//! The profile face (ADR 0034). The output kind in use is the slide switch;
//! which kind's settings stand on the face is only seen, two illuminated
//! keys lit on the kind shown. Headphones: the BRIR set's two card slots, a
//! folder's and a file's. Speakers: the sixteen layouts as keys, the SECS 2R
//! correction's slot, and the device's channels as a patch strip. On the
//! right the LEVEL encoder, the map, and a key per direction for the test
//! signal.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, ElementId, KeyDownEvent, Role, SharedString, Stateful, div};
use screen_kit::px;
use screen_model::profile::{
    KINDS, LAYOUTS, brir_dialog, channel_table, correction_dialog, kind_name, layout_hint,
    layout_locked, profile_tab,
};
use ssr_types::app::{Intent, ProfileKind, SpeakerLayout};

use crate::controls::{families, kind, level, picks, upmix_switch};
use crate::frame::etched_room;
use crate::map::{DENSE, angles, directions, said, sound_map};
use crate::parts::{
    Cap as _, Card, FINE, Glow, IKey, KeyRow, LedSize, MKey, Mark, SlotOf, Stop, Type, VALUE,
    group, hairline, led, say, say_centred, slot, spec, sub_group, tag,
};
use crate::scope::Scope;
use crate::theme::Tone;

const fn name(kind: ProfileKind) -> &'static str {
    match kind {
        ProfileKind::Headphones => "headphones",
        ProfileKind::Speakers => "speakers",
    }
}

/// What a change needs to say first: the file that decides, or that it takes
/// some seconds while the engine runs.
fn warns(scope: &Scope) -> Option<&'static str> {
    screen_model::profile::change_hint(scope.t, &scope.snapshot)
}

/// The two keys that choose whose settings stand on the face. The slide
/// switch above says which kind is in use.
fn kinds(scope: &Scope, open: ProfileKind) -> Div {
    let t = scope.t;
    let keys = KINDS.into_iter().map(|kind| {
        let used = kind == scope.snapshot.profile.kind;
        IKey::new(
            scope,
            format!("profile-tab-{}", name(kind)),
            kind_name(t, kind),
        )
        .tab(kind == open)
        .about(used.then_some(t.profile.in_use))
        .lit(kind == open)
        .press(scope.sets(move |view| view.profile_tab = Some(kind)))
    });
    let screen = scope.screen.clone();
    div().child(
        div()
            .id("profile-tabs")
            .role(Role::TabList)
            .aria_label(t.profile.output_title)
            .flex()
            .gap(scope.px(24.))
            // Either arrow shows the other kind: it sends nothing.
            .on_key_down(move |event: &KeyDownEvent, _, cx| {
                if matches!(event.keystroke.key.as_str(), "left" | "right") {
                    cx.stop_propagation();
                    let other = KINDS[usize::from(open == KINDS[0])];
                    screen.update(cx, |screen, cx| {
                        screen.view(|view| view.profile_tab = Some(other), cx);
                    });
                }
            })
            .children(keys),
    )
}

/// The BRIR set in either of two slots: a folder of files or one WAV.
/// Putting one in replaces the other.
fn headphones(scope: &Scope) -> Vec<AnyElement> {
    let t = scope.t;
    let profile = &scope.snapshot.profile;
    let sending = match scope.sending.as_deref() {
        Some(Intent::ImportBrir(path)) => Some(is_wav(&path.to_string_lossy())),
        _ => None,
    };
    let set = profile.headphones.brir.as_deref();
    let about = [
        Some(t.profile.brir_body),
        sending.is_some().then_some(t.profile.importing),
        warns(scope),
    ];
    let about: SharedString = about
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
        .into();
    let one = |key: &'static str, folder: bool| {
        slot(
            scope,
            SlotOf {
                key: key.into(),
                label: brir_dialog(t, folder).title.into(),
                about: about.clone(),
                card: set.filter(|it| is_wav(it) != folder).map(Card::of),
                off: profile.from_file,
                busy: sending == Some(!folder),
                eject: None,
            },
            picks(scope, brir_dialog(t, folder), Intent::ImportBrir),
        )
    };
    let mut parts = vec![
        div()
            .flex()
            .flex_wrap()
            .gap(scope.px(24.))
            .child(one("brir-folder", true))
            .child(one("brir-file", false))
            .into_any_element(),
    ];
    if scope.manual {
        parts.push(say(scope, FINE, t.profile.brir_body).into_any_element());
    }
    parts.extend(apply(scope, ProfileKind::Headphones));
    parts
}

fn is_wav(path: &str) -> bool {
    path.len() >= 4
        && path.is_char_boundary(path.len() - 4)
        && path[path.len() - 4..].eq_ignore_ascii_case(".wav")
}

/// This kind's upmix switch, with what it does when the manual is out.
fn apply(scope: &Scope, kind: ProfileKind) -> Vec<AnyElement> {
    let Some(switch) = upmix_switch(scope, kind, scope.t.profile.upmix_apply) else {
        return Vec::new();
    };
    let mut parts = vec![
        hairline(scope).into_any_element(),
        switch.into_any_element(),
    ];
    if scope.manual {
        parts.push(say(scope, FINE, scope.t.profile.upmix_apply_hint).into_any_element());
    }
    parts
}

/// The layout the speakers use while no correction is in the slot: sixteen
/// keys, a family a line, in columns.
fn layout(scope: &Scope) -> Stateful<Div> {
    let t = scope.t;
    let speakers = &scope.snapshot.profile.speakers;
    let plate = sub_group(scope, t.profile.layout);
    let Some(current) = speakers.layout else {
        // A speaker profile.toml lays the speakers out in its own way.
        return plate.child(say(scope, FINE, t.profile.layout_from_file));
    };
    let sending = match scope.sending.as_deref() {
        Some(Intent::SetSpeakerLayout(layout)) => Some(*layout),
        _ => None,
    };
    let chosen = sending.unwrap_or(current);
    let hint = layout_hint(&scope.frame);
    let off = layout_locked(&scope.snapshot);
    let mut row = KeyRow::new(scope, "speaker-layout", t.profile.layout)
        .small()
        .lines(families(LAYOUTS.map(SpeakerLayout::name)), 58.)
        .about(hint.or(warns(scope)).map(Into::into))
        .locked(scope.busy())
        .sending(sending.and_then(|it| LAYOUTS.iter().position(|other| *other == it)));
    for layout in LAYOUTS {
        row = row.stop(
            Stop::new(
                format!("speaker-layout-{}", layout.name()),
                layout.name(),
                layout == chosen,
            )
            .off(off)
            .press(scope.sends(Intent::SetSpeakerLayout(layout))),
            None,
        );
    }
    plate
        // The columns are wider than the keys in them; the first key stands
        // on the plate's edge like everything else.
        .child(div().ml(-scope.px(12.)).child(row))
        // "Applying" is the blinking key's to show.
        .children(
            hint.filter(|_| sending.is_none())
                .map(|hint| say(scope, FINE, hint)),
        )
}

/// The SECS 2R correction in a slot, with the key that takes it out.
fn correction(scope: &Scope) -> Stateful<Div> {
    let t = scope.t;
    let profile = &scope.snapshot.profile;
    let current = profile.speakers.correction.as_ref();
    let importing = scope.is_sending(|it| matches!(it, Intent::ImportCorrection(_)));
    let clearing = scope.is_sending(|it| *it == Intent::ClearCorrection);
    let about = [
        Some(t.profile.correction_body),
        importing.then_some(t.profile.importing),
        clearing.then_some(t.profile.applying),
        warns(scope),
    ];
    let eject = current.map(|_| {
        MKey::new(scope, "correction-clear", t.profile.correction_clear)
            .small()
            .beside()
            .mark(Mark::Eject)
            .off(profile.from_file)
            .locked(scope.busy())
            .busy(clearing)
            .about(warns(scope))
            .press(scope.sends(Intent::ClearCorrection))
            .into_any_element()
    });
    let dialog = correction_dialog(t);
    sub_group(scope, t.profile.correction_title)
        .child(slot(
            scope,
            SlotOf {
                key: "correction-import".into(),
                label: dialog.filter.unwrap_or(dialog.title).into(),
                about: about
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .into(),
                card: current.map(|it| Card::of(&it.path)),
                off: profile.from_file,
                busy: importing || clearing,
                eject,
            },
            picks(scope, dialog, Intent::ImportCorrection),
        ))
        .children(current.map(|it| {
            spec(
                scope,
                [(t.profile.correction_name.into(), it.title.clone().into())],
            )
        }))
        .children(
            scope
                .manual
                .then(|| say(scope, FINE, t.profile.correction_body)),
        )
}

const NUMBER: Type = Type::new(12., 600).quiet();

/// What each of the device's channels plays, as the patch strip printed by a
/// processor's outputs: its number, an LED, the speaker. The LED is lit
/// while the engine plays through that channel.
fn channels(scope: &Scope) -> Stateful<Div> {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let carried = scope
        .engine
        .as_deref()
        .filter(|it| {
            scope.is_running()
                && snapshot.profile.kind == ProfileKind::Speakers
                && it.output_rate != 0
        })
        .map_or(0, |it| u32::from(it.output_channels));
    let rows: Vec<Div> = channel_table(t, snapshot)
        .into_iter()
        .map(|row| {
            div()
                .flex()
                .items_center()
                .gap(scope.px(10.))
                .h(scope.px(26.))
                .border_b(px(1.))
                .border_color(scope.palette.rule_2)
                .child(
                    say(scope, NUMBER, row.channel.to_string())
                        .w(scope.px(18.))
                        .text_right(),
                )
                .child(led(
                    scope,
                    Tone::On,
                    Glow::lit(row.channel <= carried),
                    LedSize::Xs,
                ))
                .child(say(scope, VALUE, row.name.to_owned()).flex_none())
                .children(row.tag.map(|it| tag(scope, it)))
        })
        .collect();
    // In columns read downwards, as the strip on a rack is: of eight, or
    // three longer ones.
    let mut columns: Vec<Vec<Div>> = Vec::new();
    let tall = 8.max(rows.len().div_ceil(3));
    for (index, row) in rows.into_iter().enumerate() {
        if index % tall == 0 {
            columns.push(Vec::new());
        }
        if let Some(column) = columns.last_mut() {
            column.push(row);
        }
    }
    sub_group(scope, t.profile.channels_title).child(
        div()
            .flex()
            .flex_wrap()
            .items_start()
            .gap_x(scope.px(24.))
            .children(columns.into_iter().map(|column| {
                div()
                    .flex_1()
                    .min_w(scope.px(120.))
                    .max_w(scope.px(290.))
                    .flex()
                    .flex_col()
                    .children(column)
            })),
    )
}

fn speakers(scope: &Scope) -> Vec<AnyElement> {
    let mut parts = vec![
        layout(scope).into_any_element(),
        correction(scope).into_any_element(),
        channels(scope).into_any_element(),
    ];
    parts.extend(apply(scope, ProfileKind::Speakers));
    parts
}

/// A key per direction of the layout in use, dead while the engine is off.
fn tests(scope: &Scope) -> Stateful<Div> {
    let t = scope.t;
    let running = scope.is_running();
    let directions = directions(scope);
    let plate = group(scope, t.profile.test_title)
        .children(scope.manual.then(|| say(scope, FINE, t.profile.test_body)));
    if directions.is_empty() {
        return plate.child(say(scope, FINE, t.profile.no_directions));
    }
    let dense = directions.len() > DENSE;
    let keys = directions.iter().map(|direction| {
        let detail = scope.manual.then(|| {
            if dense {
                format!(
                    "{}° / {}°",
                    direction.azimuth_deg.round(),
                    direction.elevation_deg.round()
                )
            } else {
                angles(scope, direction)
            }
        });
        let intent = Intent::TestDirection(direction.id);
        let busy = scope.is_sending(|it| *it == intent);
        let key = MKey::new(
            scope,
            format!("direction-{}", direction.id.0),
            said(scope, direction),
        )
        .prints(direction.name.clone())
        .detail(detail)
        .about((!running).then_some(t.common.test_after_enable))
        .off(!running)
        .locked(scope.busy())
        .busy(busy);
        let key = if dense { key.small() } else { key };
        let key = if running {
            key.press(scope.sends(intent))
        } else {
            key
        };
        div()
            .w(scope.px(match (dense, scope.manual) {
                (true, false) => 46.,
                (true, true) => 62.,
                (false, false) => 72.,
                (false, true) => 104.,
            }))
            .flex()
            .justify_center()
            .child(key)
    });
    plate
        .child(
            div()
                .id("directions")
                .role(Role::Group)
                .aria_label(t.profile.test_label)
                .flex()
                .flex_wrap()
                .gap_y(scope.px(14.))
                .children(keys),
        )
        .children((!running).then(|| say(scope, FINE, t.common.test_after_enable)))
}

/// The profile page.
pub(crate) fn profile(scope: &Scope, below: bool) -> AnyElement {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let open = profile_tab(snapshot, &scope.view);
    let wide = scope.wide();
    let width = scope.width();
    let gap = 18.;
    let (main, side) = if wide {
        let main = ((width - gap) * 0.55).round();
        (main, width - gap - main)
    } else {
        (width, width)
    };
    let file = snapshot.profile.from_file.then(|| {
        div()
            .flex()
            .items_center()
            .gap(scope.px(10.))
            .child(tag(scope, t.profile.from_file_tag))
            .child(say(scope, VALUE, snapshot.profile.name.clone()))
    });
    let running =
        (scope.is_running() && !snapshot.profile.from_file).then_some(t.profile.import_running);
    let settings = group(scope, t.profile.output_title)
        .gap(scope.px(16.))
        .children(file)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(scope.px(40.))
                .gap_y(scope.px(14.))
                .child(kind(scope, true)),
        )
        .children(running.map(|words| say(scope, FINE, words)))
        .child(hairline(scope))
        .child(kinds(scope, open))
        .child(
            div()
                .id(ElementId::Name(format!("profile-{}", name(open)).into()))
                .test_support()
                .role(Role::TabPanel)
                .aria_label(kind_name(t, open))
                .flex()
                .flex_col()
                .gap(scope.px(20.))
                .pt(scope.px(4.))
                .children(match open {
                    ProfileKind::Headphones => headphones(scope),
                    ProfileKind::Speakers => speakers(scope),
                }),
        );
    let volume = group(scope, t.profile.gain_title)
        .child(level(scope, 74., true))
        .children(scope.manual.then(|| say(scope, FINE, t.pedal.gain_body)));
    let map_side = (side - 60.).min(300.);
    let map = group(scope, t.profile.map_title)
        .children(scope.manual.then(|| say(scope, FINE, t.pedal.map_body)))
        .child(sound_map(scope, map_side, below))
        .children(
            (scope.manual && scope.is_running())
                .then(|| say_centred(scope, FINE, t.pedal.map_test)),
        );
    let column = |width: f32| {
        div()
            .flex_none()
            .w(scope.px(width))
            .flex()
            .flex_col()
            .gap(scope.px(24.))
    };
    // The headphones' settings are always the shorter column, the speakers'
    // the longer.
    let etched = |shorter: bool| (wide && shorter).then(|| etched_room(scope, 24.));
    let left = column(main)
        .child(settings)
        .children(etched(open == ProfileKind::Headphones));
    let right = column(side)
        .child(volume)
        .child(map)
        .child(tests(scope))
        .children(etched(open == ProfileKind::Speakers));
    div()
        .id("profile")
        .flex_grow_1()
        .flex_shrink_0()
        .pt(scope.px(10.))
        .flex()
        .gap(scope.px(gap))
        .map(|it| {
            if wide {
                it.items_stretch()
            } else {
                it.flex_col().gap(scope.px(24.))
            }
        })
        .child(left)
        .child(right)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::is_wav;

    #[test]
    fn a_set_is_a_file_when_it_is_a_wav() {
        assert!(is_wav(r"C:\a\hrir.WAV"));
        assert!(!is_wav(r"C:\a\living-room"));
        assert!(!is_wav("방"));
    }
}
