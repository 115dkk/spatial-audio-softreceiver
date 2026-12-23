#![forbid(unsafe_code)]

//! What a console is expected to have beside its controls: the way past the
//! sidebar, explanations that open and close, groups worked with the arrows,
//! what is copied, and how a control waits.

use std::time::Duration;

use screen_kit::stage::{Scene, Stage};
use screen_model::Tab;
use ssr_types::app::{
    Intent, Language, NextAction, Skin, SpeakerLayout, UpmixerChoice, UpmixerSetting, UserError,
};

fn open(scene: Scene) -> Stage {
    Stage::open(scene, |screen, window, cx| {
        skin_console::hold_clock(cx, 12, 3);
        skin_console::view(screen, window, cx)
    })
}

fn scene(fixture: &str, tab: Tab) -> Scene {
    // Tall enough for a whole page, so a test can press what it names.
    Scene::fixture(fixture, Language::Ko, Skin::Console)
        .tab(tab)
        .size(1280., 3600.)
}

fn stage(fixture: &str, tab: Tab) -> Stage {
    open(scene(fixture, tab))
}

fn has_focus(stage: &mut Stage, handle: &str) -> bool {
    stage
        .find(handle)
        .is_some_and(|it| it.try_focused() == Ok(Some(true)))
}

fn label(stage: &mut Stage, handle: &str) -> String {
    let control = stage
        .find(handle)
        .unwrap_or_else(|| panic!("there is no {handle}"));
    control.label().unwrap_or_default().to_owned()
}

fn copied(stage: &mut Stage) -> String {
    stage
        .screen(|_, cx| cx.read_from_clipboard())
        .and_then(|item| item.text())
        .expect("something was copied")
}

/// What the window shows now.
fn now_says(stage: &mut Stage, words: &str) -> bool {
    stage.listen_again();
    stage.says(words)
}

#[test]
fn the_keyboard_passes_the_sidebar_in_one_step() {
    let mut stage = stage("ready", Tab::Profile);
    assert!(stage.find("cn-skip-words").is_none());
    stage.press("tab");
    assert!(has_focus(&mut stage, "cn-skip"), "it is the first stop");
    assert!(stage.shows("cn-skip-words"));
    stage.press("enter");
    assert!(stage.find("cn-skip-words").is_none());
    stage.press("tab");
    assert!(
        has_focus(&mut stage, "profile-tab-speakers"),
        "the page's first control comes next"
    );
}

#[test]
fn the_explanation_shows_for_the_pointer_and_for_the_keyboard_until_escape() {
    let mut stage = stage("running-upmix", Tab::Upmix);
    let shown = |stage: &mut Stage| stage.find("upmix-info-tip").is_some();
    assert!(!shown(&mut stage));
    stage.hover("upmix-info");
    assert!(shown(&mut stage));
    stage.press("escape");
    assert!(!shown(&mut stage));
    stage.hover("upmixer-0-off");
    stage.hover("upmix-info");
    assert!(shown(&mut stage), "it opens again when the pointer is back");

    // A press does not close what the pointer opened, and it stays while the
    // button has the keyboard.
    stage.click("upmix-info");
    assert!(shown(&mut stage));
    stage.hover("upmixer-0-off");
    assert!(shown(&mut stage));
    stage.press("escape");
    assert!(!shown(&mut stage));
    stage.press("tab");
    assert!(!shown(&mut stage));
    stage.focus("upmix-info");
    assert!(shown(&mut stage));
}

#[test]
fn the_arrows_go_through_the_output_kinds_and_look_only() {
    let mut stage = stage("ready", Tab::Profile);
    stage.focus("profile-tab-speakers");
    stage.press("left");
    assert!(has_focus(&mut stage, "profile-tab-headphones"));
    stage.press("enter");
    assert!(stage.shows("profile-headphones"));
    assert_eq!(stage.sent(), []);
}

#[test]
fn the_arrows_choose_an_upmixer_and_pass_over_the_one_not_built() {
    let mut stage = stage("running-upmix", Tab::Upmix);
    stage.focus("upmixer-0-off");
    stage.press("up");
    let choice = |choice| {
        Intent::SetUpmixer(UpmixerSetting {
            endpoint: 0,
            choice,
        })
    };
    assert_eq!(stage.sent(), [choice(UpmixerChoice::Plugin)]);
    stage.wait(Duration::from_secs(1));
    assert!(has_focus(&mut stage, "upmixer-0-plugin"));
    // Up again would be the app's own, which is not built: round to the last.
    stage.press("up");
    assert!(
        stage
            .sent()
            .iter()
            .all(|sent| *sent == choice(UpmixerChoice::Off))
    );
    assert!(!has_focus(&mut stage, "upmixer-0-first_party"));
}

#[test]
fn what_is_copied_is_what_a_report_wants() {
    let snapshot = screen_fixtures::snapshot("running", Language::Ko).unwrap();
    let platform = snapshot.platform.as_ref().unwrap();
    let mut settings = stage("running", Tab::Settings);
    settings.click("copy-report");
    let report = copied(&mut settings);
    for line in [
        format!("컴퓨터 이름: {}", platform.computer_name),
        format!("Windows 빌드: {}", platform.os_build),
    ] {
        assert!(report.lines().any(|it| it == line), "{line} in {report}");
    }

    let mut profile = stage("running", Tab::Profile);
    profile.click("copy-brir");
    let brir = snapshot.profile.headphones.brir.as_deref();
    assert_eq!(Some(copied(&mut profile).as_str()), brir);
}

