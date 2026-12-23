//! What every face and part gets for one frame: the kit's [`Frame`], the
//! palette, the one scale all lengths go through (법칙 11), and the few
//! things the box itself remembers.

use std::cell::Cell;
use std::ops::Deref;
use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Context, Div, FocusHandle, Pixels, Role, SharedString,
    Stateful, WeakEntity, Window, div, px, transparent_black,
};
use screen_kit::{Announce, Frame, Lip, print};

use crate::Pedal;
use crate::theme::{ALUMINIUM, DARK_METAL, Palette};
use crate::turn::Dial;

/// The window every part is drawn for. A larger one scales the parts up.
const DESIGN: (f32, f32) = (1280., 800.);
/// At most this much larger.
const MOST: f32 = 1.5;
/// The scale moves in these steps, so dragging the window's edge does not
/// make a new raster of every part for every pixel.
const NOTCH: f32 = 0.05;

/// How much room the window gives the parts (법칙 11): they move, and then
/// the face runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Room {
    /// Under 760 wide.
    Narrow,
    /// Under 1180 wide: the three stages of the sound do not fit side by side.
    Middle,
    Wide,
}

#[derive(Clone, Debug)]
pub(crate) struct Scope {
    pub frame: Frame,
    pub palette: &'static Palette,
    pub k: f32,
    pub room: Room,
    /// The window's own size.
    pub size: (f32, f32),
    /// The manual key is lit: the faces print what their parts are for (법칙 5).
    pub manual: bool,
    /// The box's own state.
    pub pedal: WeakEntity<Pedal>,
    pub held: Held,
    /// Motion is reduced: lights stay and parts jump to their stops.
    pub still: bool,
    /// Numbers the spoken words of a frame.
    spoken: Rc<Cell<usize>>,
}

/// What is only seen, copied out of the view for one frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Held {
    /// The lane whose row of apps stands open.
    pub picking: Option<u16>,
    /// The LEVEL encoder's value while it turns.
    pub gain: Option<f32>,
    /// The ASIO attenuation knob's while it turns.
    pub attenuation: Option<f32>,
}

impl Held {
    pub(crate) fn turned(&self, dial: Dial) -> Option<f32> {
        match dial {
            Dial::Gain => self.gain,
            Dial::Attenuation => self.attenuation,
        }
    }
}

impl Deref for Scope {
    type Target = Frame;

    fn deref(&self) -> &Frame {
        &self.frame
    }
}

/// The scale for a window this large.
pub(crate) fn scale(width: f32, height: f32) -> f32 {
    let whole = (width / DESIGN.0).min(height / DESIGN.1).clamp(1., MOST);
    // A hair more, so 1.05 does not come out as the notch below it.
    ((whole / NOTCH + 1e-3).floor() * NOTCH * 100.).round() / 100.
}

impl Scope {
    pub(crate) fn new(
        frame: Frame,
        manual: bool,
        held: Held,
        pedal: WeakEntity<Pedal>,
        window: &Window,
        cx: &App,
    ) -> Self {
        let size = window.viewport_size();
        let (width, height) = (f32::from(size.width), f32::from(size.height));
        Self {
            palette: if frame.dark() {
                &DARK_METAL
            } else {
                &ALUMINIUM
            },
            frame,
            k: scale(width, height),
            room: match width {
                ..760. => Room::Narrow,
                760. ..1180. => Room::Middle,
                _ => Room::Wide,
            },
            size: (width, height),
            manual,
            pedal,
            held,
            still: cx.reduce_motion(),
            spoken: Rc::default(),
        }
    }

    /// What a knob shows: where it is turned to, or the value that stands.
    pub(crate) fn dialled(&self, dial: Dial) -> f32 {
        let turned = self.held.turned(dial);
        turned.unwrap_or_else(|| dial.settled(&self.frame))
    }

    /// A length of the design. Every length and type size goes through here.
    pub(crate) fn px(&self, length: f32) -> Pixels {
        // Whole and half pixels, so parts drawn in layers stay in register.
        px((length * self.k * 2.).round() / 2.)
    }

    /// A type size: not rounded, or the steps between sizes would differ.
    pub(crate) fn type_size(&self, size: f32) -> Pixels {
        px(size * self.k)
    }

