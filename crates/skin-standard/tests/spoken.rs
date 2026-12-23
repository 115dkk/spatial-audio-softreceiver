#![forbid(unsafe_code)]
// Only a debug build says in the tree which element a node is of.
#![cfg(debug_assertions)]

//! What a screen reader says of the page, and what it says without being
//! asked. The stage's window has no accessibility tree, so these pages open in
//! the one of GPUI's own tests, which has it once a reader connects.

use gpui_kit::test::TestQueryExt as _;
use gpui_kit::{
    AnyView, AppContext as _, Bounds, Context, Entity, IntoElement, Modifiers, MouseButton, Pixels,
    Render, Role, TestAppContext, VisualTestContext, Window, point, px, size,
};
use screen_kit::Screen;
use screen_kit::stage::any_shell;
use screen_model::Tab;
use ssr_types::app::{AsioSettings, Language, NextAction, Snapshot, UserError};

struct Host(AnyView);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

/// A page with a screen reader at it.
struct Read<'a> {
    screen: Entity<Screen>,
    cx: &'a mut VisualTestContext,
}

fn read(cx: &mut TestAppContext, snapshot: Snapshot, tab: Tab) -> Read<'_> {
    let screen = cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
        cx.new(|cx| Screen::new(snapshot, tab, any_shell(), cx))
    });
    let shown = screen.clone();
    let (_, cx) =
        cx.add_window_view(move |window, cx| Host(skin_standard::view(shown, window, cx)));
    cx.simulate_resize(size(px(1280.), px(2800.)));
    cx.simulate_accessibility_activation();
    let mut read = Read { screen, cx };
    read.act(|_, cx| cx.notify());
    read
}

