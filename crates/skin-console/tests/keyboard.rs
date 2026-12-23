#![forbid(unsafe_code)]

//! The console from the keyboard: the command palette (law 5), the status
//! history (law 8), the sidebar's sections and a narrow window's menu.

use std::time::Duration;

use screen_kit::stage::{Scene, Stage};
use screen_model::Tab;
use ssr_types::app::{Intent, Language, Skin};

fn open(scene: Scene) -> Stage {
    Stage::open(scene, |screen, window, cx| {
        skin_console::hold_clock(cx, 12, 3);
        skin_console::view(screen, window, cx)
    })
}

fn stage(fixture: &str, tab: Tab) -> Stage {
    open(Scene::fixture(fixture, Language::Ko, Skin::Console).tab(tab))
}

fn has_focus(stage: &mut Stage, handle: &str) -> bool {
    stage
        .find(handle)
        .is_some_and(|it| it.try_focused() == Ok(Some(true)))
}

#[test]
fn the_palette_opens_with_nothing_focused_and_runs_what_is_typed() {
    let mut stage = stage("ready", Tab::Status);
    stage.press("ctrl-k");
    assert!(stage.shows("cn-finder"));
    assert_eq!(
        stage.find("cmd-power").unwrap().selected(),
        Some(true),
        "the power comes first"
    );
    // Spaces do not matter: 출력장치 finds 출력 장치.
    stage.input("출력장치");
    assert!(stage.find("cmd-power").is_none());
    assert!(stage.shows("cmd-outputs-toggle"));
    stage.press("escape");
    assert!(stage.find("cn-finder").is_none());

    stage.press("ctrl-k");
    stage.input("켜기");
    stage.press("enter");
    assert_eq!(stage.sent(), [Intent::Enable]);
    assert!(stage.find("cn-finder").is_none());
}

#[test]
fn the_arrows_move_the_mark_and_the_focus_goes_back_where_it_was() {
    let mut stage = stage("ready", Tab::Status);
    stage.focus("nav-profile");
    stage.press("ctrl-k");
    let marked = |stage: &mut Stage, handle: &str| {
        stage.find(handle).and_then(|it| it.selected()) == Some(true)
    };
    assert!(marked(&mut stage, "cmd-power"));
    let top = |stage: &mut Stage, handle: &str| stage.find(handle).unwrap().bounds().top();
    assert!(
        top(&mut stage, "cmd-output-profile") < top(&mut stage, "cmd-go-settings")
            && top(&mut stage, "cmd-go-settings") < top(&mut stage, "cmd-go-cn-sec-kpi"),
        "what it does, then the pages, then the sections of this one"
    );
    stage.press("down");
    assert!(!marked(&mut stage, "cmd-power"));
    stage.press("up");
    assert!(marked(&mut stage, "cmd-power"));
    // Round the end to the last, which is a place to go to.
    stage.press("up");
    assert!(!marked(&mut stage, "cmd-power"));
    stage.press("escape");
    assert!(has_focus(&mut stage, "nav-profile"));

    stage.click("cn-palette");
    assert!(stage.shows("cn-finder"));
    stage.press("ctrl-k");
    assert!(stage.find("cn-finder").is_none());
}

#[test]
fn a_command_that_cannot_run_says_why_and_does_not() {
    let mut stage = stage("ready", Tab::Profile);
    stage.click("profile-tab-headphones");
    stage.press("ctrl-k");
    stage.input("헤드폰 사용");
    let label = stage
        .find("cmd-use-headphones")
        .unwrap()
        .label()
        .unwrap()
        .to_owned();
    let reason = ssr_i18n::supervisor::import_brir_first(Language::Ko);
    assert!(label.contains(reason), "{label}");
    stage.press("enter");
    assert_eq!(stage.sent(), []);
    assert!(stage.shows("cn-finder"), "it stays open to say so");
}

#[test]
fn a_command_goes_to_a_page_and_to_a_section() {
    let mut stage = stage("ready", Tab::Status);
    stage.press("ctrl-k");
    stage.input("이동: 설정");
    stage.press("enter");
    assert!(stage.shows("autostart"));

    assert!(!stage.shows("asio-enabled"));
    stage.press("ctrl-k");
    stage.input("이동 ASIO");
    stage.press("enter");
    stage.settle();
    assert!(stage.shows("asio-enabled"));
    assert_eq!(
        stage.find("nav-cn-sec-asio").unwrap().selected(),
        Some(true),
        "the sidebar marks where the reader is"
    );
}

