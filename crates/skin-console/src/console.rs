//! The console's view: the state that is this window's own, and how a frame
//! is put together.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{ScrollBounce, Scrollbar};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, FocusHandle, FontWeight, KeystrokeEvent, Pixels, Render,
    ScrollHandle, SharedString, Subscription, Task, Window, div, point, px,
};
use screen_kit::{Frame, Screen, fonts};
use screen_model::health::{HistorySelection, PARTS, Traces};
use screen_model::{Moment, Tab, profile};
use ssr_types::app::{AsioSettings, Intent, Phase};

use crate::dial::Dial;
use crate::draw::{Command, Draw, Room, Section};
use crate::finder::Finder;
use crate::glyph::started;
use crate::parts::Items;
use crate::shell::skip;
use crate::theme::{BODY, Palette};
use crate::trim::Trim;
use crate::{kpi, profile_page, settings, setup, shell, sidebar, status, upmix_page};

/// The page's own margin: its top, and what stays above a section gone to.
const GAP: f32 = 16.;
/// A page is not wider than this, however wide the window is.
const WIDEST: f32 = 1680.;
/// What a page's length by key leaves in sight, and an arrow's step.
const OVERLAP: f32 = 48.;
const LINE: f32 = 48.;
/// The key context of a part that uses every key that scrolls the page: a
/// slider, an open list.
pub(crate) const OWN_KEYS: &str = "OwnKeys";
/// The key context of a part that uses the arrows alone. A select has GPUI
/// Kit's, `Select`.
pub(crate) const OWN_ARROWS: &str = "OwnArrows";
/// An intent in flight for longer shows on the controls that wait for it. An
/// answer takes them a second more at most, while the snapshot follows.
const LONG: Duration = Duration::from_millis(1200);

/// What this window shows that no snapshot says. It goes with the window.
pub(crate) struct State {
    /// The sidebar is open over the page (a narrow window).
    pub menu_open: bool,
    /// The meters of the last minute.
    pub traces: Traces,
    /// The minute of the status history that is read out.
    pub minute: Option<HistorySelection>,
    /// The part of the history the keyboard brought into sight last.
    pub history_shown: Option<usize>,
    /// The pointer is on the status history.
    pub history_hovered: bool,
    /// The copy button that says it copied.
    pub copied: Option<&'static str>,
    /// The inputs whose errors are listed by kind.
    pub errors_open: HashSet<u16>,
    /// The page's explanation: the pointer is on its button, and Escape has
    /// put it away since the pointer or the keyboard came.
    pub tip_hovered: bool,
    pub tip_closed: bool,
    /// The intent in flight has been so for long.
    pub waits_long: bool,
    pub gain: Entity<Dial>,
    pub attenuation: Entity<Dial>,
    pub history_focus: [FocusHandle; 4],
    pub tip_focus: FocusHandle,
    pub side_focus: FocusHandle,
    pub side_scroll: ScrollHandle,
    /// Where the keyboard is after going to a section.
    pub section_focus: HashMap<SharedString, FocusHandle>,
}

impl State {
    /// The page's explanation shows while the pointer or the keyboard is on
    /// its button, until Escape.
    pub(crate) fn shows_tip(&self, window: &Window) -> bool {
        (self.tip_hovered || self.tip_focus.is_focused(window)) && !self.tip_closed
    }

    /// The pointer or the keyboard is on the status history. The minute read
    /// out goes on changing after that, unasked for.
    pub(crate) fn reads_history(&self, window: &Window) -> bool {
        self.history_hovered || self.history_focus.iter().any(|it| it.is_focused(window))
    }
}

/// The page a layout belongs to.
#[derive(Clone, Debug, PartialEq)]
struct Shown {
    phase: Phase,
    tab: Tab,
}

pub(crate) struct Console {
    screen: Entity<Screen>,
    trim: Rc<dyn Trim>,
    pub(crate) state: State,
    /// Runs while an intent is in flight.
    wait: Option<Task<()>>,
    pub(crate) finder: Option<Finder>,
    /// Of the last frame, for the finder's keys.
    pub(crate) commands: Rc<Vec<Command>>,
    sections: Vec<Section>,
    /// The page last laid out. The scroll handle knows where its parts are.
    laid: Option<Shown>,
    /// A section to go to once the page it is on is laid out.
    jump: Option<SharedString>,
    main_focus: FocusHandle,
    skip_focus: FocusHandle,
    _kept: Vec<Subscription>,
}

