use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, Canvas, ContentMask, Context, Pixels, Render, Window, canvas};
use ssr_types::status::EngineStatus;

use crate::screen::Frame;

type Paint = Rc<dyn Fn(Option<&EngineStatus>, Bounds<Pixels>, &mut Window, &mut App)>;

struct Part {
    bounds: Bounds<Pixels>,
    mask: ContentMask<Pixels>,
    paint: Paint,
}

/// What moves with the sound, painted over the page 30 times a second while
/// the page itself, which costs ten times as much, is drawn five times. The
/// app's root view lays it over the page; see [`moving`].
#[derive(Default)]
pub struct Live {
    parts: Rc<RefCell<Vec<Part>>>,
    engine: Option<Rc<EngineStatus>>,
    /// Some root view shows it. Without one a part paints itself in its place.
    shown: bool,
    /// The page is drawn afresh in every frame, so this keeps to its pace.
    still: bool,
}

impl fmt::Debug for Live {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Live")
            .field("parts", &self.parts.borrow().len())
            .field("shown", &self.shown)
            .field("still", &self.still)
            .finish_non_exhaustive()
    }
}

impl Live {
    /// The page is about to be drawn again and brings its parts anew.
    pub(crate) fn clear(&self) {
        self.parts.borrow_mut().clear();
    }

    /// What the page is about to be drawn with; none when the engine is off.
    pub(crate) fn follow(&mut self, engine: Option<Rc<EngineStatus>>) {
        self.engine = engine;
    }

    /// The engine's next status. Gives how many of them pass from one drawing
    /// of the page to the next.
    pub(crate) fn beat(&mut self, engine: Option<Rc<EngineStatus>>, cx: &mut Context<Self>) -> u8 {
        self.engine = engine;
        let in_sight = |part: &Part| !part.mask.bounds.intersect(&part.bounds).is_empty();
        if !self.still && self.parts.borrow().iter().any(in_sight) {
            cx.notify();
        }
        match (self.shown, self.still) {
            // No root view shows this: the page has to keep the pace itself.
            (false, _) => 1,
            // So it does here, at a cost: ten times a second.
            (true, true) => 3,
            // Five times: numbers that change faster cannot be read.
            (true, false) => 6,
        }
    }

    /// The root view lays this over the page. `still` when it cannot keep the
    /// page's last drawing.
    pub fn over(&mut self, still: bool) {
        self.shown = true;
        self.still = still;
    }
}

impl Render for Live {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (parts, engine) = (self.parts.clone(), self.engine.clone());
        canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                for part in parts.borrow().iter() {
                    window.with_content_mask(Some(part.mask), |window| {
                        (part.paint)(engine.as_deref(), part.bounds, window, cx);
                    });
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

/// A part of the page that follows the engine at its full pace, such as the
/// sounds on a map: `paint` gets the running engine's latest status, or none.
/// It fills its parent, which is `relative`.
///
/// It lies over everything else on the page, so a popup over it is `deferred`.
/// `paint` keeps nothing of the [`Frame`] and no entity of the screen, only
/// values taken from them: what it holds lives as long as the screen does, and
/// the screen holds it.
pub fn moving(
    frame: &Frame,
    paint: impl Fn(Option<&EngineStatus>, Bounds<Pixels>, &mut Window, &mut App) + 'static,
) -> Canvas<()> {
    let live = frame.live.clone();
    let engine = frame.engine.clone().filter(|_| frame.is_running());
    canvas(
        |_, _, _| {},
        move |bounds, (), window, cx| {
            if !live.read(cx).shown {
                paint(engine.as_deref(), bounds, window, cx);
                return;
            }
            let part = Part {
                bounds,
                mask: window.content_mask(),
                paint: Rc::new(paint),
            };
            live.read(cx).parts.borrow_mut().push(part);
        },
    )
    .absolute()
    .inset_0()
}
