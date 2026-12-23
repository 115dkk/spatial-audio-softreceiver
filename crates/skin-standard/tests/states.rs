#![forbid(unsafe_code)]

//! What a page says about a state, and how it holds together at every width
//! between the two that `sweep.rs` draws in full.

mod common;

use std::time::Duration;

use common::{open, page, scene};
use screen_kit::stage::{Scene, Stage};
use screen_model::Tab;
use ssr_types::app::{Intent, Language, NextAction, Skin, UserError};

const LANGUAGES: [Language; 2] = [Language::Ko, Language::En];

fn window(fixture: &str, language: Language, tab: Tab, width: f32, height: f32) -> Stage {
    let scene = Scene::fixture(fixture, language, Skin::Standard)
        .tab(tab)
        .size(width, height);
    open(scene)
}

fn wide(stage: &mut Stage, handle: &str) -> f32 {
    f32::from(stage.find(handle).unwrap().bounds().size.width)
}

fn refusal(next: NextAction) -> UserError {
    UserError {
        message: "거절했습니다.".to_owned(),
        next,
    }
}

/// The error's band is as wide as the column. Once the map stands beside the
/// settings, a wider window does not put it under them again.
#[test]
fn a_wider_window_never_gets_a_narrower_page() {
    let mut last = 0.;
    let mut beside = false;
    let around_the_change = (836..=904).step_by(4);
    for width in [720, 780].into_iter().chain(around_the_change).chain([960]) {
        let mut stage = window(
            "ready-layout-unsupported",
            Language::Ko,
            Tab::Profile,
            width as f32,
            900.,
        );
        let column = wide(&mut stage, "error-band");
        assert!(column >= last, "{column} in {width}, {last} in less");
        last = column;

        let map = stage.find("map").unwrap().bounds();
        let settings = stage.find("profile-speakers").unwrap().bounds();
        let now = map.left() > settings.right();
        assert!(now || !beside, "the map went back under at {width}");
        beside = now;
    }
    assert!(beside);
}

/// A long word for the state takes room from the output beside it, and is as
/// wide as where there is plenty.
#[test]
fn the_state_is_never_cut() {
    for fixture in ["running-reconnecting", "running", "faulted"] {
        for language in LANGUAGES {
            let word = |width| {
                let mut stage = window(fixture, language, Tab::Status, width, 700.);
                wide(&mut stage, "power-state")
            };
            let whole = word(1280.);
            for width in [720., 880., 960., 1040.] {
                assert_eq!(word(width), whole, "{fixture}, {language:?}, {width}");
            }
        }
    }
}

/// "Not implemented yet" beside a dot and two paddings.
#[test]
fn an_upmixer_has_room_for_its_tag() {
    for width in [720., 860., 880., 960., 1008., 1040., 1280.] {
        let mut stage = window("ready", Language::En, Tab::Upmix, width, 900.);
        let choice = wide(&mut stage, "upmixer-0-first_party");
        assert!(choice >= 200., "{choice} in {width}");
    }
}

#[test]
fn the_keys_scroll_what_has_no_control() {
    let mut stage = window("ready", Language::Ko, Tab::Settings, 1280., 600.);
    let shown = |stage: &mut Stage| f32::from(stage.find("autostart").unwrap().bounds().top());
    let top = shown(&mut stage);
    let below = stage.overflow().1;
    stage.press("pagedown");
    let paged = top - shown(&mut stage);
    assert!(paged > 400. && paged < 600., "{paged}");
    stage.press("down");
    assert!(top - shown(&mut stage) > paged);
    // The facts of this PC are the page's last lines.
    stage.press("end");
    assert!((top - shown(&mut stage) - below).abs() < 1.);
    stage.press("pagedown");
    assert!((top - shown(&mut stage) - below).abs() < 1.);
    stage.press("pageup");
    assert!(top - shown(&mut stage) < below);
    stage.press("home");
    assert_eq!(shown(&mut stage), top);

    // An open list and a slider have their own use for them.
    stage.focus("language");
    let held = shown(&mut stage);
    stage.press("enter");
    stage.press("down");
    stage.press("end");
    assert_eq!(shown(&mut stage), held);
    stage.press("escape");
    stage.focus("asio-attenuation");
    let held = shown(&mut stage);
    stage.press("end");
    assert_eq!(shown(&mut stage), held);
    assert_eq!(stage.sent(), [Intent::SetAsioSystemAttenuation(60.)]);
}

/// What a control does with a key is all that happens.
#[test]
fn the_keys_of_a_control_do_not_scroll_the_page() {
    let slider = ["up", "down", "pageup", "pagedown", "end"];
    for (tab, control, keys, watched) in [
        (Tab::Settings, "asio-attenuation", &slider[..], "record"),
        (
            Tab::Upmix,
            "upmixer-1-off",
            &["up", "down"],
            "upmixer-1-plugin",
        ),
        (
            Tab::Profile,
            "profile-tab-speakers",
            &["home", "end", "left", "right"],
            "profile-tab-headphones",
        ),
    ] {
        for key in keys {
            let mut stage = window("ready", Language::Ko, tab, 720., 480.);
            stage.focus(control);
            let before = stage.find(watched).unwrap().bounds().top();
            stage.press(key);
            let after = stage.find(watched).unwrap().bounds().top();
            assert_eq!(after, before, "{control}, {key}");
        }
    }
}

