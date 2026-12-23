#![forbid(unsafe_code)]

//! The playground's law (ADR 0047): the same handles send the same intents as
//! the console, a favour is asked for only after the supervisor has taken what
//! was sent and once a feature, the links are the two fixed ones, the tips are
//! fifty and come one at a time, leaving takes two presses and no more, and
//! the English page has no Hangul.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{AnyView, App, Entity, Window};
use screen_kit::stage::{Asked, Scene, Stage};
use screen_kit::{Link, Screen};
use screen_model::Tab;
use ssr_i18n::{playground_text, screen_text};
use ssr_types::app::{Intent, Language, NextAction, Phase, ProfileKind, Skin, UserError};

const FAVOURS: [&str; 3] = ["playground-beg", "playground-yesno", "playground-stars"];

fn show(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    skin_playground::hold_tips(cx, 7);
    skin_playground::view(screen, window, cx)
}

fn scene(fixture: &str, language: Language, tab: Tab) -> Scene {
    Scene::fixture(fixture, language, Skin::Playground).tab(tab)
}

/// Tall enough for a whole page, so a test can press what it names.
fn stage(fixture: &str, tab: Tab) -> Stage {
    Stage::open(scene(fixture, Language::Ko, tab).size(1280., 3600.), show)
}

fn is_hangul(char: char) -> bool {
    matches!(u32::from(char), 0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF)
}

/// The answer to an intent lands: no snapshot follows on the stage, so it
/// takes the controls' second.
fn land(stage: &mut Stage) {
    stage.wait(Duration::from_secs(1));
}

/// The favour being asked, if one is.
fn asking(stage: &mut Stage) -> Option<&'static str> {
    FAVOURS.into_iter().find(|id| stage.shows(id))
}

/// The words on the window now. The skin holds some of them together with a
/// space that does not break.
fn says(stage: &mut Stage, words: &str) -> bool {
    stage.listen_again();
    let mut heard = stage.heard().into_iter();
    heard.any(|line| line.replace('\u{a0}', " ").contains(words))
}

fn refusal(message: &str) -> UserError {
    UserError {
        message: message.to_owned(),
        next: NextAction::None,
    }
}

#[test]
fn every_state_is_drawn_on_every_page_in_both_languages() {
    for language in [Language::Ko, Language::En] {
        for (width, height) in [(1280., 800.), (720., 480.)] {
            let mut stage = Stage::open(
                scene("ready", language, Tab::Status).size(width, height),
                show,
            );
            for name in screen_fixtures::NAMES {
                let mut snapshot = screen_fixtures::snapshot(name, language).unwrap();
                snapshot.skin = Skin::Playground;
                let paged = !matches!(snapshot.phase, Phase::Setup(_) | Phase::Quit);
                let quit = snapshot.phase == Phase::Quit;
                stage.screen(|screen, cx| screen.show(snapshot, cx));
                for tab in Tab::ALL {
                    stage.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
                    if asking(&mut stage).is_some() {
                        stage.press("escape");
                    }
                    assert!(stage.shows("health"), "{name} {tab:?}");
                    // Nobody is left to sell to on the closing screen.
                    assert_eq!(stage.shows("tip"), !quit, "{name} {tab:?}");
                    let (right, _) = stage.overflow();
                    assert!(
                        right <= 0.,
                        "{name} {tab:?} runs {right} px over at {width}"
                    );
                    if language == Language::En {
                        stage.listen_again();
                        for line in stage.heard() {
                            assert!(!line.contains(is_hangul), "{name} {tab:?}: {line}");
                        }
                    }
                    if !paged {
                        break;
                    }
                }
            }
        }
    }
}

#[test]
fn its_words_lie_over_the_catalogue_and_keep_the_facts() {
    let mut stage = stage("ready", Tab::Status);
    let (loud, plain) = (
        screen_text(Language::Ko, Skin::Playground),
        screen_text(Language::Ko, Skin::Console),
    );
    assert_ne!(loud.console.overview, plain.console.overview);
    assert!(says(&mut stage, loud.console.overview));
    assert!(says(&mut stage, loud.console.health_off));
    // The health line still names where the sound will play.
    let snapshot = screen_fixtures::snapshot("ready", Language::Ko).unwrap();
    assert!(stage.says(&snapshot.chosen_output.unwrap().name));
    // A sentence it does not replace is the catalogue's own.
    assert_eq!(loud.settings.autostart, plain.settings.autostart);
}

