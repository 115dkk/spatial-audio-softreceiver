//! The settings face: the on/off options as a bank of DIP switches, the
//! entrance and the output path as slide switches, the language and the skin
//! as rotary selectors, the input each app plays into as a routing matrix,
//! the ASIO input's layouts as keys and its attenuation as a knob, the
//! update's and the diagnostic recording's keys, and what the supervisor
//! knows about this PC and the driver on spec plates.

use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, SharedString, Stateful, div};
use screen_model::entrance::{
    ENTRANCE_KINDS, app_mode, capture_of, entrance_blocked, entrance_gets, entrance_key,
    entrance_name, entrance_needs, entrance_of,
};
use screen_model::facts::{driver_rows, platform_rows};
use screen_model::settings::entrance_name as endpoint;
use screen_model::settings::{
    asio_device, asio_settings, attenuation_text, output_path_hint, output_path_locked,
    routing_unavailable,
};
use ssr_types::app::{
    AsioLayout, AsioSettings, Entrance, EntranceKind, Intent, Language, OutputPath, Skin,
};

use crate::controls::{discard_row, families};
use crate::frame::etched_room;
use crate::parts::{
    Cap as _, Encoder, FINE, Glow, IKey, KeyRow, LABEL, Lever, MKey, Notes, Rotary, SMALL, Slide,
    Stop, VALUE, dip, dip_legend, group, hairline, lock_lamp, mark, readout, say, spec, tag,
};
use crate::routing::routing;
use crate::scope::Scope;
use crate::theme::Tone;

/// A sentence of the manual under its parts, parted from them by a hairline.
fn manual(scope: &Scope, words: impl Into<SharedString>) -> Vec<Div> {
    if !scope.manual {
        return Vec::new();
    }
    vec![hairline(scope), say(scope, FINE, words)]
}

/// The on/off options. Under the bank, with the manual out, a line per lever
/// says what the lever's position does now.
fn options(scope: &Scope, notes: &mut Notes) -> Stateful<Div> {
    let t = scope.t;
    let s = &t.settings;
    let snapshot = &scope.snapshot;
    let on = scope.view.autostart_wanted.or(scope.view.autostart) == Some(true);
    let wanted = scope.view.autostart_wanted.is_some();
    let words = if on {
        s.autostart_hint
    } else {
        s.autostart_off
    };
    let mut legend: Vec<SharedString> = vec![words.into()];
    let mut levers = vec![
        Lever::new(scope, "autostart", s.autostart, on)
            .off(scope.view.autostart.is_none())
            .locked(wanted)
            .busy(wanted)
            .about(words)
            .press(scope.does(move |screen, cx| screen.set_autostart(!on, cx))),
    ];
    // The app-sound entrance has no endpoints to send apps to (ADR 0043).
    if !app_mode(snapshot) {
        let shut = routing_unavailable(t, snapshot);
        let sending = match scope.sending.as_deref() {
            Some(Intent::SetRoutingEnabled(on)) => Some(*on),
            _ => None,
        };
        let on = sending.unwrap_or(snapshot.routing.enabled);
        let words: SharedString = if on && shut.is_none() {
            (s.routing_hint)(&endpoint(t, Entrance::Pass), &endpoint(t, Entrance::Main)).into()
        } else {
            s.routing_off.into()
        };
        let at = shut.map(|why| notes.add(Tone::Wait, Glow::On, None, why));
        let about = match shut {
            Some(why) => format!("{why} {words}").into(),
            None => words.clone(),
        };
        levers.push(
            Lever::new(scope, "routing-enabled", s.routing_enabled, on)
                .off(shut.is_some())
                .locked(scope.busy())
                .busy(sending.is_some())
                .about(about)
                .mark(at.map(|at| mark(scope, Some((Tone::Wait, Glow::On)), at)))
                .press(scope.sends(Intent::SetRoutingEnabled(!on))),
        );
        legend.push(words);
    }
    let on = asio_settings(&scope.frame).enabled;
    let words: SharedString = if on {
        (s.asio_hint)(&asio_device()).into()
    } else {
        s.asio_off.into()
    };
    levers.push(
        Lever::new(scope, "asio-enabled", s.asio_enabled, on)
            .locked(scope.busy())
            .busy(scope.is_sending(|it| matches!(it, Intent::SetAsioEnabled(_))))
            .about(format!("{words} {}", s.asio_limits))
            .press(scope.sends(Intent::SetAsioEnabled(!on))),
    );
    legend.push(words);
    group(scope, t.pedal.options)
        .child(dip(scope, t.facts.on, levers))
        .when(scope.manual, |it| {
            it.child(hairline(scope)).child(dip_legend(scope, legend))
        })
}

