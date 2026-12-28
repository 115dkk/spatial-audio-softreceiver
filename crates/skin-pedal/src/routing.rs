//! Which input each app plays into (ADR 0028) as a routing matrix (법칙 2):
//! an app a row, an input a column, an illuminated key at each crossing. The
//! names this PC gives stand on label tape, the factory's rules in print
//! with a mark under the factory's input.

use gpui_kit::prelude::*;
use gpui_kit::{Div, Role, SharedString, Stateful, div};
use screen_kit::{print, px};
use screen_model::entrance::app_mode;
use ssr_types::app::{AppRule, Entrance, Intent};

use crate::materials::{cast, drawing};
use crate::parts::{
    Cap as _, FINE, Glow, IKey, LABEL, LedSize, MKey, Mark, SMALL, Type, group, led, say, tape,
};
use crate::scope::Scope;
use crate::theme::Tone;

const ENTRANCES: [Entrance; 3] = [Entrance::Main, Entrance::Music, Entrance::Pass];
/// A crossing's width, and the row's end.
const CELL: f32 = 40.;
const END: f32 = 42.;

const fn id(entrance: Entrance) -> &'static str {
    match entrance {
        Entrance::Main => "main",
        Entrance::Music => "music",
        Entrance::Pass => "pass",
    }
}

/// An input by the name printed by its jack.
fn short(scope: &Scope, entrance: Entrance) -> &'static str {
    let at = ENTRANCES.iter().position(|it| *it == entrance).unwrap_or(0);
    scope.t.pedal.lamps.get(at).copied().unwrap_or("")
}

/// An app with sound now, or a rule saved for one without.
struct Row {
    exe: String,
    name: SharedString,
    rule: Option<Entrance>,
    built_in: Option<Entrance>,
    /// Where it plays now; `None` for an app without sound.
    now: Option<Option<Entrance>>,
    moved: bool,
    /// The program's file as well, when the name is the app's own.
    file: Option<String>,
}

/// The factory's input: a small triangle printed under its key.
fn factory(scope: &Scope) -> Div {
    let ink = scope.palette.ink_2;
    let svg = drawing("factory", scope.palette.dark, || {
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 6"><path d="M4.5 .6L8.4 5.4H.6Z" fill="{ink}"/></svg>"##
        )
    });
    cast(scope, svg, (9., 6.), 0.)
}

const NAMED: Type = Type::new(12.5, 600).leading(1.35);

fn row(scope: &Scope, row: Row, shut: bool) -> Div {
    let t = scope.t;
    let s = &t.settings;
    let factory_set = row.built_in.is_some();
    let changed = factory_set && row.rule != row.built_in;
    // What the eye sees in the lights and the marks, in words.
    let said: Vec<String> = [
        row.file.clone(),
        row.now.map(|now| {
            format!(
                "{} {}",
                s.routing_now,
                now.map_or("-", |it| short(scope, it))
            )
        }),
        row.moved.then(|| s.routing_moved.to_owned()),
        row.rule.is_none().then(|| s.routing_no_rule.to_owned()),
        row.built_in.map(|it| {
            if changed {
                (s.routing_built_in_was)(&short(scope, it))
            } else {
                s.routing_built_in.to_owned()
            }
        }),
    ]
    .into_iter()
    .flatten()
    .collect();
    let said: SharedString = said.join(" · ").into();
    let sending = match scope.sending.as_deref() {
        Some(Intent::SetAppRule(rule)) if rule.exe == row.exe => Some(rule.entrance),
        _ => None,
    };
    let locked = scope.busy() || shut;
    let cells = ENTRANCES.into_iter().enumerate().map(|(lane, entrance)| {
        let on = row.rule == Some(entrance);
        // Pressing the lit key takes the rule away: the app plays where
        // Windows sends it.
        let rule = AppRule {
            exe: row.exe.clone(),
            entrance: (!on).then_some(entrance),
        };
        let key = IKey::new(
            scope,
            format!("routing-rule-{}-{}", row.exe, id(entrance)),
            format!("{}, {}", row.name, short(scope, entrance)),
        )
        .small()
        .unnamed()
        .tone(Tone::Lane(lane as u16))
        .latch(on)
        .lit(on)
        .dim(row.now == Some(Some(entrance)))
        .off(shut)
        .locked(locked)
        .busy(sending.is_some_and(|to| to == Some(entrance) || (to.is_none() && on)))
        .about(Some(said.clone()))
        .press(scope.sends(Intent::SetAppRule(rule)));
        div()
            .relative()
            .flex_none()
            .w(scope.px(CELL))
            .flex()
            .justify_center()
            .child(key)
            .children((row.built_in == Some(entrance)).then(|| {
                div()
                    .absolute()
                    .bottom(-scope.px(8.))
                    .left(px(0.))
                    .right(px(0.))
                    .flex()
                    .justify_center()
                    .child(factory(scope))
            }))
    });
    let end = (changed || (!factory_set && row.rule.is_some())).then(|| {
        let (label, mark) = if changed {
            (s.routing_restore, Mark::Back)
        } else {
            (s.routing_remove, Mark::Clear)
        };
        let intent = Intent::RemoveAppRule(row.exe.clone());
        let busy = scope.is_sending(|it| *it == intent);
        MKey::new(scope, format!("routing-remove-{}", row.exe), label)
            .small()
            .unnamed()
            .mark(mark)
            .off(shut)
            .locked(locked)
            .busy(busy)
            .about(Some(row.name.clone()))
            .press(scope.sends(intent))
    });
    let name = if factory_set {
        NAMED
            .set(scope)
            .child(print(row.name.clone()).one_line().lip(scope.lip()))
    } else {
        tape(scope, row.name.clone())
    };
    div()
        .flex()
        .items_center()
        .h(scope.px(42.))
        .border_t(px(1.))
        .border_color(scope.palette.rule_2)
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .pr(scope.px(8.))
                .child(name),
        )
        .children(cells)
        .child(
            div()
                .flex_none()
                .w(scope.px(END))
                .flex()
                .justify_end()
                .children(end),
        )
}

