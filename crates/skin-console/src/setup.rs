//! The first run as a checklist (ADR 0043): how sound comes in, then what
//! that way needs. The supervisor decides the step; this names it and offers
//! what moves it.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div};
use screen_kit::{print, px};
use screen_model::Tone;
use screen_model::entrance::{
    ENTRANCE_KINDS, entrance_blocked, entrance_gets, entrance_key, entrance_name, entrance_needs,
    switch_target,
};
use screen_model::facts::{driver_rows, platform_rows};
use screen_model::status::endpoint_name;
use ssr_i18n::supervisor;
use ssr_types::app::{EntranceKind, Intent, Language, OutputChoice, SetupStep};
use ssr_types::ports::{DeviceId, DriverState};

use crate::controls::{Type, actions};
use crate::draw::Draw;
use crate::parts::{Col, Grid, Items, Line, cell, pill, stack};

pub(crate) fn page(d: &Draw, step: SetupStep) -> Items {
    d.grouped(d.t.console.check_title, || {
        vec![checklist(d, step), step_panel(d, step)]
    })
}

/// The row of the checklist a step works on.
const fn row_of(step: SetupStep, kind: EntranceKind) -> usize {
    match (step, kind) {
        (SetupStep::Welcome, _) => 0,
        (SetupStep::Unsupported, _) => 1,
        (SetupStep::ChooseOutput, EntranceKind::AppSound) | (SetupStep::NotTestSigning, _) => 2,
        (SetupStep::ChooseDiscard, EntranceKind::AppSound)
        | (SetupStep::Driver | SetupStep::RebootRequired, _) => 3,
        (SetupStep::ChooseOutput | SetupStep::ChooseDiscard, EntranceKind::Driver) => 4,
    }
}

