//! The upmix page: what upmixing does in a sentence, then a card for each of
//! the driver's inputs with what its upmixer is doing now, the three to choose
//! from side by side, and the VST plugin when that is the one.

use gpui_kit::base::{Radio, RadioGroup};
use gpui_kit::prelude::*;
use gpui_kit::{Axis, Div, FontWeight, SharedString, div};
use screen_kit::{print, px};
use screen_model::Tone;
use screen_model::status::endpoint_name;
use screen_model::upmix::{
    Choice, choices, delay_hint, editor_open, format_name, plugin_dialog, state,
};
use ssr_i18n::supervisor;
use ssr_types::app::{EndpointUpmixView, Intent, PluginChoice, UpmixerChoice, UpmixerSetting};

use crate::glyph::spinner;
use crate::theme::{self, CONTROL};
use crate::ui::{Ui, column, row, sized};

/// The name's column beside the choices, and the gap between the two.
const NAME: f32 = 224.;
const GAP: f32 = 32.;
/// The room that three choices side by side take: a name and its tag each.
const THREE: f32 = 640.;

impl Ui {
    pub fn upmix(&self) -> Div {
        column(16.).child(self.intro()).children(
            self.snapshot
                .upmix
                .endpoints
                .iter()
                .map(|it| self.upmixer(it)),
        )
    }

