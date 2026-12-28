//! The settings, on one sheet. A group's name stands on the left, what it says
//! in the middle and the control at the row's end, so every control on the
//! page is on one line down the right side.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, FontWeight, IntoElement, SharedString, Window, div};
use screen_kit::{print, px};
use screen_model::entrance::{
    ENTRANCE_KINDS, app_mode, capture_of, entrance_blocked, entrance_gets, entrance_name,
    entrance_needs, entrance_of,
};
use screen_model::facts::{driver_rows, platform_rows};
use ssr_i18n::supervisor;
use ssr_types::app::{
    AsioLayout, AsioSettings, EntranceKind, Intent, Language, OutputPath, Phase, Skin,
};

use crate::Standard;
use crate::controls::Toggle;
use crate::devices::Devices;
use crate::select::{Item, Select};
use crate::theme;
use crate::ui::{Ui, column, row, sized};

/// The group names' column.
const NAME: f32 = 176.;
/// The facts' names, wide enough for both languages' longest.
const FACT: f32 = 128.;

const LANGUAGES: [(&str, Option<Language>); 3] = [
    ("auto", None),
    ("ko", Some(Language::Ko)),
    ("en", Some(Language::En)),
];
const SKINS: [(&str, Skin); 4] = [
    ("standard", Skin::Standard),
    ("pedal", Skin::Pedal),
    ("console", Skin::Console),
    ("playground", Skin::Playground),
];
const PATHS: [(&str, OutputPath); 2] = [
    ("wasapi", OutputPath::Wasapi),
    ("kernel_streaming", OutputPath::KernelStreaming),
];

impl Ui {
    pub fn settings(&self, own: &Standard, window: &mut Window, cx: &mut App) -> Div {
        let t = self.t;
        let s = &t.settings;
        let groups: Vec<(&'static str, Vec<AnyElement>)> = vec![
            (s.startup, vec![self.autostart().into_any_element()]),
            (s.language, vec![self.language().into_any_element()]),
            (t.skins.label, vec![self.skins().into_any_element()]),
            (t.entrance.label, self.entrance()),
            (s.output_path, self.output_path()),
            (s.routing, self.routing()),
            (t.asio, self.asio_settings(own, window, cx)),
            (s.update, vec![self.updates().into_any_element()]),
            (s.diagnostics, vec![self.diagnostics().into_any_element()]),
            (s.platform, vec![self.platform().into_any_element()]),
            (s.driver, vec![self.driver().into_any_element()]),
        ];
        self.card()
            .py(px(4.))
            .children(groups.into_iter().enumerate().map(|(at, (name, parts))| {
                let name = self.section(name);
                let body = column(20.).children(parts);
                let group = if self.narrow {
                    column(12.).child(name).child(body)
                } else {
                    div()
                        .flex()
                        .items_start()
                        .gap(px(32.))
                        .child(name.flex_none().w(px(NAME)))
                        .child(body.flex_1())
                };
                group
                    .py(px(20.))
                    .when(at > 0, |it| it.border_t(px(1.)).border_color(self.c.line))
            }))
    }

    /// The room beside a group's name.
    pub fn beside(&self) -> f32 {
        if self.narrow {
            self.inner()
        } else {
            self.inner() - NAME - 32.
        }
    }