#[test]
fn the_health_line_goes_to_the_section_that_mends_it() {
    let mut stage = stage("running-asio-fault", Tab::Status);
    stage.click("health-action");
    stage.settle();
    assert!(stage.shows("asio-enabled"));
}

#[test]
fn every_control_is_reached_with_tab() {
    for (fixture, tab, handles) in [
        (
            "ready",
            Tab::Status,
            &[
                "cn-skip",
                "nav-status",
                "nav-cn-sec-history",
                "nav-settings",
                "cn-palette",
                "power",
                "history-driver",
                "history-plugins",
                "outputs-toggle",
                "output-profile",
            ][..],
        ),
        ("running", Tab::Status, &["errors-1", "errors-2"][..]),
        (
            "ready-apps",
            Tab::Status,
            &["capture-app-0", "capture-app-1"][..],
        ),
        (
            "ready-headphones",
            Tab::Profile,
            &[
                "profile-tab-headphones",
                "copy-brir",
                "brir-folder",
                "brir-file",
                "gain",
            ][..],
        ),
        (
            "ready",
            Tab::Profile,
            &[
                "profile-tab-speakers",
                "speaker-layout",
                "correction-import",
            ][..],
        ),
        (
            "ready-speakers",
            Tab::Profile,
            &["copy-correction", "correction-clear"][..],
        ),
        (
            "running",
            Tab::Profile,
            &["direction-0", "direction-10"][..],
        ),
        (
            "running-upmix",
            Tab::Upmix,
            &[
                "upmix-info",
                "upmix-apply-headphones",
                "upmix-apply-speakers",
                "upmixer-1-plugin",
                "plugin-folder-1",
                "plugin-file-1",
                "plugin-editor-1",
            ][..],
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
                "routing-remove-player.exe",
                "asio-enabled",
                "asio-layout",
                "asio-attenuation",
                "record",
                "copy-report",
            ][..],
        ),
        (
            "ready-apps",
            Tab::Settings,
            &["settings-discard-1", "app-capture-exclusive"][..],
        ),
        (
            "setup-welcome",
            Tab::Status,
            &["entrance-driver", "entrance-app-sound"][..],
        ),
        ("setup-driver-not-installed", Tab::Status, &["install"][..]),
        (
            "setup-not-test-signing",
            Tab::Status,
            &["recheck", "entrance-app-sound"][..],
        ),
        ("setup-choose-output", Tab::Status, &["output-0"][..]),
        ("setup-choose-discard", Tab::Status, &["discard-0"][..]),
        ("faulted", Tab::Status, &["health-action"][..]),
    ] {
        let mut stage = stage(fixture, tab);
        for handle in handles {
            stage.focus(handle);
            assert!(stage.shows(handle), "{handle} is scrolled into sight");
        }
    }
}

#[test]
fn the_keyboard_is_somewhere_after_its_control_is_gone() {
    let mut stage = stage("ready", Tab::Settings);
    stage.refuse(ssr_types::app::UserError {
        message: "거절했습니다.".to_owned(),
        next: ssr_types::app::NextAction::None,
    });
    stage.focus("record");
    stage.press("enter");
    stage.wait(Duration::from_secs(1));
    stage.focus("banner-0");
    stage.press("enter");
    assert!(stage.find("banner-0").is_none());
    stage.focus("autostart");
}

/// A refusal comes over the supervisor's error, which keeps its button.
#[test]
fn an_error_keeps_the_keyboard_when_another_comes_before_it() {
    let refusal = |message: &str| ssr_types::app::UserError {
        message: message.to_owned(),
        next: ssr_types::app::NextAction::None,
    };
    let mut scene = Scene::fixture("ready", Language::Ko, Skin::Console).tab(Tab::Settings);
    scene.snapshot.error = Some(refusal("기록하지 못했습니다."));
    let mut stage = open(scene);
    stage.focus("banner-0");
    stage.screen(|screen, cx| screen.report(refusal("거절했습니다."), cx));
    assert!(stage.shows("banner-1"));
    assert!(has_focus(&mut stage, "banner-0"));
    let (over, under) = (stage.find("error-band-1"), stage.find("error-band"));
    assert!(over.unwrap().bounds().bottom() <= under.unwrap().bounds().top());
}