fn joined(rows: impl IntoIterator<Item = (&'static str, String)>) -> String {
    rows.into_iter()
        .map(|(label, value)| format!("{label} {value}"))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// What is checked for the way sound comes in, and what was read.
fn checks(d: &Draw, step: SetupStep, kind: EntranceKind) -> Vec<(&'static str, String)> {
    let t = d.t;
    let (c, f) = (&t.console, &t.facts);
    let snapshot = &d.snapshot;
    let unknown = || t.settings.unknown.to_owned();
    let found = |chosen: Option<&OutputChoice>, all: &[OutputChoice], none: &str| match chosen {
        Some(output) => output.name.clone(),
        None if all.is_empty() => none.to_owned(),
        None => (c.outputs_found)(&all.len()),
    };
    let chosen = (
        t.entrance.label,
        // Nothing is chosen until the first step is passed.
        if step == SetupStep::Welcome {
            "-".to_owned()
        } else {
            entrance_name(t, kind).to_owned()
        },
    );
    let platform = snapshot.platform.as_ref().map(|it| platform_rows(t, it));
    let read = |labels: &[&str]| match &platform {
        None => unknown(),
        Some(rows) => joined(
            rows.iter()
                .filter(|(label, _)| labels.contains(label))
                .cloned(),
        ),
    };
    let windows = (c.check_windows, read(&[f.os_build, f.arch]));
    let output = (
        t.status.output,
        found(
            snapshot.chosen_output.as_ref(),
            &snapshot.outputs,
            t.status.no_output,
        ),
    );
    if kind == EntranceKind::AppSound {
        let capture = &snapshot.app_capture;
        let discard = found(
            capture.discard.as_ref(),
            &capture.discards,
            t.entrance.no_discard,
        );
        return vec![chosen, windows, output, (t.entrance.discard, discard)];
    }
    vec![
        chosen,
        windows,
        (f.test_signing, read(&[f.test_signing, f.secure_boot])),
        (
            t.settings.driver,
            snapshot
                .driver
                .as_ref()
                .map_or_else(unknown, |driver| joined(driver_rows(t, driver))),
        ),
        output,
    ]
}

fn checklist(d: &Draw, step: SetupStep) -> AnyElement {
    let t = d.t;
    let c = &t.console;
    let p = &d.p;
    let kind = d.snapshot.entrance;
    let at = row_of(step, kind);
    // A restart Windows asks for is the step's work, not a fault.
    let failed = matches!(step, SetupStep::Unsupported | SetupStep::NotTestSigning)
        || (d.snapshot.error.is_some() && step != SetupStep::RebootRequired);
    let rows = checks(d, step, kind)
        .into_iter()
        .enumerate()
        .map(|(row, (name, value))| {
            let state = if row < at {
                d.badge(Tone::On, t.wizard.step_done)
            } else if row > at {
                d.badge(Tone::Off, c.waiting)
            } else if failed {
                d.badge(Tone::Error, c.check_problem)
            } else {
                // The row at work is not a state: ink, not a colour.
                pill(p.on_ink, p.ink).pl(px(9.)).child(print(c.check_now))
            };
            let name = if row == at {
                div().strong().child(print(name)).into_any_element()
            } else {
                cell(name)
            };
            Line::of([
                name,
                div().flex().child(state).into_any_element(),
                d.muted(value).into_any_element(),
            ])
            .marked(row == at)
        });
    let tight = !d.room.has_label_column();
    d.panel("checks", c.check_title, 0)
        .child(d.grid(Grid {
            id: "checks",
            label: c.check_title.into(),
            cols: vec![
                Col::Share(if tight { 1. } else { 0.8 }),
                Col::Fixed(if tight { 116. } else { 140. }),
                Col::Share(if tight { 1.4 } else { 2. }),
            ],
            head: vec![
                c.check_item.into(),
                t.status.state_label.into(),
                c.check_value.into(),
            ],
            rows: rows.collect(),
        }))
        .draw()
}

fn facts(d: &Draw, rows: Vec<(&'static str, String)>) -> AnyElement {
    rows.into_iter()
        .fold(d.facts(), |facts, (label, value)| {
            facts.row(label, [print(value)])
        })
        .draw()
        .into_any_element()
}

fn recheck(d: &Draw) -> AnyElement {
    let button = d
        .act("recheck", d.t.banner.recheck, Intent::Recheck)
        .ink()
        .draw();
    actions([button]).into_any_element()
}

fn step_panel(d: &Draw, step: SetupStep) -> AnyElement {
    let t = d.t;
    let w = &t.wizard;
    let snapshot = &d.snapshot;
    let other = switch_target(t, snapshot);
    let pc = || {
        snapshot
            .platform
            .as_ref()
            .map(|platform| facts(d, platform_rows(t, platform)))
    };
    let para = |words: &'static str| Some(d.para(words).into_any_element());
    let (title, parts): (&'static str, Vec<Option<AnyElement>>) = match step {
        SetupStep::Welcome => (
            w.welcome_title,
            w.welcome_body
                .iter()
                .map(|line| para(line))
                .chain([Some(entrances(d))])
                .collect(),
        ),
        SetupStep::Unsupported => {
            // Only the apps' sound can move on to the driver here.
            let apps = other == Some(EntranceKind::Driver);
            let (title, body) = if apps {
                (w.app_unsupported_title, w.app_unsupported_body)
            } else {
                (w.unsupported_title, w.unsupported_body)
            };
            (title, vec![para(body), pc(), switch(d, other)])
        }
        SetupStep::NotTestSigning => (
            w.test_signing_title,
            vec![
                para(w.test_signing_body),
                pc(),
                Some(recheck(d)),
                (other == Some(EntranceKind::AppSound))
                    .then(|| para(w.test_signing_other))
                    .flatten(),
                switch(d, other.filter(|kind| *kind == EntranceKind::AppSound)),
            ],
        ),
        SetupStep::Driver => {
            let again = snapshot.error.is_some()
                || matches!(snapshot.driver, Some(DriverState::Installed { .. }));
            let install = d
                .act(
                    "install",
                    if again {
                        w.driver_reinstall
                    } else {
                        w.driver_install
                    },
                    Intent::InstallDriver,
                )
                .ink()
                .waiting(w.driver_installing)
                .draw();
            (
                w.driver_title,
                vec![
                    para(w.driver_body),
                    Some(endpoints(d)),
                    snapshot
                        .driver
                        .as_ref()
                        .map(|driver| facts(d, driver_rows(t, driver))),
                    Some(actions([install]).into_any_element()),
                    Some(d.hint(w.driver_admin_hint).into_any_element()),
                ],
            )
        }
        SetupStep::RebootRequired => (w.reboot_title, vec![para(w.reboot_body), Some(recheck(d))]),
        SetupStep::ChooseOutput => (
            w.output_title,
            vec![para(w.output_body), Some(output_list(d, "output"))],
        ),
        SetupStep::ChooseDiscard => (
            w.discard_title,
            vec![para(w.discard_body), Some(discard_list(d, "discard", None))],
        ),
    };
    d.panel("step", t.console.step_title, 1)
        .child(d.heading(title))
        .children(parts.into_iter().flatten())
        .draw()
}

/// The names Windows will list once the driver is in.
fn endpoints(d: &Draw) -> AnyElement {
    let t = d.t;
    d.grid(Grid {
        id: "endpoints",
        label: t.status.entrances.into(),
        cols: vec![Col::Share(1.), Col::Share(1.)],
        head: vec![t.status.entrances.into(), t.console.purpose.into()],
        rows: (0..3)
            .map(|lane| {
                let purpose = t
                    .endpoints
                    .get(usize::from(lane))
                    .map_or("", |endpoint| endpoint.purpose);
                Line::of([
                    d.lane_name(lane, endpoint_name(t, lane)).into_any_element(),
                    print(purpose).into_any_element(),
                ])
            })
            .collect(),
    })
}

/// The two ways sound comes in, side by side in one table (law 6): what each
/// receives and needs, and the button that chooses it. One this PC cannot run
/// is listed with why, without a button.
fn entrances(d: &Draw) -> AnyElement {
    let t = d.t;
    let e = &t.entrance;
    let snapshot = &d.snapshot;
    let wide = d.room.width >= 760.;
    let rows = ENTRANCE_KINDS.map(|kind| {
        let blocked = entrance_blocked(t, snapshot, kind);
        let name = stack(
            [
                Some(
                    div()
                        .strong()
                        .child(print(entrance_name(t, kind)))
                        .into_any_element(),
                ),
                blocked
                    .is_some()
                    .then(|| d.badge(Tone::Warning, e.unavailable).into_any_element()),
            ]
            .into_iter()
            .flatten(),
        );
        let needs = stack(
            entrance_needs(t, kind, snapshot)
                .into_iter()
                .map(|need| print(need).into_any_element())
                .chain(blocked.clone().map(|why| d.warning(why).into_any_element())),
        );
        // Neither is the main action: the two weigh the same.
        let button = blocked.is_none().then(|| {
            let label = match kind {
                EntranceKind::Driver => e.choose_driver,
                EntranceKind::AppSound => e.choose_app_sound,
            };
            d.grouped(e.label, || {
                d.act(entrance_key(kind), label, Intent::ChooseEntrance(kind))
                    .draw()
            })
        });
        let gets = print(entrance_gets(t, kind)).into_any_element();
        if wide {
            let end = div().flex().justify_end().children(button);
            return Line::of([name, gets, needs, end.into_any_element()]);
        }
        let named = |label: &'static str, words: AnyElement| {
            stack([d.hint(label).into_any_element(), words])
        };
        Line::of([div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .py(px(4.))
            .child(name)
            .child(named(e.gets, gets))
            .child(named(e.needs, needs))
            .children(button)
            .into_any_element()])
    });
    let (cols, head): (Vec<Col>, Vec<SharedString>) = if wide {
        (
            vec![
                Col::Share(0.9),
                Col::Share(1.5),
                Col::Share(1.9),
                // As wide as the longer button.
                Col::Fixed(if t.language == Language::Ko {
                    192.
                } else {
                    264.
                }),
            ],
            vec![
                e.label.into(),
                e.gets.into(),
                e.needs.into(),
                SharedString::default(),
            ],
        )
    } else {
        (vec![Col::Share(1.)], vec![e.label.into()])
    };
    d.grid(Grid {
        id: "entrances-choice",
        label: e.label.into(),
        cols,
        head,
        rows: rows.into(),
    })
}

/// Moves to the other way sound can come in, where this PC can run it.
fn switch(d: &Draw, to: Option<EntranceKind>) -> Option<AnyElement> {
    let kind = to?;
    let label = match kind {
        EntranceKind::Driver => d.t.wizard.switch_to_driver,
        EntranceKind::AppSound => d.t.wizard.switch_to_app_sound,
    };
    let button = d
        .act(entrance_key(kind), label, Intent::ChooseEntrance(kind))
        .draw();
    Some(actions([button]).into_any_element())
}

/// The outputs to choose from; the overview and the first run share it.
pub(crate) fn output_list(d: &Draw, key: &'static str) -> AnyElement {
    let t = d.t;
    let snapshot = &d.snapshot;
    if snapshot.outputs.is_empty() {
        let recheck = d
            .act(format!("{key}-recheck"), t.banner.recheck, Intent::Recheck)
            .draw();
        return stack([
            d.para(t.wizard.no_outputs).into_any_element(),
            div().pt(px(6.)).child(recheck).into_any_element(),
        ]);
    }
    devices(
        d,
        "output-list",
        key,
        t.wizard.outputs_label,
        None,
        &snapshot.outputs,
        snapshot.chosen_output.as_ref(),
        None,
        Intent::ChooseOutput,
    )
}

/// The devices that can take the apps' original sound (ADR 0043). `locked`
/// says why they cannot be changed (a running engine).
pub(crate) fn discard_list(
    d: &Draw,
    key: &'static str,
    locked: Option<&'static str>,
) -> AnyElement {
    let t = d.t;
    let capture = &d.snapshot.app_capture;
    if capture.discards.is_empty() {
        // In the first run the band says so already and this offers a look
        // again.
        return if d.is_setup() {
            let recheck = d
                .act(format!("{key}-recheck"), t.banner.recheck, Intent::Recheck)
                .draw();
            actions([recheck]).into_any_element()
        } else {
            d.muted(supervisor::no_discard_output(t.language))
                .into_any_element()
        };
    }
    devices(
        d,
        "discard-list",
        key,
        t.wizard.discards_label,
        Some(t.entrance.discard),
        &capture.discards,
        capture.discard.as_ref(),
        locked,
        Intent::ChooseDiscard,
    )
}

/// Devices as a table: the one in use says so, each other has a button.
#[allow(clippy::too_many_arguments)]
fn devices(
    d: &Draw,
    id: &'static str,
    key: &'static str,
    label: &'static str,
    group: Option<&'static str>,
    all: &[OutputChoice],
    chosen: Option<&OutputChoice>,
    locked: Option<&'static str>,
    intent: fn(DeviceId) -> Intent,
) -> AnyElement {
    let t = d.t;
    let rows = all.iter().enumerate().map(|(at, output)| {
        let current = chosen.is_some_and(|chosen| chosen.id == output.id);
        let control = if current {
            d.badge(Tone::On, t.status.current_output)
                .into_any_element()
        } else {
            let group = match group {
                Some(group) => format!("{group} · {}", output.name),
                None => output.name.clone(),
            };
            d.grouped(group, || {
                d.act(
                    format!("{key}-{at}"),
                    t.wizard.use_output,
                    intent(output.id.clone()),
                )
                .about(output.name.clone())
                .locked(locked)
                .draw()
            })
        };
        Line::of([
            div()
                .flex()
                .items_center()
                .min_h(px(34.))
                .child(div().min_w_0().child(print(output.name.clone())))
                .into_any_element(),
            div()
                .flex()
                .items_center()
                .justify_end()
                .min_h(px(34.))
                .child(control)
                .into_any_element(),
        ])
        .marked(current)
    });
    div()
        .w_full()
        .child(d.grid(Grid {
            id,
            label: label.into(),
            cols: vec![Col::Share(1.), Col::Fixed(172.)],
            head: vec![label.into(), SharedString::default()],
            rows: rows.collect(),
        }))
        .into_any_element()
}
