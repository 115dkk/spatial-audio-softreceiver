#![forbid(unsafe_code)]

use screen_fixtures::snapshot;
use screen_model::{
    Band, Controller, Tab, Tone, banner::*, entrance::*, facts::*, power::*, settings,
};
use ssr_i18n::supervisor;
use ssr_types::app::{
    AsioLayout, CaptureState, EntranceKind, Intent, Language, NextAction, Phase, SetupStep, Skin,
    UserError,
};
const LANGS: [Language; 2] = [Language::Ko, Language::En];

#[test]
fn wizard_paths_are_distinct_and_unknown_platform_does_not_block() {
    use EntranceKind::*;
    use SetupStep::{
        ChooseDiscard, ChooseOutput, NotTestSigning, RebootRequired, Unsupported, Welcome,
    };
    for lang in LANGS {
        let t = ssr_i18n::screen_text(lang, Skin::Standard);
        let mut welcome = snapshot("setup-welcome", lang).unwrap();
        welcome.app_capture.supported = false;
        assert_eq!(entrance_of(&welcome), Driver);
        assert_eq!(switch_target(t, &welcome), Some(AppSound));
        assert_eq!(step_labels(t, Driver), t.wizard.steps);
        assert_eq!(step_labels(t, AppSound), t.wizard.app_steps);
        let steps = [
            Welcome,
            Unsupported,
            NotTestSigning,
            SetupStep::Driver,
            RebootRequired,
            ChooseOutput,
            ChooseDiscard,
        ];
        assert_eq!(steps.map(|s| step_index(s, Driver)), [0, 1, 1, 2, 2, 3, 3]);
        assert_eq!(
            steps.map(|s| step_index(s, AppSound)),
            [0, 0, 1, 2, 2, 1, 2]
        );
        assert_eq!(
            entrance_needs(t, Driver, &welcome),
            [t.entrance.driver_needs]
        );
        assert_eq!(
            entrance_needs(t, AppSound, &welcome)[0],
            (t.entrance.app_sound_build)(&20348)
        );
        welcome.app_capture.min_build = 0;
        assert_eq!(
            entrance_needs(t, AppSound, &welcome),
            [t.entrance.app_sound_discard]
        );
        let s = snapshot("setup-apps-unsupported", lang).unwrap();
        assert_eq!(switch_target(t, &s), Some(Driver));
        assert_eq!(app_sound_blocked(t, &s).unwrap(), s.error.unwrap().message);
        for name in ["setup-apps-unsupported-old", "setup-unsupported"] {
            let s = snapshot(name, lang).unwrap();
            assert_eq!(switch_target(t, &s), None);
            assert_eq!(entrance_blocked(t, &s, Driver), s.driver_unsupported);
            assert_eq!(
                app_sound_blocked(t, &s),
                Some((t.entrance.app_sound_build)(&20348))
            );
        }
        let mut s = snapshot("setup-not-test-signing", lang).unwrap();
        assert_eq!(switch_target(t, &s), Some(AppSound));
        s.driver_unsupported = Some(t.wizard.unsupported_title.into());
        assert_eq!(switch_target(t, &s), Some(AppSound));
        s.app_capture.supported = false;
        assert_eq!(switch_target(t, &s), None);
        let s = snapshot("running-apps", lang).unwrap();
        for kind in ENTRANCE_KINDS {
            assert_eq!(
                entrance_blocked(t, &s, kind).unwrap(),
                supervisor::disable_before_changing_entrance(lang)
            );
        }
        assert!(switch_target(t, &s).is_none());
    }
}

