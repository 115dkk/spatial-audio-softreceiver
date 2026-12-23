#![forbid(unsafe_code)]

//! How the controls behave: lists, sliders, switches and the line of help, by
//! pointer and by key, and what they do while something is in flight.

mod common;

use std::time::Duration;

use common::{open, page, scene};
use screen_kit::stage::{Asked, Scene, Stage};
use screen_model::{SkinQuestion, Tab, UpdateState};
use ssr_types::app::{
    CaptureAppChoice, CaptureAppView, Intent, Language, NextAction, ProfileKind, Skin, Snapshot,
    SpeakerLayout, UserError,
};

fn refusal() -> UserError {
    UserError {
        message: "거절했습니다.".to_owned(),
        next: NextAction::None,
    }
}

#[test]
fn a_list_opens_and_is_chosen_from_with_the_keyboard_alone() {
    let mut stage = page("ready", Tab::Profile);
    stage.focus("speaker-layout");
    assert_eq!(stage.find("speaker-layout").unwrap().value(), Some("2.0"));
    stage.press("down");
    assert_eq!(stage.find("speaker-layout").unwrap().expanded(), Some(true));
    assert_eq!(
        stage.find("speaker-layout-2.0").unwrap().selected(),
        Some(true)
    );
    stage.press("down");
    stage.press("down");
    stage.press("up");
    stage.press("enter");
    assert_eq!(
        stage.sent(),
        [Intent::SetSpeakerLayout(SpeakerLayout::Stereo21)]
    );
    assert!(stage.find("speaker-layout-2.0").is_none());
}

#[test]
fn a_list_goes_to_its_ends_and_to_a_letter() {
    let mut stage = page("ready", Tab::Profile);
    stage.focus("speaker-layout");
    stage.press("enter");
    stage.press("end");
    stage.press("enter");
    assert_eq!(
        stage.sent(),
        [Intent::SetSpeakerLayout(SpeakerLayout::Surround302)]
    );

    let mut stage = page("ready", Tab::Settings);
    stage.focus("language");
    stage.press("space");
    stage.press("영");
    stage.press("enter");
    assert_eq!(stage.sent(), [Intent::SetLanguage(Some(Language::En))]);
}

#[test]
fn escape_and_a_press_elsewhere_close_a_list_without_a_choice() {
    let mut stage = page("ready", Tab::Profile);
    stage.click("speaker-layout");
    assert!(stage.shows("speaker-layout-7.1"));
    stage.press("escape");
    assert!(!stage.shows("speaker-layout-7.1"));
    assert_eq!(stage.find("speaker-layout").unwrap().focused(), Some(true));

    stage.click("speaker-layout");
    assert!(stage.shows("speaker-layout-7.1"));
    stage.click_at(4., 400.);
    assert!(!stage.shows("speaker-layout-7.1"));

    // The button closes what it opened.
    stage.click("speaker-layout");
    stage.click("speaker-layout");
    assert!(!stage.shows("speaker-layout-7.1"));

    // What is chosen already is not sent again.
    stage.click("speaker-layout");
    stage.click("speaker-layout-2.0");
    assert!(!stage.shows("speaker-layout-2.0"));
    assert_eq!(stage.sent(), []);
}

#[test]
fn a_list_closes_when_the_focus_leaves_and_keeps_it_through_a_choice() {
    let mut stage = page("ready", Tab::Settings);
    stage.focus("language");
    stage.press("enter");
    assert!(stage.shows("language-en"));
    stage.press("tab");
    assert!(!stage.shows("language-en"));
    stage.press("shift-tab");
    assert_eq!(stage.find("language").unwrap().focused(), Some(true));
    assert!(!stage.shows("language-en"));

    stage.press("enter");
    stage.press("end");
    stage.press("enter");
    stage.wait(Duration::from_secs(1));
    assert_eq!(stage.sent().len(), 1);
    assert_eq!(stage.find("language").unwrap().focused(), Some(true));
}

