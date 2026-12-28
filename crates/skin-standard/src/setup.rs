//! The first run, one step at a time, and the page after the app has ended.
//! A step is a title and a sentence on the page itself; only what is chosen
//! from or read stands on a card.

use gpui_kit::prelude::*;
use gpui_kit::{Div, FontWeight, IntoElement, Role, SharedString, div};
use screen_kit::{print, px};
use screen_model::entrance::{
    ENTRANCE_KINDS, capture_of, entrance_blocked, entrance_gets, entrance_key, entrance_name,
    entrance_needs, entrance_of, step_index, step_labels, switch_target,
};
use screen_model::facts::{driver_rows, platform_rows};
use screen_model::status::endpoint_name;
use ssr_types::app::{EntranceKind, Intent, SetupStep};
use ssr_types::ports::DriverState;

use crate::glyph::{Glyph, glyph};
use crate::theme;
use crate::ui::{Ui, column, row, sized};

/// The column, and the facts' names in it.
pub const WIDTH: f32 = 680.;
const FACT: f32 = 128.;
/// The names of the driver's devices.
const DEVICE: f32 = 208.;

impl Ui {
    /// The brand and the steps, which stand above the errors.
    pub fn setup_head(&self, step: Option<SetupStep>) -> Div {
        let w = &self.t.wizard;
        let brand = row(12.).flex_wrap().child(self.brand());
        let Some(step) = step else {
            return brand;
        };
        let entrance = entrance_of(&self.snapshot);
        let current = step_index(step, entrance);
        let steps = step_labels(self.t, entrance)
            .iter()
            .enumerate()
            .map(|(at, label)| self.step(at, label, current));
        column(24.)
            .child(brand.child(self.muted().child(print(w.heading))))
            .child(
                div()
                    .id("steps")
                    .role(Role::List)
                    .aria_label(w.steps_label)
                    .grid()
                    .grid_cols(4)
                    .gap(px(8.))
                    .children(steps),
            )
    }

    fn step(&self, at: usize, label: &'static str, current: usize) -> impl IntoElement + use<> {
        let c = self.c;
        let done = at < current;
        let now = at == current;
        let spoken = if done {
            format!("{label} ({})", self.t.wizard.step_done)
        } else {
            label.to_owned()
        };
        let number = row(0.)
            .flex_none()
            .justify_center()
            .size(px(24.))
            .rounded_full()
            .border(px(1.))
            .map(|it| {
                if now {
                    it.bg(c.mark).border_color(c.mark)
                } else {
                    it.border_color(if done { c.mark } else { c.line_strong })
                }
            })
            .child(if done {
                glyph(Glyph::Check, 14., c.mark).into_any_element()
            } else {
                sized(theme::SMALL)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if now { c.on_mark } else { c.muted })
                    .child(print((at + 1).to_string()).quiet())
                    .into_any_element()
            });
        div()
            .id(SharedString::from(format!("step-{at}")))
            .role(Role::ListItem)
            .aria_label(spoken)
            .aria_selected(now)
            .flex()
            .items_center()
            .gap(px(8.))
            .pt(px(12.))
            .border_t(px(2.))
            .border_color(if done || now { c.mark } else { c.line })
            .child(number)
            .child(
                sized(theme::UI)
                    .min_w_0()
                    .font_weight(if now {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if done || now { c.ink } else { c.muted })
                    .child(print(label).quiet()),
            )
    }

    pub fn setup(&self, step: SetupStep) -> Div {
        let w = &self.t.wizard;
        match step {
            SetupStep::Welcome => self.welcome(),
            SetupStep::Unsupported => self.unsupported(),
            SetupStep::NotTestSigning => self.test_signing(),
            SetupStep::Driver => self.install(),
            SetupStep::RebootRequired => self
                .says(w.reboot_title, w.reboot_body)
                .child(self.actions().child(self.recheck_first())),
            SetupStep::ChooseOutput => self
                .says(w.output_title, w.output_body)
                .child(self.outputs("output")),
            SetupStep::ChooseDiscard => {
                let page = self.says(w.discard_title, w.discard_body);
                // With none the band above has the supervisor's sentence.
                if capture_of(&self.snapshot).discards.is_empty() {
                    page.child(self.actions().child(self.recheck("discard-recheck")))
                } else {
                    page.child(self.discards("discard", None))
                }
            }
        }
    }

    /// The page after the app has ended.
    pub fn quit(&self) -> Div {
        self.says(self.t.wizard.quit_title, self.t.wizard.quit_body)
    }

    fn says(&self, title: &'static str, body: &'static str) -> Div {
        column(20.).child(column(8.).child(self.title(title)).child(self.body(body)))
    }

    fn recheck_first(&self) -> impl IntoElement + use<> {
        self.press("recheck", self.t.banner.recheck)
            .primary()
            .waits()
            .spinning(
                self.is_sending(|it| *it == Intent::Recheck),
                self.t.banner.recheck,
            )
            .on_click(self.sends(Intent::Recheck))
    }

    /// The two ways sound can come in, side by side and of the same weight.
    fn welcome(&self) -> Div {
        let w = &self.t.wizard;
        let choices = ENTRANCE_KINDS.map(|kind| self.entrance_choice(kind));
        column(24.)
            .child(
                column(8.)
                    .child(self.title(w.welcome_title))
                    .children(w.welcome_body.iter().map(|it| self.body(*it))),
            )
            .child(div().grid().grid_cols(2).gap(px(16.)).children(choices))
    }

