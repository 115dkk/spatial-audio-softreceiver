#![forbid(unsafe_code)]

use screen_fixtures::snapshot;
use screen_model::{Controller, Tab, Tone, health::*};
use ssr_types::app::{HealthPart, Intent, Language, MinuteState, Phase, Skin};
const LANGS: [Language; 2] = [Language::Ko, Language::En];

/// A clock nobody puts forward or back.
fn clock(now_ms: i64) -> impl Fn(usize) -> i64 {
    move |ago| now_ms - ago as i64 * 60_000
}

#[test]
fn every_scene_has_a_localized_headline_and_real_history() {
    for lang in LANGS {
        for name in screen_fixtures::NAMES {
            let mut s = snapshot(name, lang).unwrap();
            s.skin = Skin::Console;
            let m = Controller::new(s, Tab::Status).moment();
            let h = health(&m);
            let past = history(m.t, &m.snapshot, &clock(0));
            assert!(!h.title.is_empty(), "{name}");
            assert_eq!(past.rows.len(), 4);
            assert_eq!(past.rows[0].slots.len(), 90);
            if lang == Language::En {
                for line in [
                    &h.title,
                    h.detail.as_ref().unwrap_or(&h.title),
                    &past.summary.label,
                    &past.rows[0].label,
                ] {
                    assert!(
                        !line.chars().any(|c| ('가'..='힣').contains(&c)),
                        "{name}: {line}"
                    );
                }
            }
            if matches!(m.snapshot.phase, Phase::Setup(_)) {
                assert_eq!(past.summary.label, m.t.console.history_empty);
                assert!(past.incidents.is_empty());
            }
        }
    }
}

#[test]
fn health_prioritizes_transitions_errors_and_reconnection() {
    for lang in LANGS {
        let mut ctrl = Controller::new(snapshot("ready", lang).unwrap(), Tab::Status);
        let t = ctrl.text();
        let c = &t.console;
        let h = health(&ctrl.moment());
        assert_eq!(h.title, c.health_off);
        assert!(h.detail.unwrap().contains("2.0"));
        ctrl.begin(Intent::Enable);
        assert_eq!(health(&ctrl.moment()).title, c.health_turning_on);
        let mut ctrl =
            Controller::new(snapshot("running-reconnecting", lang).unwrap(), Tab::Status);
        let h = health(&ctrl.moment());
        assert_eq!(h.title, c.health_reconnecting);
        assert_eq!(h.tone, Tone::Warning);
        assert!(h.detail.is_some());
        ctrl.begin(Intent::Disable);
        assert_eq!(health(&ctrl.moment()).title, c.health_turning_off);
        let mut ctrl = Controller::new(snapshot("faulted", lang).unwrap(), Tab::Status);
        assert!(matches!(
            health(&ctrl.moment()).action,
            Some(HealthAction::Intent {
                intent: Intent::Recheck,
                ..
            })
        ));
        let mut s = snapshot("ready", lang).unwrap();
        s.chosen_output = None;
        ctrl.show(s);
        assert!(matches!(
            health(&ctrl.moment()).action,
            Some(HealthAction::ChooseOutput { .. })
        ));
        for (name, label) in [
            ("setup-welcome", c.setup_welcome),
            ("setup-apps-unsupported", t.wizard.app_unsupported_title),
            ("setup-apps-unsupported-old", t.wizard.unsupported_title),
            ("setup-driver-not-installed", c.setup_driver),
            ("setup-driver-problem", c.setup_driver_problem),
            ("setup-choose-discard", t.wizard.discard_title),
            ("quit", t.wizard.quit_title),
        ] {
            ctrl.show(snapshot(name, lang).unwrap());
            assert_eq!(health(&ctrl.moment()).title, label);
        }
    }
}