#[test]
fn an_item_that_cannot_be_chosen_stays_with_its_reason() {
    let mut stage = page("ready-apps", Tab::Settings);
    stage.click("output-path");
    let blocked = stage.find("output-path-kernel_streaming").unwrap();
    assert!(blocked.visible());
    let why = blocked.description().unwrap().to_owned();
    assert!(stage.says(&why));
    stage.click("output-path-kernel_streaming");
    assert_eq!(stage.sent(), []);
    // The arrow keys go past it.
    stage.press("down");
    stage.press("enter");
    assert_eq!(stage.sent(), []);

    // The app the other lane takes.
    let mut stage = page("ready-apps", Tab::Status);
    stage.click("capture-app-1");
    stage.click("capture-app-1-game.exe");
    assert_eq!(stage.sent(), []);
}

/// The app sound entrance with nothing chosen and these apps to choose from.
fn with_apps(names: &[&str]) -> Snapshot {
    let mut snapshot = screen_fixtures::snapshot("ready-apps-no-app", Language::Ko).unwrap();
    snapshot.app_capture.apps = names
        .iter()
        .map(|name| CaptureAppView {
            exe: format!("{name}.exe"),
            display_name: (*name).to_owned(),
            active: true,
        })
        .collect();
    snapshot
}

/// The list of apps, open by key with the mark on the last one.
fn marked_at_the_end(names: &[&str]) -> Stage {
    let mut stage = page("ready-apps-no-app", Tab::Status);
    stage.screen(|screen, cx| screen.show(with_apps(names), cx));
    stage.focus("capture-app-0");
    stage.press("enter");
    stage.press("end");
    stage
}

fn chosen(name: &str) -> Vec<Intent> {
    vec![Intent::ChooseCaptureApp(CaptureAppChoice {
        lane: 0,
        exe: Some(format!("{name}.exe")),
    })]
}

/// The supervisor sends the apps that play every second, open list or not.
#[test]
fn an_open_list_may_shrink_under_its_mark() {
    let keys = ["up", "down", "home", "end", "a", "enter", "space", "escape"];
    for left in [&["Ash"][..], &[]] {
        for key in keys {
            let mut stage = marked_at_the_end(&["Ash", "Birch", "Cedar"]);
            stage.screen(|screen, cx| screen.show(with_apps(left), cx));
            assert_eq!(stage.find("capture-app-0").unwrap().expanded(), Some(true));
            stage.press(key);
            let took = matches!(key, "enter" | "space") && !left.is_empty();
            let sent = if took { chosen("Ash") } else { Vec::new() };
            assert_eq!(stage.sent(), sent, "{key} with {left:?}");
        }
    }
}

#[test]
fn an_open_list_that_was_empty_is_chosen_from_again() {
    let mut stage = marked_at_the_end(&["Ash", "Birch", "Cedar"]);
    stage.screen(|screen, cx| screen.show(with_apps(&[]), cx));
    stage.press("down");
    stage.screen(|screen, cx| screen.show(with_apps(&["Ash", "Birch"]), cx));
    stage.press("up");
    stage.press("enter");
    assert_eq!(stage.sent(), chosen("Ash"));
}

#[test]
fn the_mark_stays_on_its_app_when_the_list_is_sorted_anew() {
    let mut stage = marked_at_the_end(&["Ash", "Birch", "Cedar"]);
    stage.press("up");
    let next = with_apps(&["Cedar", "Ash", "Alder", "Birch", "Dogwood"]);
    stage.screen(|screen, cx| screen.show(next.clone(), cx));
    stage.press("enter");
    assert_eq!(stage.sent(), chosen("Birch"));

    // The keys go on from where it stands now.
    let mut stage = marked_at_the_end(&["Ash", "Birch", "Cedar"]);
    stage.screen(|screen, cx| screen.show(next, cx));
    stage.press("down");
    stage.press("enter");
    assert_eq!(stage.sent(), chosen("Ash"));
}

