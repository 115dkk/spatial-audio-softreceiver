#![forbid(unsafe_code)]
// Only a debug build says in the tree which element a node is of.
#![cfg(debug_assertions)]

//! What a screen reader says without being asked. The stage's window has no
//! accessibility tree, so these faces open in the one of GPUI's own tests,
//! which has it once a reader connects.

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, Context, Entity, Render, TestAppContext, VisualTestContext, Window, px, size,
};
use screen_kit::Screen;
use screen_kit::model::Tab;
use screen_kit::stage::any_shell;
use ssr_types::app::{Language, NextAction, Snapshot, UserError};

struct Host(AnyView);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

/// A window with a screen reader at it.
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
    let (_, cx) = cx.add_window_view(move |window, cx| Host(skin_pedal::view(shown, window, cx)));
    cx.simulate_resize(size(px(1280.), px(800.)));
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

    /// The nodes of the texts with exactly these words that are said by
    /// themselves. Another node is another text, and is said again.
    fn told(&mut self, words: &str) -> Vec<String> {
        let tree = self
            .cx
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("a reader is there");
        tree.split("\"accesskit_id\": \"")
            .skip(1)
            .filter(|node| node.contains(r#""Name(\"announced\")""#))
            .filter(|node| node.contains(&format!("\"value\": \"{words}\"")))
            .filter_map(|node| Some(node.split_once('"')?.0.to_owned()))
            .collect()
    }

    /// The one text with these words.
    fn node(&mut self, words: &str) -> String {
        let told = self.told(words);
        assert_eq!(told.len(), 1, "{words}");
        told[0].clone()
    }
}

fn state(fixture: &str) -> Snapshot {
    screen_fixtures::snapshot(fixture, Language::Ko).unwrap()
}

fn error(message: &str, next: NextAction) -> UserError {
    UserError {
        message: message.to_owned(),
        next,
    }
}

#[gpui_kit::test]
fn an_error_is_told_once_whatever_comes_around_it(cx: &mut TestAppContext) {
    let kept = error("장치가 사라졌습니다.", NextAction::None);
    let refusal = error("거절했습니다.", NextAction::None);
    let mut snapshot = state("ready");
    snapshot.error = Some(kept.clone());
    let mut read = read(cx, snapshot.clone(), Tab::Status);
    let node = read.node(&kept.message);

    // Another face, with more or less printed on it, and a note.
    for tab in Tab::ALL {
        read.act(|screen, cx| screen.view(|view| view.tab = tab, cx));
        assert_eq!(read.node(&kept.message), node, "{tab:?}");
    }
    snapshot.notes.push("알림입니다.".to_owned());
    read.show(snapshot);
    assert_eq!(read.node(&kept.message), node);

    // A refusal comes to stand at the foot; the one above it is closed.
    read.act(|screen, cx| screen.report(refusal.clone(), cx));
    let foot = read.node(&refusal.message);
    assert_eq!(read.node(&kept.message), node);
    read.act(|screen, cx| screen.dismiss(&kept, cx));
    assert!(read.told(&kept.message).is_empty());
    assert_eq!(read.node(&refusal.message), foot);
}

#[gpui_kit::test]
fn what_to_do_about_an_error_is_told_with_it(cx: &mut TestAppContext) {
    let mut snapshot = state("ready");
    snapshot.error = Some(error("Windows를 다시 시작하십시오.", NextAction::Reboot));
    let mut read = read(cx, snapshot, Tab::Status);
    let t = ssr_i18n::screen_text(Language::Ko, ssr_types::app::Skin::Pedal);
    read.node("Windows를 다시 시작하십시오.");
    read.node(t.banner.reboot_hint);
}

#[gpui_kit::test]
fn the_power_is_told_when_it_changes(cx: &mut TestAppContext) {
    let mut read = read(cx, state("ready"), Tab::Status);
    let node = read.node("꺼짐");
    for tab in Tab::ALL {
        read.act(|screen, cx| screen.view(|view| view.tab = tab, cx));
        assert_eq!(read.node("꺼짐"), node, "{tab:?}");
    }
    read.show(state("running"));
    assert_eq!(read.node("켜짐"), node);
    read.show(state("running-reconnecting"));
    assert_eq!(read.node("다시 연결 중"), node);
}

#[gpui_kit::test]
fn a_note_is_told_once_whatever_stands_before_it(cx: &mut TestAppContext) {
    let with = |notes: &[&str]| {
        let mut snapshot = state("ready");
        snapshot.notes = notes.iter().map(|note| (*note).to_owned()).collect();
        snapshot
    };
    let mut read = read(cx, with(&["둘째"]), Tab::Status);
    let second = read.node("둘째");
    read.show(with(&["첫째", "둘째"]));
    read.node("첫째");
    assert_eq!(read.node("둘째"), second);
    // The same words twice are two notes.
    read.show(with(&["둘째", "첫째", "둘째"]));
    let twice = read.told("둘째");
    assert_eq!(twice.len(), 2);
    assert!(twice.contains(&second));
}