#[test]
fn a_band_leads_to_the_list_of_outputs() {
    let mut lost = scene("ready", Tab::Settings);
    lost.snapshot.error = Some(refusal(NextAction::OpenSettings));
    let mut stage = open(lost);
    assert!(stage.find("output-list").is_none());
    stage.click("banner-0");
    assert!(stage.shows("output-list"));
    assert_eq!(stage.find("nav-status").unwrap().selected(), Some(true));
    assert_eq!(stage.sent(), []);
}

/// The first run has no list to open, so its own explanation has no button and
/// a refusal has the one that closes it.
#[test]
fn a_refusal_on_the_first_run_can_be_closed() {
    let mut stage = page("setup-choose-discard", Tab::Status);
    stage.refuse(refusal(NextAction::OpenSettings));
    stage.click("discard-0");
    assert!(stage.shows("error-band"));
    stage.click("banner-0");
    assert!(!stage.shows("error-band"));

    let mut stage = page("setup-output-missing", Tab::Status);
    assert!(stage.shows("error-band"));
    assert!(stage.find("banner-0").is_none());
}

#[test]
fn an_entrance_this_pc_cannot_have_says_why_beside_the_choice() {
    let why = "이 PC에서는 드라이버를 설치할 수 없습니다.";
    let mut blocked = scene("ready-apps", Tab::Settings);
    blocked.snapshot.driver_unsupported = Some(why.to_owned());
    let mut stage = open(blocked);
    assert!(stage.says(why));
    stage.click("entrance");
    let driver = stage.find("entrance-driver").unwrap();
    assert_eq!(driver.description(), Some(why));
    stage.click("entrance-driver");
    assert_eq!(stage.sent(), []);
}

#[test]
fn routing_windows_cannot_do_stays_in_view_locked_with_the_reason() {
    let mut stage = page("ready-routing-unavailable", Tab::Settings);
    let toggle = stage.find("routing-enabled").unwrap();
    assert_eq!(toggle.disabled(), Some(true));
    let why = ssr_i18n::supervisor::entrance_routing_unavailable(Language::Ko);
    assert!(toggle.description().unwrap().starts_with(why));
    assert!(stage.says("applemusic.exe"));
}

#[test]
fn a_page_without_outputs_offers_to_look_again() {
    let mut none = scene("ready", Tab::Status);
    none.snapshot.outputs.clear();
    let mut stage = open(none);
    stage.click("outputs-toggle");
    stage.click("status-output-recheck");
    assert_eq!(stage.sent(), [Intent::Recheck]);
}

/// Each on its own control, once the answer is slow.
#[test]
fn what_the_shell_works_on_is_named() {
    let words = |fixture, tab, handles: &[&str]| {
        let mut stage = open(scene(fixture, tab).hold());
        stage.will_pick("C:\\picked");
        for handle in handles {
            stage.click(handle);
        }
        stage.wait(Duration::from_secs(1));
        stage.listen_again();
        stage
    };
    let stage = words("ready-upmix", Tab::Upmix, &["plugin-file-1"]);
    assert!(stage.says("플러그인 확인 중"), "{:?}", stage.heard());
    let mut stage = words("running-upmix", Tab::Upmix, &["plugin-editor-1"]);
    let editor = stage.find("plugin-editor-1").unwrap();
    assert_eq!(editor.label(), Some("여는 중"));
    let stage = words("ready-headphones", Tab::Profile, &["brir-file"]);
    assert!(stage.says("가져오는 중"), "{:?}", stage.heard());
    let mut stage = words(
        "ready-headphones",
        Tab::Profile,
        &["profile-tab-speakers", "use-speakers"],
    );
    let switch = stage.find("use-speakers").unwrap();
    assert_eq!(switch.disabled(), Some(true));
    assert_eq!(switch.label(), Some("변경 중"));
    let mut stage = words("setup-driver-not-installed", Tab::Status, &["install"]);
    assert_eq!(stage.find("install").unwrap().label(), Some("설치 중"));
}

/// Nothing on the page moves when a slow answer is told of.
#[test]
fn telling_of_a_slow_answer_moves_nothing() {
    for (fixture, tab, handles, under) in [
        (
            "ready",
            Tab::Profile,
            ["speaker-layout", "speaker-layout-5.1"].as_slice(),
            "correction-import",
        ),
        (
            "ready-upmix",
            Tab::Upmix,
            &["upmixer-1-off"],
            "plugin-file-1",
        ),
        (
            "ready-speakers",
            Tab::Profile,
            &["correction-clear"],
            "gain",
        ),
    ] {
        let mut stage = open(scene(fixture, tab).hold());
        for handle in handles {
            stage.click(handle);
        }
        let before = stage.find(under).unwrap().bounds();
        stage.wait(Duration::from_secs(1));
        assert_eq!(stage.find(under).unwrap().bounds(), before, "{fixture}");
    }
}
