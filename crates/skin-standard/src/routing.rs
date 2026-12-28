//! Which of the driver's inputs each app plays into: a switch for the whole
//! of it, the apps with sound now, and the rules for the others.

use std::iter;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, IntoElement, Role, SharedString, div};
use screen_kit::{print, px};
use screen_model::entrance::app_mode;
use screen_model::status::endpoint_name;
use ssr_i18n::supervisor;
use ssr_types::app::{AppRule, Entrance, Intent, RoutedApp, RuleView};

use crate::select::Item;
use crate::ui::{Ui, column};

const ENTRANCES: [(&str, Entrance); 3] = [
    ("main", Entrance::Main),
    ("music", Entrance::Music),
    ("pass", Entrance::Pass),
];

impl Ui {
    fn entrance_of(&self, entrance: Entrance) -> String {
        let at = match entrance {
            Entrance::Main => 0,
            Entrance::Music => 1,
            Entrance::Pass => 2,
        };
        endpoint_name(self.t, at)
    }

    pub fn routing(&self) -> Vec<AnyElement> {
        let t = self.t;
        let s = &t.settings;
        // App sound has no devices to send apps to.
        if app_mode(&self.snapshot) {
            return vec![self.hint(t.entrance.driver_only).into_any_element()];
        }
        let routing = &self.snapshot.routing;
        let locked = !routing.available;
        let sent = match self.sending.as_deref() {
            Some(Intent::SetRoutingEnabled(on)) => Some(*on),
            _ => None,
        };
        let why = locked.then(|| supervisor::entrance_routing_unavailable(t.language));
        let mut parts = vec![
            self.toggle("routing-enabled", s.routing_enabled)
                .locked(why)
                .hint((s.routing_hint)(
                    &self.entrance_of(Entrance::Pass),
                    &self.entrance_of(Entrance::Main),
                ))
                .on(sent.unwrap_or(routing.enabled))
                .waits()
                .sending(sent.is_some())
                .on_change(self.switches(Intent::SetRoutingEnabled))
                .into_any_element(),
        ];
        // Where Windows cannot route them no app is listed, and "none playing"
        // would be a guess.
        if routing.available || !routing.apps.is_empty() {
            parts.push(
                column(8.)
                    .child(self.name(s.routing_apps))
                    .child(if routing.apps.is_empty() {
                        self.hint(s.routing_no_apps)
                    } else {
                        self.playing(&routing.apps, locked)
                    })
                    .into_any_element(),
            );
        }
        let others: Vec<&RuleView> = routing
            .rules
            .iter()
            .filter(|rule| routing.apps.iter().all(|app| app.exe != rule.exe))
            .collect();
        if !others.is_empty() {
            parts.push(
                column(8.)
                    .child(self.name(s.routing_others))
                    .child(self.rules(&others, locked))
                    .into_any_element(),
            );
        }
        parts
    }

    /// The columns of both tables: the app takes what is left, and the last
    /// stands at the group's end with the other controls.
    fn columns(&self) -> (f32, f32) {
        if self.narrow {
            (188., 228.)
        } else {
            (216., 236.)
        }
    }