    /// The sentences, with the (i) right after the last whether they share a
    /// line or not.
    fn intro(&self) -> Div {
        let u = &self.t.upmix;
        let mut sentences: Vec<&'static str> = u.intro.split_inclusive(". ").collect();
        let last = sentences.pop().unwrap_or_default();
        let says = |text: &'static str| {
            sized(theme::BODY)
                .min_w_0()
                .child(print(text.trim_end()).balance())
        };
        div()
            .flex()
            .flex_wrap()
            .gap_x(px(4.))
            .children(sentences.into_iter().map(says))
            .child(row(8.).child(says(last)).child(self.info(
                "upmix-info",
                u.info_label,
                u.info_tip,
            )))
    }

    fn upmixer(&self, it: &EndpointUpmixView) -> Div {
        let t = self.t;
        let purpose = t
            .endpoints
            .get(usize::from(it.endpoint))
            .map_or("", |it| it.purpose);
        let side = column(12.)
            .child(
                column(0.)
                    .child(self.section(endpoint_name(t, it.endpoint)))
                    .child(self.muted().child(print(purpose).balance())),
            )
            .child(self.upmix_state(it));
        let main = column(16.)
            .child(self.upmix_choices(it))
            .when(it.effective == UpmixerChoice::Plugin, |main| {
                main.child(self.rule()).child(self.plugin(it))
            });
        self.card().child(if self.narrow {
            column(20.).child(side).child(main)
        } else {
            div()
                .flex()
                .items_start()
                .gap(px(GAP))
                .child(side.flex_none().w(px(NAME)))
                .child(main.flex_1())
        })
    }

    /// What it is doing, and the numbers of it under the word.
    fn upmix_state(&self, it: &EndpointUpmixView) -> Div {
        let state = state(self.t, &self.snapshot, it);
        match state.word.tone {
            // The original stereo in its place, or off for good: a sentence.
            Tone::Warning | Tone::Error => {
                return self.alarm(state.word.tone, state.word.label);
            }
            Tone::Busy => {
                return row(8.)
                    .child(spinner(
                        SharedString::from(format!("starting-{}", it.endpoint)),
                        14.,
                        self.c.mark,
                    ))
                    .child(self.value().child(print(state.word.label)));
            }
            Tone::On | Tone::Off => {}
        }
        let details = [
            state.reason.map(str::to_owned),
            state.latency,
            state.outputs,
        ];
        column(0.)
            .child(
                self.word(&state.word, theme::UI)
                    .font_weight(FontWeight::MEDIUM),
            )
            .children(
                details
                    .into_iter()
                    .flatten()
                    .map(|line| self.muted().pl(px(16.)).child(print(line).balance())),
            )
    }

    fn upmix_choices(&self, it: &EndpointUpmixView) -> Div {
        let u = &self.t.upmix;
        let endpoint = it.endpoint;
        let sending = self
            .is_sending(|sent| matches!(sent, Intent::SetUpmixer(set) if set.endpoint == endpoint));
        // A narrow window has the name above the choices, not beside them.
        let across = !self.narrow && self.inner() - NAME - GAP >= THREE;
        let options = choices(self, it);
        let count = options.len();
        let options = options.into_iter().enumerate().map(|(at, choice)| {
            // Nothing chosen yet: the one the default comes to says so.
            let default = it.choice.is_none() && choice.choice == it.effective;
            self.upmix_choice(endpoint, choice, default)
                .set_position(at + 1, count)
        });
        column(8.)
            .child(
                // On the title's line, so nothing under it moves.
                row(16.)
                    .justify_between()
                    .child(self.part(u.choice_label))
                    .children(
                        sending
                            .then(|| self.working(self.t.profile.applying))
                            .flatten(),
                    ),
            )
            .child(
                RadioGroup::new(SharedString::from(format!("upmixer-{endpoint}")))
                    .axis(if across {
                        Axis::Horizontal
                    } else {
                        Axis::Vertical
                    })
                    .aria_label(format!(
                        "{} {}",
                        endpoint_name(self.t, endpoint),
                        u.choice_label
                    ))
                    .when(across, |it| it.grid().grid_cols(3))
                    .when(!across, |it| it.flex().flex_col())
                    .gap(px(8.))
                    .children(options),
            )
            .children(delay_hint(self.t, it).map(|it| self.hint(it)))
    }

    fn upmix_choice(&self, endpoint: u16, it: Choice, default: bool) -> Radio {
        let c = self.c;
        let choice = it.choice;
        let key = match choice {
            UpmixerChoice::FirstParty => "first_party",
            UpmixerChoice::Plugin => "plugin",
            UpmixerChoice::Off => "off",
        };
        let unbuilt = it.blocked.is_some();
        let off = unbuilt || self.busy();
        let checked = it.checked;
        // The dot is the choice, the edge says it again for the whole box.
        let dot = div()
            .flex_none()
            .mt(px(4.))
            .size(px(16.))
            .rounded_full()
            .border_color(if checked { c.mark } else { c.edge })
            .when(checked, |it| it.border(px(5.)))
            .when(!checked, |it| it.border(px(1.5)))
            .when(unbuilt, |it| it.border_color(c.line_strong));
        let send = self.switches(move |_| Intent::SetUpmixer(UpmixerSetting { endpoint, choice }));
        Radio::new(SharedString::from(format!("upmixer-{endpoint}-{key}")))
            .checked(checked)
            .disabled(off)
            .accessibility_label(it.name)
            .aria_description(match it.blocked {
                Some(why) => format!("{why}. {}", it.body),
                None => it.body.clone(),
            })
            .on_change(move |on, _, window, cx| send(on, window, cx))
            .flex()
            .items_start()
            .gap(px(10.))
            .p(px(12.))
            .min_w_0()
            .rounded(px(CONTROL))
            .border(px(1.))
            .border_color(if checked { c.mark } else { c.line })
            .when(unbuilt, |it| it.border_dashed().border_color(c.line_strong))
            .when(!off && !checked, |it| {
                it.hover(move |it| it.border_color(c.edge).bg(c.sunk))
                    .active(move |it| it.bg(c.pressed))
            })
            .focus_visible(move |it| it.shadow(c.ring(c.surface)))
            .child(dot)
            .child(
                column(4.)
                    .flex_1()
                    .child(
                        row(8.)
                            .flex_wrap()
                            .gap_y(px(4.))
                            .child(
                                sized(theme::BODY)
                                    .font_weight(if checked {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(if unbuilt { c.muted } else { c.ink })
                                    .child(print(it.name).quiet()),
                            )
                            .children(
                                it.blocked
                                    .map(|why| self.tag(why).border_dashed().border_color(c.edge)),
                            )
                            .when(default, |it| it.child(self.tag(self.t.upmix.default_note))),
                    )
                    .child(self.muted().child(print(it.body).quiet().balance())),
            )
    }

    /// The plugin: what it is and where, its editor, and the way to another.
    fn plugin(&self, it: &EndpointUpmixView) -> Div {
        let u = &self.t.upmix;
        let endpoint = it.endpoint;
        let choose = move |path| Intent::ChoosePlugin(PluginChoice { endpoint, path });
        let scanning = self.is_sending(
            |sent| matches!(sent, Intent::ChoosePlugin(sent) if sent.endpoint == endpoint),
        );
        let opening = self.is_sending(|sent| *sent == Intent::OpenPluginEditor(endpoint));
        let open = editor_open(it);
        let about = match &it.plugin {
            None => column(0.)
                .child(
                    sized(theme::BODY)
                        .font_weight(FontWeight::MEDIUM)
                        .child(print(u.no_plugin)),
                )
                .child(self.hint(supervisor::choose_plugin_first(self.t.language))),
            Some(plugin) => {
                let mut rows = vec![
                    (u.plugin_name, plugin.name.clone()),
                    (u.plugin_vendor, plugin.vendor.clone()),
                    (
                        u.plugin_format,
                        format_name(self.t, plugin.format).to_owned(),
                    ),
                ];
                // The speakers the stereo is placed on before the plugin.
                if !it.inputs.is_empty() {
                    rows.push((u.plugin_inputs, it.inputs.join(" ")));
                }
                rows.push((u.plugin_path, plugin.path.clone()));
                self.lines(&rows, 64.)
            }
        };
        let editor = it.plugin.as_ref().map(|_| {
            self.press(format!("plugin-editor-{endpoint}"), u.open_editor)
                .disabled(!open)
                .waits()
                .sending(opening, u.opening)
                .about((!open).then_some(u.editor_hint))
                .on_click(self.sends(Intent::OpenPluginEditor(endpoint)))
        });
        column(12.)
            .child(self.part(u.plugin_title))
            .child(about)
            .child(
                self.actions()
                    .children(editor)
                    .child(self.picks(
                        format!("plugin-folder-{endpoint}"),
                        u.pick_folder,
                        plugin_dialog(self.t, true),
                        false,
                        choose,
                    ))
                    .child(self.picks(
                        format!("plugin-file-{endpoint}"),
                        u.pick_file,
                        plugin_dialog(self.t, false),
                        false,
                        choose,
                    ))
                    .children(scanning.then(|| self.working(u.scanning)).flatten()),
            )
            .children((it.plugin.is_some() && !open).then(|| self.hint(u.editor_hint)))
    }
}
