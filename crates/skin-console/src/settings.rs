//! The settings page: each setting as a label and its control, the apps and
//! their rules as tables (law 6), the PC and the driver as facts.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, Window, div};
use screen_kit::{print, px};
use screen_model::entrance::{
    ENTRANCE_KINDS, app_mode, entrance_blocked, entrance_gets, entrance_name, entrance_needs,
};
use screen_model::facts::{driver_rows, platform_rows};
use screen_model::settings::{
    asio_device, asio_settings, attenuation_text, entrance_name as endpoint, output_path_hint,
    output_path_locked, routing_unavailable, rule_row,
};
use ssr_i18n::supervisor;
use ssr_types::app::{
    AppRule, AsioLayout, Entrance, EntranceKind, Intent, Language, OutputPath, Skin,
};

use crate::choose::{Choice, Item};
use crate::controls::{Toggle, Type, actions};
use crate::dial::Range;
use crate::draw::{Draw, from_click};
use crate::parts::{Col, Grid, Items, Line, cell, stack};
use crate::setup::discard_list;

const ENTRANCES: [Entrance; 3] = [Entrance::Main, Entrance::Music, Entrance::Pass];

pub(crate) const fn skin_id(skin: Skin) -> &'static str {
    match skin {
        Skin::Standard => "standard",
        Skin::Pedal => "pedal",
        Skin::Console => "console",
        Skin::Playground => "playground",
    }
}

pub(crate) fn page(d: &Draw, window: &mut Window, cx: &mut App) -> Items {
    let t = d.t;
    let general = d.grouped(t.console.general, || general(d));
    let entrance_panel = d.grouped(t.entrance.label, || entrance(d));
    let output = d.grouped(t.status.output, || output_path(d));
    let routing = d.grouped(t.settings.routing, || routing(d));
    let asio = d.grouped(t.asio, || asio(d, window, cx));
    let maintenance = d.grouped(t.console.maintenance, || maintenance(d));
    vec![
        general,
        entrance_panel,
        output,
        routing,
        asio,
        maintenance,
        pc(d),
    ]
}

fn general(d: &Draw) -> AnyElement {
    let t = d.t;
    let s = &t.settings;
    let wanted = d.view.autostart_wanted;
    let on = wanted.or(d.view.autostart) == Some(true);
    let autostart = d.toggle(
        Toggle {
            key: "autostart",
            label: s.autostart,
            about: None,
            on,
            // The shell keeps this one, not the supervisor: an intent in
            // flight does not hold it.
            locked: if wanted.is_some() {
                Some(t.console.busy.into())
            } else {
                d.view.autostart.is_none().then(|| s.unknown.into())
            },
            follows_busy: false,
            busy: wanted.is_some(),
        },
        |on| from_click(d.frame.does(move |screen, cx| screen.set_autostart(on, cx))),
    );
    let languages = [
        ("auto", s.language_auto, None),
        ("ko", s.language_ko, Some(Language::Ko)),
        ("en", s.language_en, Some(Language::En)),
    ];
    let language = d.choose(Choice {
        key: "language".into(),
        label: s.language.into(),
        about: None,
        current: languages
            .iter()
            .position(|(_, _, value)| *value == d.snapshot.language_choice),
        items: languages
            .into_iter()
            .map(|(value, label, language)| Item {
                value: value.into(),
                label: label.into(),
                blocked: None,
                intent: Intent::SetLanguage(language),
            })
            .collect(),
        placeholder: None,
        locked: None,
        fills: false,
    });
    let skins = [
        (Skin::Standard, t.skins.standard),
        (Skin::Pedal, t.skins.pedal),
        (Skin::Console, t.skins.console),
        (Skin::Playground, t.skins.playground),
    ];
    let skin = d.choose(Choice {
        key: "skin".into(),
        label: t.skins.label.into(),
        about: None,
        current: skins
            .iter()
            .position(|(value, _)| *value == d.snapshot.skin),
        items: skins
            .into_iter()
            .map(|(value, label)| Item {
                value: skin_id(value).into(),
                label: label.into(),
                blocked: None,
                intent: Intent::SetSkin(value),
            })
            .collect(),
        placeholder: None,
        locked: None,
        fills: false,
    });
    d.panel("general", t.console.general, 0)
        .child(
            d.form()
                .row(
                    s.startup,
                    [autostart, d.hint(s.autostart_hint).into_any_element()],
                )
                .row(
                    s.language,
                    [language, d.hint(s.language_hint).into_any_element()],
                )
                .row(
                    t.skins.label,
                    [skin, d.hint(t.skins.hint).into_any_element()],
                )
                .draw(),
        )
        .draw()
}