#[test]
fn the_mark_of_an_app_that_went_goes_to_the_nearest() {
    let all = ["Ash", "Birch", "Cedar", "Dogwood"];
    // From the middle to the one that took its place, and not back with it.
    let mut stage = marked_at_the_end(&all);
    stage.press("up");
    stage.press("up");
    stage.screen(|screen, cx| screen.show(with_apps(&["Ash", "Cedar", "Dogwood"]), cx));
    stage.screen(|screen, cx| screen.show(with_apps(&all), cx));
    stage.press("enter");
    assert_eq!(stage.sent(), chosen("Cedar"));

    // From the end to the last one left.
    let mut stage = marked_at_the_end(&all);
    stage.screen(|screen, cx| screen.show(with_apps(&["Ash", "Birch"]), cx));
    stage.press("enter");
    assert_eq!(stage.sent(), chosen("Birch"));
}

#[test]
fn the_choice_in_flight_is_the_one_shown_and_everything_else_waits() {
    let mut stage = open(scene("ready", Tab::Settings).hold());
    stage.click("language");
    stage.click("language-en");
    let language = stage.find("language").unwrap();
    assert_eq!(language.value(), Some("영어"));
    assert_eq!(language.disabled(), Some(true));
    for other in [
        "skin",
        "record",
        "asio-enabled",
        "routing-enabled",
        "asio-attenuation",
    ] {
        assert_eq!(stage.find(other).unwrap().disabled(), Some(true), "{other}");
    }
    stage.click("skin");
    assert!(!stage.shows("skin-pedal"));
    assert_eq!(stage.sent(), [Intent::SetLanguage(Some(Language::En))]);
}

#[test]
fn a_switch_stands_where_it_goes_while_its_change_is_in_flight() {
    let mut stage = open(scene("ready", Tab::Settings).hold());
    assert_eq!(stage.find("asio-enabled").unwrap().checked(), Some(true));
    stage.focus("asio-enabled");
    stage.press("space");
    assert_eq!(stage.sent(), [Intent::SetAsioEnabled(false)]);
    let toggle = stage.find("asio-enabled").unwrap();
    assert_eq!(toggle.checked(), Some(false));
    assert_eq!(toggle.disabled(), Some(true));
    // The rest of the group is locked with it.
    assert_eq!(stage.find("asio-layout").unwrap().disabled(), Some(true));
}

#[test]
fn autostart_waits_for_what_the_system_holds() {
    let mut unknown = scene("ready", Tab::Settings);
    unknown.autostart = None;
    let mut stage = open(unknown);
    assert_eq!(stage.find("autostart").unwrap().disabled(), Some(true));

    let mut on = scene("ready", Tab::Settings);
    on.autostart = Some(true);
    let mut stage = open(on);
    assert_eq!(stage.find("autostart").unwrap().checked(), Some(true));
    stage.click("autostart");
    assert_eq!(stage.find("autostart").unwrap().checked(), Some(false));
}

#[test]
fn a_refused_change_of_the_login_start_says_why_and_shows_what_the_system_holds() {
    for held in [true, false] {
        let mut scene = scene("ready", Tab::Settings);
        scene.autostart = Some(held);
        let mut stage = open(scene);
        stage.refuse(refusal());
        stage.click("autostart");
        assert_eq!(stage.asked(), [Asked::Autostart(!held)]);
        let band = stage.find("error-band").expect("the refusal is shown");
        assert!(band.visible());
        assert_eq!(band.label(), Some("거절했습니다."));
        let toggle = stage.find("autostart").unwrap();
        assert_eq!(toggle.checked(), Some(held));
        assert_ne!(toggle.disabled(), Some(true));

        // It closes, and the next try goes through.
        stage.click("banner-0");
        assert!(!stage.shows("error-band"));
        stage.click("autostart");
        assert!(!stage.shows("error-band"));
        let toggle = stage.find("autostart").unwrap();
        assert_eq!(toggle.checked(), Some(!held));
    }
}