#[test]
fn an_intent_is_sent_first_then_praised_then_a_favour_is_asked_once() {
    let own = playground_text(Language::Ko);
    let mut stage = stage("ready", Tab::Status);
    assert_eq!(asking(&mut stage), None);
    stage.click("power");
    assert_eq!(stage.sent(), [Intent::Enable]);
    // It has been sent, and is not used before its answer has landed.
    assert_eq!(asking(&mut stage), None);
    assert!(stage.find("playground-toasts").is_none());
    land(&mut stage);
    assert_eq!(asking(&mut stage), Some("playground-yesno"));
    assert!(stage.shows("playground-toasts"));
    assert!(says(&mut stage, "축하합니다! 엔진 켜기에 성공하셨습니다"));
    stage.click("playground-close");
    assert_eq!(asking(&mut stage), None);
    assert_eq!(stage.asked(), [], "closing it does nothing else");

    // The praise comes every time, the favour does not.
    stage.wait(Duration::from_secs(5));
    assert!(
        stage.find("playground-toasts").is_none(),
        "it goes by itself"
    );
    stage.click("power");
    land(&mut stage);
    assert!(says(&mut stage, own.toast.done_body));
    assert_eq!(asking(&mut stage), None);
}

#[test]
fn every_intent_is_called_by_its_name_and_only_pro_ones_beg() {
    let own = playground_text(Language::Ko);
    let pro = [
        own.features.set_profile_kind,
        own.features.set_gain,
        own.features.set_upmixer,
        own.features.set_speaker_layout,
        own.features.choose_output,
        own.features.start_diagnostic_recording,
    ];
    let mut names = BTreeSet::new();
    let mut turns = Vec::new();
    let mut stage = stage("ready", Tab::Status);
    let mut seen = BTreeSet::new();
    for intent in screen_fixtures::intents() {
        if matches!(intent, Intent::SetSkin(_) | Intent::Quit)
            || !seen.insert(format!("{:?}", std::mem::discriminant(&intent)))
        {
            continue;
        }
        stage.screen(|screen, cx| screen.send(intent.clone(), cx));
        assert_eq!(stage.sent(), std::slice::from_ref(&intent));
        land(&mut stage);
        let favour = asking(&mut stage).unwrap_or_else(|| panic!("{intent:?} asks once"));
        stage.listen_again();
        let praised = stage
            .heard()
            .into_iter()
            .find_map(|line| {
                let line = line.replace('\u{a0}', " ");
                let line = line.strip_prefix("축하합니다! ")?;
                Some(line.strip_suffix("에 성공하셨습니다")?.to_owned())
            })
            .unwrap_or_else(|| panic!("{intent:?} is praised"));
        assert_ne!(praised, own.features.other, "{intent:?} has a name");
        assert_eq!(
            favour == "playground-beg",
            pro.contains(&praised.as_str()),
            "{intent:?}"
        );
        if favour != "playground-beg" {
            turns.push(favour);
        }
        assert!(names.insert(praised), "{intent:?} has a name of its own");
        stage.press("escape");
        // The praise goes, so the next one is read alone.
        stage.wait(Duration::from_secs(5));
    }
    assert_eq!(names.len(), 30, "every intent but the skin's and quitting");
    for (at, favour) in turns.iter().enumerate() {
        let expected = ["playground-yesno", "playground-stars"][at % 2];
        assert_eq!(*favour, expected, "a star and a rating take turns");
    }
}

