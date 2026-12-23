#![forbid(unsafe_code)]

//! The lights that follow the sound keep the meters' pace while the page
//! under them keeps its last drawing (ADR 0048).

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, Context, Entity, PlatformInput, ScrollDelta, ScrollEvent, StyleRefinement, Window,
    div, point, px,
};
use screen_kit::Screen;
use screen_kit::stage::{Scene, Stage};
use ssr_types::app::{Language, Skin};

/// The app's root view, as far as this goes.
struct Root {
    page: AnyView,
    screen: Entity<Screen>,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let live = self.screen.read(cx).live().clone();
        live.update(cx, |live, _| live.over(false));
        let whole = StyleRefinement::default().size_full();
        div()
            .size_full()
            .relative()
            .child(self.page.clone().cached(whole))
            .child(live)
    }
}

fn stage(scene: Scene) -> Stage {
    Stage::open(scene, |screen, window, cx| {
        let page = skin_pedal::view(screen.clone(), window, cx);
        cx.new(|_| Root { page, screen }).into()
    })
}

/// The rails' shadow falls on the lights too (법칙 11), though they are
/// painted over the page that has it.
#[test]
fn a_light_that_runs_under_a_rail_is_in_its_shadow() {
    let scene = Scene::fixture("running", Language::Ko, Skin::Pedal);
    let mut stage = stage(scene.size(720., 480.));
    let Ok(picture) = stage.picture() else { return };
    let jack = stage.find("jack-0").unwrap().bounds();
    let foot = f32::from(stage.find("page").unwrap().bounds().bottom()) as u32;
    let x = f32::from(jack.left()) as u32 + 10;
    let lit: Vec<u8> = (foot / 2..foot)
        .map(|y| picture.get_pixel(x, y).0.map(i32::from))
        .filter(|[r, _, b, _]| b - r > 40)
        .map(|[_, _, b, _]| b as u8)
        .collect();
    let open = *lit.iter().max().expect("the game input sounds");
    let last = *lit.last().unwrap();
    assert!(last < open - 25, "{last} by the rail, {open} in the open");
}

#[test]
fn a_bar_graph_follows_every_status() {
    let scene = Scene::fixture("running", Language::Ko, Skin::Pedal);
    let mut engine = scene.snapshot.engine.clone().expect("it runs");
    engine.scene.retain(|object| object.lane == 0);
    let mut stage = stage(scene);
    // No Vulkan driver, nothing to look at.
    if stage.last_picture().is_err() {
        return;
    }
    let mut last = None;
    for beat in 0..4 {
        for object in &mut engine.scene {
            object.level_dbfs = -50. + 12. * beat as f32;
        }
        stage.act(|screen, cx| screen.meter(engine.clone(), cx));
        let now = stage.last_picture().unwrap();
        // Lit lenses of the game input's bar graph, down its middle.
        let bar = stage.find("jack-0").unwrap().bounds();
        let (x, top) = (f32::from(bar.left()) as u32 + 10, bar.bottom());
        let lit = (f32::from(top) as u32..now.height())
            .filter(|y| {
                let [r, g, b, _] = now.get_pixel(x, *y).0.map(i32::from);
                b > 200 && b > r.max(g) + 40
            })
            .count();
        if let Some(last) = last {
            assert!(lit > last + 10, "status {beat}: {lit} after {last}");
        }
        last = Some(lit);
    }
}

/// The page keeps its last drawing under the lights: turned by the wheel,
/// both have to move, and the lights with the rails' shadow on them.
#[test]
fn the_lights_run_with_the_plate() {
    let scene = Scene::fixture("running", Language::Ko, Skin::Pedal);
    let mut stage = stage(scene.size(720., 480.));
    if stage.last_picture().is_err() {
        return;
    }
    let position = stage.find("page").unwrap().bounds().center();
    let mut before = stage.last_picture().unwrap();
    for _ in 0..4 {
        stage.act(move |_, cx| {
            cx.defer(move |cx| {
                let event = ScrollEvent {
                    position,
                    delta: ScrollDelta::Pixels(point(px(0.), px(-60.))),
                    ..Default::default()
                };
                cx.windows()[0]
                    .update(cx, |_, window, cx| {
                        window.dispatch_event(PlatformInput::Scroll(event), cx);
                    })
                    .unwrap();
            });
        });
        // The arrow keys at the face's edge follow a frame later.
        stage.act(|_, _| {});
        let now = stage.last_picture().unwrap();
        assert!(now != before, "the plate stands still");
        assert!(now == stage.picture().unwrap(), "a whole drawing differs");
        before = now;
    }
}
