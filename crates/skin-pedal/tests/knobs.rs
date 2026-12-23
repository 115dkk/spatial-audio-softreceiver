#![forbid(unsafe_code)]

//! What a knob showed last is what is sent, once, whatever ends its turn: the
//! hand, the wheel, the keys, another face or the window going.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::test::TestEventExt as _;
use gpui_kit::{
    AnyView, AnyWindowHandle, App, Bounds, Context, Entity, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, Render, ScrollDelta, ScrollEvent,
    Window, WindowBounds, WindowOptions, div, point, px, size,
};
use screen_kit::model::Tab;
use screen_kit::stage::{Scene, Stage};
use ssr_types::app::{Intent, Language, NextAction, Phase, Skin, Snapshot, UserError};

/// Longer than the wheel rests before its value is sent.
const RESTED: Duration = Duration::from_millis(500);

fn fixture(name: &str) -> Snapshot {
    Scene::fixture(name, Language::Ko, Skin::Pedal).snapshot
}

/// The same with this gain, on the status face.
fn ready(gain: f32) -> Snapshot {
    let mut snapshot = fixture("ready-headphones");
    snapshot.profile.gain_db = gain;
    snapshot
}

fn on(snapshot: Snapshot, tab: Tab) -> Stage {
    Stage::open(Scene::new(snapshot).tab(tab), skin_pedal::view)
}

fn value(stage: &mut Stage, knob: &str) -> f64 {
    stage.find(knob).unwrap().numeric_value().unwrap()
}

/// Acts in the stage's window.
fn in_window(stage: &mut Stage, act: impl FnOnce(&mut Window, &mut App) + 'static) {
    stage.screen(|_, cx| {
        cx.defer(move |cx| {
            let window = cx.windows()[0];
            window
                .update(cx, |_, window, cx| act(window, cx))
                .expect("the stage's window is open");
        });
    });
}

/// Everything here comes before the next frame is drawn.
fn at_once(stage: &mut Stage, events: Vec<PlatformInput>) {
    in_window(stage, |window, cx| {
        for event in events {
            window.dispatch_event(event, cx);
        }
    });
}

fn middle(stage: &mut Stage, knob: &str) -> Point<Pixels> {
    stage.hover(knob);
    stage.find(knob).unwrap().bounds().center()
}

fn press(position: Point<Pixels>) -> PlatformInput {
    PlatformInput::MouseDown(MouseDownEvent {
        position,
        button: MouseButton::Left,
        click_count: 1,
        ..Default::default()
    })
}

/// The hand `steps` above where it took hold; a step is four pixels.
fn pull(from: Point<Pixels>, steps: f32) -> PlatformInput {
    PlatformInput::MouseMove(MouseMoveEvent {
        position: from - point(px(0.), px(4. * steps)),
        pressed_button: Some(MouseButton::Left),
        ..Default::default()
    })
}

fn release(from: Point<Pixels>, steps: f32) -> PlatformInput {
    PlatformInput::MouseUp(MouseUpEvent {
        position: from - point(px(0.), px(4. * steps)),
        button: MouseButton::Left,
        click_count: 1,
        ..Default::default()
    })
}

fn wheel(position: Point<Pixels>, lines: f32) -> PlatformInput {
    PlatformInput::Scroll(ScrollEvent {
        position,
        delta: ScrollDelta::Lines(point(0., lines)),
        ..Default::default()
    })
}

/// Three notches up, 1.5 dB on the LEVEL encoder.
fn roll(stage: &mut Stage, knob: &str) {
    let at = middle(stage, knob);
    at_once(stage, vec![wheel(at, 3.), wheel(at, 3.), wheel(at, 3.)]);
}

/// Another face, without a press.
fn face(stage: &mut Stage, tab: Tab) {
    stage.screen(|screen, cx| screen.view(|view| view.tab = tab, cx));
}

// ---------------------------------------------------------------- between two frames

#[test]
fn a_press_a_turn_and_a_release_in_one_frame_send_the_last_value() {
    let mut stage = on(ready(0.), Tab::Status);
    let at = middle(&mut stage, "gain");
    at_once(
        &mut stage,
        vec![press(at), pull(at, 4.), pull(at, 10.), release(at, 10.)],
    );
    assert_eq!(stage.sent(), [Intent::SetGain(5.)]);

    let mut stage = on(fixture("ready"), Tab::Settings);
    let from = value(&mut stage, "asio-attenuation") as f32;
    let at = middle(&mut stage, "asio-attenuation");
    at_once(&mut stage, vec![press(at), pull(at, 4.), release(at, 4.)]);
    assert_eq!(stage.sent(), [Intent::SetAsioSystemAttenuation(from + 4.)]);
}

