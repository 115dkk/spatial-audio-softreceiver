#![forbid(unsafe_code)]

//! What a control is called by who hears it without the row it stands in, and
//! why it is locked.

use screen_kit::stage::{Scene, Stage};
use screen_model::Tab;
use screen_model::settings::rule_row;
use ssr_i18n::screen_text;
use ssr_i18n::supervisor;
use ssr_types::app::{Language, Skin, Snapshot};

fn scene(fixture: &str, language: Language, tab: Tab) -> Scene {
    // Tall enough for a whole page, so a test can press what it names.
    Scene::fixture(fixture, language, Skin::Console)
        .tab(tab)
        .size(1280., 3600.)
}

fn open(scene: Scene) -> Stage {
    Stage::open(scene, |screen, window, cx| {
        skin_console::hold_clock(cx, 12, 3);
        skin_console::view(screen, window, cx)
    })
}

fn stage(fixture: &str, tab: Tab) -> Stage {
    open(scene(fixture, Language::Ko, tab))
}

fn label(stage: &mut Stage, handle: &str) -> String {
    let control = stage
        .find(handle)
        .unwrap_or_else(|| panic!("there is no {handle}"));
    control.label().unwrap_or_default().to_owned()
}

/// Why the control cannot be used, as it says so itself.
fn reason(stage: &mut Stage, handle: &str) -> Option<String> {
    let control = stage
        .find(handle)
        .unwrap_or_else(|| panic!("there is no {handle}"));
    control.description().map(str::to_owned)
}

fn snapshot(fixture: &str, language: Language) -> Snapshot {
    screen_fixtures::snapshot(fixture, language).unwrap()
}

#[test]
fn what_sends_an_app_to_an_input_says_which_app() {
    for language in [Language::Ko, Language::En] {
        let t = screen_text(language, Skin::Console);
        let routing = snapshot("ready", language).routing;
        let mut stage = open(scene("ready", language, Tab::Settings));
        assert!(!routing.apps.is_empty());
        for app in &routing.apps {
            let handle = format!("routing-rule-{}", app.exe);
            assert_eq!(
                label(&mut stage, &handle),
                format!("{}: {}", app.display_name, t.settings.routing_rule)
            );
        }
        let away: Vec<_> = routing
            .rules
            .iter()
            .filter(|rule| !routing.apps.iter().any(|app| app.exe == rule.exe))
            .filter(|rule| rule_row(t, rule).intent.is_some())
            .collect();
        assert!(!away.is_empty());
        for rule in away {
            let handle = format!("routing-remove-{}", rule.exe);
            assert_eq!(
                label(&mut stage, &handle),
                format!("{}: {}", rule.exe, rule_row(t, rule).label)
            );
        }
    }
}

#[test]
fn a_button_in_a_table_says_whose_row_it_is() {
    for language in [Language::Ko, Language::En] {
        let t = screen_text(language, Skin::Console);
        let mut stage = open(scene("running", language, Tab::Status));
        let called = label(&mut stage, "errors-1");
        let name = screen_model::status::endpoint_name(t, 1);
        let errors = format!("{name}: {} ", t.status.chain_errors);
        assert!(called.starts_with(&errors), "{called}");

        let ready = snapshot("ready", language);
        let mut stage = open(scene("ready", language, Tab::Status));
        stage.click("outputs-toggle");
        let current = ready.chosen_output.as_ref().map(|it| &it.id);
        let mut others = 0;
        for (at, output) in ready.outputs.iter().enumerate() {
            if Some(&output.id) != current {
                assert_eq!(
                    label(&mut stage, &format!("status-output-{at}")),
                    format!("{}: {}", output.name, t.wizard.use_output)
                );
                others += 1;
            }
        }
        assert!(others > 0);
    }
}

/// The palette has the app beside the command already.
#[test]
fn the_palette_keeps_its_names() {
    let t = screen_text(Language::Ko, Skin::Console);
    let app = snapshot("ready", Language::Ko).routing.apps[0].clone();
    let mut stage = stage("ready", Tab::Settings);
    stage.press("ctrl-k");
    let said = label(&mut stage, &format!("cmd-routing-rule-{}-none", app.exe));
    let words = format!(
        "{}: {}, {}",
        t.settings.routing_rule, t.settings.routing_no_rule, app.display_name
    );
    assert!(said.starts_with(&words), "{said}");
}

#[test]
fn a_test_tone_says_its_angles_and_why_it_waits_for_the_engine() {
    let t = screen_text(Language::Ko, Skin::Console);
    let directions = snapshot("running", Language::Ko).profile.directions;
    let mut running = stage("running", Tab::Profile);
    for direction in &directions {
        let angles = (t.profile.angles)(
            &direction.azimuth_deg.round(),
            &direction.elevation_deg.round(),
        );
        let handle = format!("direction-{}", direction.id.0);
        assert_eq!(
            label(&mut running, &handle),
            format!("{}, {angles}", direction.name)
        );
        assert_eq!(reason(&mut running, &handle), None);
    }
    let mut off = stage("ready", Tab::Profile);
    assert_eq!(
        reason(&mut off, "direction-0").as_deref(),
        Some(t.common.test_after_enable)
    );
}

#[test]
fn a_locked_control_says_why() {
    let t = screen_text(Language::Ko, Skin::Console);
    let from_file = t.common.profile_file_takes_precedence;
    for (fixture, tab, handle, why) in [
        (
            "ready-profile-file",
            Tab::Profile,
            "correction-import",
            from_file,
        ),
        (
            "ready",
            Tab::Profile,
            "use-headphones",
            supervisor::import_brir_first(Language::Ko),
        ),
        (
            "ready-routing-unavailable",
            Tab::Settings,
            "routing-enabled",
            supervisor::entrance_routing_unavailable(Language::Ko),
        ),
        (
            "ready",
            Tab::Upmix,
            "upmixer-0-first_party",
            t.upmix.not_built,
        ),
    ] {
        let mut stage = stage(fixture, tab);
        if handle == "correction-import" {
            stage.click("profile-tab-speakers");
        } else if handle == "use-headphones" {
            stage.click("profile-tab-headphones");
        }
        let control = stage.find(handle).unwrap();
        assert_eq!(control.disabled(), Some(true), "{handle}");
        assert_eq!(reason(&mut stage, handle).as_deref(), Some(why), "{handle}");
        assert!(stage.says(why), "{handle}: the page prints it too");
    }

    // An option that cannot be chosen, in a list that can be opened.
    let mut apps = stage("ready-apps", Tab::Settings);
    apps.click("output-path");
    let why = reason(&mut apps, "output-path-kernel_streaming").expect("it says why");
    assert!(apps.says(&why), "{why}");
    assert_eq!(reason(&mut apps, "output-path-wasapi"), None);
}

/// An intent in flight locks everything for a moment, and the page does not
/// say so.
#[test]
fn a_control_that_only_waits_has_nothing_to_explain() {
    let mut stage = open(scene("ready", Language::Ko, Tab::Settings).hold());
    stage.click("record");
    for handle in ["record", "asio-enabled", "routing-remove-player.exe"] {
        assert_eq!(
            stage.find(handle).unwrap().disabled(),
            Some(true),
            "{handle}"
        );
        assert_eq!(reason(&mut stage, handle), None, "{handle}");
    }
}