#[test]
fn a_dragged_slider_sends_once_it_is_let_go() {
    let mut stage = page("ready", Tab::Profile);
    let gain = stage.find("gain").unwrap().bounds();
    let step = f32::from(gain.size.width) / 30.;
    // From the middle of the scale, -5 dB, by about four.
    stage.drag("gain", step * 4., 0.);
    let sent = stage.sent();
    let [Intent::SetGain(value)] = sent[..] else {
        panic!("sent {sent:?}");
    };
    assert!((value + 1.).abs() <= 0.5, "{value}");
    assert_eq!(value * 2., (value * 2.).round(), "on a half");
}

#[test]
fn a_slider_moves_by_key_and_keeps_the_steps_made_while_one_is_in_flight() {
    let mut stage = page("ready", Tab::Profile);
    stage.focus("gain");
    stage.press("left");
    assert_eq!(stage.sent(), [Intent::SetGain(-0.5)]);
    assert!(stage.says("-0.5\u{a0}dB"));
    // The first is still waiting for its snapshot.
    stage.press("left");
    stage.press("left");
    assert_eq!(stage.sent(), []);
    assert!(stage.says("-1.5\u{a0}dB"));
    stage.wait(Duration::from_secs(1));
    assert_eq!(stage.sent(), [Intent::SetGain(-1.5)]);
    assert_eq!(stage.find("gain").unwrap().focused(), Some(true));

    stage.wait(Duration::from_secs(1));
    let mut stage = page("ready", Tab::Settings);
    stage.focus("asio-attenuation");
    stage.press("end");
    assert_eq!(stage.sent(), [Intent::SetAsioSystemAttenuation(60.)]);
    stage.listen_again();
    assert!(stage.says("음소거"));
}

#[test]
fn a_slider_follows_the_snapshot_and_a_refusal_takes_it_back() {
    let mut stage = page("ready", Tab::Profile);
    stage.refuse(refusal());
    stage.focus("gain");
    stage.press("home");
    assert_eq!(stage.sent(), [Intent::SetGain(-20.)]);
    stage.wait(Duration::from_secs(1));
    stage.listen_again();
    assert!(stage.says("거절했습니다."));
    assert!(stage.says("0.0\u{a0}dB"));

    let mut snapshot = screen_fixtures::snapshot("ready", Language::Ko).unwrap();
    snapshot.profile.gain_db = 4.5;
    stage.screen(|screen, cx| screen.show(snapshot, cx));
    stage.listen_again();
    assert!(stage.says("4.5\u{a0}dB"));
}

#[test]
fn a_refusal_stays_until_it_is_closed_or_the_state_moves_on() {
    let mut stage = page("ready", Tab::Settings);
    stage.refuse(refusal());
    stage.click("record");
    assert!(stage.shows("error-band"));
    stage.click("banner-0");
    assert!(!stage.shows("error-band"));

    stage.wait(Duration::from_secs(1));
    stage.refuse(refusal());
    stage.click("record");
    assert!(stage.shows("error-band"));
    let running = Scene::fixture("running", Language::Ko, Skin::Standard).snapshot;
    stage.screen(|screen, cx| screen.show(running, cx));
    assert!(!stage.shows("error-band"));
}

#[test]
fn a_refusal_at_the_foot_of_a_page_is_told_there() {
    let small = Scene::fixture("ready", Language::Ko, Skin::Standard)
        .tab(Tab::Settings)
        .size(1280., 700.);
    let mut stage = open(small);
    stage.focus("record");
    let place = stage.find("record").unwrap().bounds();
    stage.refuse(refusal());
    stage.press("enter");
    // And the button does not move for it.
    assert_eq!(stage.find("record").unwrap().bounds(), place);
    let band = stage.find("error-band").unwrap();
    assert!(band.visible());
    assert!(f32::from(band.bounds().top()) < 100., "{:?}", band.bounds());
    stage.click("banner-0");
    assert!(!stage.shows("error-band"));
    // Nor when the error goes.
    assert_eq!(stage.find("record").unwrap().bounds(), place);
}