impl Console {
    pub(crate) fn new(
        screen: Entity<Screen>,
        trim: Rc<dyn Trim>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let dial = |key, ends, step, intent, cx: &mut Context<Self>| {
            let screen = screen.clone();
            cx.new(|cx| Dial::new(key, ends, step, screen, intent, cx))
        };
        let gain = dial(
            "gain",
            (profile::GAIN_MIN, profile::GAIN_MAX),
            profile::GAIN_STEP,
            Intent::SetGain,
            cx,
        );
        let attenuation = dial(
            "asio-attenuation",
            (0., AsioSettings::MAX_SYSTEM_ATTENUATION_DB),
            1.,
            Intent::SetAsioSystemAttenuation,
            cx,
        );
        let this = cx.weak_entity();
        let here = window.window_handle();
        // Before any element sees the key: with nothing focused, no element
        // of this view would, and the finder's arrows would move the caret.
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == here {
                let taken = this.update(cx, |this, cx| this.key(event, window, cx));
                if taken.unwrap_or(false) {
                    cx.stop_propagation();
                }
            }
        });
        // After every element: only a key that nothing in this window has taken.
        let scrolls = cx.observe_keystrokes(move |this, event, window, cx| {
            if event.action.is_none() && window.window_handle() == here {
                this.scroll_by_key(event, window, cx);
            }
        });
        let kept = vec![
            keys,
            scrolls,
            cx.observe(&screen, |this, screen, cx| {
                this.watch(&screen.read(cx).controller().moment(), cx);
                cx.notify();
            }),
            // A control that goes while it has the keyboard (a band's, say)
            // leaves it to what it stood in, or Tab would lead nowhere.
            cx.on_focus_lost(window, |this, window, cx| {
                let to = window
                    .focus_lost_restore_target(cx)
                    .unwrap_or_else(|| this.main_focus.clone());
                window.focus(&to, cx);
            }),
            cx.observe(&gain, |_, _, cx| cx.notify()),
            cx.observe(&attenuation, |_, _, cx| cx.notify()),
        ];
        let stop = |cx: &mut Context<Self>| cx.focus_handle().tab_stop(true);
        let mut this = Self {
            state: State {
                menu_open: false,
                traces: Traces::default(),
                minute: None,
                history_hovered: false,
                history_shown: None,
                copied: None,
                errors_open: HashSet::new(),
                tip_hovered: false,
                tip_closed: false,
                waits_long: false,
                gain,
                attenuation,
                history_focus: [stop(cx), stop(cx), stop(cx), stop(cx)],
                tip_focus: stop(cx),
                side_focus: cx.focus_handle(),
                side_scroll: ScrollHandle::new(),
                section_focus: HashMap::new(),
            },
            finder: None,
            commands: Rc::default(),
            sections: Vec::new(),
            laid: None,
            jump: None,
            main_focus: cx.focus_handle(),
            skip_focus: stop(cx),
            _kept: kept,
            screen,
            trim,
            wait: None,
        };
        let moment = this.screen.read(cx).controller().moment();
        this.watch(&moment, cx);
        this
    }

    /// Takes a sample of the running engine's meters; a stopped engine has no
    /// past. Notes an intent that takes long.
    fn watch(&mut self, moment: &Moment, cx: &mut Context<Self>) {
        if !moment.busy() {
            self.wait = None;
            self.state.waits_long = false;
        } else if self.wait.is_none() {
            self.wait = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(LONG).await;
                let _ = this.update(cx, |this, cx| {
                    this.state.waits_long = true;
                    cx.notify();
                });
            }));
        }
        match &moment.engine {
            Some(engine) if moment.is_running() => {
                let now = steady_ms(cx);
                self.state.traces.sample(now, kpi::readings(engine));
            }
            _ => self.state.traces.clear(),
        }
    }

    /// Takes a key before the page does. True when it is spent.
    fn key(&mut self, event: &KeystrokeEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let key = &event.keystroke;
        let with = key.modifiers;
        if key.key == "k" && (with.control || with.platform) && !with.alt && !with.shift {
            if self.finder.is_some() {
                self.close_finder(window, cx);
            } else {
                self.open_finder(window, cx);
            }
            return true;
        }
        if with.modified() {
            return false;
        }
        if let Some(finder) = &mut self.finder {
            // An input method that is composing owns its Enter and arrows.
            if finder.is_composing(cx) {
                return false;
            }
            match key.key.as_str() {
                "up" => finder.step(&self.commands, -1, cx),
                "down" => finder.step(&self.commands, 1, cx),
                "enter" => {
                    if let Some(command) = finder.marked(&self.commands, cx) {
                        self.run(command, window, cx);
                    }
                }
                _ => return false,
            }
            cx.notify();
            return true;
        }
        if key.key == "escape" && self.state.menu_open {
            self.set_menu(false, window, cx);
            return true;
        }
        if key.key == "escape" && self.state.shows_tip(window) {
            self.state.tip_closed = true;
            cx.notify();
            return true;
        }
        false
    }

    /// The keys that scroll a page: what stands on it without a control, such
    /// as the facts at the foot of the settings, is out of Tab's reach.
    fn scroll_by_key(&self, event: &KeystrokeEvent, window: &Window, cx: &mut Context<Self>) {
        let menu = self.state.menu_open && is_narrow(window);
        if self.finder.is_some() || menu || self.is_asked(cx) {
            return;
        }
        let key = &event.keystroke;
        let with = key.modifiers;
        let space = key.key == "space";
        if with.control || with.alt || with.platform || with.function || (with.shift && !space) {
            return;
        }
        // Not by what the part did with the key: while its last change is in
        // flight it is locked and lets the next press of a key held down pass.
        let on = |context| event.context_stack.iter().any(|it| it.contains(context));
        let page = self.screen.read(cx).page();
        let whole = page.bounds().size.height - px(OVERLAP);
        let step = match key.key.as_str() {
            _ if on(OWN_KEYS) => return,
            "up" | "down" if on(OWN_ARROWS) || on("Select") => return,
            "space" if self.presses(window, cx) => return,
            "space" if with.shift => -whole,
            "space" | "pagedown" => whole,
            "pageup" => -whole,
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

    /// The keyboard is on something Space presses, not on the page, on what
    /// holds the page or on a part of it that is only read.
    fn presses(&self, window: &Window, cx: &App) -> bool {
        let state = &self.state;
        window.focused(cx).is_some_and(|focused| {
            !focused.contains(&self.main_focus, window)
                && !state.history_focus.contains(&focused)
                && !state.section_focus.values().any(|it| *it == focused)
        })
    }

    /// A question stands over the page.
    fn is_asked(&self, cx: &App) -> bool {
        let view = self.screen.read(cx).controller().view();
        view.skin_question.is_some() || self.trim.is_asking(cx)
    }

    /// Runs a command of the finder, unless it cannot run now.
    pub(crate) fn run(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        if command.reason.is_some() {
            return;
        }
        self.close_finder(window, cx);
        // The command may change this view, which is being changed now.
        window.defer(cx, move |window, cx| (command.run)(window, cx));
    }

    pub(crate) fn open_finder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let moment = self.screen.read(cx).controller().moment();
        if self.finder.is_some() || self.is_asked(cx) || moment.snapshot.phase == Phase::Quit {
            return;
        }
        self.state.menu_open = false;
        self.finder = Some(Finder::new(moment.t, window, cx));
        cx.notify();
    }

    pub(crate) fn close_finder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(finder) = self.finder.take() {
            match finder.came_from {
                Some(focus) => window.focus(&focus, cx),
                None => window.blur(cx),
            }
            cx.notify();
        }
    }

    pub(crate) fn set_menu(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.menu_open == open {
            return;
        }
        self.state.menu_open = open;
        if open {
            window.focus(&self.state.side_focus, cx);
        } else {
            window.focus(&self.main_focus, cx);
        }
        cx.notify();
    }

    /// Opens a page, at one of its sections if one is named.
    pub(crate) fn go(
        &mut self,
        tab: Tab,
        section: Option<&'static str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.menu_open = false;
        self.jump = section.map(Into::into);
        self.screen
            .update(cx, |screen, cx| screen.view(|view| view.tab = tab, cx));
        if section.is_none() {
            self.screen
                .read(cx)
                .page()
                .set_offset(point(px(0.), px(0.)));
        }
        window.refresh();
    }

    /// Goes to a section of the open page.
    pub(crate) fn jump(&mut self, section: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.state.menu_open = false;
        self.jump = Some(SharedString::from(section.to_owned()));
        cx.notify();
        window.refresh();
    }

    /// Scrolls to the section waited for, once its page is laid out.
    fn land(&mut self, shown: &Shown, page: &ScrollHandle, window: &mut Window, cx: &mut App) {
        let Some(id) = self.jump.clone() else {
            return;
        };
        if self.laid.as_ref() != Some(shown) {
            // The page is laid out by this frame; land in the next.
            window.request_animation_frame();
            return;
        }
        self.jump = None;
        let Some(section) = self.sections.iter().find(|section| section.id == id) else {
            return;
        };
        if let Some(bounds) = page.bounds_for_item(section.item) {
            let to = page.bounds().top() + px(GAP) - bounds.top();
            let end = -page.max_offset().y;
            page.set_offset(point(px(0.), to.clamp(end, px(0.))));
        }
        if let Some(focus) = self.state.section_focus.get(&id) {
            window.focus(focus, cx);
        }
    }

    /// The keyboard on a part of the status history reads that part, from the
    /// minute being read or the one in progress.
    fn read_focused_part(&mut self, window: &Window) {
        let state = &mut self.state;
        let focused = state
            .history_focus
            .iter()
            .position(|focus| focus.is_focused(window));
        if focused.is_none() {
            state.history_shown = None;
        }
        if let Some(at) = focused.filter(|_| window.last_input_was_keyboard()) {
            let ago = state.minute.map_or(0, |minute| minute.ago);
            state.minute = Some(HistorySelection {
                part: PARTS[at],
                ago,
            });
        }
    }

    /// The item of the page the reader is at: the last one whose head has
    /// passed the top, or at the page's foot the last one there is.
    fn here(&self, sections: &[Section], shown: &Shown, page: &ScrollHandle) -> usize {
        let first = sections.first().map_or(0, |section| section.item);
        let last = sections.last().map_or(0, |section| section.item);
        if self.laid.as_ref() != Some(shown) {
            return first;
        }
        let (offset, most) = (page.offset().y, page.max_offset().y);
        if most > px(0.) && offset <= -most + px(2.) {
            return last;
        }
        let line = page.bounds().top() + px(72.);
        sections
            .iter()
            .filter(|section| {
                page.bounds_for_item(section.item)
                    .is_some_and(|bounds| bounds.top() + offset <= line)
            })
            .map(|section| section.item)
            .next_back()
            .unwrap_or(first)
    }

    fn page(&self, d: &Draw, window: &mut Window, cx: &mut Context<Self>) -> Items {
        match &d.snapshot.phase {
            Phase::Quit => Vec::new(),
            Phase::Setup(step) => setup::page(d, *step),
            _ => match d.view.tab {
                Tab::Status => status::page(d, window, cx),
                Tab::Profile => profile_page::page(d, window, cx),
                Tab::Upmix => upmix_page::page(d, window, cx),
                Tab::Settings => settings::page(d, window, cx),
            },
        }
    }
}

