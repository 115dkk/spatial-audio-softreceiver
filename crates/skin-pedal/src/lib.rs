#![forbid(unsafe_code)]

//! The pedal skin: the window is one effects pedal of today (ADR 0046).
//!
//! Every function has its own face on the same box (status, profile, upmix,
//! settings, setup, quit), and everything on it is a part of the box: jacks,
//! LEDs, knobs, switches, keys and print. This file keeps only what is seen
//! and never saved: a knob's turn, the open app row, whether the manual is
//! printed, and the hand on the plate.

mod bands;
mod channel;
mod controls;
mod frame;
mod map;
mod materials;
mod numbers;
mod output;
mod parts;
mod profile;
mod rails;
mod routing;
mod scope;
mod settings;
mod setup;
mod status;
mod theme;
mod turn;
mod upmix;

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, App, Context, Entity, FocusHandle, KeyDownEvent, Pixels, Render, ScrollHandle, Task,
    Window, px,
};
use screen_kit::{Frame, Screen};
use screen_model::Tab;
use screen_model::map::BelowLegend;
use ssr_types::app::Phase;

use crate::scope::{Held, Scope};
use crate::turn::{Dial, Turn};

/// The skin's view of `screen`, for the app's root view and the stage.
pub fn view(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| {
        cx.observe(&screen, |pedal: &mut Pedal, _, cx| {
            pedal.flush(cx);
            cx.notify();
        })
        .detach();
        // A key or a button that comes up now is another window's.
        cx.observe_window_activation(window, |pedal, window, cx| {
            if !window.is_window_active() {
                for dial in Dial::ALL {
                    pedal.let_go(dial, cx);
                }
            }
        })
        .detach();
        cx.on_release(Pedal::leave).detach();
        Pedal {
            screen,
            picking: None,
            gain: Turn::default(),
            attenuation: Turn::default(),
            manual: false,
            cues: (false, false),
            taken: None,
            glide: None,
            plate: cx.focus_handle().tab_stop(false),
            arrows: [cx.focus_handle(), cx.focus_handle()],
            reached: None,
            below: BelowLegend::default(),
        }
    })
    .into()
}

#[derive(Debug)]
struct Pedal {
    screen: Entity<Screen>,
    /// The lane whose row of apps stands open.
    picking: Option<u16>,
    /// The LEVEL encoder's turn, and the ASIO attenuation knob's.
    gain: Turn,
    attenuation: Turn,
    /// The manual key is lit. A new window's is dark.
    manual: bool,
    /// There is more of the face above, and below.
    cues: (bool, bool),
    /// Where the hand took the plate, and how far it had run then.
    taken: Option<(Pixels, Pixels)>,
    /// The plate running after an arrow key was pressed.
    glide: Option<Task<()>>,
    /// The keyboard on the plate itself.
    plate: FocusHandle,
    /// The arrow keys up and down.
    arrows: [FocusHandle; 2],
    /// The control the keyboard came to last.
    reached: Option<FocusHandle>,
    /// A sound below the ears was on the map, so its mark is explained.
    below: BelowLegend,
}

impl Pedal {
    /// Whether the map's legend has the mark for what lies below the ears.
    fn below(&mut self, scope: &Scope) -> bool {
        let scene = scope.engine.as_deref().map_or(&[][..], |it| &it.scene);
        self.below.show_below(&[], scene)
    }

    /// Whether the face runs on past its top and its foot.
    fn reach(page: &ScrollHandle) -> (bool, bool) {
        let (top, most) = (-page.offset().y, page.max_offset().y);
        (top > px(1.), top < most - px(1.))
    }

    /// The keyboard is on `handle`; says whether it has just come.
    fn reached(&mut self, handle: &FocusHandle) -> bool {
        let new = self.reached.as_ref() != Some(handle);
        if new {
            self.reached = Some(handle.clone());
        }
        new
    }