#[test]
fn an_output_without_sound_comes_first_with_its_way_back() {
    for lang in LANGS {
        let t = ssr_i18n::screen_text(lang, Skin::Console);
        let mut s = snapshot("running-silent", lang).unwrap();
        s.upmix = snapshot("running-upmix-fallback", lang).unwrap().upmix;
        let mut ctrl = Controller::new(s, Tab::Status);
        let h = health(&ctrl.moment());
        assert_eq!(h.tone, Tone::Warning);
        assert_eq!(h.title, (t.silent.title)(&t.names.endpoint_main));
        let detail = h.detail.unwrap();
        assert!(detail.starts_with(t.silent.detail));
        // The second output and the upmixer wait behind it.
        assert!(detail.ends_with(&(t.console.more_issues)(&2)));
        assert_eq!(
            h.action,
            Some(HealthAction::Intent {
                intent: Intent::RestoreFormat(0),
                label: t.silent.action
            })
        );
        ctrl.show(snapshot("running-apps", lang).unwrap());
        assert_eq!(health(&ctrl.moment()).tone, Tone::On);
    }
}

#[test]
fn issues_are_current_and_ordered_not_cumulative() {
    for lang in LANGS {
        let mut s = snapshot("running-asio-fault", lang).unwrap();
        let t = ssr_i18n::screen_text(lang, Skin::Console);
        s.upmix = snapshot("running-upmix-fallback", lang).unwrap().upmix;
        s.engine.as_mut().unwrap().output_fell_back = true;
        let found = issues(t, &s, s.engine.as_ref());
        assert_eq!(found.len(), 4);
        assert_eq!(found[0].go, Some((Tab::Settings, Some("cn-sec-asio"))));
        assert_eq!(
            found[1].detail.as_deref(),
            Some(t.unsupported.direct_layout)
        );
        assert_eq!(found[2].go, Some((Tab::Upmix, None)));
        assert!(found[3].title.contains(t.meters.fell_back));
        let mut ctrl = Controller::new(s, Tab::Status);
        let h = health(&ctrl.moment());
        assert_eq!(h.title, found[0].title);
        assert!(h.detail.unwrap().ends_with(&(t.console.more_issues)(&3)));
        assert!(matches!(
            h.action,
            Some(HealthAction::Go {
                tab: Tab::Settings,
                ..
            })
        ));
        ctrl.show(snapshot("running-apps", lang).unwrap());
        let h = health(&ctrl.moment());
        assert_eq!(h.tone, Tone::On);
        assert_eq!(h.title, t.console.health_good);
        ctrl.show(snapshot("running-apps-waiting", lang).unwrap());
        let h = health(&ctrl.moment());
        assert!(h.title.contains(t.entrance.state_waiting));
        assert_eq!(h.detail.as_deref(), Some("Game (game.exe)"));
        ctrl.show(snapshot("running-upmix-pass", lang).unwrap());
        let h = health(&ctrl.moment());
        assert_eq!(h.tone, Tone::On);
        assert!(h.detail.unwrap().contains("BRIR living-room"));
    }
}