/// The sidebar is put away.
fn is_narrow(window: &Window) -> bool {
    f32::from(window.viewport_size().width) < shell::NARROW
}

/// Milliseconds since the app first moved anything. Never goes back.
pub(crate) fn steady_ms(cx: &mut App) -> u64 {
    let now = cx.background_executor().now();
    let since = now.duration_since(started(cx));
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}

impl Render for Console {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = Frame::new(&self.screen, window, cx);
        let t = frame.t;
        let p = Rc::new(self.trim.palette(frame.scheme));
        let phase = frame.snapshot.phase.clone();
        let shown = Shown {
            phase: phase.clone(),
            tab: frame.view.tab,
        };
        let page = frame.page.clone();
        self.land(&shown, &page, window, cx);
        self.read_focused_part(window);
        if !self.state.tip_hovered && !self.state.tip_focus.is_focused(window) {
            self.state.tip_closed = false;
        }
        if self.laid.as_ref() != Some(&shown) {
            // What went with its page tells of no pointer leaving it.
            self.state.history_hovered = false;
        }

        let view = window.viewport_size();
        let narrow = is_narrow(window);
        let margin = if narrow { 16. } else { 24. };
        let side = if narrow { 0. } else { shell::SIDE };
        let wide = (f32::from(view.width) - side - margin * 2.).min(WIDEST);
        // A panel's padding and border.
        let room = Room { width: wide - 34. };
        let trim = self.trim.clone();
        let console = cx.entity();
        // The drawing reads the state while the finder is drawn from the
        // commands it files, so both are taken from `self` one after the
        // other.
        let d = Draw::new(&frame, p.clone(), &self.state, console, &*trim, room);