    /// The print's one crisp lip (법칙 6): a pixel, whatever the scale.
    pub(crate) fn lip(&self) -> Lip {
        Lip {
            color: self.palette.lip.into(),
            offset: px(if self.palette.lip_down { 1. } else { -1. }),
        }
    }

    pub(crate) fn wide(&self) -> bool {
        self.room == Room::Wide
    }

    /// The box's distance from the window's edge.
    pub(crate) fn inset(&self) -> f32 {
        if self.wide() { 12. } else { 8. }
    }

    /// The room left and right of what stands on the plate. The right one
    /// also holds the arrow keys.
    pub(crate) fn margins(&self) -> (f32, f32) {
        if self.wide() { (32., 44.) } else { (20., 40.) }
    }

    /// How wide the faces are, in the design's lengths.
    pub(crate) fn width(&self) -> f32 {
        let (left, right) = self.margins();
        self.size.0 / self.k - 2. * self.inset() - left - right
    }

    /// Brings a control the keyboard has just reached into the face's
    /// window. Once for each move, so the wheel can take it out again.
    pub(crate) fn reveal(
        &self,
        handle: &FocusHandle,
        bounds: Bounds<Pixels>,
        margin: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) {
        let first = self.pedal.update(cx, |pedal, _| pedal.reached(handle));
        let shown = self.page.bounds();
        // A control on the rails has the window's own mask.
        if !first.unwrap_or(false) || window.content_mask().bounds.bottom() > shown.bottom() {
            return;
        }
        let over = (shown.top() + margin - bounds.top()).max(px(0.));
        let under = (bounds.bottom() + margin - shown.bottom()).max(px(0.));
        if over == px(0.) && under == px(0.) {
            return;
        }
        let mut offset = self.page.offset();
        offset.y += if over > px(0.) { over } else { -under };
        self.page.set_offset(offset);
        window.on_next_frame(|window, _| window.refresh());
    }

    /// Words for a screen reader alone, for what the eye sees as light: they
    /// are in the accessibility tree and take no room.
    pub(crate) fn spoken(&self, words: impl Into<SharedString>) -> AnyElement {
        let at = self.spoken.get();
        self.spoken.set(at + 1);
        div()
            .id(SharedString::from(format!("spoken-{at}")))
            .test_support()
            .absolute()
            .size(px(1.))
            .role(Role::Label)
            .aria_value(words)
            .into_any_element()
    }

    /// The same for words a screen reader says by itself when they change.
    pub(crate) fn told(&self, id: &'static str, words: &str) -> Stateful<Div> {
        div()
            .id(id)
            .absolute()
            .size(px(1.))
            .overflow_hidden()
            .text_color(transparent_black())
            .child(
                print(words.to_owned())
                    .one_line()
                    .announced(Announce::Polite),
            )
    }

    /// A click that changes the box's own state.
    pub(crate) fn turns(
        &self,
        change: impl Fn(&mut Pedal, &mut Context<Pedal>) + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let pedal = self.pedal.clone();
        move |_, _, cx| {
            // The view is there as long as its window is.
            let _ = pedal.update(cx, |pedal, cx| {
                change(pedal, cx);
                cx.notify();
            });
        }
    }
}

impl Scope {
    /// A click that acts on the box and needs its window.
    pub(crate) fn turns_in(
        &self,
        act: impl Fn(&mut Pedal, &mut Window, &mut Context<Pedal>) + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let pedal = self.pedal.clone();
        move |_, window, cx| {
            let _ = pedal.update(cx, |pedal, cx| {
                act(pedal, window, cx);
                cx.notify();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::scale;

    #[test]
    fn parts_grow_with_the_window_up_to_half_again() {
        assert_eq!(scale(720., 480.), 1.);
        assert_eq!(scale(1280., 800.), 1.);
        assert_eq!(scale(1344., 840.), 1.05);
        assert_eq!(scale(1920., 1080.), 1.35);
        assert_eq!(scale(1920., 1200.), 1.5);
        assert_eq!(scale(3840., 2160.), 1.5);
        // The shorter side decides.
        assert_eq!(scale(1920., 800.), 1.);
    }
}
