#![forbid(unsafe_code)]
// Only a debug build says in the tree which element a node is of.
#![cfg(debug_assertions)]

//! What a screen reader says of a toast without being asked: its title, once,
//! while others come and go. The stage has no accessibility tree, so the
//! window here is GPUI's own (see the console's test of the same name).

use std::time::Duration;

use gpui_kit::base::Root;
use gpui_kit::private::serde_json::{self, Value};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, ElementId, Entity, TestAppContext, VisualTestContext, px, size};
use screen_kit::Screen;
use screen_kit::stage::any_shell;
use screen_model::Tab;
use ssr_types::app::{Intent, Language, Skin};

/// The texts marked to be said, by their nodes.
fn marked(cx: &mut VisualTestContext) -> Vec<(String, String)> {
    cx.run_until_parked();
    let tree = cx.update(|window, cx| {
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
            let part = |value: &Value| value.as_str().unwrap_or_default().replace('\u{a0}', " ");
            (part(&node["accesskit_id"]), part(&node["aria"]["value"]))
        })
        .collect()
}

#[test]
fn a_toast_is_said_once() {
    let mut app = TestAppContext::single();
    let mut snapshot = screen_fixtures::snapshot("ready", Language::Ko).unwrap();
    snapshot.skin = Skin::Playground;
    let screen: Entity<Screen> = app.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
        skin_playground::hold_tips(cx, 7);
        cx.new(|cx| Screen::new(snapshot, Tab::Settings, any_shell(), cx))
    });
    let shown = screen.clone();
    let window = app.open_window(size(px(1280.), px(900.)), |window, cx| {
        let view = skin_playground::view(shown, window, cx);
        Root::new(view, window, cx)
    });
    let mut cx = VisualTestContext::from_window(window.into(), &app);
    cx.simulate_accessibility_activation();
    let quiet = marked(&mut cx).len();

    let toasts = |cx: &mut VisualTestContext| -> Vec<(String, String)> {
        let mut texts = marked(cx);
        texts.retain(|(_, words)| words.contains("성공하셨습니다"));
        texts
    };
    let used = |cx: &mut VisualTestContext, intent: Intent| {
        cx.update(|_, cx| screen.update(cx, |screen, cx| screen.send(intent, cx)));
        cx.executor().advance_clock(Duration::from_secs(1));
    };
    used(&mut cx, Intent::Enable);
    let first = toasts(&mut cx);
    assert!(
        first.len() == 1 && first[0].1.contains("엔진 켜기에"),
        "{first:?}"
    );
    cx.executor().advance_clock(Duration::from_secs(2));
    used(&mut cx, Intent::StartDiagnosticRecording);
    let both = toasts(&mut cx);
    assert!(both.len() == 2 && both.contains(&first[0]), "{both:?}");
    // The first has been there long enough.
    cx.executor().advance_clock(Duration::from_secs(2));
    let second = toasts(&mut cx);
    assert!(second.len() == 1 && second != first, "{second:?}");
    assert!(both.contains(&second[0]), "{second:?}");
    cx.executor().advance_clock(Duration::from_secs(5));
    assert_eq!(marked(&mut cx).len(), quiet);
}