#[test]
fn a_select_is_worked_with_the_arrows() {
    let mut stage = stage("ready", Tab::Settings);
    stage.focus("language");
    stage.press("enter");
    assert!(stage.shows("language-ko"));
    stage.press("down");
    stage.press("down");
    stage.press("enter");
    assert_eq!(
        stage.sent(),
        [Intent::SetLanguage(Some(Language::En))],
        "two under the first"
    );
    assert!(stage.find("language-ko").is_none());
    stage.wait(Duration::from_secs(1));
    assert!(has_focus(&mut stage, "language"), "it kept the keyboard");
    stage.press("down");
    assert!(stage.shows("language-ko"));
    stage.press("escape");
    assert!(stage.find("language-ko").is_none());
    assert_eq!(stage.sent(), []);
    assert!(has_focus(&mut stage, "language"));
}

#[test]
fn the_arrows_read_the_minutes_of_the_history() {
    let snapshot = screen_fixtures::snapshot("running-reconnecting", Language::Ko).unwrap();
    let mut stage = stage("running-reconnecting", Tab::Status);
    stage.focus("history-output");
    let read = |stage: &mut Stage| {
        stage
            .find("history-readout")
            .unwrap()
            .label()
            .unwrap()
            .to_owned()
    };
    let now = read(&mut stage);
    assert!(now.contains("12:03") && now.contains("중단"), "{now}");
    stage.press("left");
    assert!(read(&mut stage).contains("12:02 (1분 전)"));
    stage.press("home");
    let first = read(&mut stage);
    assert!(
        first.contains("89분 전") && first.contains("기록 없음"),
        "{first}"
    );
    stage.press("end");
    for _ in 0..3 {
        stage.press("left");
    }
    let minute = snapshot.health.minutes.iter().rev().nth(3).unwrap();
    let counts = format!(
        "끊김 {}회, 출력 복구 {}회",
        minute.underruns, minute.output_recoveries
    );
    let third = read(&mut stage);
    assert!(
        third.contains("3분 전") && third.contains(&counts),
        "{third}"
    );
}

#[test]
fn the_pointer_reads_a_minute_too() {
    let mut stage = stage("running", Tab::Status);
    let before = stage
        .find("history-readout")
        .unwrap()
        .label()
        .unwrap()
        .to_owned();
    stage.hover("history-driver");
    let after = stage.find("history-readout").unwrap();
    assert_ne!(after.label(), Some(before.as_str()));
    assert!(after.label().unwrap().contains("가상 장치 드라이버"));
}

#[test]
fn a_narrow_window_has_its_sidebar_behind_a_button() {
    let mut stage = open(
        Scene::fixture("ready", Language::Ko, Skin::Console)
            .tab(Tab::Settings)
            .size(720., 480.),
    );
    assert!(stage.find("nav-status").is_none());
    stage.click("cn-menu");
    assert!(stage.shows("nav-status"));
    stage.press("escape");
    assert!(stage.find("nav-status").is_none());
    stage.click("cn-menu");
    stage.click("nav-profile");
    assert!(stage.find("nav-profile").is_none(), "it closes behind you");
    assert!(stage.shows("profile-tab-speakers"));
}

#[test]
fn what_people_paste_elsewhere_is_copied() {
    let mut stage = open(
        Scene::fixture("running", Language::Ko, Skin::Console)
            .tab(Tab::Settings)
            .size(1280., 3600.),
    );
    stage.click("copy-report");
    assert_eq!(
        stage.find("copy-report").unwrap().label(),
        Some("복사했습니다")
    );
    stage.wait(Duration::from_secs(2));
    assert_eq!(
        stage.find("copy-report").unwrap().label(),
        Some("진단 정보 복사")
    );
}