#[test]
fn moves_after_the_last_frame_count() {
    let mut stage = on(ready(0.), Tab::Status);
    let at = middle(&mut stage, "gain");
    at_once(&mut stage, vec![press(at), pull(at, 4.)]);
    assert_eq!(value(&mut stage, "gain"), 2.);
    at_once(
        &mut stage,
        vec![pull(at, 7.), pull(at, 6.), release(at, 6.)],
    );
    assert_eq!(stage.sent(), [Intent::SetGain(3.)]);
    // Back at the start in the same frame as the release: nothing is new.
    let mut stage = on(ready(0.), Tab::Status);
    at_once(&mut stage, vec![press(at), pull(at, 4.)]);
    at_once(&mut stage, vec![pull(at, 0.), release(at, 0.)]);
    assert_eq!(stage.sent(), []);
    assert_eq!(value(&mut stage, "gain"), 0.);
}

#[test]
fn every_notch_of_one_frame_counts() {
    let mut stage = on(ready(0.), Tab::Status);
    roll(&mut stage, "gain");
    assert_eq!(value(&mut stage, "gain"), 1.5);
    assert_eq!(stage.sent(), [], "the wheel still runs");
    stage.wait(RESTED);
    assert_eq!(stage.sent(), [Intent::SetGain(1.5)]);
    // Nothing is left of it, not even part of a notch.
    let at = middle(&mut stage, "gain");
    stage.screen(|screen, cx| screen.show(ready(1.5), cx));
    at_once(&mut stage, vec![wheel(at, 0.9)]);
    stage.wait(RESTED);
    at_once(&mut stage, vec![wheel(at, 0.2)]);
    stage.wait(RESTED);
    assert_eq!(value(&mut stage, "gain"), 1.5);
    assert_eq!(stage.sent(), []);
}

/// The value a screen reader gets is the hand's, in words too.
#[test]
fn the_spoken_value_follows_the_hand() {
    let mut stage = on(ready(0.), Tab::Status);
    let at = middle(&mut stage, "gain");
    at_once(&mut stage, vec![press(at), pull(at, 4.), pull(at, 5.)]);
    let knob = stage.find("gain").unwrap();
    assert_eq!(knob.numeric_value(), Some(2.5));
    assert_eq!(knob.value(), Some("2.5 dB"));
    // Across a face with the same knob.
    face(&mut stage, Tab::Profile);
    let knob = stage.find("gain").unwrap();
    assert_eq!(knob.numeric_value(), Some(2.5));
    assert_eq!(knob.value(), Some("2.5 dB"));

    let mut stage = on(fixture("ready"), Tab::Settings);
    let from = value(&mut stage, "asio-attenuation");
    roll(&mut stage, "asio-attenuation");
    let knob = stage.find("asio-attenuation").unwrap();
    assert_eq!(knob.numeric_value(), Some(from + 3.));
    assert_eq!(knob.value(), Some(&*format!("{:.0} dB", from + 3.)));
}

// ---------------------------------------------------------------- the face changes

#[test]
fn the_wheels_value_is_sent_though_the_face_changes_and_never_again() {
    let mut stage = on(ready(0.), Tab::Status);
    roll(&mut stage, "gain");
    stage.click("nav-settings");
    stage.wait(RESTED);
    assert_eq!(stage.sent(), [Intent::SetGain(1.5)]);
    // Whatever the gain has become, the face finds it and leaves it.
    stage.screen(|screen, cx| screen.show(ready(-6.), cx));
    stage.click("nav-status");
    assert_eq!(value(&mut stage, "gain"), -6.);
    stage.wait(RESTED);
    stage.click("nav-profile");
    stage.wait(RESTED);
    assert_eq!(stage.sent(), []);

    // Another face with the knob goes on with the turn.
    stage.click("nav-status");
    roll(&mut stage, "gain");
    stage.click("nav-profile");
    assert_eq!(value(&mut stage, "gain"), -4.5);
    roll(&mut stage, "gain");
    stage.wait(RESTED);
    assert_eq!(stage.sent(), [Intent::SetGain(-3.)]);

    let mut stage = on(fixture("ready"), Tab::Settings);
    let from = value(&mut stage, "asio-attenuation") as f32;
    roll(&mut stage, "asio-attenuation");
    stage.click("nav-status");
    stage.wait(RESTED);
    assert_eq!(stage.sent(), [Intent::SetAsioSystemAttenuation(from + 3.)]);
}