#[test]
fn a_press_on_a_band_reaches_nothing_scrolled_under_it() {
    let small = Scene::fixture("faulted", Language::En, Skin::Standard)
        .tab(Tab::Settings)
        .size(720., 480.);
    let mut stage = open(small);
    // Scrolls until a control that opens a list is under the band.
    stage.focus("record");
    let mut under = None;
    for _ in 0..40 {
        stage.press("shift-tab");
        let band = stage.find("error-band").unwrap().bounds();
        under = ["asio-layout", "output-path", "entrance", "skin", "language"]
            .into_iter()
            .find_map(|handle| {
                let at = stage.find(handle)?.bounds().intersect(&band);
                (at.size.height > gpui_kit::px(4.)).then(|| (handle, at.center()))
            });
        if under.is_some() {
            break;
        }
    }
    let (handle, at) = under.expect("no list went under the band");
    stage.click_at(f32::from(at.x), f32::from(at.y));
    let button = stage.find(handle).unwrap();
    assert_eq!(button.focused(), Some(false), "{handle} took the press");
    assert_eq!(stage.sent(), []);
}

#[test]
fn what_the_keyboard_reaches_is_not_behind_a_band() {
    // The English sentence takes two lines here.
    let small = Scene::fixture("faulted", Language::En, Skin::Standard)
        .tab(Tab::Settings)
        .size(720., 480.);
    let mut stage = open(small);
    stage.focus("record");
    let mut met = 0;
    for _ in 0..40 {
        stage.press("shift-tab");
        let band = stage.find("error-band").unwrap().bounds();
        for handle in [
            "asio-layout",
            "asio-enabled",
            "output-path",
            "entrance",
            "skin",
        ] {
            let Some(control) = stage.find(handle) else {
                continue;
            };
            if control.focused() == Some(true) {
                met += 1;
                let top = control.bounds().top();
                assert!(top >= band.bottom(), "{handle} at {top}, {band:?}");
            }
        }
    }
    assert!(met >= 4, "only {met} of them were reached");
}

#[test]
fn the_map_stands_level_beside_a_band_and_stays_in_sight() {
    let scene = Scene::fixture("ready-layout-unsupported", Language::Ko, Skin::Standard)
        .tab(Tab::Profile)
        .size(1280., 700.);
    let mut stage = open(scene);
    let mut top = |handle| {
        stage.settle();
        stage.find(handle).unwrap().bounds().top()
    };
    let apart = top("map") - top("profile-tab-speakers");
    stage.focus("gain");
    stage.settle();
    let map = stage.find("map").unwrap();
    assert!(map.visible());
    let band = stage.find("error-band").unwrap().bounds();
    assert!(map.bounds().top() > band.bottom());

    stage.click("nav-status");
    stage.click("nav-profile");
    stage.click("banner-0");
    stage.settle();
    let alone = stage.find("map").unwrap().bounds().top()
        - stage.find("profile-tab-speakers").unwrap().bounds().top();
    assert_eq!(apart, alone);
}

#[test]
fn the_playground_asks_before_anything_is_sent() {
    let mut stage = page("running", Tab::Settings);
    stage.click("skin");
    stage.click("skin-playground");
    assert_eq!(stage.sent(), []);
    let asked = stage.screen(|screen, _| screen.controller().view().skin_question);
    assert_eq!(asked, Some(SkinQuestion::Enter));
}

#[test]
fn two_bands_at_once_are_told_apart() {
    let mut stage = page("ready-layout-unsupported", Tab::Profile);
    assert!(stage.shows("error-band"));
    stage.refuse(refusal());
    stage.click("speaker-layout");
    stage.click("speaker-layout-5.1");
    stage.click("banner-1");
    assert!(stage.shows("error-band"));
}