/// How sound comes in (ADR 0043): the choice, what the chosen way receives
/// and needs, and with the apps' sound the output that takes the original.
fn entrance(d: &Draw) -> AnyElement {
    let t = d.t;
    let e = &t.entrance;
    let snapshot = &d.snapshot;
    let current = snapshot.entrance;
    let running = d.is_running();
    let blocked = |kind| {
        (!running && kind != current)
            .then(|| entrance_blocked(t, snapshot, kind))
            .flatten()
    };
    let locked = running.then(|| supervisor::disable_before_changing_entrance(t.language));
    let choice = d.choose(Choice {
        key: "entrance".into(),
        label: e.label.into(),
        about: None,
        current: ENTRANCE_KINDS.iter().position(|kind| *kind == current),
        items: ENTRANCE_KINDS
            .into_iter()
            .map(|kind| Item {
                value: match kind {
                    EntranceKind::Driver => "driver",
                    EntranceKind::AppSound => "app_sound",
                }
                .into(),
                label: entrance_name(t, kind).into(),
                blocked: blocked(kind).map(Into::into),
                intent: Intent::ChooseEntrance(kind),
            })
            .collect(),
        placeholder: None,
        locked: locked.map(Into::into),
        fills: false,
    });
    let about = std::iter::once(entrance_gets(t, current).to_owned())
        .chain(entrance_needs(t, current, snapshot))
        .collect::<Vec<_>>()
        .join(" ");
    let why = ENTRANCE_KINDS.into_iter().find_map(blocked);
    let mut rows = d.form().row(
        e.label,
        [
            Some(choice),
            locked.map(|words| d.hint(words).into_any_element()),
            why.map(|words| d.warning(words).into_any_element()),
            Some(d.hint(about).into_any_element()),
        ]
        .into_iter()
        .flatten(),
    );
    if app_mode(snapshot) {
        let locked = output_path_locked(t, snapshot);
        rows = rows.row_led(
            e.discard,
            20.,
            [
                Some(d.hint(e.discard_hint).into_any_element()),
                Some(discard_list(d, "settings-discard", locked)),
                locked.map(|words| d.hint(words).into_any_element()),
            ]
            .into_iter()
            .flatten(),
        );
    }
    d.panel("entrance", e.label, 1).child(rows.draw()).draw()
}

fn output_path(d: &Draw) -> AnyElement {
    let t = d.t;
    let s = &t.settings;
    let e = &t.entrance;
    let snapshot = &d.snapshot;
    let apps = app_mode(snapshot);
    let running = d.is_running();
    let current = snapshot.output_path;
    let locked = output_path_locked(t, snapshot);
    let about = output_path_hint(t, snapshot);
    let paths = [
        (
            OutputPath::Wasapi,
            "wasapi",
            if apps { e.wasapi } else { s.output_path_wasapi },
        ),
        (
            OutputPath::KernelStreaming,
            "kernel_streaming",
            t.meters.kernel_streaming,
        ),
    ];
    let choice = d.choose(Choice {
        key: "output-path".into(),
        label: s.output_path.into(),
        about: None,
        current: paths.iter().position(|(path, ..)| *path == current),
        items: paths
            .into_iter()
            .map(|(path, value, label)| Item {
                value: value.into(),
                label: label.into(),
                // The apps' sound never opens kernel streaming (ADR 0043).
                blocked: (apps && path == OutputPath::KernelStreaming && path != current)
                    .then(|| about.into()),
                intent: Intent::SetOutputPath(path),
            })
            .collect(),
        placeholder: None,
        locked: locked.map(Into::into),
        fills: false,
    });
    let mut rows = d.form().row(
        s.output_path,
        [
            Some(choice),
            locked.map(|words| d.hint(words).into_any_element()),
            Some(d.hint(about).into_any_element()),
        ]
        .into_iter()
        .flatten(),
    );
    if apps {
        let sending = match d.sending.as_deref() {
            Some(Intent::SetAppCaptureExclusive(on)) => Some(*on),
            _ => None,
        };
        let exclusive = d.toggle(
            Toggle {
                key: "app-capture-exclusive",
                label: e.exclusive,
                about: None,
                on: sending.unwrap_or(snapshot.app_capture.exclusive),
                locked: None,
                follows_busy: true,
                busy: sending.is_some(),
            },
            |on| d.sender(Intent::SetAppCaptureExclusive(on)),
        );
        rows = rows.row(
            t.meters.output_mode,
            [
                Some(exclusive),
                Some(d.hint(e.exclusive_hint).into_any_element()),
                running.then(|| d.hint(e.exclusive_when).into_any_element()),
            ]
            .into_iter()
            .flatten(),
        );
    }
    d.panel("output-path", t.status.output, 2)
        .child(rows.draw())
        .draw()
}

