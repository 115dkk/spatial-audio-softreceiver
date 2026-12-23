#![forbid(unsafe_code)]

//! The standard skin: a quiet desktop utility, one readable column under a bar
//! of tabs (ADR 0041).

mod bands;
mod bar;
mod controls;
mod devices;
mod dial;
mod glyph;
mod inputs;
mod map;
mod meters;
mod profile;
mod routing;
mod select;
mod settings;
mod setup;
mod status;
mod theme;
mod tip;
mod ui;
mod upmix;

use std::cell::Cell;
use std::cmp::Ordering;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{Scrollbar, ScrollbarAxis, ScrollbarHandle, ScrollbarMode};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyView, App, Bounds, Context, Entity, Keystroke, Pixels, Point, Render, Role, ScrollHandle,
    Size, Subscription, Window, div, point, px,
};
use screen_kit::{Frame, Screen, fonts};
use screen_model::Tab;
use screen_model::profile::{GAIN_MAX, GAIN_MIN, GAIN_STEP};
use ssr_types::DirectionId;
use ssr_types::app::{AsioSettings, Intent, Phase};

use bar::Underline;
use dial::{Dial, Which};
use map::Drawn;
use profile::Beside;
use ui::{Ui, column};

/// The skin's view of `screen`, for the app's root view and the stage.
pub fn view(screen: Entity<Screen>, window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Standard::new(screen, window, cx)).into()
}

/// What a page's length by key leaves in sight, and an arrow's step.
const OVERLAP: f32 = 48.;
const LINE: f32 = 48.;

/// How long an intent may take before the controls waiting for it show it.
const SLOW: Duration = Duration::from_millis(400);

/// What is open on the page, which no snapshot knows about.
#[derive(Clone, Debug, Default)]
struct Kept {
    /// The kinds of an input's errors, by the input.
    errors: [bool; 3],
    /// The counters under the measurements.
    details: bool,
    /// The direction whose tone the pointer is on, for the map to show.
    tone: Option<DirectionId>,
}

#[derive(Debug)]
struct Standard {
    screen: Entity<Screen>,
    kept: Kept,
    /// How many intents have gone out, the one in flight, and whether it has
    /// kept the controls waiting for long.
    sent: usize,
    busy: bool,
    slow: bool,
    underline: Underline,
    /// How far under the bar the page's first card stood last.
    lead: Rc<Cell<f32>>,
    map: Drawn,
    beside: Beside,
    gain: Dial,
    attenuation: Dial,
    _keys: Subscription,
}

impl Standard {
    fn new(screen: Entity<Screen>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let own = window.window_handle();
        let keys = cx.observe_keystrokes(move |this, event, window, cx| {
            // Only a key that nothing in this window has taken.
            if event.action.is_none() && window.window_handle() == own {
                this.scroll_by_key(&event.keystroke, cx);
            }
        });
        cx.observe(&screen, |this, screen, cx| {
            this.watch(&screen, cx);
            // A tone that went with its page tells of no pointer leaving it.
            if screen.read(cx).controller().view().tab != Tab::Profile {
                this.kept.tone = None;
            }
            this.gain.flush(&screen, cx);
            this.attenuation.flush(&screen, cx);
            cx.notify();
        })
        .detach();
        Self {
            screen,
            kept: Kept::default(),
            sent: 0,
            busy: false,
            slow: false,
            underline: Underline::default(),
            lead: Rc::default(),
            map: Drawn::default(),
            beside: Beside::default(),
            gain: Dial::new(
                (GAIN_MIN, GAIN_MAX, GAIN_STEP),
                Intent::SetGain,
                Which::Gain,
                cx,
            ),
            attenuation: Dial::new(
                (0., AsioSettings::MAX_SYSTEM_ATTENUATION_DB, 1.),
                Intent::SetAsioSystemAttenuation,
                Which::Attenuation,
                cx,
            ),
            _keys: keys,
        }
    }

    /// The keys that scroll a page: what stands on it without a control, such
    /// as the facts at the foot of the settings, is out of Tab's reach.
    fn scroll_by_key(&self, key: &Keystroke, cx: &mut Context<Self>) {
        let screen = self.screen.read(cx);
        // Under the playground's question the page holds still.
        if key.modifiers.modified() || screen.controller().view().skin_question.is_some() {
            return;
        }
        let page = screen.page();
        let whole = page.bounds().size.height;
        let step = match key.key.as_str() {
            "pagedown" => whole - px(OVERLAP),
            "pageup" => px(OVERLAP) - whole,
            "down" => px(LINE),
            "up" => px(-LINE),
            "end" => page.max_offset().y,
            "home" => -page.max_offset().y,
            _ => return,
        };
        let at = page.offset();
        let y = (at.y - step).clamp(-page.max_offset().y, px(0.));
        if y != at.y {
            page.set_offset(point(at.x, y));
            cx.notify();
        }
    }