    /// What a control is for on the left, and the control at the row's end.
    fn setting(&self, words: Div, control: impl IntoElement) -> Div {
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(24.))
            .child(words.flex_1().min_w_0())
            // Centred on the words' first line, whatever comes under it.
            .child(
                div()
                    .flex_none()
                    .max_w(px(self.beside() * 0.6))
                    .my(px(-6.))
                    .child(control),
            )
    }

    /// The lines beside a control, what locks it first and in full ink.
    fn words(&self, name: Option<&'static str>, locked: Option<&str>, hints: &[String]) -> Div {
        column(2.)
            .children(name.map(|name| self.name(name)))
            .children(locked.map(|why| self.locked(why)))
            .children(hints.iter().map(|hint| self.hint(hint.clone())))
    }

    /// Why something cannot be changed now.
    fn locked(&self, why: &str) -> Div {
        self.hint(why.to_owned()).text_color(self.c.ink)
    }

    /// The name of one setting in a group of several.
    pub fn name(&self, text: impl Into<SharedString>) -> Div {
        sized(theme::BODY)
            .min_w_0()
            .font_weight(FontWeight::MEDIUM)
            .text_color(self.c.ink)
            .child(print(text))
    }

    fn autostart(&self) -> Toggle {
        let s = &self.t.settings;
        let wanted = self.view.autostart_wanted;
        let screen = self.screen.clone();
        self.toggle("autostart", s.autostart)
            .hint(s.autostart_hint)
            .on(wanted.or(self.view.autostart).unwrap_or(false))
            // Until the system has said what it holds, there is nothing to change.
            .disabled(self.view.autostart.is_none())
            .sending(wanted.is_some())
            .on_change(move |on, _, cx| {
                screen.update(cx, |screen, cx| screen.set_autostart(on, cx));
            })
    }

    fn language(&self) -> Div {
        let s = &self.t.settings;
        let sent = match self.sending.as_deref() {
            Some(Intent::SetLanguage(language)) => Some(*language),
            _ => None,
        };
        let shown = sent.unwrap_or(self.snapshot.language_choice);
        let select = self
            .select("language", s.language)
            .items(LANGUAGES.map(|(key, language)| {
                let name = match language {
                    None => s.language_auto,
                    Some(Language::Ko) => s.language_ko,
                    Some(Language::En) => s.language_en,
                };
                Item::new(key, name)
            }))
            .chosen(LANGUAGES.iter().position(|(_, it)| *it == shown))
            .waits()
            .sending(sent.is_some())
            .on_choose(self.chooses((), |(), at| Intent::SetLanguage(LANGUAGES[at].1)));
        self.setting(self.words(None, None, &[s.language_hint.into()]), select)
    }

    fn skins(&self) -> Div {
        let s = &self.t.skins;
        let sent = match self.sending.as_deref() {
            Some(Intent::SetSkin(skin)) => Some(*skin),
            _ => None,
        };
        let shown = sent.unwrap_or(self.snapshot.skin);
        let select = self
            .select("skin", s.label)
            .items(SKINS.map(|(key, skin)| {
                let name = match skin {
                    Skin::Standard => s.standard,
                    Skin::Pedal => s.pedal,
                    Skin::Console => s.console,
                    Skin::Playground => s.playground,
                };
                Item::new(key, name)
            }))
            .chosen(SKINS.iter().position(|(_, it)| *it == shown))
            .waits()
            .sending(sent.is_some())
            .on_choose(self.chooses((), |(), at| Intent::SetSkin(SKINS[at].1)));
        self.setting(self.words(None, None, &[s.hint.into()]), select)
    }

    /// How sound comes in, what the chosen way receives and needs and, with
    /// app sound, the output its apps' own sound is sent to.
    fn entrance(&self) -> Vec<AnyElement> {
        let t = self.t;
        let snapshot = &self.snapshot;
        let current = entrance_of(snapshot);
        let running = snapshot.phase == Phase::Running;
        let sent = match self.sending.as_deref() {
            Some(Intent::ChooseEntrance(kind)) => Some(*kind),
            _ => None,
        };
        let shown = sent.unwrap_or(current);
        let items = ENTRANCE_KINDS.map(|kind| {
            let key = match kind {
                EntranceKind::Driver => "driver",
                EntranceKind::AppSound => "app-sound",
            };
            let blocked = entrance_blocked(t, snapshot, kind).filter(|_| kind != current);
            Item::new(key, entrance_name(t, kind)).blocked(blocked)
        });
        let locked = running.then(|| supervisor::disable_before_changing_entrance(t.language));
        // What the chosen one receives and needs, then why this PC cannot have
        // the other: known without opening the list.
        let mut chosen = vec![entrance_gets(t, current).to_owned()];
        chosen.extend(entrance_needs(t, current, snapshot));
        let mut hints = vec![chosen.join(" ")];
        hints.extend(
            items
                .iter()
                .filter(|_| !running)
                .find_map(|it| it.blocked.as_ref())
                .map(ToString::to_string),
        );
        let select = self
            .select("entrance", t.entrance.label)
            .items(items)
            .chosen(ENTRANCE_KINDS.iter().position(|it| *it == shown))
            .disabled(running)
            .waits()
            .sending(sent.is_some())
            .on_choose(self.chooses((), |(), at| Intent::ChooseEntrance(ENTRANCE_KINDS[at])));
        let mut parts = vec![
            self.setting(self.words(None, locked, &hints), select)
                .into_any_element(),
        ];
        if app_mode(snapshot) {
            let discards = &capture_of(snapshot).discards;
            let locked = running.then(|| supervisor::disable_before_changing_output(t.language));
            parts.push(
                column(12.)
                    .child(
                        column(2.)
                            .child(self.name(t.entrance.discard))
                            .children(locked.map(|why| self.locked(why)))
                            .child(self.hint(t.entrance.discard_hint)),
                    )
                    .child(if discards.is_empty() {
                        self.hint(supervisor::no_discard_output(t.language))
                            .into_any_element()
                    } else {
                        self.discards("settings-discard", locked).into_any_element()
                    })
                    .into_any_element(),
            );
        }
        parts
    }

    /// The devices that can take the apps' own sound.
    pub fn discards(
        &self,
        key: &'static str,
        locked: Option<&'static str>,
    ) -> impl IntoElement + use<> {
        let capture = capture_of(&self.snapshot);
        self.devices(Devices {
            region: "discard-list",
            label: self.t.wizard.discards_label,
            key,
            list: &capture.discards,
            current: capture.discard.as_ref(),
            locked,
            intent: Intent::ChooseDiscard,
        })
    }

    /// How the engine reaches the device. App sound never streams through the
    /// kernel; the choice stays in view, locked, with the reason.
    fn output_path(&self) -> Vec<AnyElement> {
        let t = self.t;
        let s = &t.settings;
        let snapshot = &self.snapshot;
        let apps = app_mode(snapshot);
        let running = snapshot.phase == Phase::Running;
        let sent = match self.sending.as_deref() {
            Some(Intent::SetOutputPath(path)) => Some(*path),
            _ => None,
        };
        let shown = sent.unwrap_or(snapshot.output_path);
        let not_for_apps = supervisor::ks_not_for_app_capture(t.language);
        let items = PATHS.map(|(key, path)| match path {
            OutputPath::Wasapi if apps => Item::new(key, t.entrance.wasapi),
            OutputPath::Wasapi => Item::new(key, s.output_path_wasapi),
            OutputPath::KernelStreaming => Item::new(key, t.meters.kernel_streaming)
                .blocked((apps && shown != path).then_some(not_for_apps)),
        });
        let locked = running.then(|| supervisor::disable_before_changing_output(t.language));
        let hints = [String::from(if apps {
            not_for_apps
        } else {
            s.output_path_hint
        })];
        let select = self
            .select("output-path", s.output_path)
            .items(items)
            .chosen(PATHS.iter().position(|(_, it)| *it == shown))
            .disabled(running)
            .waits()
            .sending(sent.is_some())
            .on_choose(self.chooses((), |(), at| Intent::SetOutputPath(PATHS[at].1)));
        let mut parts = vec![
            self.setting(self.words(None, locked, &hints), select)
                .into_any_element(),
        ];
        if apps {
            parts.push(self.exclusive(running).into_any_element());
        }
        parts
    }

    /// App sound shares the device unless this is on. It is taken in any
    /// phase and used when it turns on next.
    fn exclusive(&self, running: bool) -> Toggle {
        let e = &self.t.entrance;
        let sent = match self.sending.as_deref() {
            Some(Intent::SetAppCaptureExclusive(on)) => Some(*on),
            _ => None,
        };
        let toggle = self
            .toggle("app-capture-exclusive", e.exclusive)
            .hint(e.exclusive_hint)
            .on(sent.unwrap_or(capture_of(&self.snapshot).exclusive))
            .waits()
            .sending(sent.is_some())
            .on_change(self.switches(Intent::SetAppCaptureExclusive));
        if running {
            toggle.hint(e.exclusive_when)
        } else {
            toggle
        }
    }

    /// The ASIO input: whether it is there, the layout the DAW sends, and how
    /// far the system's sound goes down while one plays. Off, the last two
    /// stay in view, locked.
    fn asio_settings(&self, own: &Standard, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let t = self.t;
        let s = &t.settings;
        let asio = &self.snapshot.asio;
        let sent = self.sending.as_deref();
        let (mut enabled, mut layout, mut attenuation) =
            (asio.enabled, asio.layout, asio.system_attenuation_db);
        match sent {
            Some(Intent::SetAsioEnabled(on)) => enabled = *on,
            Some(Intent::SetAsioLayout(to)) => layout = *to,
            Some(Intent::SetAsioSystemAttenuation(db)) => attenuation = *db,
            _ => {}
        }
        let locked = !enabled;

        // The driver names itself in English to every DAW.
        let device = ssr_i18n::names::product(Language::En);
        let toggle = self
            .toggle("asio-enabled", s.asio_enabled)
            .hint((s.asio_hint)(&device))
            .hint(s.asio_limits)
            .on(enabled)
            .waits()
            .sending(matches!(sent, Some(Intent::SetAsioEnabled(_))))
            .on_change(self.switches(Intent::SetAsioEnabled));

        let select: Select = self
            .select("asio-layout", s.asio_layout)
            .items(AsioLayout::ALL.map(|it| {
                let channels: u32 = it
                    .name()
                    .split('.')
                    .filter_map(|n| n.parse::<u32>().ok())
                    .sum();
                let name = format!("{} ({})", it.name(), (t.format.channels)(&channels));
                Item::new(it.name(), name)
            }))
            .chosen(AsioLayout::ALL.iter().position(|it| *it == layout))
            .disabled(locked)
            .waits()
            .sending(matches!(sent, Some(Intent::SetAsioLayout(_))))
            .on_choose(self.chooses((), |(), at| Intent::SetAsioLayout(AsioLayout::ALL[at])));
        let layout = self.setting(
            self.words(Some(s.asio_layout), None, &[s.asio_layout_hint.into()]),
            select,
        );

        let value = own.attenuation.settle(attenuation, window, cx);
        let most = AsioSettings::MAX_SYSTEM_ATTENUATION_DB;
        let readout = if value >= most {
            t.status.muted.to_owned()
        } else {
            format!("{value:.0}\u{a0}{}", t.profile.gain_unit)
        };
        let marks = [(0., "0".into()), (most, format!("{most:.0}").into())];
        let slider = column(8.)
            .child(
                row(24.)
                    .items_start()
                    .child(
                        self.words(
                            Some(s.asio_attenuation),
                            None,
                            &[s.asio_attenuation_hint.into()],
                        )
                        .flex_1(),
                    )
                    .child(
                        self.readout(readout.clone())
                            .when(!enabled, |it| it.text_color(self.c.muted)),
                    ),
            )
            .child(self.slider(
                (s.asio_attenuation, &readout),
                &own.attenuation,
                &marks,
                locked,
                window,
                cx,
            ));
        vec![
            toggle.into_any_element(),
            layout.into_any_element(),
            slider.into_any_element(),
        ]
    }

    /// The version that runs and, once one is downloaded, the restart into it.
    fn updates(&self) -> Div {
        let s = &self.t.settings;
        let Some(update) = &self.view.update else {
            return self.hint(s.update_unknown);
        };
        let current = self.name((s.update_current)(&update.current));
        match &update.ready {
            None => column(2.).child(current).child(self.hint(s.update_none)),
            Some(ready) => self.setting(
                column(2.)
                    .child(current)
                    .child(self.hint((s.update_ready)(ready))),
                self.press("update-apply", s.update_apply)
                    .primary()
                    .waits()
                    .on_click(self.does(|screen, cx| screen.apply_update(cx))),
            ),
        }
    }

    fn diagnostics(&self) -> Div {
        let s = &self.t.settings;
        self.setting(
            self.words(None, None, &[s.record_hint.into()]),
            self.press("record", s.record)
                .waits()
                .spinning(
                    self.is_sending(|it| *it == Intent::StartDiagnosticRecording),
                    s.record,
                )
                .on_click(self.sends(Intent::StartDiagnosticRecording)),
        )
    }

    fn platform(&self) -> Div {
        match &self.snapshot.platform {
            Some(platform) => self
                .lines(&platform_rows(self.t, platform), FACT)
                .my(px(-6.)),
            None => self.hint(self.t.settings.unknown),
        }
    }

    fn driver(&self) -> Div {
        match &self.snapshot.driver {
            Some(driver) => self.lines(&driver_rows(self.t, driver), FACT).my(px(-6.)),
            None if app_mode(&self.snapshot) => self.hint(self.t.entrance.driver_only),
            None => self.hint(self.t.settings.unknown),
        }
    }
}
