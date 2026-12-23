#![forbid(unsafe_code)]
// Only a debug build says in the tree which element a node is of.
#![cfg(debug_assertions)]

//! What a screen reader says without being asked. It speaks a text marked for
//! that when the text is new to the tree GPUI gives it or has other words, so
//! these follow the marked texts through that tree. The stage has none, so
//! the window here is GPUI's own.

use gpui_kit::base::Root;
use gpui_kit::private::serde_json::{self, Value};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, ElementId, Entity, TestAppContext, VisualTestContext, px, size};
use screen_kit::Screen;
use screen_kit::stage::any_shell;
use screen_model::Tab;
use screen_model::health::health;
use ssr_types::app::{Language, NextAction, Phase, Skin, Snapshot, UserError};

/// A window with a screen reader on it.
struct Reader {
    cx: VisualTestContext,
    screen: Entity<Screen>,
    /// The marked texts it knows, by their nodes.
    known: Vec<(String, String)>,
}

fn snapshot(fixture: &str) -> Snapshot {
    let mut snapshot = screen_fixtures::snapshot(fixture, Language::Ko).unwrap();
    snapshot.skin = Skin::Console;
    snapshot
}

fn refusal(message: &str) -> UserError {
    UserError {
        message: message.to_owned(),
        next: NextAction::None,
    }
}

impl Reader {
    fn open(snapshot: Snapshot, tab: Tab) -> Self {
        let mut app = TestAppContext::single();
        let screen = app.update(|cx| {
            gpui_kit::init(cx);
            cx.set_reduce_motion(true);
            skin_console::hold_clock(cx, 12, 3);
            cx.new(|cx| Screen::new(snapshot, tab, any_shell(), cx))
        });
        let shown = screen.clone();
        let window = app.open_window(size(px(1280.), px(3600.)), |window, cx| {
            let view = skin_console::view(shown, window, cx);
            Root::new(view, window, cx)
        });
        let mut cx = VisualTestContext::from_window(window.into(), &app);
        cx.simulate_accessibility_activation();
        let mut reader = Self {
            cx,
            screen,
            known: Vec::new(),
        };
        reader.said();
        reader
    }

    /// The marked texts of the window as it is now.
    fn marked(&mut self) -> Vec<(String, String)> {
        self.cx.run_until_parked();
        let tree = self.cx.update(|window, cx| {
            window.refresh();
            window.render_frame(cx);
            window.debug_a11y_tree_json()
        });
        let tree: Value = serde_json::from_str(&tree.expect("a reader is there")).unwrap();
        let name = format!("{:?}", ElementId::Name("announced".into()));
        let nodes = tree["nodes"].as_object().unwrap().values();
        nodes
            .filter(|node| node["element_id"] == name.as_str())
            .map(|node| {
                let part = |value: &Value| value.as_str().unwrap_or_default().to_owned();
                (part(&node["accesskit_id"]), part(&node["aria"]["value"]))
            })
            .collect()
    }

    /// What it says since the last time.
    fn said(&mut self) -> Vec<String> {
        let now = self.marked();
        let known = std::mem::replace(&mut self.known, now);
        let new = self.known.iter().filter(|text| !known.contains(text));
        let mut said: Vec<String> = new.map(|(_, words)| words.clone()).collect();
        said.sort();
        said
    }

    fn screen(&mut self, act: impl FnOnce(&mut Screen, &mut gpui_kit::Context<Screen>)) {
        let screen = self.screen.clone();
        self.cx.update(|_, cx| screen.update(cx, act));
    }

    fn title(&mut self) -> String {
        let screen = self.screen.clone();
        self.cx
            .update(|_, cx| health(&screen.read(cx).controller().moment()).title)
    }

    fn press(&mut self, key: &str) {
        self.cx.update(|window, cx| window.press(key, cx));
        self.cx.run_until_parked();
    }

    /// Presses Tab until the control has the keyboard.
    fn focus(&mut self, handle: &str) {
        for _ in 0..200 {
            let id = ElementId::Name(handle.to_owned().into());
            let there = self.cx.update(|window, cx| {
                window.render_frame(cx);
                window
                    .try_find(id)
                    .is_some_and(|it| it.try_focused() == Ok(Some(true)))
            });
            if there {
                return;
            }
            self.press("tab");
        }
        panic!("Tab does not reach {handle}");
    }

    fn hover(&mut self, handle: &str) {
        let id = ElementId::Name(handle.to_owned().into());
        self.cx.update(|window, cx| window.hover(id, cx));
        self.cx.run_until_parked();
    }
}

/// GPUI drops a node whose name another one has; a debug build stops at it.
#[test]
fn every_page_has_a_whole_tree() {
    let mut reader = Reader::open(snapshot("ready"), Tab::Status);
    for name in screen_fixtures::NAMES {
        let snapshot = snapshot(name);
        let paged = !matches!(snapshot.phase, Phase::Setup(_) | Phase::Quit);
        reader.screen(|screen, cx| screen.show(snapshot, cx));
        for tab in Tab::ALL {
            reader.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
            let title = reader.title();
            let marked = reader.marked();
            assert!(
                marked.iter().any(|(_, words)| *words == title),
                "{name} {tab:?}: {title} in {marked:?}"
            );
            if !paged {
                break;
            }
        }
    }
}