    fn entrance_choice(&self, kind: EntranceKind) -> Div {
        let t = self.t;
        let e = &t.entrance;
        let blocked = entrance_blocked(t, &self.snapshot, kind);
        let fact = |name: &'static str, lines: Vec<String>| {
            column(0.).child(self.muted().child(print(name))).children(
                lines
                    .into_iter()
                    .map(|it| self.value().child(print(it).balance())),
            )
        };
        let label = match kind {
            EntranceKind::Driver => e.choose_driver,
            EntranceKind::AppSound => e.choose_app_sound,
        };
        let foot = match &blocked {
            Some(why) => self.hint(why.clone()).into_any_element(),
            None => div()
                .flex()
                .child(self.choose_entrance(kind, label))
                .into_any_element(),
        };
        self.card()
            .gap(px(16.))
            .child(
                row(8.)
                    .flex_wrap()
                    .child(self.section(entrance_name(t, kind)))
                    .children(blocked.is_some().then(|| {
                        self.tag(e.unavailable)
                            .border_dashed()
                            .border_color(self.c.edge)
                    })),
            )
            .child(fact(e.gets, vec![entrance_gets(t, kind).to_owned()]))
            .child(fact(e.needs, entrance_needs(t, kind, &self.snapshot)))
            // The buttons stand level at the cards' feet.
            .child(div().flex_1())
            .child(foot)
    }

    fn choose_entrance(&self, kind: EntranceKind, label: &'static str) -> impl IntoElement + use<> {
        let choose = Intent::ChooseEntrance(kind);
        self.press(entrance_key(kind), label)
            .waits()
            .spinning(self.sending.as_deref() == Some(&choose), label)
            .on_click(self.sends(choose))
    }

    /// The way over to the other entrance, only when this PC can take it.
    fn other_entrance(&self) -> Option<(EntranceKind, Div)> {
        let kind = switch_target(self.t, &self.snapshot)?;
        let label = match kind {
            EntranceKind::Driver => self.t.wizard.switch_to_driver,
            EntranceKind::AppSound => self.t.wizard.switch_to_app_sound,
        };
        Some((
            kind,
            self.actions().child(self.choose_entrance(kind, label)),
        ))
    }

    fn platform_card(&self) -> Option<Div> {
        let platform = self.snapshot.platform.as_ref()?;
        Some(
            self.card()
                .py(px(8.))
                .child(self.lines(&platform_rows(self.t, platform), FACT)),
        )
    }

    fn unsupported(&self) -> Div {
        let w = &self.t.wizard;
        let other = self.other_entrance();
        let page = if matches!(other, Some((EntranceKind::Driver, _))) {
            self.says(w.app_unsupported_title, w.app_unsupported_body)
        } else {
            self.says(w.unsupported_title, w.unsupported_body)
        };
        page.children(self.platform_card())
            .children(other.map(|(_, it)| it))
    }

    fn test_signing(&self) -> Div {
        let w = &self.t.wizard;
        let other = self
            .other_entrance()
            .filter(|(kind, _)| *kind == EntranceKind::AppSound);
        self.says(w.test_signing_title, w.test_signing_body)
            .children(self.platform_card())
            .child(self.actions().child(self.recheck_first()))
            .children(other.map(|(_, button)| {
                column(12.)
                    .child(self.rule())
                    .child(self.body(w.test_signing_other).pt(px(8.)))
                    .child(button)
            }))
    }

    /// The driver, and the devices that come with it by their names.
    fn install(&self) -> Div {
        let t = self.t;
        let w = &t.wizard;
        let driver = self.snapshot.driver.as_ref();
        let again =
            self.snapshot.error.is_some() || matches!(driver, Some(DriverState::Installed { .. }));
        let label = if again {
            w.driver_reinstall
        } else {
            w.driver_install
        };
        let names: Vec<_> = t
            .endpoints
            .iter()
            .enumerate()
            .map(|(at, it)| (endpoint_name(t, at as u16), it.purpose))
            .collect();
        let names = names.into_iter().enumerate().map(|(at, (name, purpose))| {
            row(16.)
                .py(px(8.))
                .when(at > 0, |it| it.border_t(px(1.)).border_color(self.c.line))
                .child(
                    self.value()
                        .flex_none()
                        .w(px(DEVICE))
                        .font_weight(FontWeight::MEDIUM)
                        .child(print(name)),
                )
                .child(self.muted().flex_1().min_w_0().child(print(purpose)))
        });
        self.says(w.driver_title, w.driver_body)
            .child(self.card().py(px(8.)).children(names))
            .children(driver.map(|it| {
                self.card()
                    .py(px(8.))
                    // On the line of the purposes above.
                    .child(self.lines(&driver_rows(t, it), DEVICE))
            }))
            .child(
                column(8.)
                    .child(
                        self.actions().child(
                            self.press("install", label)
                                .primary()
                                .waits()
                                .sending(
                                    self.is_sending(|it| *it == Intent::InstallDriver),
                                    w.driver_installing,
                                )
                                .on_click(self.sends(Intent::InstallDriver)),
                        ),
                    )
                    .child(self.hint(w.driver_admin_hint)),
            )
    }
}