/// A switch and the lamp that says the running engine holds it.
fn held(scope: &Scope, switch: Slide, note: Option<usize>) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(scope.px(9.))
        .child(switch.centred())
        .child(lock_lamp(scope, note))
}

/// The entrance sound comes in through (ADR 0043), taken only while the
/// engine is off. A stop this PC cannot run is off beside the reason.
fn entrance(scope: &Scope, notes: &mut Notes) -> Stateful<Div> {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let sending = match scope.sending.as_deref() {
        Some(Intent::ChooseEntrance(kind)) => Some(*kind),
        _ => None,
    };
    let current = sending.unwrap_or(entrance_of(snapshot));
    let running = scope.is_running();
    let other = match current {
        EntranceKind::Driver => EntranceKind::AppSound,
        EntranceKind::AppSound => EntranceKind::Driver,
    };
    let why = entrance_blocked(t, snapshot, other);
    let at = why
        .as_ref()
        .filter(|_| running)
        .map(|why| notes.add(Tone::Wait, Glow::On, None, why.clone()));
    let blocked = why.clone().filter(|_| !running);
    let stops = ENTRANCE_KINDS.map(|kind| {
        let about = [
            blocked.clone().filter(|_| kind == other),
            Some(entrance_gets(t, kind).to_owned()),
        ];
        Stop::new(entrance_key(kind), entrance_name(t, kind), kind == current)
            .off(kind == other && blocked.is_some())
            .about(Some(
                about.into_iter().flatten().collect::<Vec<_>>().join(" "),
            ))
            .press(scope.sends(Intent::ChooseEntrance(kind)))
    });
    let needs = entrance_needs(t, current, snapshot).join(" ");
    let about = [why.filter(|_| running), Some(needs.clone())];
    let switch = Slide::new(scope, "entrance", t.entrance.label, stops)
        .about(Some(
            about.into_iter().flatten().collect::<Vec<_>>().join(" "),
        ))
        .held(running)
        .locked(scope.busy())
        .busy(sending.is_some());
    group(scope, t.entrance.label)
        .child(held(scope, switch, at))
        .children(blocked.map(|why| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(scope.px(6.))
                .child(tag(scope, t.entrance.unavailable))
                .child(say(scope, FINE, why))
        }))
        .when(scope.manual, |it| {
            it.child(hairline(scope))
                .child(say(scope, FINE, entrance_gets(t, current)))
                .child(say(scope, FINE, needs))
        })
}

/// WASAPI or kernel streaming (ADR 0028), taken only while the engine is
/// off. The app-sound entrance opens WASAPI alone (ADR 0043), shared unless
/// its own lever says otherwise.
fn output_path(scope: &Scope, notes: &mut Notes) -> Stateful<Div> {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let apps = app_mode(snapshot);
    let locked = output_path_locked(t, snapshot);
    let sending = match scope.sending.as_deref() {
        Some(Intent::SetOutputPath(path)) => Some(*path),
        _ => None,
    };
    let current = sending.unwrap_or(snapshot.output_path);
    let hint = output_path_hint(t, snapshot);
    let at = locked.map(|why| notes.add(Tone::Wait, Glow::On, None, why));
    let stop = |key: &'static str, name: &'static str, path: OutputPath| {
        Stop::new(key, name, path == current).press(scope.sends(Intent::SetOutputPath(path)))
    };
    let stops = [
        stop(
            "output-path-wasapi",
            if apps {
                t.entrance.wasapi
            } else {
                t.settings.output_path_wasapi
            },
            OutputPath::Wasapi,
        ),
        stop(
            "output-path-kernel_streaming",
            t.meters.kernel_streaming,
            OutputPath::KernelStreaming,
        )
        .off(apps && current != OutputPath::KernelStreaming)
        .about(apps.then_some(hint)),
    ];
    let about = [locked, Some(hint)];
    let switch = Slide::new(scope, "output-path", t.settings.output_path, stops)
        .about(Some(
            about.into_iter().flatten().collect::<Vec<_>>().join(" "),
        ))
        .held(locked.is_some())
        .locked(scope.busy())
        .busy(sending.is_some());
    let exclusive = apps.then(|| {
        let e = &t.entrance;
        let sending = match scope.sending.as_deref() {
            Some(Intent::SetAppCaptureExclusive(on)) => Some(*on),
            _ => None,
        };
        let on = sending.unwrap_or(capture_of(snapshot).exclusive);
        let words = if on { e.exclusive_on } else { e.exclusive_off };
        // It can be moved while the engine runs; it counts from the next
        // start.
        let when = scope.is_running().then_some(e.exclusive_when);
        let at = when.map(|when| notes.add(Tone::Wait, Glow::On, None, when));
        let about = [Some(words), when];
        div()
            .flex()
            .flex_col()
            .gap(scope.px(12.))
            .child(hairline(scope))
            .child(dip(
                scope,
                t.facts.on,
                vec![
                    Lever::new(scope, "app-capture-exclusive", e.exclusive, on)
                        .locked(scope.busy())
                        .busy(sending.is_some())
                        .about(about.into_iter().flatten().collect::<Vec<_>>().join(" "))
                        .mark(at.map(|at| mark(scope, None, at)))
                        .press(scope.sends(Intent::SetAppCaptureExclusive(!on))),
                ],
            ))
            .children(scope.manual.then(|| dip_legend(scope, vec![words.into()])))
    });
    group(scope, t.settings.output_path)
        .child(held(scope, switch, at))
        .children(scope.manual.then(|| say(scope, FINE, hint)))
        .children(exclusive)
}