fn part(scope: &Scope, title: &'static str) -> Div {
    div()
        .flex()
        .items_end()
        .h(scope.px(30.))
        .pb(scope.px(5.))
        .child(say(scope, LABEL, title))
}

/// What a lit ring, a dim one and the marks say, printed once under the
/// matrix as a panel prints its lamps' legend.
fn legend(scope: &Scope, back: bool, clear: bool, playing: bool) -> Div {
    let s = &scope.t.settings;
    let entry = |mark: Div, words: &'static str| {
        div()
            .flex()
            .items_center()
            .gap(scope.px(8.))
            .child(mark)
            .child(say(scope, SMALL, words))
    };
    let cap = |mark: Mark| {
        let ink = scope.palette.ink_2;
        let svg = drawing("legend-mark", (scope.palette.dark, mark), || {
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-10 -7 20 14"><rect x="-9.3" y="-6.3" width="18.6" height="12.6" rx="2.4" fill="none" stroke="{ink}"/><g fill="{ink}" stroke="{ink}" transform="scale(.82)">{}</g></svg>"##,
                mark.path()
            )
        });
        cast(scope, svg, (20., 14.), 0.)
    };
    div()
        .flex()
        .flex_wrap()
        .gap_x(scope.px(18.))
        .gap_y(scope.px(8.))
        .child(entry(
            led(scope, Tone::White, Glow::On, LedSize::Sm),
            s.routing_rule,
        ))
        .when(playing, |it| {
            it.child(entry(
                led(scope, Tone::White, Glow::Dim, LedSize::Sm),
                s.routing_now,
            ))
        })
        .child(entry(factory(scope), s.routing_built_in))
        .when(back, |it| {
            it.child(entry(cap(Mark::Back), s.routing_restore))
        })
        .when(clear, |it| {
            it.child(entry(cap(Mark::Clear), s.routing_remove))
        })
}

/// The matrix: the apps with sound now, then the rules saved for others.
pub(crate) fn routing(scope: &Scope) -> Stateful<Div> {
    let t = scope.t;
    let s = &t.settings;
    let plate = group(scope, s.routing);
    if app_mode(&scope.snapshot) {
        return plate.child(say(scope, FINE, t.entrance.driver_only));
    }
    let view = &scope.snapshot.routing;
    let shut = !view.available;
    let built_in = |exe: &str| {
        view.rules
            .iter()
            .find(|rule| rule.exe == exe)
            .and_then(|rule| rule.built_in)
    };
    let playing: Vec<Row> = view
        .apps
        .iter()
        .map(|app| Row {
            exe: app.exe.clone(),
            name: if app.display_name.is_empty() {
                app.exe.clone().into()
            } else {
                app.display_name.clone().into()
            },
            rule: app.rule,
            built_in: built_in(&app.exe),
            now: Some(app.entrance_now),
            moved: app.moved,
            file: (!app.display_name.is_empty() && app.display_name != app.exe)
                .then(|| app.exe.clone()),
        })
        .collect();
    let others: Vec<Row> = view
        .rules
        .iter()
        .filter(|rule| view.apps.iter().all(|app| app.exe != rule.exe))
        .map(|rule| Row {
            exe: rule.exe.clone(),
            name: rule.exe.clone().into(),
            rule: rule.entrance,
            built_in: rule.built_in,
            now: None,
            moved: false,
            file: None,
        })
        .collect();
    let all = || playing.iter().chain(&others);
    let back = all().any(|it| it.built_in.is_some() && it.rule != it.built_in);
    let clear = all().any(|it| it.built_in.is_none() && it.rule.is_some());
    let any = !playing.is_empty();
    let head = div()
        .flex()
        .pb(scope.px(5.))
        .border_b(px(1.))
        .border_color(scope.palette.rule)
        .child(div().flex_1())
        .children(ENTRANCES.map(|entrance| {
            say(
                scope,
                Type::new(11., 700).leading(1.3),
                short(scope, entrance),
            )
            .flex_none()
            .w(scope.px(CELL))
            .text_center()
        }))
        .child(div().flex_none().w(scope.px(END)));
    // The supervisor lists no app where it cannot route them; "none playing"
    // would be a guess there.
    let apps = !shut || any;
    let matrix = div()
        .id("routing")
        .role(Role::Table)
        .aria_label(s.routing)
        .aria_description(if shut {
            s.routing_off.to_owned()
        } else {
            s.routing_rule.to_owned()
        })
        .flex()
        .flex_col()
        .child(head)
        .when(apps, |it| {
            it.child(part(scope, s.routing_apps))
                .children(playing.into_iter().map(|it| row(scope, it, shut)))
                .when(!any, |it| {
                    it.child(say(scope, FINE, s.routing_no_apps).pb(scope.px(6.)))
                })
        })
        .when(!others.is_empty(), |it| {
            it.child(part(scope, s.routing_others))
                .children(others.into_iter().map(|it| row(scope, it, shut)))
        })
        .border_b(px(1.))
        .border_color(scope.palette.rule_2);
    plate.child(matrix).child(legend(scope, back, clear, any))
}