#[test]
fn a_computer_without_a_name_is_this_pc() {
    let mut scene = scene("running", Tab::Status);
    let name = scene
        .snapshot
        .platform
        .as_ref()
        .unwrap()
        .computer_name
        .clone();
    let mut named = open(scene.clone());
    assert!(named.shows("computer") && now_says(&mut named, &name));
    scene
        .snapshot
        .platform
        .as_mut()
        .unwrap()
        .computer_name
        .clear();
    let mut unnamed = open(scene);
    assert!(unnamed.shows("computer") && now_says(&mut unnamed, "이 PC"));
}

#[test]
fn a_missing_output_leads_to_the_list_of_them() {
    let mut none = Scene::fixture("ready", Language::Ko, Skin::Console).tab(Tab::Settings);
    none.snapshot.chosen_output = None;
    let mut stage = open(none);
    assert!(stage.find("output-list").is_none());
    stage.click("health-action");
    stage.settle();
    assert!(stage.shows("output-list"), "it is open, and in sight");
    assert!(stage.shows("cn-sec-output"));

    // The first run has the list on its page already.
    let mut lost =
        open(Scene::fixture("setup-output-missing", Language::Ko, Skin::Console).size(1280., 480.));
    assert!(!lost.shows("output-0"));
    lost.click("banner-0");
    lost.settle();
    assert!(lost.shows("output-0"));
    assert_eq!(lost.sent(), []);
}

#[test]
fn the_errors_of_an_input_open_by_kind() {
    let mut stage = stage("running", Tab::Status);
    let closed = stage.find("errors-1").unwrap();
    assert_eq!(closed.expanded(), Some(false));
    let snapshot = screen_fixtures::snapshot("running", Language::Ko).unwrap();
    let engine = snapshot.engine.unwrap();
    let kinds = screen_model::format::chain_error_entries(
        &ssr_i18n::screen::KO,
        &engine.endpoints[1].chain_errors,
    );
    let kind = &kinds.first().expect("the fixture has errors").label;
    assert!(!now_says(&mut stage, kind));
    stage.click("errors-1");
    assert_eq!(stage.find("errors-1").unwrap().expanded(), Some(true));
    assert!(now_says(&mut stage, kind));
    // "None" is not a control.
    assert!(stage.find("errors-0").is_none());
}

#[test]
fn a_closed_app_offers_nothing() {
    let mut stage = stage("quit", Tab::Status);
    assert!(stage.shows("health"));
    assert!(stage.find("power").is_none() && stage.find("cn-palette").is_none());
    stage.press("ctrl-k");
    assert!(stage.find("cn-finder").is_none());
}

#[test]
fn the_health_line_does_not_lead_to_the_page_it_is_on() {
    let mut there = stage("ready-upmix-failed", Tab::Upmix);
    assert!(there.find("health-action").is_none());
    let mut away = stage("ready-upmix-failed", Tab::Status);
    away.click("health-action");
    assert!(away.shows("upmix-info"));
}

#[test]
fn a_state_and_what_to_do_about_it_are_two_sentences() {
    let mut stage = stage("ready", Tab::Settings);
    stage.refuse(UserError {
        message: "거절했습니다.".to_owned(),
        next: NextAction::None,
    });
    stage.click("record");
    stage.listen_again();
    let lines = stage.heard();
    assert!(lines.iter().any(|line| line == "엔진 꺼짐"), "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("아래 오류를 확인하십시오. 켜면")),
        "{lines:?}"
    );
}

#[test]
fn a_choice_in_flight_stands_where_it_goes() {
    let mut stage = open(scene("ready", Tab::Profile).hold());
    stage.click("speaker-layout");
    stage.click("speaker-layout-5.1");
    assert_eq!(
        stage.sent(),
        [Intent::SetSpeakerLayout(SpeakerLayout::Surround51)]
    );
    // It keeps the keyboard, and does not open again before the answer.
    assert!(has_focus(&mut stage, "speaker-layout"));
    stage.click("speaker-layout");
    stage.press("down");
    assert!(stage.find("speaker-layout-5.1").is_none());
    assert!(now_says(&mut stage, "5.1"));
    assert!(stage.says("적용 중"));

    let mut kind = open(scene("ready-headphones", Tab::Profile).hold());
    kind.click("profile-tab-speakers");
    kind.click("use-speakers");
    assert_eq!(label(&mut kind, "use-speakers"), "변경 중");
    assert!(now_says(&mut kind, "변경 중"), "in words, beside a spinner");

    let mut install = open(scene("setup-driver-not-installed", Tab::Status).hold());
    install.click("install");
    assert_eq!(label(&mut install, "install"), "설치 중");
    assert!(now_says(&mut install, "설치 중"));
}

#[test]
fn the_page_does_not_flash_while_an_answer_is_awaited() {
    // How it looks shows in the picture alone.
    let mut stage = open(scene("ready", Tab::Settings).hold());
    let Ok(before) = stage.picture() else { return };
    let language = stage.find("language").unwrap().bounds();
    stage.click("record");
    assert_eq!(stage.find("language").unwrap().disabled(), Some(true));
    let differs = |now: &image::RgbaImage| {
        let edge = |at: gpui_kit::Pixels| f32::from(at) as u32;
        (edge(language.top())..edge(language.bottom())).any(|y| {
            (edge(language.left())..edge(language.right()))
                .any(|x| before.get_pixel(x, y) != now.get_pixel(x, y))
        })
    };
    assert!(!differs(&stage.picture().unwrap()));
    stage.wait(Duration::from_secs(2));
    assert!(
        differs(&stage.picture().unwrap()),
        "one that takes long shows"
    );
}