fn language(scope: &Scope) -> Stateful<Div> {
    let s = &scope.t.settings;
    let sending = match scope.sending.as_deref() {
        Some(Intent::SetLanguage(choice)) => Some(*choice),
        _ => None,
    };
    let at = sending.unwrap_or(scope.snapshot.language_choice);
    let stop = |key: &'static str, name: &'static str, choice: Option<Language>| {
        Stop::new(key, name, at == choice).press(scope.sends(Intent::SetLanguage(choice)))
    };
    group(scope, s.language)
        .child(Rotary {
            scope: scope.clone(),
            key: "language",
            label: s.language.into(),
            about: Some(s.language_hint.into()),
            stops: vec![
                stop("language-auto", s.language_auto, None),
                stop("language-ko", s.language_ko, Some(Language::Ko)),
                stop("language-en", s.language_en, Some(Language::En)),
            ],
            locked: scope.busy(),
            busy: sending.is_some(),
        })
        .children(manual(scope, s.language_hint))
}

/// The skin (ADR 0041). The supervisor saves it and the window changes.
fn skin(scope: &Scope) -> Stateful<Div> {
    let s = &scope.t.skins;
    let sending = match scope.sending.as_deref() {
        Some(Intent::SetSkin(skin)) => Some(*skin),
        _ => None,
    };
    let at = sending.unwrap_or(Skin::Pedal);
    let stop = |key: &'static str, name: &'static str, skin: Skin| {
        Stop::new(key, name, at == skin).press(scope.sends(Intent::SetSkin(skin)))
    };
    group(scope, s.label)
        .child(Rotary {
            scope: scope.clone(),
            key: "skin",
            label: s.label.into(),
            about: Some(s.hint.into()),
            stops: vec![
                stop("skin-standard", s.standard, Skin::Standard),
                stop("skin-pedal", s.pedal, Skin::Pedal),
                stop("skin-console", s.console, Skin::Console),
                stop("skin-playground", s.playground, Skin::Playground),
            ],
            locked: scope.busy(),
            busy: sending.is_some(),
        })
        .children(manual(scope, s.hint))
}

