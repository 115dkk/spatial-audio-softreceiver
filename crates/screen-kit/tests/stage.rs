#![forbid(unsafe_code)]

use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, App, Context, Entity, FontWeight, Render, Window, div, linear_color_stop,
    linear_gradient, px, rgb,
};
use screen_kit::stage::{Asked, Scene, Stage, is_emoji};
use screen_kit::{Frame, Lip, Screen, art, fonts, print};
use ssr_types::app::{Intent, Language, NextAction, Skin, UserError};

const SENTENCE: &str = "이 채널 수에 맞는 스피커 위치가 정해져 있지 않습니다.";

struct Sample(Entity<Screen>);

impl Render for Sample {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = Frame::new(&self.0, window, cx);
        div()
            .size_full()
            .p(px(24.))
            .flex()
            .flex_col()
            .gap(px(16.))
            .font_family(fonts::PLEX)
            .text_size(px(15.))
            .bg(rgb(0xffffff))
            .text_color(rgb(0x1c1c1b))
            .child(div().w(px(150.)).child(print(SENTENCE)))
            .child(div().w(px(150.)).child(print(SENTENCE).at_most(2)))
            .child(div().w(px(260.)).child(print(SENTENCE).balance()))
            .child(
                Button::new("power")
                    .accessibility_label(frame.t.common.turn_on)
                    .disabled(frame.busy())
                    .on_click(frame.sends(Intent::Enable))
                    .w(px(120.))
                    .h(px(36.))
                    .border_1()
                    .child(print(frame.t.common.turn_on).quiet()),
            )
            .child(
                div()
                    .relative()
                    .w(px(500.))
                    .h(px(120.))
                    .rounded(px(24.))
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(rgb(0xdfe1e2), 0.),
                        linear_color_stop(rgb(0xc4c7c9), 1.),
                    ))
                    .child(art(GRAIN, px(120.), px(120.)).tiled(px(24.)))
                    .child(div().p(px(24.)).font_weight(FontWeight::SEMIBOLD).child(
                        print("SPATIAL 볼륨").tracking(px(3.)).lip(Lip {
                            color: gpui_kit::white(),
                            offset: px(1.),
                        }),
                    )),
            )
            .children(
                frame
                    .errors
                    .iter()
                    .map(|band| print(band.error.message.clone())),
            )
    }
}

const GRAIN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120"><filter id="n" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" stitchTiles="stitch"/><feColorMatrix values="0 0 0 0 .1 0 0 0 0 .1 0 0 0 0 .1 0 0 0 .9 -.3"/></filter><rect width="120" height="120" filter="url(#n)"/></svg>"##;

fn sample(screen: Entity<Screen>, _: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        cx.observe(&screen, |_, _, cx| cx.notify()).detach();
        Sample(screen)
    })
    .into()
}

fn stage() -> Stage {
    Stage::open(
        Scene::fixture("ready", Language::Ko, Skin::Standard),
        sample,
    )
}

#[test]
fn a_control_sends_and_a_refusal_is_told() {
    let mut stage = stage();
    stage.refuse(UserError {
        message: "거절했습니다.".to_owned(),
        next: NextAction::None,
    });
    stage.click("power");
    assert_eq!(stage.sent(), [Intent::Enable]);
    assert!(stage.says("거절했습니다."));
    assert_eq!(stage.find("power").unwrap().disabled(), Some(true));
    stage.wait(std::time::Duration::from_secs(1));
    assert_ne!(stage.find("power").unwrap().disabled(), Some(true));

    stage.focus("power");
    stage.press("enter");
    assert_eq!(stage.asked(), [Asked::Intent(Intent::Enable)]);
}

#[test]
fn a_held_intent_keeps_the_control_busy() {
    let mut stage = Stage::open(
        Scene::fixture("ready", Language::Ko, Skin::Standard).hold(),
        sample,
    );
    stage.click("power");
    stage.wait(std::time::Duration::from_secs(5));
    assert_eq!(stage.find("power").unwrap().disabled(), Some(true));
    stage.click_at(60., 60.);
    assert_eq!(stage.sent(), [Intent::Enable]);
}

#[test]
fn no_korean_word_is_split_over_two_lines() {
    let stage = stage();
    let words: Vec<&str> = SENTENCE.split(' ').collect();
    for line in stage.heard() {
        if !SENTENCE.contains(&line) || line.is_empty() {
            continue;
        }
        for part in line.split(' ').filter(|part| !part.is_empty()) {
            assert!(words.contains(&part), "{line:?} splits a word");
        }
    }
    assert!(!is_emoji('가') && is_emoji('🚀'));
}

#[test]
fn a_picture_is_taken_where_there_is_a_vulkan_driver() {
    let mut stage = stage();
    match stage.picture() {
        Ok(picture) => {
            assert_eq!((picture.width(), picture.height()), (1280, 800));
            if let Some(path) = std::env::var_os("SSR_STAGE_PICTURE") {
                picture.save(path).unwrap();
            }
        }
        Err(error) => eprintln!("no picture: {error}"),
    }
}

/// The gallery opens more than a thousand in one process.
#[cfg(target_os = "linux")]
#[test]
fn a_stage_leaves_no_files_open() {
    let open_files = || std::fs::read_dir("/proc/self/fd").unwrap().count();
    let _ = stage().picture();
    // Other tests open files of their own meanwhile, but not this many.
    let before = open_files();
    for _ in 0..12 {
        let _ = stage().picture();
    }
    assert!(open_files() < before + 60, "{before} -> {}", open_files());
}