#[test]
fn nothing_is_praised_over_an_error() {
    // Refused.
    let mut stage = stage("ready", Tab::Settings);
    stage.refuse(refusal("거절했습니다."));
    stage.click("record");
    assert!(stage.shows("error-band"));
    land(&mut stage);
    assert_eq!(asking(&mut stage), None);
    assert!(stage.find("playground-toasts").is_none());
    // Taken the next time, and it has not asked yet.
    stage.click("record");
    land(&mut stage);
    assert_eq!(asking(&mut stage), Some("playground-beg"));

    // Refused, and the snapshot that says so lands at once.
    let mut stage = self::stage("ready", Tab::Status);
    stage.refuse(refusal("열지 못했습니다."));
    stage.click("power");
    let mut failed = screen_fixtures::snapshot("ready-start-failed", Language::Ko).unwrap();
    failed.skin = Skin::Playground;
    stage.screen(|screen, cx| screen.show(failed.clone(), cx));
    land(&mut stage);
    assert_eq!(asking(&mut stage), None);
    // Again, for the very reason that is still on show.
    stage.refuse(failed.error.clone().unwrap());
    stage.click("power");
    assert_eq!(stage.sent(), [Intent::Enable, Intent::Enable]);
    land(&mut stage);
    assert_eq!(asking(&mut stage), None);
    assert!(stage.find("playground-toasts").is_none());
}

#[test]
fn an_answer_still_awaited_is_not_used() {
    let mut held = Stage::open(scene("ready", Language::Ko, Tab::Status).hold(), show);
    held.click("power");
    held.wait(Duration::from_secs(10));
    assert_eq!(held.find("power").unwrap().disabled(), Some(true));
    assert_eq!(asking(&mut held), None);
    assert!(held.find("playground-toasts").is_none());
}

#[test]
fn a_pro_page_begs_opens_only_the_sponsors_and_does_not_ask_again() {
    let own = playground_text(Language::Ko);
    let mut stage = stage("running", Tab::Status);
    stage.click("nav-upmix");
    assert_eq!(asking(&mut stage), Some("playground-beg"));
    assert!(stage.shows("upmix-info"), "the page is open already");
    assert!(says(&mut stage, "업믹스 화면 열기"));
    stage.click("playground-give");
    assert_eq!(stage.asked(), [Asked::Link(Link::Sponsors)]);
    assert_eq!(asking(&mut stage), None);
    assert!(says(&mut stage, own.toast.give_body));
    stage.click("nav-status");
    stage.press("escape");
    stage.click("nav-upmix");
    assert_eq!(asking(&mut stage), None);
    // The card in the sidebar leads to the same place.
    stage.click("pg-beg");
    assert_eq!(stage.asked(), [Asked::Link(Link::Sponsors)]);
}

#[test]
fn a_star_and_a_rating_take_turns_and_open_the_repository() {
    let own = playground_text(Language::Ko);
    let mut stage = stage("ready", Tab::Status);
    stage.click("nav-profile");
    assert_eq!(asking(&mut stage), Some("playground-yesno"));
    stage.click("playground-no");
    assert_eq!(stage.asked(), []);
    assert!(says(&mut stage, own.toast.no_body));
    stage.click("nav-settings");
    assert_eq!(asking(&mut stage), Some("playground-stars"));
    stage.hover("playground-star-4");
    assert!(says(&mut stage, own.modal.grades[3]));
    stage.click("playground-star-4");
    assert_eq!(stage.asked(), [Asked::Link(Link::Repo)]);
    assert!(says(&mut stage, "별 4개 감사합니다!"));
    stage.click("nav-status");
    assert_eq!(asking(&mut stage), Some("playground-yesno"));
    stage.click("playground-yes");
    assert_eq!(stage.asked(), [Asked::Link(Link::Repo)]);
}

#[test]
fn what_is_asked_outlives_the_view_but_not_the_app() {
    // The other skin and back again: a new view on the same app.
    let mut stage = Stage::open(
        scene("ready", Language::Ko, Tab::Status),
        |screen, window, cx| {
            skin_playground::hold_tips(cx, 7);
            screen::view(screen, window, cx).into()
        },
    );
    stage.click("nav-profile");
    assert_eq!(asking(&mut stage), Some("playground-yesno"));
    for skin in [Skin::Console, Skin::Playground] {
        let mut snapshot = screen_fixtures::snapshot("ready", Language::Ko).unwrap();
        snapshot.skin = skin;
        stage.screen(|screen, cx| screen.show(snapshot, cx));
        assert_eq!(asking(&mut stage), None);
    }
    stage.click("nav-status");
    assert_eq!(asking(&mut stage), Some("playground-stars"), "its turn");
    stage.press("escape");
    stage.click("nav-profile");
    assert_eq!(asking(&mut stage), None);
}