/// The ASIO input (ADR 0025): the layout a DAW sends and how much the
/// system's sound is lowered meanwhile.
fn asio(scope: &Scope) -> Stateful<Div> {
    let t = scope.t;
    let s = &t.settings;
    let now = asio_settings(&scope.frame);
    let off = !now.enabled;
    let sending = match scope.sending.as_deref() {
        Some(Intent::SetAsioLayout(layout)) => AsioLayout::ALL.iter().position(|it| it == layout),
        _ => None,
    };
    let mut row = KeyRow::new(scope, "asio-layout", s.asio_layout)
        .small()
        .lines(families(AsioLayout::ALL.map(AsioLayout::name)), 56.)
        .about(Some(s.asio_layout_hint.into()))
        .locked(scope.busy())
        .sending(sending);
    for layout in AsioLayout::ALL {
        let channels: u32 = layout
            .name()
            .split('.')
            .filter_map(|it| it.parse::<u32>().ok())
            .sum();
        row = row.stop(
            Stop::new(
                format!("asio-layout-{}", layout.name()),
                layout.name(),
                layout == now.layout,
            )
            .off(off)
            .press(scope.sends(Intent::SetAsioLayout(layout))),
            Some(format!("{channels} {}", t.pedal.channels_unit).into()),
        );
    }
    let settled = now.system_attenuation_db;
    let value = scope.held.attenuation.unwrap_or(settled);
    let _ = scope.sends(Intent::SetAsioSystemAttenuation(settled));
    let (pedal, screen) = (scope.pedal.clone(), scope.screen.clone());
    let most = AsioSettings::MAX_SYSTEM_ATTENUATION_DB;
    let knob = Encoder {
        scope: scope.clone(),
        key: "asio-attenuation",
        label: s.asio_attenuation.into(),
        about: Some(s.asio_attenuation_hint.into()),
        min: 0.,
        max: most,
        step: 1.,
        settled,
        turning: scope.held.attenuation,
        said: attenuation_text(t, value).into(),
        ring: 0,
        ends: None,
        width: 48.,
        off,
        locked: scope.busy(),
        busy: scope.is_sending(|it| matches!(it, Intent::SetAsioSystemAttenuation(_))),
        turned: Rc::new(move |to, _, cx| {
            let _ = pedal.update(cx, |pedal, cx| {
                pedal.held.attenuation = to;
                cx.notify();
            });
        }),
        commit: Rc::new(move |to, _, cx| {
            screen.update(cx, |screen, cx| {
                screen.send(Intent::SetAsioSystemAttenuation(to), cx);
            });
        }),
    };
    group(scope, t.asio)
        .children(scope.manual.then(|| say(scope, FINE, s.asio_limits)))
        .child(say(scope, LABEL, s.asio_layout))
        .child(div().ml(-scope.px(9.)).child(row))
        .children(scope.manual.then(|| say(scope, FINE, s.asio_layout_hint)))
        .child(hairline(scope))
        .child(say(scope, LABEL, s.asio_attenuation))
        .child(
            div()
                .flex()
                .items_center()
                .gap(scope.px(12.))
                .ml(-scope.px(6.))
                .child(knob)
                .child(readout(
                    scope,
                    (2, 22.),
                    &if off {
                        String::new()
                    } else {
                        format!("{value:.0}")
                    },
                    t.profile.gain_unit,
                    "",
                ))
                .children((value >= most && !off).then(|| tag(scope, t.status.muted))),
        )
        .children(
            scope
                .manual
                .then(|| say(scope, FINE, s.asio_attenuation_hint)),
        )
}

/// The running version, and the downloaded one with the key that applies it.
/// The app restarts, so the key has no light (법칙 3).
fn update(scope: &Scope) -> Stateful<Div> {
    let s = &scope.t.settings;
    let plate = group(scope, s.update);
    let Some(update) = &scope.view.update else {
        return plate.child(say(scope, FINE, s.update_unknown));
    };
    let plate = plate.child(say(scope, VALUE, (s.update_current)(&update.current)));
    match &update.ready {
        None => plate.children(scope.manual.then(|| say(scope, FINE, s.update_none))),
        Some(ready) => plate
            .child(say(scope, FINE.inked(true), (s.update_ready)(ready)))
            .child(
                div().flex().child(
                    MKey::new(scope, "update-apply", s.update_apply)
                        .beside()
                        .locked(scope.busy())
                        .press(scope.does(|screen, cx| screen.apply_update(cx))),
                ),
            ),
    }
}

/// The diagnostic recording's key, its ring red while one is being started.
fn diagnostics(scope: &Scope) -> Stateful<Div> {
    let s = &scope.t.settings;
    let busy = scope.is_sending(|it| *it == Intent::StartDiagnosticRecording);
    group(scope, s.diagnostics)
        .child(
            div().flex().child(
                IKey::new(scope, "record", s.record)
                    .tone(Tone::Fault)
                    .beside()
                    .lit(busy)
                    .busy(busy)
                    .locked(scope.busy())
                    .about(Some(s.record_hint))
                    .press(scope.sends(Intent::StartDiagnosticRecording)),
            ),
        )
        .children(manual(scope, s.record_hint))
}

