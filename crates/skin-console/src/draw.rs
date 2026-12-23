//! One frame's drawing: what every page draws from, and what the drawing
//! files as it goes. A control files itself as a command of the palette (law
//! 5) and a section as a place to go to, so neither list can miss one.

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

use gpui_kit::{App, ClickEvent, Entity, SharedString, Window};
use screen_kit::Frame;
use screen_model::Text;
use ssr_types::app::Intent;

use crate::console::{Console, State};
use crate::theme::Palette;
use crate::trim::Trim;

pub(crate) type Run = Rc<dyn Fn(&mut Window, &mut App)>;

/// A command of the palette.
#[derive(Clone)]
pub(crate) struct Command {
    /// The control's handle, or a go-to command's own name.
    pub id: SharedString,
    pub label: SharedString,
    /// What the command belongs to (a section, an input), beside its label.
    pub group: Option<SharedString>,
    /// What running it does where the label does not say (a switch's 켜기 or
    /// 끄기).
    pub action: Option<SharedString>,
    /// Why it cannot run now.
    pub reason: Option<SharedString>,
    pub run: Run,
}

/// A section of the open page.
#[derive(Clone, Debug)]
pub(crate) struct Section {
    /// `cn-sec-<name>`; the sidebar's item is `nav-cn-sec-<name>`.
    pub id: SharedString,
    pub label: SharedString,
    /// Its place among the page's children.
    pub item: usize,
}

/// The page's width decides its layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Room {
    /// Inside a panel's padding.
    pub width: f32,
}

impl Room {
    /// Two panels stand side by side.
    pub(crate) fn splits(self) -> bool {
        self.width >= 840.
    }

    /// A form's label stands beside its control.
    pub(crate) fn has_label_column(self) -> bool {
        self.width >= 560.
    }

    /// The part of the room one of two panels side by side has.
    pub(crate) fn half(self) -> Self {
        if self.splits() {
            Self {
                width: (self.width - 48.) / 2.,
            }
        } else {
            self
        }
    }
}

pub(crate) struct Draw<'a> {
    pub frame: &'a Frame,
    pub t: &'static Text,
    pub p: Rc<Palette>,
    pub state: &'a State,
    pub console: Entity<Console>,
    pub trim: &'a dyn Trim,
    pub room: Room,
    commands: RefCell<Vec<Command>>,
    sections: RefCell<Vec<Section>>,
    group: RefCell<Option<SharedString>>,
}

impl Deref for Draw<'_> {
    type Target = Frame;

    fn deref(&self) -> &Frame {
        self.frame
    }
}

impl<'a> Draw<'a> {
    pub(crate) fn new(
        frame: &'a Frame,
        p: Rc<Palette>,
        state: &'a State,
        console: Entity<Console>,
        trim: &'a dyn Trim,
        room: Room,
    ) -> Self {
        Self {
            frame,
            t: frame.t,
            p,
            state,
            console,
            trim,
            room,
            commands: RefCell::default(),
            sections: RefCell::default(),
            group: RefCell::default(),
        }
    }

    /// Files what `draw` draws under `group`.
    pub(crate) fn grouped<R>(&self, group: impl Into<SharedString>, draw: impl FnOnce() -> R) -> R {
        let outer = self.group.replace(Some(group.into()));
        let drawn = draw();
        self.group.replace(outer);
        drawn
    }

    pub(crate) fn command(
        &self,
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        action: Option<&'static str>,
        reason: Option<SharedString>,
        run: Run,
    ) {
        self.commands.borrow_mut().push(Command {
            id: id.into(),
            label: label.into(),
            group: self.group.borrow().clone(),
            action: action.map(Into::into),
            reason,
            run,
        });
    }

    pub(crate) fn file_section(&self, id: &str, label: impl Into<SharedString>, item: usize) {
        self.sections.borrow_mut().push(Section {
            id: format!("cn-sec-{id}").into(),
            label: label.into(),
            item,
        });
    }

    pub(crate) fn sections(&self) -> Vec<Section> {
        self.sections.borrow().clone()
    }

    pub(crate) fn into_commands(self) -> Vec<Command> {
        self.commands.into_inner()
    }

    /// Why a control is locked: its own reason first, then an intent in
    /// flight.
    pub(crate) fn lock(&self, own: Option<SharedString>) -> Option<SharedString> {
        own.or_else(|| self.busy().then(|| self.t.console.busy.into()))
    }

    /// Whether a locked control looks it. One that only waits for an intent
    /// in flight keeps its look unless that takes long: most answers come at
    /// once, and the whole page would flash.
    pub(crate) fn is_faint(&self, has_reason: bool, follows_busy: bool) -> bool {
        has_reason || (follows_busy && self.state.waits_long && self.busy())
    }

    /// Sends an intent from a click or from the palette.
    pub(crate) fn sender(&self, intent: Intent) -> Run {
        from_click(self.frame.sends(intent))
    }

    /// Changes the console's own view state.
    pub(crate) fn turns(
        &self,
        change: impl Fn(&mut Console, &mut Window, &mut gpui_kit::Context<Console>) + 'static,
    ) -> Run {
        let console = self.console.clone();
        Rc::new(move |window, cx| {
            console.update(cx, |console, cx| {
                change(console, window, cx);
                cx.notify();
            });
        })
    }
}

/// The frame's handlers take a click; a command has none.
pub(crate) fn from_click(handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Run {
    Rc::new(move |window, cx| handler(&ClickEvent::default(), window, cx))
}