fn tip_on_show(stage: &mut Stage, language: Language) -> usize {
    stage.listen_again();
    let heard = stage.heard();
    let own = playground_text(language);
    own.tips
        .iter()
        .position(|tip| heard.iter().any(|line| line == tip))
        .expect("a tip shows")
}

#[test]
fn one_of_fifty_tips_shows_and_another_when_it_is_closed_or_the_page_changes() {
    for language in [Language::Ko, Language::En] {
        let tips = playground_text(language).tips;
        assert_eq!(tips.len(), 50);
        assert_eq!(tips.iter().collect::<BTreeSet<_>>().len(), 50);
    }
    let mut stage = stage("running", Tab::Status);
    let mut last = tip_on_show(&mut stage, Language::Ko);
    let mut seen = BTreeSet::new();
    for _ in 0..20 {
        stage.click("pg-tip-next");
        let next = tip_on_show(&mut stage, Language::Ko);
        assert_ne!(next, last);
        last = next;
        seen.insert(next);
    }
    assert!(seen.len() > 10, "{seen:?} are not picked at random");
    stage.click("nav-settings");
    assert_ne!(tip_on_show(&mut stage, Language::Ko), last);

    // Held, they are the same ones every time.
    let first = |seed| {
        let scene = scene("ready", Language::En, Tab::Status);
        let mut stage = Stage::open(scene, |screen, window, cx| {
            skin_playground::hold_tips(cx, seed);
            skin_playground::view(screen, window, cx)
        });
        tip_on_show(&mut stage, Language::En)
    };
    assert_eq!(first(3), first(3));
    assert_ne!(first(3), first(4));
}

#[test]
fn a_tip_of_any_length_moves_nothing() {
    for language in [Language::Ko, Language::En] {
        for width in [720., 1280.] {
            let mut stage = Stage::open(
                scene("ready", language, Tab::Status).size(width, 800.),
                show,
            );
            let place = stage.find("health").unwrap().bounds();
            for _ in 0..30 {
                stage.click("pg-tip-next");
                assert_eq!(stage.find("health").unwrap().bounds(), place);
            }
            // Two lines are enough for every one of them.
            let cut: Vec<_> = stage
                .heard()
                .into_iter()
                .filter(|line| {
                    let begun = line.trim_end_matches('…');
                    let tips = playground_text(language).tips;
                    // A letter or two is only a layout trying its least width.
                    begun != line
                        && begun.chars().count() > 3
                        && tips.iter().any(|tip| tip.contains(begun))
                })
                .collect();
            assert!(cut.is_empty(), "{language:?} at {width}: {cut:?}");
        }
    }
}

/// Chooses a skin as a viewer does.
fn choose(stage: &mut Stage, skin: &str) {
    stage.click("skin");
    stage.click(&format!("skin-{skin}"));
}

#[test]
fn leaving_is_held_on_to_twice_and_staying_sends_nothing() {
    let own = &playground_text(Language::Ko).stay;
    let mut stage = stage("ready", Tab::Settings);
    choose(&mut stage, "console");
    assert!(stage.shows("playground-stay"));
    let name = screen_text(Language::Ko, Skin::Playground).skins.console;
    assert!(says(&mut stage, name));
    for loss in own.losses {
        assert!(stage.says(loss.split_once(' ').unwrap().1), "{loss}");
    }
    stage.click("playground-remain");
    assert!(stage.find("playground-stay").is_none());
    assert!(says(&mut stage, own.toast_body), "staying is thanked");

    // Every way out of either dialog but the grey one is staying.
    for (deeper, close) in [
        (false, "x"),
        (false, "escape"),
        (true, "x"),
        (true, "escape"),
    ] {
        choose(&mut stage, "pedal");
        if deeper {
            stage.click("playground-leave");
            assert!(stage.shows("playground-offer"));
        }
        if close == "x" {
            stage.click("playground-close");
        } else {
            stage.press("escape");
        }
        assert!(stage.find("playground-stay").is_none());
        assert!(stage.find("playground-offer").is_none());
    }
    // And so is the page behind.
    choose(&mut stage, "pedal");
    stage.click_at(240., 3000.);
    assert!(stage.find("playground-stay").is_none());
    assert_eq!(stage.sent(), []);

    choose(&mut stage, "console");
    stage.click("playground-leave");
    assert!(stage.find("playground-stay").is_none());
    assert_eq!(stage.sent(), [], "it holds on once more");
    stage.click("playground-leave");
    assert_eq!(stage.sent(), [Intent::SetSkin(Skin::Console)]);
    assert!(stage.find("playground-offer").is_none());
    land(&mut stage);
    assert_eq!(asking(&mut stage), None, "nothing is asked after it");
}

