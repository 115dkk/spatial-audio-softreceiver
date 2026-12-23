#![forbid(unsafe_code)]

//! The places another skin lays its own parts in (ADR 0047).

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, Window, div, px};
use screen_kit::stage::{Scene, Stage};
use screen_kit::{Frame, Scheme, print};
use skin_console::{Palette, Trim};
use ssr_types::app::{Intent, Language, Skin};

struct Sample {
    asking: Rc<Cell<bool>>,
}

fn part(id: &'static str) -> Option<AnyElement> {
    Some(
        div()
            .id(id)
            .test_support()
            .flex_none()
            .min_w(px(20.))
            .h(px(20.))
            .child(print(id).quiet())
            .into_any_element(),
    )
}

impl Trim for Sample {
    fn palette(&self, scheme: Scheme) -> Palette {
        let mut palette = Palette::of(scheme);
        palette.here = palette.lanes[2];
        palette.search_edge = palette.lanes[1].into();
        palette
    }
    fn beside_brand(&self, _: &Frame, short: bool) -> Option<AnyElement> {
        if short { None } else { part("beside-brand") }
    }
    fn under_brand(&self, _: &Frame, _: &mut Window, _: &mut App) -> Option<AnyElement> {
        part("under-brand")
    }
    fn over_engine_card(
        &self,
        _: &Frame,
        short: bool,
        _: &mut Window,
        _: &mut App,
    ) -> Option<AnyElement> {
        part(if short { "small-card" } else { "whole-card" })
    }
    fn header_extras(&self, _: &Frame, _: &mut Window, _: &mut App) -> Option<AnyElement> {
        part("header-extras")
    }
    fn under_header(&self, _: &Frame, _: &mut Window, _: &mut App) -> Option<AnyElement> {
        part("under-header")
    }
    fn search_width(&self, _: &Frame) -> Pixels {
        px(300.)
    }
    fn search_edge(&self, _: &Frame) -> Option<AnyElement> {
        let edge = div().absolute().inset_0().children(part("search-edge"));
        Some(edge.into_any_element())
    }
    fn behind_page(&self, _: &Frame) -> Option<AnyElement> {
        part("behind-page")
    }
    fn chip(&self, handle: &str, _: &Frame) -> Option<AnyElement> {
        match handle {
            "nav-upmix" => part("chip-page"),
            "outputs-toggle" => part("chip-button"),
            _ => None,
        }
    }
    fn overlay(&self, _: &Frame, _: &mut Window, _: &mut App) -> Option<AnyElement> {
        part("overlay")
    }
    fn is_asking(&self, _: &App) -> bool {
        self.asking.get()
    }
}

#[test]
fn every_part_has_its_place_and_the_console_works_as_before() {
    let asking = Rc::new(Cell::new(false));
    let trim = Rc::new(Sample {
        asking: asking.clone(),
    });
    let scene = Scene::fixture("ready", Language::Ko, Skin::Playground).size(1280., 3600.);
    let mut stage = Stage::open(scene, |screen, window, cx| {
        skin_console::view_with(screen, trim, window, cx)
    });
    for handle in [
        "beside-brand",
        "under-brand",
        "whole-card",
        "header-extras",
        "under-header",
        "search-edge",
        "behind-page",
        "chip-page",
        "chip-button",
        "overlay",
    ] {
        assert!(stage.shows(handle), "{handle}");
    }
    let search = stage.find("cn-palette").unwrap().bounds();
    assert_eq!(search.size.width, px(302.), "as wide as asked, in its edge");
    asking.set(true);
    stage.press("ctrl-k");
    assert!(stage.find("cn-finder").is_none());
    asking.set(false);
    stage.press("ctrl-k");
    assert!(stage.shows("cn-finder"));
    stage.press("escape");
    stage.click("power");
    assert_eq!(stage.sent(), [Intent::Enable]);
}

#[test]
fn a_low_or_narrow_window_has_less_of_it() {
    let trim = || {
        Rc::new(Sample {
            asking: Rc::default(),
        })
    };
    let open = |width, height| {
        let scene = Scene::fixture("ready", Language::Ko, Skin::Playground).size(width, height);
        Stage::open(scene, |screen, window, cx| {
            skin_console::view_with(screen, trim(), window, cx)
        })
    };
    let mut low = open(1280., 800.);
    assert!(low.shows("small-card") && !low.shows("beside-brand"));
    // The card takes the engine's lines, and not the pages, where there is
    // no room for all of them.
    let mut tight = open(960., 640.);
    assert!(tight.find("computer").is_none() && tight.shows("nav-settings"));
    let plain = Scene::fixture("ready", Language::Ko, Skin::Console).size(960., 640.);
    let mut plain = Stage::open(plain, skin_console::view);
    assert!(plain.shows("computer") && plain.shows("nav-settings"));
    let mut narrow = open(720., 480.);
    assert!(narrow.shows("under-header") && !narrow.shows("header-extras"));
}
