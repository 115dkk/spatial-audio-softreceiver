//! The profile page: the two kinds of output as tabs, each with what makes
//! its sound, then the gain, a test signal from each direction and the sound
//! positions.

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::{Tab as TabPart, Tabs};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Role, SharedString, Window, div};
use screen_kit::{print, px};
use screen_model::Tone;
use screen_model::format::one_decimal;
use screen_model::profile::{
    KINDS, LAYOUTS, brir_dialog, change_hint, channel_table, correction_dialog, correction_rows,
    gain, kind_name, profile_tab, show_upmix_apply, use_blocked,
};
use screen_model::upmix::applies;
use ssr_types::app::{Intent, ProfileKind, UpmixApply};

use crate::choose::{Choice, Item};
use crate::controls::{Toggle, Type, actions};
use crate::dial::Range;
use crate::draw::Draw;
use crate::map;
use crate::parts::{Items, Rows};
use crate::theme::INNER;

const fn kind_id(kind: ProfileKind) -> &'static str {
    match kind {
        ProfileKind::Headphones => "headphones",
        ProfileKind::Speakers => "speakers",
    }
}

/// profile.toml has the last word on everything here.
fn file_lock(d: &Draw) -> Option<SharedString> {
    d.snapshot
        .profile
        .from_file
        .then(|| d.t.common.profile_file_takes_precedence.into())
}

pub(crate) fn page(d: &Draw, window: &mut Window, cx: &mut App) -> Items {
    vec![
        kind(d),
        d.grouped(d.t.profile.gain_title, || gain_panel(d, window, cx)),
        d.grouped(d.t.profile.test_title, || tones(d)),
        map::panel(d, 3, d.room.width),
    ]
}

fn kind(d: &Draw) -> AnyElement {
    let t = d.t;
    let p = &d.p;
    let profile = &d.snapshot.profile;
    let open = profile_tab(&d.snapshot, &d.view);
    let file = profile.from_file.then(|| {
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .px(px(14.))
            .py(px(10.))
            .rounded(px(INNER))
            .bg(p.raised)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(d.tag(t.profile.from_file_tag))
                    .child(print(profile.name.clone())),
            )
            .child(d.hint(t.common.profile_file_takes_precedence))
    });
    let rows = d.grouped(kind_name(t, open), || match open {
        ProfileKind::Headphones => headphones(d),
        ProfileKind::Speakers => speakers(d),
    });
    let foot = d.grouped(kind_name(t, open), || foot(d, open));
    d.panel("kind", t.profile.output_title, 0)
        .children(file)
        .child(tabs(d, open))
        .child(
            div()
                .id(SharedString::from(format!("profile-{}", kind_id(open))))
                .test_support()
                .role(Role::TabPanel)
                .aria_label(kind_name(t, open))
                .pt(px(4.))
                .child(rows),
        )
        .child(foot)
        .draw()
}

/// Opening a tab looks at a kind; it does not switch to it.
fn tabs(d: &Draw, open: ProfileKind) -> impl IntoElement {
    let t = d.t;
    let p = &d.p;
    let tabs = KINDS.into_iter().enumerate().map(|(at, kind)| {
        let selected = kind == open;
        let used = kind == d.snapshot.profile.kind;
        let key = format!("profile-tab-{}", kind_id(kind));
        let name = kind_name(t, kind);
        let label = if used {
            format!("{name}, {}", t.profile.in_use)
        } else {
            name.to_owned()
        };
        let look = d.frame.sets(move |view| view.profile_tab = Some(kind));
        TabPart::new(SharedString::from(key.clone()))
            .selected(selected)
            .set_position(at + 1, KINDS.len())
            .accessibility_label(label)
            .on_click(look)
            .gap(px(8.))
            .h(px(32.))
            .px(px(14.))
            .rounded(px(7.))
            .line_height(px(21.))
            .cursor_pointer()
            .text_color(if selected { p.text } else { p.text_2 })
            // The list's own edge is as near as the ring's gap would be.
            .focus_visible(|style| style.shadow(p.near_ring()))
            .map(|this| {
                if selected {
                    this.bg(p.surface).shadow(vec![
                        gpui_kit::BoxShadow::new(px(0.), px(0.), p.line_strong)
                            .spread_radius(px(1.)),
                    ])
                } else {
                    this.hover(|style| style.text_color(p.text))
                }
            })
            .child(print(name).quiet())
            .when(used, |this| {
                this.child(
                    div()
                        .caption()
                        .text_color(p.text_2)
                        .child(print(t.profile.in_use).quiet()),
                )
            })
            .children(d.trim.chip(&key, d.frame))
    });
    div().flex().child(
        Tabs::new("profile-tabs")
            .flex()
            .gap(px(2.))
            .p(px(3.))
            .rounded(px(INNER))
            .border(px(1.))
            .border_color(p.line)
            .bg(p.raised)
            .children(tabs),
    )
}