#[test]
fn the_health_line_is_said_when_its_words_change_and_not_with_the_page() {
    let mut reader = Reader::open(snapshot("ready"), Tab::Status);
    let off = reader.title();
    for tab in [Tab::Profile, Tab::Upmix, Tab::Settings, Tab::Status] {
        reader.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
        assert_eq!(reader.said(), [""; 0], "{tab:?}");
    }
    reader.screen(|screen, cx| screen.show(snapshot("running"), cx));
    let on = reader.title();
    assert_ne!(on, off);
    let news = snapshot("running").notes.into_iter().chain([on]);
    let mut news: Vec<String> = news.collect();
    news.sort();
    assert_eq!(reader.said(), news);

    // The meters go on under the same words.
    let engine = snapshot("running").engine.unwrap();
    for tick in 0..20_u8 {
        let mut engine = engine.clone();
        engine.latency.p50_ms += f32::from(tick);
        reader.screen(|screen, cx| screen.meter(engine, cx));
        assert_eq!(reader.said(), [""; 0]);
    }
}

#[test]
fn an_error_is_said_once() {
    let mut reader = Reader::open(snapshot("ready"), Tab::Settings);
    reader.screen(|screen, cx| screen.report(refusal("거절했습니다."), cx));
    let said = reader.said();
    assert!(said.contains(&"거절했습니다.".to_owned()), "{said:?}");
    reader.screen(|screen, cx| screen.view(|view| view.tab = Tab::Profile, cx));
    assert_eq!(reader.said(), [""; 0]);
}

#[test]
fn what_to_do_about_an_error_is_said_with_it() {
    let mut failed = snapshot("ready");
    failed.error = Some(UserError {
        message: "Windows를 다시 시작하십시오.".to_owned(),
        next: NextAction::Reboot,
    });
    let mut reader = Reader::open(snapshot("ready"), Tab::Settings);
    reader.screen(|screen, cx| screen.show(failed, cx));
    let said = reader.said();
    let hint = ssr_i18n::screen::KO.banner.reboot_hint;
    assert!(said.iter().any(|it| it == hint), "{said:?}");
}

/// A refusal stands over the supervisor's error, which stays as it was.
#[test]
fn an_error_is_not_said_again_when_another_comes_before_it() {
    let failed = snapshot("ready-start-failed");
    let kept = failed.error.clone().unwrap().message;
    let mut reader = Reader::open(snapshot("ready"), Tab::Settings);
    reader.screen(|screen, cx| screen.show(failed, cx));
    assert!(reader.said().contains(&kept));
    reader.screen(|screen, cx| screen.report(refusal("거절했습니다."), cx));
    let said = reader.said();
    assert!(said.contains(&"거절했습니다.".to_owned()), "{said:?}");
    assert!(!said.contains(&kept), "{said:?}");
    reader.screen(|screen, cx| screen.dismiss(&refusal("거절했습니다."), cx));
    let said = reader.said();
    assert!(!said.contains(&kept), "{said:?}");

    // Nor the refusal when the other is closed under it.
    let mut noted = snapshot("ready");
    noted.error = Some(refusal("기록하지 못했습니다."));
    reader.screen(|screen, cx| {
        screen.show(noted, cx);
        screen.report(refusal("거절했습니다."), cx);
    });
    reader.said();
    reader.screen(|screen, cx| screen.dismiss(&refusal("기록하지 못했습니다."), cx));
    let said = reader.said();
    assert!(!said.contains(&"거절했습니다.".to_owned()), "{said:?}");
}

#[test]
fn a_note_is_said_once_wherever_it_stands() {
    let mut noted = snapshot("ready");
    noted.notes = vec!["둘째".to_owned(), "셋째".to_owned()];
    let mut reader = Reader::open(snapshot("ready"), Tab::Status);
    reader.screen(|screen, cx| screen.show(noted.clone(), cx));
    assert_eq!(reader.said(), ["둘째", "셋째"]);
    // The shell's own come before the supervisor's, and one may come twice.
    noted.notes = ["첫째", "둘째", "셋째", "둘째"].map(str::to_owned).to_vec();
    reader.screen(|screen, cx| screen.show(noted.clone(), cx));
    assert_eq!(reader.said(), ["둘째", "첫째"]);
    noted.notes.remove(1);
    reader.screen(|screen, cx| screen.show(noted, cx));
    assert_eq!(reader.said(), [""; 0]);
}

#[test]
fn the_history_is_said_while_it_is_read() {
    let mut reader = Reader::open(snapshot("running-reconnecting"), Tab::Status);
    // How to read it is not news.
    assert_eq!(reader.known.len(), 1, "{:?}", reader.known);
    reader.focus("history-output");
    let said = reader.said();
    assert!(said.len() == 1 && said[0].contains("12:03"), "{said:?}");
    reader.press("left");
    let said = reader.said();
    assert!(said.len() == 1 && said[0].contains("12:02"), "{said:?}");

    // Its minutes go by, and the keyboard is elsewhere.
    reader.press("tab");
    reader.press("tab");
    assert_eq!(reader.said(), [""; 0]);
    let mut later = snapshot("running-reconnecting");
    later.health.minutes.remove(0);
    reader.screen(|screen, cx| screen.show(later, cx));
    assert_eq!(reader.said(), [""; 0]);
    for tab in [Tab::Settings, Tab::Status] {
        reader.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
        assert_eq!(reader.said(), [""; 0], "{tab:?}");
    }

    // The pointer reads as the keyboard does.
    reader.hover("history-driver");
    let said = reader.said();
    assert!(
        said.len() == 1 && said[0].contains("가상 장치 드라이버"),
        "{said:?}"
    );
    reader.hover("history-engine");
    assert_eq!(reader.said().len(), 1);
    reader.screen(|screen, cx| screen.view(|view| view.tab = Tab::Settings, cx));
    reader.said();
    reader.hover("record");
    reader.screen(|screen, cx| screen.view(|view| view.tab = Tab::Status, cx));
    assert_eq!(reader.said(), [""; 0], "the pointer left it with the page");
}