fn routing(d: &Draw) -> AnyElement {
    let t = d.t;
    let s = &t.settings;
    let panel = d.panel("routing", s.routing, 3);
    // The apps' sound has no inputs to send apps to (ADR 0043).
    if app_mode(&d.snapshot) {
        return panel.child(d.muted(t.entrance.driver_only)).draw();
    }
    let view = &d.snapshot.routing;
    let locked = routing_unavailable(t, &d.snapshot);
    let sending = match d.sending.as_deref() {
        Some(Intent::SetRoutingEnabled(on)) => Some(*on),
        _ => None,
    };
    let enabled = d.toggle(
        Toggle {
            key: "routing-enabled",
            label: s.routing_enabled,
            about: None,
            on: sending.unwrap_or(view.enabled),
            locked: locked.map(Into::into),
            follows_busy: true,
            busy: sending.is_some(),
        },
        |on| d.sender(Intent::SetRoutingEnabled(on)),
    );
    let about = (s.routing_hint)(&t.names.endpoint_pass, &t.names.endpoint_main);
    let rows = d.form().row(
        t.status.state_label,
        [
            Some(enabled),
            locked.map(|words| d.warning(words).into_any_element()),
            Some(d.hint(about).into_any_element()),
        ]
        .into_iter()
        .flatten(),
    );
    let playing = (view.available || !view.apps.is_empty()).then(|| {
        let table = if view.apps.is_empty() {
            d.muted(s.routing_no_apps).into_any_element()
        } else {
            playing_apps(d, locked)
        };
        titled(d, s.routing_apps, table)
    });
    let others = other_rules(d, locked).map(|table| titled(d, s.routing_others, table));
    panel
        .child(rows.draw())
        .children(playing)
        .children(others)
        .draw()
}

/// A table under its own small heading.
pub(crate) fn titled(d: &Draw, title: &'static str, table: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .pt(px(4.))
        .child(d.heading(title))
        .child(table)
        .into_any_element()
}

fn playing_apps(d: &Draw, locked: Option<&'static str>) -> AnyElement {
    let s = &d.t.settings;
    let rows = d.snapshot.routing.apps.iter().map(|app| {
        let rules = std::iter::once(None).chain(ENTRANCES.map(Some));
        let rule = d.grouped(app.display_name.clone(), || {
            d.choose(Choice {
                key: format!("routing-rule-{}", app.exe).into(),
                label: s.routing_rule.into(),
                about: Some(app.display_name.clone().into()),
                current: rules.clone().position(|rule| rule == app.rule),
                items: rules
                    .clone()
                    .map(|rule| Item {
                        value: match rule {
                            None => "none",
                            Some(Entrance::Main) => "main",
                            Some(Entrance::Music) => "music",
                            Some(Entrance::Pass) => "pass",
                        }
                        .into(),
                        label: rule
                            .map_or(s.routing_no_rule, |to| endpoint(d.t, to))
                            .into(),
                        blocked: None,
                        intent: Intent::SetAppRule(AppRule {
                            exe: app.exe.clone(),
                            entrance: rule,
                        }),
                    })
                    .collect(),
                placeholder: None,
                locked: locked.map(Into::into),
                fills: true,
            })
        });
        let name = stack([
            print(app.display_name.clone()).into_any_element(),
            div()
                .caption()
                .text_color(d.p.text_2)
                .child(print(app.exe.clone()))
                .into_any_element(),
        ]);
        let now = app.entrance_now.map_or("-", |now| endpoint(d.t, now));
        let now = stack(
            [
                Some(print(now).into_any_element()),
                app.moved
                    .then(|| d.hint(s.routing_moved).into_any_element()),
            ]
            .into_iter()
            .flatten(),
        );
        Line::of([name, now, rule])
    });
    // An input's name is read to its end in a narrow window too.
    let cols = if d.room.has_label_column() && d.room.width < 760. {
        vec![Col::Share(0.8), Col::Share(1.), Col::Share(1.25)]
    } else {
        vec![Col::Share(1.); 3]
    };
    d.grid(Grid {
        id: "routing-apps",
        label: s.routing_apps.into(),
        cols,
        head: vec![
            s.routing_app.into(),
            s.routing_now.into(),
            s.routing_rule.into(),
        ],
        rows: rows.collect(),
    })
}