#[test]
fn a_band_leaves_out_what_the_page_offers() {
    // The power switch is the retry.
    let mut stage = page("ready-start-failed", Tab::Status);
    assert!(stage.shows("error-band"));
    assert!(stage.find("banner-0").is_none());
    // Away from it the band has the button.
    stage.click("nav-settings");
    stage.click("banner-0");
    assert_eq!(stage.sent(), [Intent::Enable]);
}

#[test]
fn the_power_switch_turns_while_the_intent_is_in_flight() {
    let mut stage = open(scene("ready", Tab::Status).hold());
    stage.focus("power");
    stage.press("enter");
    let power = stage.find("power").unwrap();
    assert_eq!(power.disabled(), Some(true));
    assert_eq!(power.label(), Some("켜는 중"));
    assert_eq!(power.focused(), Some(true));
    // The bar says so on another page.
    stage.click("nav-profile");
    stage.listen_again();
    assert!(stage.says("켜는 중"));
}

#[test]
fn a_page_opens_by_key_and_starts_at_its_top() {
    let small = Scene::fixture("ready", Language::Ko, Skin::Standard)
        .tab(Tab::Settings)
        .size(720., 480.);
    let mut stage = open(small);
    // Below the fold: the focus brings it into view.
    stage.focus("record");
    assert!(stage.shows("record"));
    let bottom = stage.find("record").unwrap().bounds().bottom();
    assert!(
        f32::from(bottom) <= 480. - 8.,
        "room for the ring: {bottom:?}"
    );

    stage.focus("nav-upmix");
    assert_eq!(stage.find("nav-upmix").unwrap().selected(), Some(false));
    stage.press("enter");
    assert_eq!(stage.find("nav-upmix").unwrap().selected(), Some(true));
    assert!(stage.shows("upmix-info"));
}

#[test]
fn the_kinds_of_output_are_tabs_that_send_nothing() {
    let mut stage = page("ready", Tab::Profile);
    assert!(stage.shows("profile-speakers"));
    stage.focus("profile-tab-speakers");
    stage.press("left");
    stage.press("enter");
    assert!(stage.shows("profile-headphones"));
    assert!(stage.find("profile-speakers").is_none());
    assert_eq!(stage.sent(), []);
    // It stays open across a snapshot.
    let next = Scene::fixture("ready", Language::Ko, Skin::Standard).snapshot;
    stage.screen(|screen, cx| screen.show(next, cx));
    assert!(stage.shows("profile-headphones"));
}

#[test]
fn a_profile_file_locks_all_it_decides_but_not_the_upmix_switch() {
    let mut stage = page("ready-profile-file", Tab::Profile);
    for handle in ["brir-folder", "brir-file"] {
        assert_eq!(
            stage.find(handle).unwrap().disabled(),
            Some(true),
            "{handle}"
        );
    }
    stage.click("profile-tab-speakers");
    for handle in ["use-speakers", "speaker-layout", "correction-import"] {
        assert_eq!(
            stage.find(handle).unwrap().disabled(),
            Some(true),
            "{handle}"
        );
    }

    let mut snapshot = screen_fixtures::snapshot("ready-upmix", Language::Ko).unwrap();
    snapshot.profile.from_file = true;
    snapshot.profile.kind = ProfileKind::Speakers;
    stage.screen(|screen, cx| screen.show(snapshot, cx));
    assert_ne!(
        stage.find("upmix-apply-speakers").unwrap().disabled(),
        Some(true)
    );
}

#[test]
fn a_correction_locks_the_layout_and_clearing_it_is_offered() {
    let mut stage = page("ready-speakers", Tab::Profile);
    assert_eq!(stage.find("speaker-layout").unwrap().disabled(), Some(true));
    assert!(stage.shows("correction-clear"));
}