    /// Runs the face most of its window's height up or down (법칙 11).
    fn turn(&mut self, up: bool, window: &Window, cx: &mut Context<Self>) {
        let page = self.screen.read(cx).page().clone();
        let by = page.bounds().size.height * 0.8;
        let from = page.offset().y;
        let to = (if up { from + by } else { from - by }).clamp(-page.max_offset().y, px(0.));
        let put = move |page: &ScrollHandle, y: Pixels| {
            let mut offset = page.offset();
            offset.y = y;
            page.set_offset(offset);
        };
        if cx.reduce_motion() {
            put(&page, to);
            cx.notify();
            return;
        }
        const STEPS: u32 = 14;
        self.glide = Some(cx.spawn_in(window, async move |pedal, cx| {
            for step in 1..=STEPS {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let share = 1. - (1. - step as f32 / STEPS as f32).powi(3);
                let moved = pedal.update(cx, |_, cx| {
                    put(&page, from + (to - from) * share);
                    cx.notify();
                });
                if moved.is_err() {
                    return;
                }
            }
        }));
    }

    /// The keyboard is somewhere on the box from the start, and goes back to
    /// the plate from an arrow key that went dark, so the page keys always
    /// turn the face.
    fn hold(&self, window: &mut Window, cx: &mut Context<Self>) {
        let dark = [!self.cues.0, !self.cues.1];
        let lost = self
            .arrows
            .iter()
            .zip(dark)
            .any(|(arrow, dark)| dark && arrow.is_focused(window));
        if lost || window.focused(cx).is_none() {
            let plate = self.plate.clone();
            window.defer(cx, move |window, cx| window.focus(&plate, cx));
        }
    }

    /// The keys that move the plate, where the part under the keyboard has
    /// no use for them.
    fn key(&mut self, event: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let page = self.screen.read(cx).page().clone();
        let bare = self.plate.is_focused(window);
        let mut offset = page.offset();
        let most = page.max_offset().y;
        offset.y = match event.keystroke.key.as_str() {
            "pageup" => return self.turn(true, window, cx),
            "pagedown" => return self.turn(false, window, cx),
            "up" if bare => offset.y + px(40.),
            "down" if bare => offset.y - px(40.),
            "home" if bare => px(0.),
            "end" if bare => -most,
            _ => return,
        }
        .clamp(-most, px(0.));
        page.set_offset(offset);
        cx.notify();
    }
}

impl Render for Pedal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = Frame::new(&self.screen, window, cx);
        self.cues = Self::reach(&frame.page);
        self.hold(window, cx);
        let held = Held {
            picking: self.picking,
            gain: self.gain.shown(),
            attenuation: self.attenuation.shown(),
        };
        let scope = Scope::new(frame, self.manual, held, cx.weak_entity(), window, cx);
        // The box's parts that offer an intent first, then the face, then
        // the bands, which leave out what the box or the face offers.
        let power = rails::power(&scope);
        let (body, tab) = match (&scope.snapshot.phase, scope.view.tab) {
            (Phase::Setup(step), _) => (setup::setup(&scope, *step), None),
            (Phase::Quit, _) => (setup::quit(&scope), None),
            (_, tab) => {
                let body = match tab {
                    Tab::Status => status::status(&scope, self.below(&scope)),
                    Tab::Profile => profile::profile(&scope, self.below(&scope)),
                    Tab::Upmix => upmix::upmix(&scope),
                    Tab::Settings => settings::settings(&scope),
                };
                (body, Some(tab))
            }
        };
        // A knob that is not on the face or is dead there hears no release.
        for dial in Dial::ALL {
            if self.dial(dial).runs() && !scope.offers(&dial.intent(0.)) {
                cx.defer_in(window, move |pedal, _, cx| pedal.let_go(dial, cx));
            }
        }
        let face = frame::Face { body, tab };
        frame::enclosure(&scope, self, power, face)
    }
}