#[test]
fn leaving_puts_away_what_was_being_asked() {
    let mut stage = stage("ready", Tab::Status);
    stage.click("nav-settings");
    assert_eq!(asking(&mut stage), Some("playground-yesno"));
    stage.screen(|screen, cx| screen.send(Intent::SetSkin(Skin::Pedal), cx));
    assert!(stage.shows("playground-stay"));
    assert_eq!(asking(&mut stage), None);
    stage.press("escape");
    assert_eq!(asking(&mut stage), None);
    assert_eq!(stage.sent(), []);
}

#[test]
fn the_workspace_and_the_account_say_there_is_none() {
    let own = playground_text(Language::En);
    let mut stage = Stage::open(scene("ready", Language::En, Tab::Status), show);
    stage.click("pg-workspace");
    assert!(says(&mut stage, own.workspace.toast_body));
    stage.click("pg-account");
    assert!(says(&mut stage, "There is no account"));
    assert_eq!(stage.asked(), [], "they change nothing");
    // Pressed, a toast goes.
    let place = stage.find("playground-toasts").unwrap().bounds().center();
    for _ in 0..2 {
        stage.click_at(place.x.into(), f32::from(place.y) + 30.);
    }
    assert!(stage.find("playground-toasts").is_none());
}

#[test]
fn the_praise_lies_over_the_dialog_that_came_with_it() {
    let mut stage = stage("ready", Tab::Status);
    stage.click("power");
    land(&mut stage);
    let toast = stage.find("playground-toasts").unwrap().bounds().center();
    stage.click_at(toast.x.into(), toast.y.into());
    // The press reached the toast, not the page behind the dialog.
    assert!(stage.find("playground-toasts").is_none());
    assert_eq!(asking(&mut stage), Some("playground-yesno"));
}

#[test]
fn what_changes_by_itself_is_told_to_the_screen() {
    // The app keeps the page's last drawing until the screen has news. The
    // stage draws everything every time and would not show it missing.
    let told = Rc::new(Cell::new(false));
    let tells = told.clone();
    let mut stage = Stage::open(
        scene("ready", Language::Ko, Tab::Status),
        move |screen, window, cx| {
            cx.observe(&screen, move |_, _| tells.set(true)).detach();
            show(screen, window, cx)
        },
    );
    let news = || told.replace(false);
    news();
    stage.click("pg-tip-next");
    assert!(news(), "another tip");
    stage.click("pg-account");
    assert!(news(), "a toast comes");
    stage.wait(Duration::from_secs(5));
    assert!(news(), "a toast goes");
    stage.click("nav-profile");
    stage.press("escape");
    stage.click("nav-settings");
    news();
    stage.hover("playground-star-3");
    assert!(news(), "a star lights");
    stage.press("escape");
    assert!(news(), "a dialog closes");
}

#[test]
fn the_consoles_handles_work_through_the_noise() {
    let mut stage = stage("ready-headphones", Tab::Status);
    for handle in [
        "power",
        "outputs-toggle",
        "nav-status",
        "nav-profile",
        "nav-upmix",
        "nav-settings",
        "cn-palette",
        "health",
    ] {
        assert!(stage.shows(handle), "{handle}");
    }
    // A chip on a control does not take its press.
    stage.click("outputs-toggle");
    assert!(stage.shows("output-list"));
    stage.click("nav-profile");
    stage.press("escape");
    stage.click("profile-tab-speakers");
    stage.click("use-speakers");
    assert_eq!(
        stage.sent(),
        [Intent::SetProfileKind(ProfileKind::Speakers)]
    );
}
