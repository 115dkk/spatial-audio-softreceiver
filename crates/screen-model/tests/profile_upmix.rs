#![forbid(unsafe_code)]

use screen_fixtures::snapshot;
use screen_model::{
    Controller, Tab, Tone,
    power::*,
    profile::*,
    status::{profile_value, upmix_line},
    upmix::*,
};
use ssr_types::app::{
    Intent, Language, ProfileKind, UpmixApply, UpmixBypass, UpmixState, UpmixerChoice,
    UpmixerSetting,
};
const LANGS: [Language; 2] = [Language::Ko, Language::En];

#[test]
fn tabs_follow_the_active_profile_until_opened_and_gain_follows_pending() {
    use ProfileKind::*;
    assert_eq!((GAIN_MIN, GAIN_MAX, GAIN_STEP), (-20., 10., 0.5));
    for lang in LANGS {
        let mut ctrl = Controller::new(snapshot("ready", lang).unwrap(), Tab::Profile);
        let t = ctrl.text();
        assert_eq!(profile_tab(ctrl.snapshot(), ctrl.view()), Speakers);
        assert_eq!(
            use_blocked(t, ctrl.snapshot(), Headphones),
            Some(ssr_i18n::supervisor::import_brir_first(lang))
        );
        assert_eq!(
            correction_rows(t, ctrl.snapshot()),
            [(t.profile.correction_file, t.profile.none)]
        );
        assert!(!layout_locked(ctrl.snapshot()));
        assert_eq!(upmix_apply(&ctrl.moment(), Speakers), None);
        ctrl.show(snapshot("ready-headphones", lang).unwrap());
        assert_eq!(profile_tab(ctrl.snapshot(), ctrl.view()), Headphones);
        assert!(brir_in_use(ctrl.snapshot()));
        assert_eq!(gain(&ctrl.moment()), -3.5);
        ctrl.change_view(|v| v.profile_tab = Some(Speakers));
        ctrl.show(snapshot("running", lang).unwrap());
        assert_eq!(profile_tab(ctrl.snapshot(), ctrl.view()), Speakers);
        assert_eq!(ctrl.snapshot().profile.kind, Headphones);
        assert_eq!(
            change_hint(t, ctrl.snapshot()),
            Some(t.profile.import_running)
        );
        ctrl.begin(Intent::SetGain(4.5));
        assert_eq!(gain(&ctrl.moment()), 4.5);
        assert_eq!(brir_dialog(t, true).title, t.profile.brir_folder_dialog);
        assert_eq!(brir_dialog(t, true).filter, None);
        assert_eq!(brir_dialog(t, false).extensions, ["wav"]);
        assert_eq!(correction_dialog(t).extensions, ["yml", "yaml"]);
        assert_eq!(
            correction_dialog(t).filter,
            Some(t.profile.correction_filter)
        );
    }
}

#[test]
fn correction_and_file_precedence_are_separate_from_upmix_switches() {
    use ProfileKind::*;
    for lang in LANGS {
        let mut ctrl = Controller::new(snapshot("ready-speakers", lang).unwrap(), Tab::Profile);
        let s = ctrl.snapshot();
        let t = ctrl.text();
        assert!(layout_locked(s));
        assert_eq!(
            layout_hint(&ctrl.moment()),
            Some(t.profile.layout_by_correction)
        );
        let rows = correction_rows(t, s);
        assert!(rows[0].1.ends_with("secs_mixed.yml"));
        assert_eq!(
            rows[1],
            (t.profile.correction_name, s.profile.name.as_str())
        );
        let channels = channel_table(t, s);
        assert_eq!(channels.len(), 13);
        assert_eq!(channels[11].name, "SW1");
        assert_eq!(channels[12].tag, Some(t.profile.subwoofer));
        assert_eq!(channels[12].channel, 13);
        assert_eq!(profile_value(t, s).2, Some(t.profile.correction_title));
        assert!(!brir_in_use(s));
        let mut file = snapshot("ready-profile-file", lang).unwrap();
        file.upmix = snapshot("ready-upmix", lang).unwrap().upmix;
        file.profile.headphones.brir = None;
        assert!(layout_locked(&file));
        assert!(brir_in_use(&file));
        assert_eq!(profile_value(t, &file).2, Some(t.profile.from_file_tag));
        assert_eq!(
            use_blocked(t, &file, Speakers),
            Some(t.common.profile_file_takes_precedence)
        );
        ctrl.show(file);
        ctrl.begin(Intent::SetUpmixApply(UpmixApply {
            kind: Speakers,
            on: false,
        }));
        assert_eq!(upmix_apply(&ctrl.moment(), Speakers), Some(false));
        assert_eq!(upmix_apply(&ctrl.moment(), Headphones), Some(true));
    }
}

#[test]
fn default_and_pending_choices_do_not_move_other_endpoints() {
    for lang in LANGS {
        let mut ctrl = Controller::new(snapshot("ready", lang).unwrap(), Tab::Upmix);
        let t = ctrl.text();
        let m = ctrl.moment();
        let v = &m.snapshot.upmix.endpoints[0];
        let options = choices(&m, v);
        assert_eq!(options[0].blocked, Some(t.upmix.not_built));
        assert!(options[0].body.contains(t.upmix.first_party_hint));
        assert!(options[2].checked);
        assert_eq!(options[2].default_note, Some(t.upmix.default_note));
        assert_eq!(state(t, &m.snapshot, v).word.label, t.upmix.state_off);
        ctrl.begin(Intent::SetUpmixer(UpmixerSetting {
            endpoint: 0,
            choice: UpmixerChoice::Plugin,
        }));
        let sending = ctrl.moment();
        assert!(choices(&sending, v)[1].checked);
        assert!(choices(&sending, &m.snapshot.upmix.endpoints[1])[2].checked);
        assert_eq!(pending_label(&sending, 0), Some(t.profile.applying));
        assert_eq!(pending_label(&sending, 1), None);
        assert_eq!(plugin_dialog(t, false).extensions, ["vst3", "dll"]);
        assert_eq!(plugin_dialog(t, true).title, t.upmix.folder_dialog);
        let mut v = v.clone();
        v.effective = UpmixerChoice::Plugin;
        assert!(!editor_open(&v));
        assert_eq!(
            upmix_state(t, &m.snapshot, &v, false).label,
            t.upmix.no_plugin
        );
        assert_eq!(state(t, &m.snapshot, &v).word.label, t.upmix.state_off);
    }
}