/// The rules of apps that are not playing now.
fn other_rules(d: &Draw, locked: Option<&'static str>) -> Option<AnyElement> {
    let s = &d.t.settings;
    let view = &d.snapshot.routing;
    let rows: Vec<Line> = view
        .rules
        .iter()
        .filter(|rule| !view.apps.iter().any(|app| app.exe == rule.exe))
        .map(|rule| {
            let row = rule_row(d.t, rule);
            let end = match row.intent {
                None => d.muted(row.label).into_any_element(),
                Some(intent) => d.grouped(rule.exe.clone(), || {
                    d.act(format!("routing-remove-{}", rule.exe), row.label, intent)
                        .about(rule.exe.clone())
                        .quiet()
                        .locked(locked)
                        .draw()
                }),
            };
            let was = row.previous.map(|was| d.hint(was).into_any_element());
            Line::of([
                cell(rule.exe.clone()),
                stack([Some(cell(row.entrance)), was].into_iter().flatten()),
                div().flex().justify_end().child(end).into_any_element(),
            ])
        })
        .collect();
    (!rows.is_empty()).then(|| {
        d.grid(Grid {
            id: "routing-others",
            label: s.routing_others.into(),
            cols: vec![Col::Share(1.), Col::Share(1.), Col::Share(1.)],
            head: vec![
                s.routing_exe.into(),
                s.routing_rule.into(),
                SharedString::default(),
            ],
            rows,
        })
    })
}

fn asio(d: &Draw, window: &mut Window, cx: &mut App) -> AnyElement {
    let t = d.t;
    let s = &t.settings;
    // A change in flight already stands where it goes.
    let now = asio_settings(d.frame);
    let off: Option<SharedString> = (!now.enabled).then(|| t.console.asio_off.into());
    let power = d.toggle(
        Toggle {
            key: "asio-enabled",
            label: s.asio_enabled,
            about: None,
            on: now.enabled,
            locked: None,
            follows_busy: true,
            busy: d.is_sending(|it| matches!(it, Intent::SetAsioEnabled(_))),
        },
        |on| d.sender(Intent::SetAsioEnabled(on)),
    );
    let layouts = d.choose(Choice {
        key: "asio-layout".into(),
        label: s.asio_layout.into(),
        about: None,
        current: AsioLayout::ALL.iter().position(|it| *it == now.layout),
        items: AsioLayout::ALL
            .into_iter()
            .map(|it| Item {
                value: it.name().into(),
                label: format!("{} ({})", it.name(), (t.format.channels)(&channels(it))).into(),
                blocked: None,
                intent: Intent::SetAsioLayout(it),
            })
            .collect(),
        placeholder: None,
        locked: off.clone(),
        fills: false,
    });
    let dial = d.state.attenuation.clone();
    let value = dial.update(cx, |dial, cx| {
        dial.follow(now.system_attenuation_db, window, cx)
    });
    let attenuation = d.range(
        Range {
            dial,
            value,
            label: s.asio_attenuation,
            says: attenuation_text(t, value),
            locked: off,
        },
        cx,
    );
    d.panel("asio", t.asio, 4)
        .child(
            d.form()
                .row(
                    t.status.state_label,
                    [
                        power,
                        d.hint((s.asio_hint)(&asio_device())).into_any_element(),
                        d.hint(s.asio_limits).into_any_element(),
                    ],
                )
                .row(
                    s.asio_layout,
                    [layouts, d.hint(s.asio_layout_hint).into_any_element()],
                )
                .row(
                    s.asio_attenuation,
                    [
                        attenuation,
                        d.hint(s.asio_attenuation_hint).into_any_element(),
                    ],
                )
                .draw(),
        )
        .draw()
}