#[test]
fn history_counts_used_minutes_only_and_clips_incidents() {
    use HealthPart::*;
    use MinuteState::*;
    for lang in LANGS {
        let t = ssr_i18n::screen_text(lang, Skin::Console);
        let c = &t.console;
        let mut s = snapshot("running-reconnecting", lang).unwrap();
        let h = history(t, &s, &clock(60_000));
        assert_eq!(h.rows[2].uptime, "96.7%");
        assert_eq!(h.rows[1].uptime, "100.0%");
        assert_eq!(h.rows[3].uptime, "-");
        assert_eq!(h.rows[1].slots[49], Degraded);
        assert_eq!(h.rows[2].slots[89], Down);
        assert_eq!(h.summary.tone, Tone::Error);
        assert_eq!(h.incidents[0].state.label, c.incident_open);
        assert_eq!(h.incidents[0].end, c.check_now);
        assert_eq!(h.incidents[0].duration, (c.duration_minutes)(&2));
        assert_eq!(h.incidents[1].counts, (t.status.asio_underruns)(&1));
        assert_eq!(h.incidents[1].state.label, c.incident_closed);
        assert_eq!(h.incidents[1].part, Engine);
        assert_eq!(at(t, 0, &clock(60_000)), format!("00:01 ({})", c.check_now));
        assert_eq!(
            at(t, 2, &clock(60_000)),
            format!("23:59 ({})", (c.minutes_ago)(&2))
        );
        let sel = HistorySelection {
            part: Engine,
            ago: 40,
        };
        let text = readout(t, &s, sel, &clock(0));
        assert!(text.contains(c.minute_degraded));
        assert!(text.ends_with(&(c.readout_counts)(&1, &0)));
        let extra = s.health.minutes[0].clone();
        s.health.minutes.extend(vec![extra; 89]);
        let clipped = history(t, &s, &clock(0));
        assert_eq!(clipped.incidents.len(), 1);
        assert_eq!(
            (clipped.incidents[0].first, clipped.incidents[0].last),
            (0, 0)
        );
        s.health.minutes.truncate(1);
        s.health.minutes[0].engine = Good;
        s.health.incidents.clear();
        let short = history(t, &s, &clock(0));
        assert_eq!(short.rows[1].slots[88], NoRecord);
        assert_eq!(short.rows[1].slots[89], Good);
        assert_eq!(
            readout(t, &s, sel, &clock(0)),
            (c.readout_state)(&at(t, 40, &clock(0)), &c.engine, &c.minute_no_record)
        );
        let apps = snapshot("running-apps", lang).unwrap();
        let h = history(t, &apps, &clock(0));
        assert_eq!(h.rows[0].name, c.part_driver_unused);
        assert_eq!(h.rows[0].uptime, "-");
        assert_eq!(h.summary.label, c.history_good);
        let faulted = snapshot("faulted", lang).unwrap();
        assert_eq!(
            history(t, &faulted, &clock(0)).summary.label,
            (c.part_state)(&c.engine, &c.minute_down)
        );
    }
}

#[test]
fn traces_are_throttled_bounded_and_cleared_without_a_clock() {
    let mut tr = Traces::default();
    assert!(tr.sample(0, [("level", Some(5.)), ("none", None)]));
    assert!(tr.points("level", 0, 120., 30.).is_none());
    assert!(!tr.sample(249, [("level", Some(10.))]));
    assert!(tr.sample(250, [("level", Some(5.)), ("none", Some(f64::NAN))]));
    assert_eq!(
        tr.points("level", 250, 120., 30.).unwrap(),
        [(119.5, 15.), (120., 15.)]
    );
    assert!(tr.sample(60000, [("level", Some(15.)), ("none", Some(1.))]));
    assert_eq!(
        tr.points("level", 60000, 120., 30.).unwrap(),
        [(0., 28.), (0.5, 28.), (120., 2.)]
    );
    assert!(tr.points("none", 60000, 120., 30.).is_none());
    tr.sample(60250, [("level", None)]);
    assert_eq!(tr.points("level", 60250, 120., 30.).unwrap().len(), 2);
    tr.clear();
    assert!(tr.points("level", 60250, 120., 30.).is_none());
    for n in 0..500 {
        assert!(tr.sample(n * 250, [("level", Some(n as f64))]));
    }
    assert_eq!(tr.points("level", 499 * 250, 120., 30.).unwrap().len(), 241);
}

#[test]
fn a_record_keeps_the_time_the_clock_showed_then() {
    // 03:10, and at 02:00 the clocks were put forward an hour.
    let clock = |ago: usize| {
        let minutes = 190 - ago as i64 - if ago > 10 { 60 } else { 0 };
        minutes * 60_000
    };
    let t = ssr_i18n::screen_text(Language::En, Skin::Console);
    assert!(at(t, 5, &clock).starts_with("03:05"));
    assert!(at(t, 20, &clock).starts_with("01:50"));
}