#[test]
fn the_tones_wait_for_the_engine_and_tell_their_angles() {
    let mut stage = page("ready-headphones", Tab::Profile);
    assert_eq!(stage.find("direction-0").unwrap().disabled(), Some(true));

    let mut stage = page("running", Tab::Profile);
    stage.hover("direction-0");
    stage.wait(Duration::from_secs(1));
    let angles = stage
        .find("direction-0")
        .unwrap()
        .description()
        .unwrap()
        .to_owned();
    assert!(stage.says(&angles));
}

#[test]
fn the_line_of_help_opens_by_key_and_by_pointer_and_escape_closes_it() {
    let mut stage = page("ready", Tab::Upmix);
    assert!(stage.find("upmix-info-tip").is_none());
    stage.focus("upmix-info");
    assert!(stage.shows("upmix-info-tip"));
    stage.press("escape");
    assert!(!stage.shows("upmix-info-tip"));

    let mut stage = page("ready", Tab::Upmix);
    stage.hover("upmix-info");
    assert!(stage.shows("upmix-info-tip"));
    // The pointer may move onto the line.
    stage.hover("upmix-info-tip");
    stage.wait(Duration::from_secs(1));
    assert!(stage.shows("upmix-info-tip"));
    stage.hover("nav-status");
    stage.wait(Duration::from_secs(1));
    assert!(!stage.shows("upmix-info-tip"));
}

#[test]
fn an_upmixer_that_is_not_built_is_shown_and_not_chosen() {
    let mut stage = page("ready", Tab::Upmix);
    let unbuilt = stage.find("upmixer-0-first_party").unwrap();
    assert_eq!(unbuilt.disabled(), Some(true));
    assert_eq!(stage.find("upmixer-0-off").unwrap().checked(), Some(true));
    // The arrow keys go past it.
    stage.focus("upmixer-0-off");
    stage.press("right");
    assert_eq!(stage.sent().len(), 1);
}

#[test]
fn the_editor_waits_for_the_plugin_to_run() {
    let mut stage = page("ready-upmix", Tab::Upmix);
    assert_eq!(
        stage.find("plugin-editor-1").unwrap().disabled(),
        Some(true)
    );
    let mut stage = page("running-upmix-fallback", Tab::Upmix);
    assert_ne!(
        stage.find("plugin-editor-1").unwrap().disabled(),
        Some(true)
    );
}

#[test]
fn the_errors_and_the_counters_open_and_close() {
    let mut stage = page("running", Tab::Status);
    // An input without errors has nothing to open.
    assert!(stage.find("errors-0").is_none());
    for handle in ["errors-1", "meter-details"] {
        assert_eq!(stage.find(handle).unwrap().expanded(), Some(false));
        stage.click(handle);
        assert_eq!(stage.find(handle).unwrap().expanded(), Some(true));
        stage.click(handle);
        assert_eq!(stage.find(handle).unwrap().expanded(), Some(false));
    }
}

#[test]
fn the_meters_move_the_page_without_a_snapshot() {
    let mut stage = page("running", Tab::Status);
    let mut engine =
        stage.screen(|screen, _| screen.controller().snapshot().engine.clone().unwrap());
    engine.underruns = 1204;
    engine.latency.p50_ms = 31.25;
    stage.screen(|screen, cx| screen.meter(engine.clone(), cx));
    assert!(stage.says("끊김 1,204회"));
    assert!(stage.says("31.3"));

    stage.click("nav-profile");
    engine.scene.truncate(1);
    stage.screen(|screen, cx| screen.meter(engine, cx));
    assert!(stage.says("소리 위치 1곳"));
}

/// Most intents are answered within a frame or two; the page says it is
/// working only when one is not.
#[test]
fn what_takes_long_says_so() {
    let mut stage = open(scene("ready", Tab::Profile).hold());
    stage.click("speaker-layout");
    stage.click("speaker-layout-5.1");
    assert!(!stage.says("적용 중"));
    stage.wait(Duration::from_secs(1));
    assert!(stage.says("적용 중"));
}