/// A chosen folder or file: its path and a button that copies it.
fn path(d: &Draw, key: &'static str, value: Option<&str>) -> AnyElement {
    let Some(value) = value else {
        return d.muted(d.t.profile.none).py(px(3.5)).into_any_element();
    };
    div()
        .flex()
        .items_start()
        // Room for the focus ring of the button.
        .gap(px(6.))
        .max_w_full()
        .child(div().min_w_0().py(px(3.5)).child(print(value.to_owned())))
        .child(d.copy(key, value.to_owned(), d.t.console.copy_path, false))
        .into_any_element()
}

fn headphones(d: &Draw) -> AnyElement {
    let t = d.t;
    let p = &t.profile;
    let brir = d.snapshot.profile.headphones.brir.as_deref();
    let pick = |key: &'static str, label: &'static str, folder| {
        d.pick(key, label, brir_dialog(t, folder), Intent::ImportBrir)
            .locked(file_lock(d))
            .draw()
    };
    let importing = d.is_sending(|it| matches!(it, Intent::ImportBrir(_)));
    let rows = d.form().row_led(
        p.brir,
        28.,
        [
            Some(path(d, "copy-brir", brir)),
            Some(d.hint(p.brir_body).into_any_element()),
            Some(
                actions([
                    pick("brir-folder", p.brir_folder, true),
                    pick("brir-file", p.brir_file, false),
                ])
                .into_any_element(),
            ),
            importing.then(|| d.hint(p.importing).into_any_element()),
        ]
        .into_iter()
        .flatten(),
    );
    upmix_apply(d, rows, ProfileKind::Headphones)
        .draw()
        .into_any_element()
}

fn speakers(d: &Draw) -> AnyElement {
    let t = d.t;
    let p = &t.profile;
    let speakers = &d.snapshot.profile.speakers;
    let by_correction = speakers.correction.is_some();
    let changing = d.is_sending(|it| matches!(it, Intent::SetSpeakerLayout(_)));
    let lock = file_lock(d).or_else(|| {
        if speakers.layout.is_none() {
            Some(p.layout_from_file.into())
        } else {
            by_correction.then(|| p.layout_by_correction.into())
        }
    });
    let layout = d.choose(Choice {
        key: "speaker-layout".into(),
        label: p.layout.into(),
        about: None,
        current: speakers
            .layout
            .and_then(|now| LAYOUTS.iter().position(|layout| *layout == now)),
        items: LAYOUTS
            .into_iter()
            .map(|layout| Item {
                value: layout.name().into(),
                label: layout.name().into(),
                blocked: None,
                intent: Intent::SetSpeakerLayout(layout),
            })
            .collect(),
        placeholder: Some(p.layout_from_file),
        locked: lock,
        fills: false,
    });
    let note = if changing {
        Some(p.applying)
    } else {
        (by_correction && !d.snapshot.profile.from_file).then_some(p.layout_by_correction)
    };
    let rows = d
        .form()
        .row(
            p.layout,
            [
                Some(layout),
                note.map(|note| d.hint(note).into_any_element()),
            ]
            .into_iter()
            .flatten(),
        )
        .row_led(p.correction_title, 28., correction(d));
    let rows = rows.row(p.channels_title, [channels(d)]);
    upmix_apply(d, rows, ProfileKind::Speakers)
        .draw()
        .into_any_element()
}