#[test]
fn a_reading_leaves_a_trace_and_a_stop_clears_it() {
    // The trace is a drawing; that it is there shows in the picture alone.
    let mut stage = stage("running", Tab::Status);
    let engine = screen_fixtures::snapshot("running", Language::Ko)
        .unwrap()
        .engine
        .unwrap();
    let Ok(before) = stage.picture() else { return };
    for tick in 0..40_u8 {
        let mut engine = engine.clone();
        engine.latency.p50_ms += f32::from(tick % 7) * 0.4;
        stage.wait(Duration::from_millis(500));
        stage.screen(|screen, cx| screen.meter(engine, cx));
    }
    let traced = stage.picture().unwrap();
    if let Some(dir) = std::env::var_os("SSR_LOOK") {
        traced
            .save(std::path::Path::new(&dir).join("traced.png"))
            .unwrap();
    }
    let differs = |other: &image::RgbaImage| {
        before
            .pixels()
            .zip(other.pixels())
            .filter(|(one, two)| one != two)
            .count()
    };
    assert!(differs(&traced) > 400);
    let ready = screen_fixtures::snapshot("running", Language::Ko).unwrap();
    stage.screen(|screen, cx| {
        screen.show(
            screen_fixtures::snapshot("ready", Language::Ko).unwrap(),
            cx,
        );
    });
    let mut again = ready;
    again.skin = Skin::Console;
    stage.screen(|screen, cx| screen.show(again, cx));
    assert!(differs(&stage.picture().unwrap()) < 400);
}

/// How far the page is scrolled down.
fn scrolled(stage: &mut Stage) -> f32 {
    -stage.screen(|screen, _| f32::from(screen.page().offset().y))
}

fn low(fixture: &str, tab: Tab) -> Stage {
    open(
        Scene::fixture(fixture, Language::Ko, Skin::Console)
            .tab(tab)
            .size(1000., 480.),
    )
}

/// The keyboard is on the control, which is in sight, and the page can go
/// either way.
fn focus_away_from_the_ends(stage: &mut Stage, control: &str) {
    stage.focus(control);
    let most = stage.overflow().1;
    let middle = f32::from(stage.find(control).unwrap().bounds().center().y);
    stage.screen(|screen, cx| {
        let at = f32::from(screen.page().offset().y) + 260. - middle;
        let at = gpui_kit::px(at.clamp(24. - most, -24.));
        let to = gpui_kit::point(gpui_kit::px(0.), at);
        screen.page().set_offset(to);
        cx.notify();
    });
    assert!(stage.shows(control), "{control}");
}

#[test]
fn the_keys_scroll_the_page() {
    let mut stage = low("ready", Tab::Settings);
    let below = stage.overflow().1;
    let mut last = 0.;
    for key in ["pagedown", "space", "down", "right"] {
        stage.press(key);
        let now = scrolled(&mut stage);
        let expected = match key {
            "pagedown" | "space" => 200_f32..480.,
            "down" => 1_f32..200.,
            // The page has nothing to the side.
            _ => 0_f32..0.5,
        };
        assert!(expected.contains(&(now - last)), "{key}: {last} to {now}");
        last = now;
    }
    for key in ["up", "shift-space", "pageup"] {
        stage.press(key);
        let now = scrolled(&mut stage);
        assert!(now < last, "{key}: {last} to {now}");
        last = now;
    }
    stage.press("end");
    assert!((scrolled(&mut stage) - below).abs() < 1.);
    stage.press("pagedown");
    assert!((scrolled(&mut stage) - below).abs() < 1., "and no further");
    stage.press("home");
    assert_eq!(scrolled(&mut stage), 0.);
    stage.press("up");
    assert_eq!(scrolled(&mut stage), 0.);
    // Another key with it is another command's.
    for key in ["ctrl-end", "alt-down", "shift-pagedown", "ctrl-space"] {
        stage.press(key);
        assert_eq!(scrolled(&mut stage), 0., "{key}");
    }
}