#[test]
fn app_picker_includes_the_closed_app_and_explains_duplicates() {
    for lang in LANGS {
        let t = ssr_i18n::screen_text(lang, Skin::Standard);
        let mut s = snapshot("ready-apps-not-running", lang).unwrap();
        let music = picker_options(t, &s, 1);
        assert_eq!(music[0].exe, None);
        assert_eq!(music[0].label, t.profile.none);
        assert_eq!(music[1].blocked, Some(supervisor::capture_same_app(lang)));
        assert_eq!(music[1].label, "Game (game.exe)");
        assert_eq!(picker_options(t, &s, 0).len(), 1);
        assert_eq!(lane_view(&s, 2), None);
        s.app_capture.apps.clear();
        let own = picker_options(t, &s, 0);
        assert_eq!(own.len(), 1);
        assert_eq!(own[0].exe.as_deref(), Some("game.exe"));
        assert_eq!(own[0].blocked, None);
        assert_eq!(app_label("x", ""), "x");
        assert_eq!(app_label("x", "x"), "x");
        assert_eq!(pickers_locked(t, &s), None);
        assert_eq!(picker_key(1), "capture-app-1");
        assert!(
            matches!(choose_app(1,None),Intent::ChooseCaptureApp(v) if v.lane==1&&v.exe.is_none())
        );
        for (name, state, label, tone) in [
            (
                "ready-apps",
                CaptureState::Running,
                t.entrance.state_running,
                Tone::Off,
            ),
            (
                "ready-apps-not-running",
                CaptureState::NotRunning,
                t.entrance.state_not_running,
                Tone::Warning,
            ),
            (
                "running-apps",
                CaptureState::Capturing,
                t.entrance.state_capturing,
                Tone::On,
            ),
            (
                "running-apps-waiting",
                CaptureState::Waiting,
                t.entrance.state_waiting,
                Tone::Warning,
            ),
        ] {
            let s = snapshot(name, lang).unwrap();
            assert_eq!(lane_view(&s, 0).unwrap().state, state);
            assert_eq!(capture_state_word(t, state), label);
            assert_eq!(capture_tone(state), tone);
            assert_eq!(
                pickers_locked(t, &s),
                (s.phase == Phase::Running).then(|| supervisor::disable_before_changing_apps(lang))
            );
            assert_eq!(lit_lanes(&s), [0]);
            assert_eq!(lane_name(t, 2), t.entrance.lanes[2]);
            let e = snapshot("running", lang).unwrap().engine.unwrap();
            assert_eq!(
                signals(Some(&e), &lit_lanes(&s)),
                [Signal::Sound, Signal::None, Signal::None, Signal::None]
            );
        }
    }
}

#[test]
fn banner_actions_depend_on_phase_and_what_the_body_already_offers() {
    for lang in LANGS {
        let t = ssr_i18n::screen_text(lang, Skin::Standard);
        for (phase, intent) in [
            (Phase::Setup(SetupStep::Driver), Intent::InstallDriver),
            (Phase::Setup(SetupStep::ChooseOutput), Intent::Recheck),
            (Phase::Ready, Intent::Enable),
            (Phase::Faulted, Intent::Recheck),
        ] {
            assert!(
                matches!(banner_action(t,&phase,NextAction::Retry),BannerAction::Intent{intent:i,..} if i==intent)
            );
            assert_eq!(
                banner_action(t, &phase, NextAction::Reboot),
                BannerAction::Intent {
                    intent: Intent::Recheck,
                    label: t.banner.recheck
                }
            );
            // A stopped engine lists no outputs until it is looked at again.
            let choose = match phase {
                Phase::Faulted => BannerAction::Intent {
                    intent: Intent::Recheck,
                    label: t.banner.recheck,
                },
                _ => BannerAction::ChooseOutput {
                    label: t.banner.choose_output,
                },
            };
            assert_eq!(banner_action(t, &phase, NextAction::OpenSettings), choose);
        }
        for phase in [Phase::Running, Phase::Quit] {
            assert_eq!(
                banner_action(t, &phase, NextAction::Retry),
                BannerAction::Nothing
            );
            assert!(matches!(
                banner_action(t, &phase, NextAction::None),
                BannerAction::Dismiss { .. }
            ));
        }
        for (name, offered) in [
            ("setup-reboot-required", Intent::Recheck),
            ("setup-driver-problem", Intent::InstallDriver),
            ("ready-start-failed", Intent::Enable),
        ] {
            let m = Controller::new(snapshot(name, lang).unwrap(), Tab::Status).moment();
            let b = band(&m, &m.errors[0], |i| *i == offered);
            assert_eq!(b.action, BannerAction::Nothing);
            assert!(!b.dismissible);
            assert_eq!(
                b.hint,
                (name == "setup-reboot-required").then_some(t.banner.reboot_hint)
            );
            assert_eq!(b.tone, Tone::Error);
        }
        let mut ctrl = Controller::new(snapshot("setup-unsupported", lang).unwrap(), Tab::Status);
        let refusal = UserError {
            message: t.banner.retry.into(),
            next: NextAction::None,
        };
        ctrl.report(refusal.clone());
        let m = ctrl.moment();
        let shown = band(&m, &m.errors[0], |_| false);
        assert!(shown.dismissible);
        assert!(matches!(shown.action, BannerAction::Dismiss { .. }));
        assert!(!band(&m, &m.errors[1], |_| false).dismissible);
        ctrl.show(snapshot("running", lang).unwrap());
        let b = Band {
            kept: false,
            error: refusal,
        };
        assert_eq!(band(&ctrl.moment(), &b, |_| false).tone, Tone::Warning);
        ctrl.show(snapshot("ready-output-renamed", lang).unwrap());
        assert!(ctrl.moment().errors.is_empty());
        assert_eq!(ctrl.snapshot().notes.len(), 1);
    }
}