#[test]
fn an_update_that_arrives_offers_the_restart() {
    let mut stage = page("ready", Tab::Settings);
    assert!(stage.find("update-apply").is_none());
    let update = UpdateState {
        current: "0.15.0".to_owned(),
        ready: Some("0.16.0".to_owned()),
    };
    stage.screen(|screen, cx| screen.updated(update, cx));
    assert!(stage.shows("update-apply"));
}

#[test]
fn running_locks_what_only_changes_while_off() {
    let mut stage = page("running", Tab::Settings);
    for handle in ["entrance", "output-path"] {
        assert_eq!(
            stage.find(handle).unwrap().disabled(),
            Some(true),
            "{handle}"
        );
    }
    let mut stage = page("running-apps", Tab::Status);
    assert_eq!(stage.find("capture-app-0").unwrap().disabled(), Some(true));
    assert!(stage.find("outputs-toggle").is_none());
}

/// Every control of a page takes the keyboard's focus in turn.
#[test]
fn the_keyboard_reaches_every_control() {
    let pages: [(&str, Tab, &[&str]); 7] = [
        (
            "setup-welcome",
            Tab::Status,
            &["entrance-driver", "entrance-app-sound"],
        ),
        (
            "setup-choose-output",
            Tab::Status,
            &["output-0", "output-2"],
        ),
        (
            "ready",
            Tab::Status,
            &["nav-status", "nav-settings", "power", "outputs-toggle"],
        ),
        (
            "running",
            Tab::Status,
            &["power", "errors-1", "errors-2", "meter-details"],
        ),
        (
            "running",
            Tab::Profile,
            &[
                "profile-tab-headphones",
                "brir-folder",
                "brir-file",
                "gain",
                "direction-0",
                "direction-10",
            ],
        ),
        (
            "running-upmix",
            Tab::Upmix,
            &[
                "upmix-info",
                "upmixer-0-off",
                "upmixer-1-plugin",
                "plugin-editor-1",
                "plugin-folder-1",
                "plugin-file-1",
            ],
        ),
        (
            "ready",
            Tab::Settings,
            &[
                "autostart",
                "language",
                "skin",
                "entrance",
                "output-path",
                "routing-enabled",
                "routing-rule-browser.exe",
                "routing-remove-kodi.exe",
                "asio-enabled",
                "asio-layout",
                "asio-attenuation",
                "record",
            ],
        ),
    ];
    for (fixture, tab, handles) in pages {
        let mut stage = page(fixture, tab);
        for handle in handles {
            stage.focus(handle);
        }
    }
}

/// Heard without the row they stand in, "Use" and "3" are nobody's.
#[test]
fn a_button_in_a_row_says_whose_row_it_is() {
    let mut stage = page("running", Tab::Status);
    let t = &ssr_i18n::screen::KO;
    let errors = stage.find("errors-1").unwrap();
    let label = errors.label().unwrap();
    let name = screen_model::status::endpoint_name(t, 1);
    assert!(label.starts_with(&format!("{name}: ")), "{label}");
    assert_eq!(errors.description(), Some(t.status.chain_errors));

    let snapshot = screen_fixtures::snapshot("ready", Language::Ko).unwrap();
    let mut stage = page("ready", Tab::Status);
    stage.click("outputs-toggle");
    let current = snapshot.chosen_output.as_ref().map(|it| &it.id);
    let mut others = 0;
    for (at, output) in snapshot.outputs.iter().enumerate() {
        if Some(&output.id) != current {
            let button = stage.find(&format!("status-output-{at}")).unwrap();
            let called = format!("{}: {}", output.name, t.wizard.use_output);
            assert_eq!(button.label(), Some(&*called));
            others += 1;
        }
    }
    assert!(others > 0);
}