        // The page first: the health line leaves out what the page offers,
        // and the bands what either does.
        let items = self.page(&d, window, cx);
        let title = match phase {
            Phase::Setup(_) => t.console.check_title,
            Phase::Quit => t.names.product,
            _ => shell::page_name(t, frame.view.tab),
        };
        let has_power = !frame.is_setup();
        let power = has_power.then(|| shell::power(&d));
        let before: Vec<AnyElement> = [
            Some(shell::health_line(&d)),
            shell::bands(&d),
            shell::notes(&d),
        ]
        .into_iter()
        .flatten()
        .collect();
        let mut sections = d.sections();
        // Two that stand beside each other keep the order they were drawn in.
        sections.sort_by_key(|section| section.item);
        for section in &mut sections {
            section.item += before.len();
        }
        d.grouped(title, || {
            for section in &sections {
                let id = section.id.clone();
                d.command(
                    format!("go-{}", section.id),
                    (t.console.go_to)(&section.label),
                    None,
                    None,
                    d.turns(move |console, window, cx| console.jump(&id, window, cx)),
                );
            }
        });
        let here = self.here(&sections, &shown, &page);
        let sidebar = sidebar::sidebar(&d, &sections, here, window, cx);
        let (sidebar, drawer) = match (narrow, self.state.menu_open) {
            (false, _) => (Some(sidebar), None),
            (true, true) => (None, Some(sidebar::drawer(&d, sidebar))),
            (true, false) => (None, None),
        };
        let topbar = shell::topbar(&d, title, power, narrow, window, cx);
        let under = trim.under_header(&frame, window, cx);
        let behind = trim.behind_page(&frame);
        let overlay = trim.overlay(&frame, window, cx);
        let (skip, skip_words) = skip(&d, &self.skip_focus, &self.main_focus, window);
        let mut commands = d.into_commands();
        // The power first; the places to go to last, pages before sections.
        commands.sort_by_key(|command| match command.id.as_ref() {
            "power" => 0,
            id if id.starts_with("go-cn-sec-") => 3,
            id if id.starts_with("go-") => 2,
            _ => 1,
        });
        let commands = Rc::new(commands);