fn plate(
    scope: &Scope,
    title: &'static str,
    rows: Option<Vec<(&'static str, String)>>,
    none: &'static str,
) -> Stateful<Div> {
    let plate = group(scope, title);
    match rows {
        Some(rows) => plate.child(spec(
            scope,
            rows.into_iter()
                .map(|(name, value)| (name.into(), value.into())),
        )),
        None => plate.child(say(scope, SMALL, none)),
    }
}

/// Between the groups of a column.
const GAP: f32 = 21.;

/// The settings page.
pub(crate) fn settings(scope: &Scope) -> AnyElement {
    let t = scope.t;
    let snapshot = &scope.snapshot;
    let apps = app_mode(snapshot);
    let mut notes = Notes::default();
    let options = options(scope, &mut notes).into_any_element();
    let entrance = entrance(scope, &mut notes).into_any_element();
    let path = output_path(scope, &mut notes).into_any_element();
    let discard = apps.then(|| {
        let locked = output_path_locked(t, snapshot);
        let at = locked.map(|why| notes.add(Tone::Wait, Glow::On, None, why));
        group(scope, t.entrance.discard)
            .children(
                scope
                    .manual
                    .then(|| say(scope, FINE, t.entrance.discard_hint)),
            )
            .child(discard_row(scope, "settings-discard", locked, 0.))
            .children(at.map(|at| lock_lamp(scope, Some(at))))
            .into_any_element()
    });
    let routing = routing(scope).into_any_element();
    let asio = asio(scope).into_any_element();
    let language = language(scope).into_any_element();
    let skin = skin(scope).into_any_element();
    let update = update(scope).into_any_element();
    let diagnostics = diagnostics(scope).into_any_element();
    let platform = plate(
        scope,
        t.settings.platform,
        snapshot.platform.as_ref().map(|it| platform_rows(t, it)),
        t.settings.unknown,
    )
    .into_any_element();
    let driver = plate(
        scope,
        t.settings.driver,
        snapshot.driver.as_ref().map(|it| driver_rows(t, it)),
        if apps {
            t.entrance.driver_only
        } else {
            t.settings.unknown
        },
    )
    .into_any_element();
    let notes = notes.plate(scope).map(IntoElement::into_any_element);

    let width = scope.width();
    let gap = 16.;
    let mut first = vec![options, entrance, path];
    first.extend(notes);
    let (shares, stacks): (&[f32], Vec<Vec<AnyElement>>) = if width >= 1150. {
        let mut third = vec![routing];
        third.extend(discard);
        (
            &[0.237, 0.25, 0.284, 0.229],
            vec![
                first,
                vec![language, skin, update, diagnostics],
                third,
                vec![asio, platform, driver],
            ],
        )
    } else if width >= 860. {
        let mut third = vec![routing];
        third.extend(discard);
        third.extend([platform, driver]);
        first.extend([update, diagnostics]);
        (
            &[0.31, 0.32, 0.37],
            vec![first, vec![language, skin, asio], third],
        )
    } else {
        first.extend([language, skin, update, diagnostics]);
        let mut second = vec![routing];
        second.extend(discard);
        second.extend([asio, platform, driver]);
        (&[0.48, 0.52], vec![first, second])
    };
    let room = width - gap * (shares.len() as f32 - 1.);
    let mut columns: Vec<Div> = stacks
        .into_iter()
        .zip(shares)
        .map(|(stack, share)| {
            div()
                .flex_none()
                .w(scope.px((room * share).floor()))
                .flex()
                .flex_col()
                .gap(scope.px(GAP))
                .children(stack)
        })
        .collect();
    // The longer lists stand on the right: the room under the first two
    // columns is one, and so is what is etched in it.
    if columns.len() > 2 {
        let rest = columns.split_off(2);
        let pair = div()
            .flex_none()
            .flex()
            .items_start()
            .gap(scope.px(gap))
            .children(columns);
        columns = vec![
            div()
                .flex_none()
                .flex()
                .flex_col()
                .child(pair)
                .child(etched_room(scope, 0.)),
        ];
        columns.extend(rest);
    }
    div()
        .id("settings")
        .flex_grow_1()
        .flex_shrink_0()
        .pt(scope.px(10.))
        .flex()
        .items_stretch()
        .gap(scope.px(gap))
        .children(columns)
        .into_any_element()
}
