//! The behaviour behind every skin's controls (ADR 0041): keeps the last
//! snapshot and the view state, sends one intent at a time and holds the
//! controls until the snapshot that follows lands, and keeps a refused
//! intent's error until the state moves on.
//!
//! It has no clock and sends nothing itself. `screen_kit::Screen` carries the
//! intents and calls back with what happened.

use std::rc::Rc;

use ssr_i18n::screen::Text;
use ssr_types::app::{HealthHistory, Intent, NextAction, Phase, Skin, Snapshot, UserError};
use ssr_types::status::EngineStatus;

use crate::view::{SkinQuestion, Tab, ViewState};

/// An error the screen shows above its body.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub error: UserError,
    /// From the snapshot (true) or a refused intent's reply (false).
    pub kept: bool,
}

/// What became of an intent a control sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Begin {
    /// Send it, and report back with this serial.
    Send(u64),
    /// Another intent is in flight.
    Busy,
    /// The playground asks first; `ViewState::skin_question` says what.
    Asked,
}

#[derive(Debug)]
struct Sending {
    serial: u64,
    intent: Rc<Intent>,
    replied: bool,
}

/// Everything a skin draws from at one moment. Cheap to clone.
#[derive(Clone, Debug)]
pub struct Moment {
    pub t: &'static Text,
    pub snapshot: Rc<Snapshot>,
    pub view: Rc<ViewState>,
    /// While running, the engine as the meters last said; otherwise the snapshot's.
    pub engine: Option<Rc<EngineStatus>>,
    /// The intent in flight. Every intent control is disabled while there is one.
    pub sending: Option<Rc<Intent>>,
    /// A refused intent's error first, then the snapshot's unless closed.
    pub errors: Vec<Band>,
}

impl Moment {
    /// An intent is in flight.
    pub fn busy(&self) -> bool {
        self.sending.is_some()
    }

    /// The intent in flight is one of these.
    pub fn is_sending(&self, which: impl Fn(&Intent) -> bool) -> bool {
        self.sending.as_deref().is_some_and(which)
    }

    /// The wizard or the closing screen: no tabs.
    pub fn is_setup(&self) -> bool {
        matches!(self.snapshot.phase, Phase::Setup(_) | Phase::Quit)
    }

    pub fn is_running(&self) -> bool {
        self.snapshot.phase == Phase::Running
    }
}

#[derive(Debug)]
pub struct Controller {
    snapshot: Rc<Snapshot>,
    view: Rc<ViewState>,
    /// A refused intent's error, until the state moves on.
    refused: Option<UserError>,
    sending: Option<Sending>,
    meters: Option<Rc<EngineStatus>>,
    serial: u64,
    /// The skin on show. The shell's stand-in snapshot after quitting carries
    /// no saved choice, and the closing screen stays in the skin it is in.
    skin: Skin,
}

impl Controller {
    pub fn new(snapshot: Snapshot, tab: Tab) -> Self {
        Self {
            skin: snapshot.skin,
            snapshot: Rc::new(snapshot),
            view: Rc::new(ViewState {
                tab,
                ..ViewState::default()
            }),
            refused: None,
            sending: None,
            meters: None,
            serial: 0,
        }
    }

    pub fn snapshot(&self) -> &Rc<Snapshot> {
        &self.snapshot
    }

    pub fn view(&self) -> &ViewState {
        &self.view
    }

    pub fn change_view(&mut self, change: impl FnOnce(&mut ViewState)) {
        change(Rc::make_mut(&mut self.view));
    }

    pub fn skin(&self) -> Skin {
        self.skin
    }