/// `7.1.4` is twelve channels.
fn channels(layout: AsioLayout) -> u32 {
    layout
        .name()
        .split('.')
        .filter_map(|part| part.parse::<u32>().ok())
        .sum()
}

fn maintenance(d: &Draw) -> AnyElement {
    let t = d.t;
    let s = &t.settings;
    let update: Vec<AnyElement> = match &d.view.update {
        None => vec![d.para(s.update_unknown).into_any_element()],
        Some(update) => {
            let now = d.para((s.update_current)(&update.current));
            match &update.ready {
                None => vec![
                    now.into_any_element(),
                    d.hint(s.update_none).into_any_element(),
                ],
                Some(ready) => vec![
                    now.into_any_element(),
                    d.para((s.update_ready)(ready)).into_any_element(),
                    d.press(
                        "update-apply",
                        s.update_apply,
                        from_click(d.frame.does(|screen, cx| screen.apply_update(cx))),
                    )
                    .draw(),
                ],
            }
        }
    };
    let record = d
        .act("record", s.record, Intent::StartDiagnosticRecording)
        .draw();
    d.panel("maintenance", t.console.maintenance, 5)
        .child(
            d.form()
                .row_led(s.update, 21., update)
                .row(
                    s.diagnostics,
                    [
                        actions([record]).into_any_element(),
                        d.hint(s.record_hint).into_any_element(),
                    ],
                )
                .draw(),
        )
        .draw()
}

/// This PC and its driver, and both as text for a report.
fn pc(d: &Draw) -> AnyElement {
    let t = d.t;
    let s = &t.settings;
    let snapshot = &d.snapshot;
    let platform = snapshot.platform.as_ref().map(|it| platform_rows(t, it));
    let driver = snapshot.driver.as_ref().map(|it| driver_rows(t, it));
    let version = d.view.update.as_ref().map(|it| it.current.clone());
    let report = version
        .map(|version| (t.names.product, version))
        .into_iter()
        .chain(platform.clone().into_iter().flatten())
        .chain(driver.clone().into_iter().flatten())
        .map(|(label, value)| format!("{label}: {value}"))
        .collect::<Vec<_>>()
        .join("\n");
    let facts = |rows: Option<Vec<(&'static str, String)>>, none: &'static str| match rows {
        None => d.muted(none).into_any_element(),
        Some(rows) => rows
            .into_iter()
            .fold(d.facts(), |facts, (label, value)| {
                facts.row(label, [print(value)])
            })
            .draw()
            .into_any_element(),
    };
    let copy = platform.is_some().then(|| {
        d.grouped(s.platform, || {
            d.copy("copy-report", report, t.console.copy_report, true)
        })
    });
    let pc = d
        .panel("platform", s.platform, 6)
        .aside(copy)
        .child(facts(platform, s.unknown))
        .draw();
    let driver_panel = d
        .panel("driver", s.driver, 6)
        .child(facts(
            driver,
            if app_mode(snapshot) {
                t.entrance.driver_only
            } else {
                s.unknown
            },
        ))
        .draw();
    split(d, pc, driver_panel)
}

/// Two panels beside each other, or one under the other in a narrow window.
pub(crate) fn split(d: &Draw, left: AnyElement, right: AnyElement) -> AnyElement {
    let side = |panel: AnyElement| {
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .when(d.room.splits(), |this| {
                this.flex_basis(px(0.)).flex_grow(1.)
            })
            .child(panel)
    };
    div()
        .flex()
        .gap(px(16.))
        .when(!d.room.splits(), |this| this.flex_col())
        .child(side(left))
        .child(side(right))
        .into_any_element()
}