    fn table(&self, name: &'static str, heads: [&'static str; 3], rows: Vec<AnyElement>) -> Div {
        let (middle, end) = self.columns();
        let head = |text: &'static str| self.muted().child(print(text).one_line());
        div().child(
            div()
                .id(SharedString::from(format!("table-{name}")))
                .role(Role::Table)
                .aria_label(name)
                .child(
                    div()
                        .flex()
                        .gap(px(16.))
                        .pb(px(6.))
                        .child(head(heads[0]).flex_1())
                        .child(head(heads[1]).flex_none().w(px(middle)))
                        .child(head(heads[2]).flex_none().w(px(end))),
                )
                .children(rows),
        )
    }

    fn table_row(&self, id: String, cells: [AnyElement; 3], tall: f32) -> AnyElement {
        let (middle, end) = self.columns();
        let [first, second, third] = cells;
        div()
            .id(SharedString::from(id))
            .role(Role::Row)
            .flex()
            .items_center()
            .gap(px(16.))
            .min_h(px(tall))
            .py(px(6.))
            .border_t(px(1.))
            .border_color(self.c.line)
            .child(div().flex_1().min_w_0().child(first))
            .child(div().flex_none().w(px(middle)).child(second))
            .child(div().flex_none().w(px(end)).child(third))
            .into_any_element()
    }

    /// The apps with sound now: where each plays and where it is sent.
    fn playing(&self, apps: &[RoutedApp], locked: bool) -> Div {
        let s = &self.t.settings;
        let rows = apps.iter().map(|app| {
            let moved = app.moved.then_some(s.routing_moved);
            // Side by side where they fit on one line.
            let about = match moved {
                Some(moved) if !self.narrow => vec![format!("{} · {moved}", app.exe)],
                moved => iter::once(app.exe.as_str())
                    .chain(moved)
                    .map(str::to_owned)
                    .collect(),
            };
            let name = column(0.)
                .child(self.name(app.display_name.clone()))
                .children(
                    about
                        .into_iter()
                        .map(|line| self.muted().child(print(line))),
                );
            let now = app
                .entrance_now
                .map_or_else(|| "-".to_owned(), |it| self.entrance_of(it));
            self.table_row(
                format!("routing-app-{}", app.exe),
                [
                    name.into_any_element(),
                    self.value().child(print(now)).into_any_element(),
                    self.rule_select(app, locked).into_any_element(),
                ],
                60.,
            )
        });
        self.table(
            s.routing_apps,
            [s.routing_app, s.routing_now, s.routing_rule],
            rows.collect(),
        )
    }

    fn rule_select(&self, app: &RoutedApp, locked: bool) -> impl IntoElement + use<> {
        let s = &self.t.settings;
        let sent = match self.sending.as_deref() {
            Some(Intent::SetAppRule(rule)) if rule.exe == app.exe => Some(rule.entrance),
            _ => None,
        };
        let shown = sent.unwrap_or(app.rule);
        let mut items = vec![Item::new("none", s.routing_no_rule)];
        items.extend(ENTRANCES.map(|(key, it)| Item::new(key, self.entrance_of(it))));
        let chosen = match shown {
            None => 0,
            Some(it) => 1 + ENTRANCES.iter().position(|(_, e)| *e == it).unwrap_or(0),
        };
        self.select(
            format!("routing-rule-{}", app.exe),
            format!("{} {}", app.display_name, s.routing_rule),
        )
        .items(items)
        .chosen(Some(chosen))
        .disabled(locked)
        .waits()
        .sending(sent.is_some())
        .width(self.columns().1)
        .on_choose(self.chooses(app.exe.clone(), |exe, at| {
            Intent::SetAppRule(AppRule {
                exe: exe.clone(),
                entrance: at.checked_sub(1).map(|at| ENTRANCES[at].1),
            })
        }))
    }

    /// The rules for apps without sound now. A built-in one as it ships says
    /// so; one that was changed names its default and offers it back; one of
    /// the user's own can be removed.
    fn rules(&self, rules: &[&RuleView], locked: bool) -> Div {
        let s = &self.t.settings;
        let rows = rules.iter().map(|rule| {
            let goes = rule
                .entrance
                .map_or_else(|| s.routing_no_rule.to_owned(), |it| self.entrance_of(it));
            let changed = rule.built_in.filter(|it| rule.entrance != Some(*it));
            let was = changed.map(|it| (s.routing_built_in_was)(&self.entrance_of(it)));
            let end = if rule.built_in.is_some() && changed.is_none() {
                self.muted()
                    .child(print(s.routing_built_in))
                    .into_any_element()
            } else {
                let label = if changed.is_some() {
                    s.routing_restore
                } else {
                    s.routing_remove
                };
                let remove = Intent::RemoveAppRule(rule.exe.clone());
                div()
                    .flex()
                    .child(
                        self.press(format!("routing-remove-{}", rule.exe), label)
                            .small()
                            .disabled(locked)
                            .waits()
                            .spinning(self.sending.as_deref() == Some(&remove), label)
                            .about(Some(rule.exe.clone()))
                            .on_click(self.sends(remove)),
                    )
                    .into_any_element()
            };
            self.table_row(
                format!("routing-other-{}", rule.exe),
                [
                    self.value()
                        .child(print(rule.exe.clone()))
                        .into_any_element(),
                    column(0.)
                        .child(self.value().child(print(goes)))
                        .children(was.map(|it| self.muted().child(print(it))))
                        .into_any_element(),
                    end,
                ],
                44.,
            )
        });
        self.table(
            s.routing_others,
            [s.routing_exe, s.routing_rule, ""],
            rows.collect(),
        )
    }
}