    pub fn text(&self) -> &'static Text {
        ssr_i18n::screen_text(self.snapshot.language, self.skin)
    }

    pub fn moment(&self) -> Moment {
        let engine = match (&self.snapshot.phase, &self.meters) {
            (Phase::Running, Some(meters)) => Some(Rc::clone(meters)),
            _ => self.snapshot.engine.clone().map(Rc::new),
        };
        Moment {
            t: self.text(),
            snapshot: Rc::clone(&self.snapshot),
            view: Rc::clone(&self.view),
            engine,
            sending: self.sending.as_ref().map(|it| Rc::clone(&it.intent)),
            errors: self.errors(),
        }
    }

    fn errors(&self) -> Vec<Band> {
        let kept = self.snapshot.error.as_ref();
        let refused = self.refused.as_ref().filter(|error| Some(*error) != kept);
        let closed = |error: &UserError| {
            error.next == NextAction::None && self.view.dismissed.as_ref() == Some(&error.message)
        };
        let band = |kept: bool| {
            move |error: &UserError| Band {
                error: error.clone(),
                kept,
            }
        };
        refused
            .map(band(false))
            .into_iter()
            .chain(kept.filter(|error| !closed(error)).map(band(true)))
            .collect()
    }

    /// Takes the snapshot the shell sent.
    pub fn show(&mut self, next: Snapshot) {
        if state_of(&self.snapshot) != state_of(&next) {
            self.refused = None;
        }
        let message = next.error.as_ref().map(|error| &error.message);
        let dismissed = self.view.dismissed.is_some() && self.view.dismissed.as_ref() == message;
        let ready = next.phase == Phase::Ready;
        self.change_view(|view| {
            if !dismissed {
                view.dismissed = None;
            }
            if !ready {
                view.outputs_open = false;
            }
        });
        if next.phase != Phase::Quit {
            self.skin = next.skin;
        }
        self.meters = None;
        self.snapshot = Rc::new(next);
        // The shell replies first and publishes the snapshot right after, so
        // one that lands before the reply is not the answer yet.
        if self.sending.as_ref().is_some_and(|sending| sending.replied) {
            self.sending = None;
        }
    }

    /// Takes the running engine's status, about 30 times a second. Says
    /// whether there is anything new to draw.
    pub fn meter(&mut self, engine: EngineStatus) -> bool {
        if self.snapshot.phase != Phase::Running {
            return false;
        }
        self.meters = Some(Rc::new(engine));
        true
    }

    /// A control sends `intent`.
    pub fn begin(&mut self, intent: Intent) -> Begin {
        if self.sending.is_some() {
            return Begin::Busy;
        }
        if let Intent::SetSkin(to) = intent
            && to != self.skin
        {
            let question = match (self.skin, to) {
                (_, Skin::Playground) => Some(SkinQuestion::Enter),
                (Skin::Playground, to) => Some(SkinQuestion::Leave { to }),
                _ => None,
            };
            if question.is_some() {
                self.change_view(|view| view.skin_question = question);
                return Begin::Asked;
            }
        }
        self.start(intent)
    }

    /// The question's yes. Leaving the playground takes two.
    pub fn agree(&mut self) -> Option<(u64, Rc<Intent>)> {
        let question = self.view.skin_question?;
        let to = match question {
            SkinQuestion::Enter => Skin::Playground,
            SkinQuestion::Leave { to } => {
                self.change_view(|view| {
                    view.skin_question = Some(SkinQuestion::LeaveAgain { to });
                });
                return None;
            }
            SkinQuestion::LeaveAgain { to } => to,
        };
        self.change_view(|view| view.skin_question = None);
        match self.start(Intent::SetSkin(to)) {
            Begin::Send(serial) => self
                .sending
                .as_ref()
                .map(|sending| (serial, Rc::clone(&sending.intent))),
            Begin::Busy | Begin::Asked => None,
        }
    }

    /// The question's no: nothing is sent.
    pub fn decline(&mut self) {
        self.change_view(|view| view.skin_question = None);
    }

    fn start(&mut self, intent: Intent) -> Begin {
        if self.sending.is_some() {
            return Begin::Busy;
        }
        self.serial += 1;
        self.refused = None;
        self.sending = Some(Sending {
            serial: self.serial,
            intent: Rc::new(intent),
            replied: false,
        });
        Begin::Send(self.serial)
    }

    /// The supervisor answered. The controls stay locked until the snapshot
    /// that follows lands ([`Self::show`]) or [`Self::settle`] gives up on it,
    /// so they do not flash back to the old state.
    pub fn replied(&mut self, serial: u64, result: Result<(), UserError>) {
        let Some(sending) = self.sending.as_mut().filter(|it| it.serial == serial) else {
            return;
        };
        sending.replied = true;
        if let Err(error) = result {
            self.refused = Some(error);
        }
    }

    /// No snapshot followed the reply in time.
    pub fn settle(&mut self, serial: u64) {
        if self.sending.as_ref().is_some_and(|it| it.serial == serial) {
            self.sending = None;
        }
    }

    /// Shows an error that is not in a snapshot.
    pub fn report(&mut self, error: UserError) {
        self.refused = Some(error);
    }

    /// Closes a band; a kept error comes back once its sentence changes.
    pub fn dismiss(&mut self, error: &UserError) {
        if self.refused.as_ref() == Some(error) {
            self.refused = None;
        }
        if self.snapshot.error.as_ref() == Some(error) {
            self.change_view(|view| view.dismissed = Some(error.message.clone()));
        }
    }

    /// The band's "choose an output" outside the wizard: the status page with
    /// the list open.
    pub fn choose_output(&mut self) {
        self.change_view(|view| {
            view.tab = Tab::Status;
            view.outputs_open = true;
        });
    }
}

/// The part of a snapshot whose change ends a refused intent's band. The
/// health history moves on by itself every minute (ADR 0041) and the engine's
/// numbers every second, so only the engine's fault counts.
fn state_of(snapshot: &Snapshot) -> Snapshot {
    Snapshot {
        health: HealthHistory::default(),
        engine: snapshot.engine.as_ref().map(|engine| EngineStatus {
            fault: engine.fault.clone(),
            ..EngineStatus::default()
        }),
        ..snapshot.clone()
    }
}