#[test]
fn host_state_and_audio_bypass_are_reported_separately() {
    for lang in LANGS {
        let ctrl = Controller::new(snapshot("running-upmix", lang).unwrap(), Tab::Upmix);
        let t = ctrl.text();
        let s = ctrl.snapshot();
        let mut v = s.upmix.endpoints[1].clone();
        let u = &t.upmix;
        assert!(upmix_applied(s));
        assert!(editor_open(&v));
        assert_eq!(delay_hint(t, &v).unwrap(), (u.delay_hint)(&"23.3"));
        let details = state(t, s, &v);
        assert_eq!(details.latency.unwrap(), (u.latency)(&"23.3"));
        assert_eq!(details.outputs.unwrap(), (u.outputs)(&"L R C LFE Ls Rs"));
        assert!(upmix_state(t, s, &v, true).label.contains("23.3"));
        assert_eq!(plugin_rows(t, &v)[3], (u.plugin_inputs, "L R".into()));
        v.inputs.clear();
        assert_eq!(plugin_rows(t, &v).len(), 4);
        for (b, reason) in [
            (UpmixBypass::NativeSurround, u.bypass_native_surround),
            (UpmixBypass::KindOff, u.bypass_kind_off),
            (UpmixBypass::RateChange, u.bypass_rate_change),
        ] {
            v.bypass = Some(b);
            let line = state(t, s, &v);
            assert_eq!(line.word.tone, Tone::On);
            assert_eq!(line.word.label, u.state_running);
            assert_eq!(line.reason, Some(reason));
            assert!(line.latency.is_none());
            let short = upmix_state(t, s, &v, true);
            assert_eq!(short.label, reason);
            assert_eq!(short.tone, Tone::Off);
            let status = upmix_line(t, &v).unwrap();
            assert_eq!(status.word.tone, Tone::Off);
            assert_eq!(status.reason, Some(reason));
        }
        v.state = UpmixState::Fallback;
        assert!(editor_open(&v));
        let fallback = upmix_line(t, &v).unwrap();
        assert_eq!(fallback.word.tone, Tone::Warning);
        assert_eq!(fallback.reason, None);
        assert_eq!(state(t, s, &v).word.label, u.state_fallback);
        v.state = UpmixState::Starting;
        assert!(!editor_open(&v));
        assert_eq!(state(t, s, &v).word.tone, Tone::Busy);
        assert!(upmix_line(t, &v).is_none());
        let stopped = snapshot("ready-speakers-upmix-off", lang).unwrap();
        assert!(!upmix_applied(&stopped));
        let line = state(t, &stopped, &stopped.upmix.endpoints[1]);
        assert_eq!(line.word.label, u.state_after_enable);
        assert_eq!(line.reason, Some(u.bypass_kind_off));
        let failed = snapshot("ready-upmix-failed", lang).unwrap();
        let v = &failed.upmix.endpoints[1];
        let line = state(t, &failed, v);
        assert_eq!(line.word.tone, Tone::Error);
        assert_eq!(UpmixState::Failed(line.word.label), v.state);
        assert!(delay_hint(t, v).is_none());
    }
}

#[test]
fn power_words_and_lamps_follow_pending_and_live_faults() {
    for lang in LANGS {
        let ctrl = Controller::new(snapshot("ready", lang).unwrap(), Tab::Status);
        let s = ctrl.snapshot();
        let t = ctrl.text();
        assert_eq!(power_state(t, s, None).label, t.status.off);
        assert_eq!(
            power_state(t, s, Some(&Intent::Enable)).label,
            t.status.power_turning_on
        );
        for (name, tone, label) in [
            ("setup-welcome", Tone::Off, t.status.off),
            ("quit", Tone::Off, t.status.off),
            ("running", Tone::On, t.status.on),
            ("running-reconnecting", Tone::Warning, t.status.reconnecting),
            ("faulted", Tone::Error, t.status.stopped),
        ] {
            let s = snapshot(name, lang).unwrap();
            let word = power_state(t, &s, None);
            assert_eq!(word.tone, tone);
            assert_eq!(word.label, label);
            assert_eq!(power_lamp(&s, None, None), tone);
        }
        let s = snapshot("running", lang).unwrap();
        assert_eq!(
            power_state(t, &s, Some(&Intent::Disable)).label,
            t.status.on
        );
        let fault = snapshot("running-reconnecting", lang).unwrap();
        assert_eq!(power_lamp(&s, None, fault.engine.as_ref()), Tone::Warning);
        assert_eq!(power_lamp(&fault, None, s.engine.as_ref()), Tone::On);
        let mut e = s.engine.unwrap();
        assert_eq!(loudest(&e, 0), -12.);
        assert_eq!(loudest(&e, 3), f32::NEG_INFINITY);
        assert_eq!(signals(None, &[0, 1, 2]), [Signal::None; 4]);
        e.scene.clear();
        assert_eq!(signals(Some(&e), &[1])[1], Signal::Idle);
    }
}