fn correction(d: &Draw) -> Vec<AnyElement> {
    let t = d.t;
    let p = &t.profile;
    let chosen = d.snapshot.profile.speakers.correction.as_ref();
    let facts =
        correction_rows(t, &d.snapshot)
            .into_iter()
            .enumerate()
            .map(|(at, (label, value))| {
                let value = if at == 0 {
                    path(
                        d,
                        "copy-correction",
                        chosen.map(|correction| correction.path.as_str()),
                    )
                } else {
                    div()
                        .py(px(3.5))
                        .child(print(value.to_owned()))
                        .into_any_element()
                };
                div()
                    .flex()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex_none()
                            .w(px(48.))
                            .py(px(3.5))
                            .text_color(d.p.text_2)
                            .child(print(label)),
                    )
                    .child(div().min_w_0().child(value))
            });
    let import = d
        .pick(
            "correction-import",
            p.correction_import,
            correction_dialog(t),
            Intent::ImportCorrection,
        )
        .locked(file_lock(d))
        .draw();
    let clear = chosen.map(|_| {
        d.act(
            "correction-clear",
            p.correction_clear,
            Intent::ClearCorrection,
        )
        .locked(file_lock(d))
        .draw()
    });
    let note = if d.is_sending(|it| matches!(it, Intent::ImportCorrection(_))) {
        Some(p.importing)
    } else {
        d.is_sending(|it| matches!(it, Intent::ClearCorrection))
            .then_some(p.applying)
    };
    vec![
        Some(
            div()
                .flex()
                .flex_col()
                .max_w_full()
                .children(facts)
                .into_any_element(),
        ),
        Some(d.hint(p.correction_body).into_any_element()),
        Some(actions(std::iter::once(import).chain(clear)).into_any_element()),
        note.map(|note| d.hint(note).into_any_element()),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The device's channels as one table folded into columns, so thirty-two of
/// them do not make a page of their own (law 6).
fn channels(d: &Draw) -> AnyElement {
    let p = &d.p;
    let t = d.t;
    let rows = channel_table(t, &d.snapshot);
    let room = if d.room.has_label_column() {
        d.room.width - 210.
    } else {
        d.room.width
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fits = (room / 200.).floor().clamp(1., 4.) as usize;
    let columns = fits.min(rows.len().div_ceil(5)).max(1);
    let tall = rows.len().div_ceil(columns);
    let head = |words: &'static str| {
        div()
            .caption()
            .strong()
            .text_color(p.text_2)
            .child(print(words))
    };
    let line = || {
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(34.))
            .px(px(12.))
    };
    // A channel is named by its number, so the numbers start where their
    // title does.
    let number = || div().flex_none().w(px(54.));
    div()
        .id("channels")
        .role(Role::Table)
        .aria_label(t.profile.channels_title)
        .flex()
        .w_full()
        .max_w(px(columns as f32 * 224.))
        .rounded(px(INNER))
        .border(px(1.))
        .border_color(p.line)
        .children(rows.chunks(tall).enumerate().map(|(at, column)| {
            let radius = px(INNER) - px(1.);
            div()
                .flex()
                .flex_col()
                .flex_basis(px(0.))
                .flex_grow(1.)
                .min_w_0()
                .when(at > 0, |this| this.border_l(px(1.)).border_color(p.line))
                .child(
                    line()
                        .bg(p.raised)
                        .when(at == 0, |this| this.rounded_tl(radius))
                        .when(at + 1 == columns, |this| this.rounded_tr(radius))
                        .child(number().child(head(t.profile.channel)))
                        .child(head(t.profile.speaker)),
                )
                .children(column.iter().map(|row| {
                    line()
                        .border_t(px(1.))
                        .border_color(p.line)
                        .child(
                            number()
                                .figures()
                                .text_color(p.text_2)
                                .child(print(row.channel.to_string())),
                        )
                        .child(div().min_w(px(32.)).child(print(row.name.to_owned())))
                        .children(row.tag.map(|tag| d.tag(tag)))
                }))
        }))
        .into_any_element()
}

/// Whether this kind of output applies the upmixers. Shown once some input
/// has one; the upmix page shows it for both kinds.
fn upmix_apply<'d>(d: &'d Draw<'d>, rows: Rows<'d>, kind: ProfileKind) -> Rows<'d> {
    if !show_upmix_apply(&d.snapshot) {
        return rows;
    }
    let p = &d.t.profile;
    let toggle = d.grouped(kind_name(d.t, kind), || {
        applies_toggle(d, kind, p.upmix_apply, None)
    });
    rows.row(
        p.upmix_apply,
        [toggle, d.hint(p.upmix_apply_hint).into_any_element()],
    )
}

/// `about` is what `label` leaves out.
pub(crate) fn applies_toggle(
    d: &Draw,
    kind: ProfileKind,
    label: &'static str,
    about: Option<&'static str>,
) -> AnyElement {
    let sending = match d.sending.as_deref() {
        Some(Intent::SetUpmixApply(apply)) if apply.kind == kind => Some(apply.on),
        _ => None,
    };
    d.toggle(
        Toggle {
            key: match kind {
                ProfileKind::Headphones => "upmix-apply-headphones",
                ProfileKind::Speakers => "upmix-apply-speakers",
            },
            label,
            about,
            on: sending.unwrap_or_else(|| applies(&d.snapshot, kind)),
            locked: None,
            follows_busy: true,
            busy: sending.is_some(),
        },
        |on| d.sender(Intent::SetUpmixApply(UpmixApply { kind, on })),
    )
}