#[test]
fn a_face_that_goes_lets_the_hand_go() {
    let mut stage = on(ready(0.), Tab::Status);
    let at = middle(&mut stage, "gain");
    at_once(&mut stage, vec![press(at), pull(at, 4.)]);
    face(&mut stage, Tab::Upmix);
    assert_eq!(stage.sent(), [Intent::SetGain(2.)]);
    stage.screen(|screen, cx| screen.show(ready(2.), cx));
    face(&mut stage, Tab::Status);
    at_once(&mut stage, vec![pull(at, 8.), release(at, 8.)]);
    assert_eq!(value(&mut stage, "gain"), 2.);
    assert_eq!(stage.sent(), []);

    // So does a knob that goes dead under it.
    let mut stage = on(fixture("ready"), Tab::Settings);
    let from = value(&mut stage, "asio-attenuation") as f32;
    let at = middle(&mut stage, "asio-attenuation");
    at_once(&mut stage, vec![press(at), pull(at, 3.)]);
    stage.screen(|screen, cx| screen.show(fixture("ready-asio-off"), cx));
    assert_eq!(stage.sent(), [Intent::SetAsioSystemAttenuation(from + 3.)]);

    // The box takes no gain while it quits.
    let mut stage = on(ready(2.), Tab::Status);
    let at = middle(&mut stage, "gain");
    at_once(&mut stage, vec![press(at), pull(at, 4.)]);
    let mut quit = ready(2.);
    quit.phase = Phase::Quit;
    stage.screen(|screen, cx| screen.show(quit, cx));
    stage.screen(|screen, cx| screen.show(ready(2.), cx));
    assert_eq!(value(&mut stage, "gain"), 2.);
    assert_eq!(stage.sent(), []);
}

/// Holds the skin's view until it is let go of, as the app's root view does
/// when another skin takes over and a window does when it closes.
struct Host(Option<AnyView>);

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().children(self.0.clone())
    }
}

fn hosted(snapshot: Snapshot) -> (Stage, Entity<Host>) {
    let kept = Rc::new(RefCell::new(None));
    let host = kept.clone();
    let stage = Stage::open(Scene::new(snapshot), move |screen, window, cx| {
        let view = skin_pedal::view(screen, window, cx);
        let view = cx.new(|_| Host(Some(view)));
        *host.borrow_mut() = Some(view.clone());
        view.into()
    });
    let host = kept.take().unwrap();
    (stage, host)
}

fn let_go(stage: &mut Stage, host: &Entity<Host>) {
    let host = host.clone();
    in_window(stage, move |_, cx| {
        host.update(cx, |host, cx| {
            host.0 = None;
            cx.notify();
        });
    });
    // The last frame is gone with the next one.
    stage.settle();
}

#[test]
fn a_view_that_goes_sends_what_its_knob_showed() {
    let (mut stage, host) = hosted(ready(0.));
    roll(&mut stage, "gain");
    let_go(&mut stage, &host);
    assert_eq!(stage.sent(), [Intent::SetGain(1.5)]);
    stage.wait(RESTED);
    assert_eq!(stage.sent(), []);

    let (mut stage, host) = hosted(ready(0.));
    let at = middle(&mut stage, "gain");
    at_once(&mut stage, vec![press(at), pull(at, 4.)]);
    let_go(&mut stage, &host);
    assert_eq!(stage.sent(), [Intent::SetGain(2.)]);

    // Another intent is in flight just then.
    let (mut stage, host) = hosted(ready(0.));
    roll(&mut stage, "gain");
    stage.click("power");
    let_go(&mut stage, &host);
    assert_eq!(stage.sent(), [Intent::Enable]);
    stage.screen(|screen, cx| screen.show(ready(0.), cx));
    assert_eq!(stage.sent(), [Intent::SetGain(1.5)]);
    stage.screen(|screen, cx| screen.show(ready(1.5), cx));
    stage.screen(|screen, cx| screen.show(ready(-6.), cx));
    assert_eq!(stage.sent(), []);
}