        for section in &sections {
            if !self.state.section_focus.contains_key(&section.id) {
                let focus = cx.focus_handle();
                self.state.section_focus.insert(section.id.clone(), focus);
            }
        }
        self.sections = sections;
        self.laid = Some(shown);
        self.commands = commands;
        let finder = self
            .finder
            .as_mut()
            .map(|finder| finder.draw(t, &p, &self.commands, window, cx));

        let body = div()
            .id("page")
            .flex()
            .flex_col()
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&page)
            .gap(px(GAP))
            .px(px(margin))
            .pt(px(margin - 4.))
            .pb(px(margin * 2.))
            .children(
                before
                    .into_iter()
                    .chain(items)
                    .map(|item| div().flex_none().w_full().max_w(px(wide)).child(item)),
            );
        div()
            .size_full()
            .relative()
            .flex()
            .font_family(fonts::PRETENDARD)
            .font_weight(FontWeight::MEDIUM)
            .text_size(BODY)
            .line_height(px(21.))
            .text_color(p.text)
            .bg(p.bg)
            .child(skip)
            .children(sidebar.map(|side| {
                div()
                    .id("cn-side")
                    .flex_none()
                    .w(px(shell::SIDE))
                    .h_full()
                    .border_r_1()
                    .border_color(p.line)
                    .child(side)
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(topbar)
                    .children(under)
                    .child(
                        div()
                            .id("main")
                            .track_focus(&self.main_focus)
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .children(behind.map(|behind| {
                                div().absolute().inset_0().overflow_hidden().child(behind)
                            }))
                            .child(ScrollBounce::new("page-edge", &page, body))
                            .child(scrollbar(&page, &p)),
                    ),
            )
            .children(skip_words)
            .children(drawer)
            .children(finder)
            .children(overlay)
    }
}

/// Along the right edge of a scrolled area, shown while it moves or the
/// pointer is over it.
pub(crate) fn scrollbar(handle: &ScrollHandle, p: &Palette) -> Scrollbar {
    let (rest, over) = (p.control.opacity(0.55), p.control);
    let round = |thumb: gpui_kit::base::ScrollbarThumbStyle, color, width: Pixels| {
        thumb
            .bg(color)
            .width(width)
            .radius(width * 0.5)
            .inset(px(3.))
    };
    Scrollbar::vertical(handle).styles(move |styles| {
        styles
            .thumb(|thumb| round(thumb, rest, px(6.)))
            .thumb_hover(|thumb| round(thumb, over, px(8.)))
            .thumb_active(|thumb| round(thumb, over, px(8.)))
    })
}