/// The kind in use says so; the other offers the switch to it.
fn foot(d: &Draw, kind: ProfileKind) -> AnyElement {
    let t = d.t;
    let p = &t.profile;
    let snapshot = &d.snapshot;
    let used = snapshot.profile.kind == kind;
    let blocked = use_blocked(t, snapshot, kind);
    let first = if used {
        d.badge(
            Tone::On,
            match kind {
                ProfileKind::Headphones => p.using_headphones,
                ProfileKind::Speakers => p.using_speakers,
            },
        )
        .into_any_element()
    } else {
        let (key, label) = match kind {
            ProfileKind::Headphones => ("use-headphones", p.use_headphones),
            ProfileKind::Speakers => ("use-speakers", p.use_speakers),
        };
        // The one action in ink is the power (law 4).
        d.act(key, label, Intent::SetProfileKind(kind))
            .waiting(p.switching)
            .locked(blocked)
            .draw()
    };
    // The file's own sentence stands at the head of the panel.
    let why = blocked.filter(|_| !used && !snapshot.profile.from_file);
    let slow = change_hint(t, snapshot).filter(|_| !snapshot.profile.from_file);
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .pt(px(14.))
        .border_t(px(1.))
        .border_color(d.p.line)
        .child(first)
        .children(why.map(|words| d.hint(words)))
        .children(slow.map(|words| d.hint(words)))
        .into_any_element()
}

fn gain_panel(d: &Draw, window: &mut Window, cx: &mut App) -> AnyElement {
    let p = &d.t.profile;
    let dial = d.state.gain.clone();
    let value = dial.update(cx, |dial, cx| dial.follow(gain(d.frame), window, cx));
    let range = d.range(
        Range {
            dial,
            value,
            label: p.gain_label,
            says: format!("{}\u{a0}{}", one_decimal(value), p.gain_unit),
            locked: None,
        },
        cx,
    );
    d.panel("gain", p.gain_title, 1)
        .lead(p.gain_body)
        .child(range)
        .draw()
}

const TONE_GAP: f32 = 8.;
/// The narrowest a direction's button can be, for its two angles, and the
/// widest it need be.
const TONE_NARROWEST: f32 = 88.;
const TONE_WIDEST: f32 = 168.;

/// The columns `count` buttons stand in: as few rows as fit in `width`, and
/// of the ways to have that many rows the one with the fewest places empty.
fn columns(count: usize, width: f32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let most = ((width + TONE_GAP) / (TONE_NARROWEST + TONE_GAP)).max(1.) as usize;
    let rows = count.div_ceil(most).max(1);
    u16::try_from(count.div_ceil(rows).max(1)).unwrap_or(u16::MAX)
}

/// A test signal from one direction at a time.
fn tones(d: &Draw) -> AnyElement {
    let t = d.t;
    let p = &t.profile;
    let directions = &d.snapshot.profile.directions;
    let running = d.is_running();
    let panel = d.panel("tones", p.test_title, 2).lead(p.test_body);
    if directions.is_empty() {
        return panel.child(d.muted(p.no_directions)).draw();
    }
    let columns = columns(directions.len(), d.room.width);
    let buttons = directions.iter().map(|direction| {
        let (azimuth, elevation) = (
            direction.azimuth_deg.round(),
            direction.elevation_deg.round(),
        );
        d.act(
            format!("direction-{}", direction.id.0),
            direction.name.clone(),
            Intent::TestDirection(direction.id),
        )
        .locked((!running).then_some(t.common.test_after_enable))
        .under(
            format!("{azimuth}° / {elevation}°"),
            (p.angles)(&azimuth, &elevation),
        )
        .tile()
        .draw()
    });
    panel
        .children((!running).then(|| d.hint(t.common.test_after_enable)))
        .child(
            div()
                .id("directions")
                .role(Role::Group)
                .aria_label(p.test_label)
                .grid()
                .grid_cols(columns)
                .gap(px(TONE_GAP))
                .w_full()
                // A few of them do not stretch over the whole panel.
                .max_w(px(f32::from(columns) * (TONE_WIDEST + TONE_GAP) - TONE_GAP))
                .children(buttons),
        )
        .draw()
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn the_directions_leave_no_one_alone_in_a_row() {
        // Ten fit in a row: eleven stand six over five, not ten over one.
        assert_eq!(columns(11, 966.), 6);
        assert_eq!(columns(22, 966.), 8);
        assert_eq!(columns(30, 966.), 10);
        assert_eq!(columns(2, 966.), 2);
        assert_eq!(columns(11, 654.), 6);
        assert_eq!(columns(0, 966.), 1);
        assert_eq!(columns(5, 40.), 1);
    }
}