impl Read<'_> {
    fn act(&mut self, act: impl FnOnce(&mut Screen, &mut Context<Screen>)) {
        self.screen.update(self.cx, act);
        self.cx.run_until_parked();
    }

    fn show(&mut self, snapshot: Snapshot) {
        self.act(|screen, cx| screen.show(snapshot, cx));
    }

    fn open(&mut self, tab: Tab) {
        self.act(|screen, cx| screen.view(|view| view.tab = tab, cx));
    }

    /// The texts a reader says by itself, each with its node: a text it has
    /// not said yet is another node, or another text in the same one.
    fn told(&mut self) -> Vec<(String, String)> {
        let tree = self
            .cx
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("a reader is there");
        let field = |node: &str, name: &str| {
            let (_, rest) = node.split_once(&format!("\"{name}\": \""))?;
            Some(
                rest.split_once("\"\n")
                    .or(rest.split_once("\",\n"))?
                    .0
                    .to_owned(),
            )
        };
        tree.split("\"accesskit_id\": \"")
            .skip(1)
            .filter(|node| node.contains(r#""Name(\"announced\")""#))
            .map(|node| {
                let (id, _) = node.split_once('"').unwrap();
                (id.to_owned(), field(node, "value").unwrap())
            })
            .collect()
    }

    /// The node that says exactly this.
    fn node(&mut self, words: &str) -> Option<String> {
        let mut told = self.told().into_iter().filter(|(_, said)| said == words);
        let node = told.next()?.0;
        assert_eq!(told.next(), None, "{words} is said twice");
        Some(node)
    }

    /// What the page's only slider is called, and where it is.
    fn slider(&mut self) -> (String, Bounds<Pixels>) {
        let sliders = self
            .cx
            .update(|window, _| window.find_all_by_role(Role::Slider));
        let [slider] = &sliders[..] else {
            panic!("{} sliders", sliders.len());
        };
        (slider.label().unwrap().to_owned(), slider.bounds())
    }
}

fn state(fixture: &str) -> Snapshot {
    screen_fixtures::snapshot(fixture, Language::Ko).unwrap()
}

fn refusal() -> UserError {
    UserError {
        message: "거절했습니다.".to_owned(),
        next: NextAction::None,
    }
}

#[gpui_kit::test]
fn an_error_is_told_once_whatever_comes_around_it(cx: &mut TestAppContext) {
    let failed = state("ready-start-failed");
    let words = failed.error.clone().unwrap().message;
    let mut read = read(cx, failed.clone(), Tab::Status);
    let node = read.node(&words).expect("the error is told");

    // Another page, one with more on it, and a note.
    read.open(Tab::Settings);
    assert_eq!(read.node(&words).as_ref(), Some(&node));
    let mut noted = failed;
    noted.notes.push("알림입니다.".to_owned());
    read.show(noted);
    assert_eq!(read.node(&words).as_ref(), Some(&node));

    // A refusal comes to stand over it and goes again.
    read.act(|screen, cx| screen.report(refusal(), cx));
    assert!(read.node(&refusal().message).is_some());
    assert_eq!(read.node(&words).as_ref(), Some(&node));
    read.act(|screen, cx| screen.dismiss(&refusal(), cx));
    assert!(read.node(&refusal().message).is_none());
    assert_eq!(read.node(&words).as_ref(), Some(&node));
}

#[gpui_kit::test]
fn what_to_do_about_an_error_is_told_with_it(cx: &mut TestAppContext) {
    let mut failed = state("ready");
    failed.error = Some(UserError {
        message: "Windows를 다시 시작하십시오.".to_owned(),
        next: NextAction::Reboot,
    });
    let mut read = read(cx, failed, Tab::Status);
    assert!(read.node("Windows를 다시 시작하십시오.").is_some());
    let hint = ssr_i18n::screen::KO.banner.reboot_hint;
    assert!(read.node(hint).is_some());
}

#[gpui_kit::test]
fn a_note_is_told_once_and_again_when_it_comes_again(cx: &mut TestAppContext) {
    let with = |notes: &[&str]| {
        let mut snapshot = state("ready");
        snapshot.notes = notes.iter().map(|note| (*note).to_owned()).collect();
        snapshot
    };
    let mut read = read(cx, with(&["둘째"]), Tab::Status);
    let second = read.node("둘째").expect("the note is told");
    read.show(with(&["첫째", "둘째"]));
    assert!(read.node("첫째").is_some());
    assert_eq!(read.node("둘째"), Some(second.clone()));

    read.show(with(&["첫째", "둘째", "둘째"]));
    let twice = read.told().into_iter().filter(|(_, it)| it == "둘째");
    let nodes: Vec<_> = twice.map(|(node, _)| node).collect();
    assert_eq!(nodes.len(), 2);
    assert_eq!(nodes[0], second);
    assert_ne!(nodes[1], second);
}

/// The node stays and its text changes, on the status page and in the bar.
#[gpui_kit::test]
fn the_state_is_told_when_it_changes(cx: &mut TestAppContext) {
    let mut read = read(cx, state("ready"), Tab::Status);
    for tab in [Tab::Status, Tab::Settings] {
        read.show(state("ready"));
        read.open(tab);
        let node = read.node("꺼짐").expect("the state is told");
        read.show(state("running"));
        assert_eq!(read.node("켜짐").as_ref(), Some(&node), "{tab:?}");
        read.show(state("running-reconnecting"));
        assert_eq!(read.node("다시 연결 중").as_ref(), Some(&node), "{tab:?}");
    }
}

#[gpui_kit::test]
fn a_slider_is_read_with_the_value_the_page_shows(cx: &mut TestAppContext) {
    let mut read = read(cx, state("ready"), Tab::Profile);
    let (name, place) = read.slider();
    assert_eq!(name, "출력 음량 조절, 0.0\u{a0}dB");

    // Under the hand, before it lets go.
    let (none, left) = (Modifiers::none(), MouseButton::Left);
    read.cx.simulate_mouse_down(place.center(), left, none);
    let (name, _) = read.slider();
    assert_eq!(name, "출력 음량 조절, -5.0\u{a0}dB");
    let end = point(place.left(), place.center().y);
    // The first move only starts the drag.
    read.cx.simulate_mouse_move(end, left, none);
    read.cx.simulate_mouse_move(end, left, none);
    let (name, _) = read.slider();
    assert_eq!(name, "출력 음량 조절, -20.0\u{a0}dB");
    read.cx.simulate_mouse_up(end, left, none);
    let (name, _) = read.slider();
    assert_eq!(name, "출력 음량 조절, -20.0\u{a0}dB");
}

#[gpui_kit::test]
fn the_mute_at_the_end_of_a_scale_is_read_as_the_word(cx: &mut TestAppContext) {
    let mut asio = state("ready");
    asio.asio.enabled = true;
    asio.asio.system_attenuation_db = 12.;
    let mut read = read(cx, asio.clone(), Tab::Settings);
    let (name, _) = read.slider();
    assert_eq!(name, "ASIO 재생 중 시스템 소리 줄이기, 12\u{a0}dB");
    asio.asio.system_attenuation_db = AsioSettings::MAX_SYSTEM_ATTENUATION_DB;
    read.show(asio);
    let (name, _) = read.slider();
    assert_eq!(name, "ASIO 재생 중 시스템 소리 줄이기, 음소거");
}
