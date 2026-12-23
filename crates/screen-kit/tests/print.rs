#![forbid(unsafe_code)]

//! Text that comes from outside, such as a path or a device's name, can be
//! anything.

use gpui_kit::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Entity, Render, Window, div, px};
use screen_kit::stage::{Scene, Stage};
use screen_kit::{Frame, Screen, fonts, print};
use ssr_types::app::{Language, Skin};

struct Page(Entity<Screen>, fn() -> AnyElement);

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = Frame::new(&self.0, window, cx);
        div()
            .size_full()
            .font_family(fonts::PLEX)
            .text_size(px(15.))
            .child((self.1)())
    }
}

/// The lines a page of this lays out.
fn heard(page: fn() -> AnyElement) -> Vec<String> {
    let scene = Scene::fixture("ready", Language::Ko, Skin::Standard);
    let stage = Stage::open(scene, |screen, _, cx| cx.new(|_| Page(screen, page)).into());
    stage.heard()
}

#[test]
fn a_very_long_text_is_laid_out_once_not_once_per_letter() {
    let heard = heard(|| {
        let path = "C:\\아주\\긴 폴더이름".repeat(1000);
        div()
            .flex()
            .child(div().w(px(200.)).child(print(path.clone()).one_line()))
            .child(div().w(px(200.)).child(print(path).at_most(3)))
            .into_any_element()
    });
    // The whole, the parts that are shown, the ellipsis and little else.
    assert!(heard.len() < 20, "{} layouts", heard.len());
    assert!(
        heard
            .iter()
            .any(|it| it.starts_with("C:\\아주") && it.ends_with('…'))
    );
}

#[test]
fn a_line_is_never_cut_inside_a_letter() {
    const ASTRONAUT: &str = "👩\u{200d}🚀";
    const ACCENTED: &str = "e\u{301}";
    let heard = heard(|| {
        let words = ASTRONAUT.repeat(20) + &ACCENTED.repeat(60);
        div()
            .child(div().w(px(90.)).child(print(words.clone())))
            .child(div().w(px(90.)).child(print(words).one_line()))
            .into_any_element()
    });
    assert!(heard.len() > 3);
    for line in heard {
        let rest = line.replace(ASTRONAUT, "").replace(ACCENTED, "");
        assert!(rest.is_empty() || rest == "…", "{line:?}");
    }
}

#[test]
fn lines_of_their_own_keep_their_own_in_the_narrowest_room() {
    let heard = heard(|| {
        div()
            .flex()
            .w(px(10.))
            .child(div().child(print("첫 줄\n둘째 줄")))
            .child(div().child(print("하나\n둘").at_most(1)))
            .child(div().w(px(0.)).child(print("")))
            .into_any_element()
    });
    assert!(heard.iter().all(|it| !it.contains('\n')));
    assert!(heard.iter().any(|it| it == "둘째"));
}

/// On every system: GPUI leaves it out on Windows unless it is told to.
#[test]
fn letters_that_ask_for_it_stand_closer() {
    let page = || {
        let row = |id: &'static str, texts: Vec<&'static str>| {
            div()
                .id(id)
                .test_support()
                .flex()
                .children(texts.into_iter().map(print))
        };
        div()
            .flex()
            .flex_col()
            .items_start()
            .text_size(px(100.))
            .child(row("word", vec!["AVAVAV"]))
            .child(row("letters", vec!["A", "V", "A", "V", "A", "V"]))
            .child(div().id("gpui").test_support().child("AVAVAV"))
            .into_any_element()
    };
    let scene = Scene::fixture("ready", Language::En, Skin::Standard);
    let mut stage = Stage::open(scene, |screen, _, cx| cx.new(|_| Page(screen, page)).into());
    let mut width = |id| f32::from(stage.find(id).unwrap().bounds().size.width);
    let (word, letters) = (width("word"), width("letters"));
    assert!(word < letters - 10., "{word} and {letters}");
    let without = width("gpui");
    if cfg!(windows) {
        assert!(
            word < without - 10.,
            "GPUI does it by itself now ({word} and {without}): drop fonts::kerned"
        );
    } else {
        assert!((word - without).abs() < 1., "{word} and {without}");
    }
}