/// The app's window closes; the screen stays with the tray.
#[test]
fn a_window_that_closes_sends_what_its_knob_showed() {
    let mut stage = on(ready(0.), Tab::Status);
    let at = middle(&mut stage, "gain");
    let opened: Rc<RefCell<Option<AnyWindowHandle>>> = Rc::default();
    let keep = opened.clone();
    stage.screen(|_, cx| {
        let screen = cx.entity();
        let area = Bounds::new(point(px(0.), px(0.)), size(px(1280.), px(800.)));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(area)),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, move |window, cx| {
            *keep.borrow_mut() = Some(window.window_handle());
            let view = skin_pedal::view(screen, window, cx);
            cx.new(|_| Host(Some(view)))
        })
        .detach();
    });
    let window = opened.take().expect("the second window opens");
    let act = |stage: &mut Stage, act: fn(&mut Window, &mut App, Point<Pixels>)| {
        stage.screen(|_, cx| {
            cx.defer(move |cx| {
                window
                    .update(cx, |_, window, cx| act(window, cx, at))
                    .unwrap();
            });
        });
    };
    act(&mut stage, |window, cx, at| {
        window.pointer_move(at, None, cx);
        window.dispatch_event(wheel(at, 3.), cx);
    });
    act(&mut stage, |window, _, _| window.remove_window());
    assert_eq!(stage.sent(), [Intent::SetGain(0.5)]);
}

// ---------------------------------------------------------------- the keyboard

#[test]
fn the_keyboard_that_leaves_a_knob_ends_its_turn() {
    let mut stage = on(ready(0.), Tab::Status);
    stage.focus("gain");
    in_window(&mut stage, |window, cx| {
        window.key_down("up", false, cx);
        window.key_down("up", true, cx);
        window.key_down("up", true, cx);
    });
    assert_eq!(value(&mut stage, "gain"), 1.5);
    assert_eq!(stage.sent(), [], "the key is still down");
    stage.press("tab");
    stage.settle();
    assert_eq!(stage.sent(), [Intent::SetGain(1.5)]);

    // The key comes up in another window.
    let mut stage = on(ready(0.), Tab::Status);
    stage.focus("gain");
    in_window(&mut stage, |window, cx| {
        window.activate_window();
        window.key_down("up", false, cx);
    });
    assert_eq!(stage.sent(), []);
    stage.screen(|_, cx| {
        cx.open_window(WindowOptions::default(), |window, cx| {
            window.activate_window();
            cx.new(|_| Host(None))
        })
        .detach();
    });
    assert_eq!(stage.sent(), [Intent::SetGain(0.5)]);
}

// ---------------------------------------------------------------- the snapshot

#[test]
fn a_snapshot_does_not_move_a_knob_that_is_held() {
    // Held and not turned: it stays, and nothing is sent.
    let mut stage = on(ready(0.), Tab::Status);
    let at = middle(&mut stage, "gain");
    at_once(&mut stage, vec![press(at)]);
    stage.screen(|screen, cx| screen.show(ready(-6.), cx));
    assert_eq!(value(&mut stage, "gain"), 0.);
    at_once(&mut stage, vec![release(at, 0.)]);
    assert_eq!(stage.sent(), []);
    assert_eq!(value(&mut stage, "gain"), -6.);

    // Turned: it goes on from where it is.
    at_once(&mut stage, vec![press(at), pull(at, 4.)]);
    stage.screen(|screen, cx| screen.show(ready(3.), cx));
    assert_eq!(value(&mut stage, "gain"), -4.);
    at_once(&mut stage, vec![pull(at, 5.)]);
    assert_eq!(value(&mut stage, "gain"), -3.5);
    at_once(&mut stage, vec![release(at, 5.)]);
    assert_eq!(stage.sent(), [Intent::SetGain(-3.5)]);
}

#[test]
fn a_value_waits_for_the_intent_in_flight() {
    let mut stage = on(ready(0.), Tab::Status);
    roll(&mut stage, "gain");
    stage.click("power");
    stage.wait(RESTED);
    assert_eq!(stage.sent(), [Intent::Enable]);
    assert_eq!(value(&mut stage, "gain"), 1.5);
    // Its answer is there, and another face.
    stage.click("nav-settings");
    let mut running = ready(0.);
    running.phase = Phase::Running;
    stage.screen(|screen, cx| screen.show(running, cx));
    assert_eq!(stage.sent(), [Intent::SetGain(1.5)]);
    stage.wait(Duration::from_secs(2));
    assert_eq!(stage.sent(), []);
}

#[test]
fn a_refused_value_is_not_kept() {
    let mut stage = on(ready(0.), Tab::Status);
    stage.refuse(UserError {
        message: "거절했습니다.".into(),
        next: NextAction::None,
    });
    roll(&mut stage, "gain");
    stage.wait(RESTED);
    assert_eq!(stage.sent(), [Intent::SetGain(1.5)]);
    stage.wait(Duration::from_secs(1));
    assert_eq!(value(&mut stage, "gain"), 0.);
    stage.click("nav-profile");
    stage.wait(RESTED);
    assert_eq!(value(&mut stage, "gain"), 0.);
    assert_eq!(stage.sent(), []);
}