/// Where the keyboard is on something that has no use for a key, the page has.
#[test]
fn a_key_a_control_does_not_know_scrolls_the_page() {
    for (tab, control, keys) in [
        (
            Tab::Settings,
            "record",
            &["pagedown", "down", "end", "up", "home"][..],
        ),
        (Tab::Settings, "language", &["pageup", "pagedown"]),
        (Tab::Upmix, "upmixer-1-off", &["pagedown", "home"]),
        (Tab::Profile, "profile-tab-speakers", &["down", "up"]),
        // A part of the history is read, not pressed.
        (Tab::Status, "history-output", &["down", "up", "space"]),
    ] {
        let mut stage = low("ready", tab);
        for key in keys {
            focus_away_from_the_ends(&mut stage, control);
            let before = scrolled(&mut stage);
            stage.press(key);
            assert_ne!(scrolled(&mut stage), before, "{control}, {key}");
        }
    }
    // The way past the sidebar ends on the page, which Space scrolls.
    let mut stage = low("ready", Tab::Settings);
    stage.focus("cn-skip");
    stage.press("enter");
    stage.press("space");
    assert!(scrolled(&mut stage) > 0.);
}

/// What a control does with a key is all that happens.
#[test]
fn the_keys_of_a_control_do_not_scroll_the_page() {
    let all = [
        "up",
        "down",
        "pageup",
        "pagedown",
        "home",
        "end",
        "space",
        "shift-space",
    ];
    for (tab, control, keys) in [
        (Tab::Settings, "asio-attenuation", &all[..]),
        (Tab::Settings, "language", &["up", "down", "space"]),
        (Tab::Settings, "record", &["space", "shift-space"]),
        (Tab::Settings, "autostart", &["space", "shift-space"]),
        (Tab::Upmix, "upmixer-1-off", &["up", "down", "space"]),
        (
            Tab::Profile,
            "profile-tab-speakers",
            &["home", "end", "left", "right", "space"],
        ),
        (
            Tab::Status,
            "history-output",
            &["left", "right", "home", "end"],
        ),
    ] {
        let mut stage = low("ready", tab);
        for key in keys {
            focus_away_from_the_ends(&mut stage, control);
            let before = scrolled(&mut stage);
            // Held down, it comes again while the first is being answered and
            // the control is locked.
            for _ in 0..2 {
                stage.press(key);
                assert_eq!(scrolled(&mut stage), before, "{control}, {key}");
            }
            // The list closes and the answer lands.
            stage.press("escape");
            stage.wait(Duration::from_secs(1));
        }
    }
}

#[test]
fn an_open_list_the_palette_and_the_menu_hold_the_page_still() {
    let all = [
        "pagedown",
        "down",
        "end",
        "pageup",
        "up",
        "home",
        "shift-space",
    ];
    let holds = |stage: &mut Stage, what: &str| {
        for key in all {
            stage.press(key);
            assert_eq!(scrolled(stage), 0., "{what}, {key}");
        }
    };
    let mut list = open(
        Scene::fixture("ready", Language::Ko, Skin::Console)
            .tab(Tab::Settings)
            .size(1000., 640.),
    );
    list.click("language");
    assert!(list.shows("language-ko"));
    holds(&mut list, "a list");
    assert!(list.shows("language-ko"));

    let mut finder = low("ready", Tab::Settings);
    finder.press("ctrl-k");
    holds(&mut finder, "the palette");
    finder.press("space");
    assert_eq!(scrolled(&mut finder), 0.);
    finder.press("escape");
    finder.press("pagedown");
    assert!(scrolled(&mut finder) > 0., "it is let go again");

    let mut menu = open(
        Scene::fixture("ready", Language::Ko, Skin::Console)
            .tab(Tab::Settings)
            .size(720., 480.),
    );
    menu.click("cn-menu");
    holds(&mut menu, "the menu");
    menu.press("escape");
    menu.press("pagedown");
    assert!(scrolled(&mut menu) > 0.);
}

/// The kit brings its own controls into sight; a part of the history is none.
#[test]
fn the_keyboard_brings_a_part_of_the_history_into_sight() {
    let mut stage = low("running", Tab::Status);
    for part in ["history-output", "history-driver", "history-plugins"] {
        stage.focus(part);
        stage.settle();
        let row = stage.find(part).unwrap().bounds();
        let page = stage.screen(|screen, _| screen.page().bounds());
        assert!(
            row.top() >= page.top() && row.bottom() <= page.bottom(),
            "{part}: {row:?} in {page:?}"
        );
    }
    // Once: the page can be moved away from it again.
    for _ in 0..8 {
        stage.press("pageup");
    }
    assert_eq!(scrolled(&mut stage), 0.);
    assert!(!stage.shows("history-plugins"));
}