#[test]
fn settings_facts_and_locks_are_localized() {
    for lang in LANGS {
        let t = ssr_i18n::screen_text(lang, Skin::Standard);
        let s = snapshot("setup-driver-problem", lang).unwrap();
        let f = &t.facts;
        assert_eq!(
            driver_rows(t, s.driver.as_ref().unwrap()),
            [
                (f.driver_state, f.driver_installed.into()),
                (f.problem_code, "52".into()),
                (f.service, f.service_stopped.into()),
                (f.exclusive_policy, f.policy_names.unknown.into())
            ]
        );
        let mut p = s.platform.unwrap();
        p.computer_name.clear();
        let rows = platform_rows(t, &p);
        assert_eq!(rows[0].1, f.computer_name_unknown);
        assert_eq!(rows[3].1, f.on);
        assert_eq!(rows[4].1, f.secure_boot_names.disabled);
        for (name, word) in [
            ("setup-driver-not-installed", f.driver_not_installed),
            ("setup-reboot-required", f.driver_reboot_required),
        ] {
            let s = snapshot(name, lang).unwrap();
            assert_eq!(
                driver_rows(t, s.driver.as_ref().unwrap()),
                [(f.driver_state, word.into())]
            );
        }
        let s = snapshot("ready", lang).unwrap();
        assert_eq!(
            driver_rows(t, s.driver.as_ref().unwrap())[1].1,
            f.problem_none
        );
        for r in &s.routing.rules {
            let row = settings::rule_row(t, r);
            match r.exe.as_str() {
                "kodi.exe" | "mpc-hc.exe" => {
                    assert_eq!(
                        row.previous.unwrap(),
                        (t.settings.routing_built_in_was)(&t.names.endpoint_pass)
                    );
                    assert_eq!(row.label, t.settings.routing_restore);
                }
                "player.exe" => {
                    assert_eq!(row.entrance, t.names.endpoint_music);
                    assert_eq!(row.label, t.settings.routing_remove);
                }
                _ => {
                    assert_eq!(row.label, t.settings.routing_built_in);
                    assert_eq!(row.intent, None);
                    continue;
                }
            }
            assert_eq!(row.intent, Some(Intent::RemoveAppRule(r.exe.clone())));
        }
        assert_eq!(
            settings::routing_unavailable(t, &snapshot("ready-routing-unavailable", lang).unwrap()),
            Some(supervisor::entrance_routing_unavailable(lang))
        );
        assert_eq!(settings::output_path_locked(t, &s), None);
        let apps = snapshot("running-apps", lang).unwrap();
        assert_eq!(
            settings::output_path_locked(t, &apps),
            Some(supervisor::disable_before_changing_output(lang))
        );
        assert_eq!(
            settings::output_path_hint(t, &apps),
            supervisor::ks_not_for_app_capture(lang)
        );
        assert_eq!(
            settings::asio_device(),
            ssr_i18n::names::product(Language::En)
        );
        assert_eq!(settings::attenuation_text(t, 60.), t.status.muted);
        assert_eq!(settings::attenuation_text(t, 11.5), "12 dB");
        for intent in [
            Intent::SetAsioLayout(AsioLayout::Surround24110),
            Intent::SetAsioEnabled(false),
            Intent::SetAsioSystemAttenuation(17.),
        ] {
            let mut ctrl = Controller::new(s.clone(), Tab::Settings);
            ctrl.begin(intent.clone());
            let a = settings::asio_settings(&ctrl.moment());
            match intent {
                Intent::SetAsioLayout(l) => assert_eq!(a.layout, l),
                Intent::SetAsioEnabled(_) => assert!(!a.enabled),
                _ => assert_eq!(a.system_attenuation_db, 17.),
            }
        }
    }
}