    /// Notes when an intent goes out and when it has taken long.
    fn watch(&mut self, screen: &Entity<Screen>, cx: &mut Context<Self>) {
        let busy = screen.read(cx).controller().moment().busy();
        if busy == self.busy {
            return;
        }
        self.busy = busy;
        self.slow = false;
        if !busy {
            return;
        }
        self.sent += 1;
        let sent = self.sent;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SLOW).await;
            this.update(cx, |this, cx| {
                if this.busy && this.sent == sent {
                    this.slow = true;
                    cx.notify();
                }
            })
        })
        .detach_and_log_err(cx);
    }

    fn dial_mut(&mut self, which: Which) -> &mut Dial {
        match which {
            Which::Gain => &mut self.gain,
            Which::Attenuation => &mut self.attenuation,
        }
    }
}

/// The page's scroll position for the focus: a control the keyboard reaches
/// below the fold comes into view with room around it for its ring.
struct Reveals(ScrollHandle);

const ROOM: f32 = 16.;

impl ScrollbarHandle for Reveals {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.0.bounds()
    }

    fn offset(&self) -> Point<Pixels> {
        self.0.offset()
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        let room = match offset.y.partial_cmp(&self.0.offset().y) {
            Some(Ordering::Less) => px(-ROOM),
            Some(Ordering::Greater) => px(ROOM),
            _ => px(0.),
        };
        let y = (offset.y + room).clamp(-self.0.max_offset().y, px(0.));
        self.0.set_offset(point(offset.x, y));
    }

    fn content_size(&self) -> Size<Pixels> {
        ScrollbarHandle::content_size(&self.0)
    }
}

impl Render for Standard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = Frame::new(&self.screen, window, cx);
        let ui = Ui::new(frame, self.kept.clone(), self.slow, cx.entity(), window);
        // The body first: the bands above it leave out what it offers.
        let (head, body, width) = match ui.snapshot.phase {
            Phase::Setup(step) => (
                Some(ui.setup_head(Some(step))),
                ui.setup(step),
                ui.width.min(setup::WIDTH),
            ),
            Phase::Quit => (
                Some(ui.setup_head(None)),
                ui.quit(),
                ui.width.min(setup::WIDTH),
            ),
            _ => {
                let body = match ui.view.tab {
                    Tab::Status => ui.status(),
                    Tab::Profile => ui.profile(self, window, cx),
                    Tab::Upmix => ui.upmix(),
                    Tab::Settings => ui.settings(self, window, cx),
                };
                (None, body, ui.width)
            }
        };
        let setup = head.is_some();
        // The first run sits a little below the top of a tall window.
        let top = match (setup, ui.narrow) {
            (true, _) => (f32::from(window.viewport_size().height) * 0.1).clamp(32., 104.),
            (false, true) => 16.,
            (false, false) => 24.,
        };
        // The first run's errors explain its step and stand under its head.
        let inline = if setup { ui.bands() } else { None };
        let lead = match (setup, ui.errors.is_empty()) {
            (false, false) => bands::REST,
            _ => top,
        };
        let page = column(if setup { 28. } else { bands::GAP })
            .w(px(width))
            .children(head)
            .children(inline)
            .children(ui.notes())
            .child(body);

        let page_handle = Rc::new(Reveals(ui.page.clone()));
        div()
            .size_full()
            .flex()
            .flex_col()
            .font_family(fonts::PLEX)
            .bg(ui.c.ground)
            .text_color(ui.c.ink)
            .when(!setup, |it| {
                it.child(ui.bar(&self.underline, window, cx))
                    .child(ui.band_rail(top, &self.lead))
            })
            .child(
                Scrollbar::bind_scroll_parent(div(), page_handle, ScrollbarAxis::Vertical)
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("page")
                            .role(Role::Main)
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&ui.page)
                            .flex()
                            .flex_col()
                            .items_center()
                            .pt(px(lead))
                            .pb(px(48.))
                            .child(page.flex_none()),
                    )
                    .child(
                        div().absolute().inset_0().child(
                            Scrollbar::vertical(&ui.page)
                                .mode(ScrollbarMode::Scrolling)
                                .styles(|bar| {
                                    bar.thumb(|it| it.bg(ui.c.edge.opacity(0.6)).radius(px(3.)))
                                        .thumb_hover(|it| it.bg(ui.c.edge).radius(px(4.)))
                                        .thumb_active(|it| it.bg(ui.c.muted).radius(px(4.)))
                                }),
                        ),
                    ),
            )
    }
}
