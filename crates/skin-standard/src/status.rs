//! The status page, read from the top: whether it is on and where the sound
//! goes, then what comes in, then the measurements. Its head stands in the
//! same places on and off, so nothing jumps under the pointer when it starts.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{Div, FontWeight, IntoElement, SharedString, div};
use screen_kit::{print, px};
use screen_model::Tone;
use screen_model::entrance::app_mode;
use screen_model::power::power_state;
use screen_model::status::{profile_value, stability};
use ssr_types::app::{Intent, Phase};

use crate::controls::{PowerWord, lamp};
use crate::devices::Devices;
use crate::theme;
use crate::ui::{Ui, column, row, sized};

/// Between the head's parts, as between the measurements' columns further down.
pub const GAP: f32 = 32.;

impl Ui {
    pub fn status(&self) -> Div {
        let apps = app_mode(&self.snapshot);
        column(16.)
            .child(self.head())
            .when(apps, |it| it.child(self.captures()))
            .children(self.inputs())
            .children(self.measurements())
    }

    fn head(&self) -> Div {
        let changes = self.snapshot.phase == Phase::Ready;
        let first = if self.narrow {
            column(20.).child(self.power()).child(self.output())
        } else {
            // The switch and its word take a column of the three, whatever the
            // word is, so the output beside them stays where it is. Only a long
            // word in a small window moves it: it is never cut.
            let third = (self.inner() - 2. * GAP) / 3.;
            row(GAP)
                .child(self.power().min_w(px(third)).flex_none())
                .child(self.output().flex_1())
        };
        self.card()
            .gap(px(20.))
            .pb(px(self.pad() - 4.))
            .child(first)
            .when(changes && self.view.outputs_open, |it| {
                it.child(self.outputs("status-output"))
            })
            .child(column(16.).child(self.rule()).child(self.facts()))
    }

    /// The switch and, large beside it, whether it is on.
    fn power(&self) -> Div {
        let t = self.t;
        let running = self.is_running();
        let (label, intent) = if running {
            (t.common.turn_off, Intent::Disable)
        } else {
            (t.common.turn_on, Intent::Enable)
        };
        let turning = if running {
            t.status.power_turning_off
        } else {
            t.status.power_turning_on
        };
        let word = power_state(t, &self.snapshot, self.sending.as_deref());
        let press = self
            .press("power", label)
            .large()
            .waits()
            .spinning(
                self.is_sending(|it| matches!(it, Intent::Enable | Intent::Disable)),
                turning,
            )
            .about(Some(word.label.clone()))
            .on_click(self.sends(intent));
        row(16.)
            .child(if running { press } else { press.primary() })
            .child(
                row(12.).child(lamp(&self.c, word.tone, 12.)).child(
                    sized(theme::STATE)
                        .id("power-state")
                        .test_support()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(self.c.ink)
                        .child(PowerWord::new(&word.label).one_line()),
                ),
            )
    }

    fn output(&self) -> Div {
        let s = &self.t.status;
        let output = self.snapshot.chosen_output.as_ref();
        let changes = self.snapshot.phase == Phase::Ready;
        let name = output.map_or(s.no_output.to_owned(), |it| it.name.clone());
        let ink = if output.is_some() {
            self.c.ink
        } else {
            self.c.muted
        };
        let toggle = changes.then(|| {
            let open = self.view.outputs_open;
            let label = match (open, output) {
                (true, _) => s.close_outputs,
                (false, Some(_)) => s.change,
                (false, None) => s.choose,
            };
            self.press("outputs-toggle", label)
                .small()
                .expanded(open)
                .on_click(self.sets(|view| view.outputs_open = !view.outputs_open))
        });
        row(16.)
            .min_w_0()
            .child(
                column(0.)
                    .flex_1()
                    .child(self.muted().child(print(s.output)))
                    .child(
                        sized(theme::VALUE)
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(ink)
                            .child(print(name).at_most(2)),
                    ),
            )
            .children(toggle)
    }

    /// One step down, on one line: what it is rendered for, how the sound comes
    /// in when that is not the driver's inputs, and whether it has dropped out.
    fn facts(&self) -> Div {
        let (t, snapshot) = (self.t, &self.snapshot);
        let (kind, name, tag) = profile_value(t, snapshot);
        let kind = format!("{kind} · {name}");
        let mut facts = vec![
            self.fact(
                t.profile.output_title,
                row(8.)
                    .flex_wrap()
                    .gap_y(px(4.))
                    .child(div().min_w_0().child(print(kind)))
                    .children(tag.map(|tag| self.tag(tag))),
            ),
        ];
        if app_mode(snapshot) {
            facts.push(self.fact(t.entrance.label, div().child(print(t.entrance.app_sound))));
        }
        if let (true, Some(engine)) = (self.is_running(), &self.engine) {
            let word = stability(t, engine);
            // Clean is the word alone; a lamp comes with the first dropout.
            let value = if word.tone == Tone::On {
                div().child(print(word.label))
            } else {
                self.word(&word, theme::UI)
            };
            facts.push(self.fact(t.status.health, value));
        }
        // The default device is the driver's inputs' business alone.
        let roles = self.is_running() && snapshot.roles_taken && !app_mode(snapshot);
        column(4.)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_x(px(GAP))
                    .gap_y(px(4.))
                    .children(facts),
            )
            .when(roles, |it| it.child(self.hint(t.status.roles_taken)))
    }

    fn fact(&self, label: &'static str, value: Div) -> Div {
        div()
            .flex()
            .min_w_0()
            .gap(px(8.))
            .child(self.muted().flex_none().child(print(label).one_line()))
            .child(
                value
                    .min_w_0()
                    .text_size(px(theme::UI.0))
                    .line_height(px(theme::UI.1))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(self.c.ink),
            )
    }

    /// The devices to choose from, the one in use marked. The wizard's step
    /// and the status page's head share it.
    pub fn outputs(&self, key: &'static str) -> impl IntoElement + use<> {
        let t = self.t;
        let snapshot = &self.snapshot;
        if snapshot.outputs.is_empty() {
            return column(16.)
                .items_start()
                .child(self.body(t.wizard.no_outputs))
                .child(self.recheck(&format!("{key}-recheck")))
                .into_any_element();
        }
        self.devices(Devices {
            region: "output-list",
            label: t.wizard.outputs_label,
            key,
            list: &snapshot.outputs,
            current: snapshot.chosen_output.as_ref(),
            locked: None,
            intent: Intent::ChooseOutput,
        })
        .into_any_element()
    }

    /// "Check again", where there is nothing to choose from.
    pub fn recheck(&self, key: &str) -> impl IntoElement + use<> {
        self.press(SharedString::from(key.to_owned()), self.t.banner.recheck)
            .waits()
            .on_click(self.sends(Intent::Recheck))
    }
}
