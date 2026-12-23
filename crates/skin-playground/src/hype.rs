//! What the playground's parts show, kept for as long as its window is open:
//! the tip, the toasts and the one favour being asked. It watches the screen
//! and never sends anything (법칙 3): an intent counts as used only once the
//! supervisor has taken it and the answer has landed.

use std::collections::HashSet;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    App, Context, Entity, FocusHandle, Global, SharedString, Subscription, Task, Window,
};
use screen_kit::Screen;
use screen_model::{Moment, SkinQuestion, Tab};
use ssr_i18n::screen::Own;
use ssr_types::app::{Intent, Phase};

use crate::features::{self, Feature};

/// How long a toast stays.
const TOAST: Duration = Duration::from_millis(4500);
/// How many show at once; an older one makes room.
const TOASTS: usize = 3;

/// What outlives a window (법칙 8): which features have asked, for as long as
/// the app runs.
struct Memory {
    asked: HashSet<&'static str>,
    /// Favours other than alms asked so far: they alternate.
    turns: usize,
    dice: u64,
}

impl Global for Memory {}

impl Default for Memory {
    fn default() -> Self {
        Self {
            asked: HashSet::new(),
            turns: 0,
            // The standard library's hasher is seeded from the OS.
            dice: RandomState::new().build_hasher().finish(),
        }
    }
}

impl Memory {
    /// A number below `sides`.
    fn roll(&mut self, sides: usize) -> usize {
        // SplitMix64.
        self.dice = self.dice.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut it = self.dice;
        it = (it ^ (it >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        it = (it ^ (it >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        it ^= it >> 31;
        (it % sides.max(1) as u64) as usize
    }
}

/// Makes the tips the same ones in the same order every time, from `seed`, so
/// a picture can be compared with the last one. Call it before [`crate::view`].
/// For the gallery and tests; the app never calls it.
pub fn hold_tips(cx: &mut App, seed: u64) {
    cx.default_global::<Memory>().dice = seed;
}

/// A favour asked for after a feature was used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Favour {
    Alms,
    Star,
    Rating,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Asking {
    pub favour: Favour,
    pub feature: Feature,
}

/// Whether there is anything to throw paper at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mood {
    Festive,
    Sober,
}

pub(crate) struct Toast {
    pub serial: u64,
    pub title: SharedString,
    pub body: SharedString,
    pub mood: Mood,
    _expiry: Task<()>,
}

/// An intent in flight.
struct Sent {
    intent: Rc<Intent>,
    refused: bool,
}

pub(crate) struct Hype {
    screen: Entity<Screen>,
    pub asking: Option<Asking>,
    pub toasts: Vec<Toast>,
    /// Which tip shows.
    pub tip: usize,
    /// The stars the pointer is over.
    pub lit: Option<usize>,
    /// The open dialog, and the button in it that comes first.
    pub dialog: FocusHandle,
    pub first: FocusHandle,
    pub stars: [FocusHandle; 5],
    /// What had the keyboard before the dialog.
    came_from: Option<FocusHandle>,
    sent: Option<Sent>,
    question: Option<SkinQuestion>,
    /// The page last seen; none in the wizard, which has no pages.
    tab: Option<Tab>,
    serial: u64,
    _watch: Subscription,
}

pub(crate) fn own(moment: &Moment) -> &'static Own {
    ssr_i18n::playground_text(moment.snapshot.language)
}

impl Hype {
    pub(crate) fn new(screen: Entity<Screen>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let watch = cx.observe_in(&screen, window, |this, _, window, cx| {
            this.watch(window, cx);
        });
        let tips = own(&screen.read(cx).controller().moment()).tips.len();
        let tip = cx.default_global::<Memory>().roll(tips);
        let mut this = Self {
            screen,
            asking: None,
            toasts: Vec::new(),
            tip,
            lit: None,
            dialog: cx.focus_handle(),
            first: cx.focus_handle(),
            stars: std::array::from_fn(|_| cx.focus_handle()),
            came_from: None,
            sent: None,
            question: None,
            tab: None,
            serial: 0,
            _watch: watch,
        };
        // A window opened again may find a question still open.
        this.watch(window, cx);
        this
    }

    /// The screen has changed: its meters, thirty times a second, or
    /// something worth a word.
    fn watch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let moment = self.screen.read(cx).controller().moment();
        if moment.snapshot.phase == Phase::Quit {
            if self.asking.is_some() || !self.toasts.is_empty() {
                self.asking = None;
                self.toasts.clear();
                self.redraw(cx);
            }
            return;
        }
        self.watch_question(&moment, window, cx);
        self.watch_sending(&moment, window, cx);
        self.watch_page(&moment, window, cx);
    }

    /// Leaving for another skin (법칙 10). The controller asks twice; this
    /// moves the keyboard along and thanks who stays.
    fn watch_question(&mut self, moment: &Moment, window: &mut Window, cx: &mut Context<Self>) {
        let question = moment.view.skin_question;
        if question == self.question {
            return;
        }
        self.question = question;
        if question.is_some() {
            // Whatever was being asked gives way.
            self.asking = None;
            self.take_focus(window, cx);
        } else {
            self.give_focus_back(window, cx);
            if !moment.is_sending(|intent| matches!(intent, Intent::SetSkin(_))) {
                let stay = &own(moment).stay;
                self.toast(stay.toast_title, stay.toast_body, Mood::Festive, cx);
            }
        }
        self.redraw(cx);
    }

    fn watch_sending(&mut self, moment: &Moment, window: &mut Window, cx: &mut Context<Self>) {
        let same = match (&self.sent, &moment.sending) {
            (Some(sent), Some(sending)) => Rc::ptr_eq(&sent.intent, sending),
            (None, None) => true,
            _ => false,
        };
        let refused = moment.errors.iter().any(|band| !band.kept);
        if !same {
            let sending = moment.sending.clone().map(|intent| Sent {
                intent,
                refused: false,
            });
            let landed = std::mem::replace(&mut self.sent, sending);
            // An error the supervisor keeps may be this very intent's, word
            // for word the one it had before, so nothing is congratulated
            // over an error.
            if let Some(landed) = landed
                && !landed.refused
                && !refused
                && moment.snapshot.error.is_none()
                && let Some(feature) = features::of_intent(&landed.intent)
            {
                let own = own(moment);
                let title = (own.toast.done_title)(&(feature.name)(&own.features));
                self.toast(title, own.toast.done_body, Mood::Festive, cx);
                self.ask(feature, window, cx);
            }
        }
        // The refusal goes with the snapshot that follows it, so it is noted
        // while it is there.
        if let Some(sent) = &mut self.sent {
            sent.refused |= refused;
        }
    }

    /// Another page: another tip, and the page asks once.
    fn watch_page(&mut self, moment: &Moment, window: &mut Window, cx: &mut Context<Self>) {
        if moment.is_setup() {
            return;
        }
        let tab = moment.view.tab;
        if self.tab.replace(tab).is_some_and(|before| before != tab) {
            self.next_tip(cx);
            self.ask(features::of_page(tab), window, cx);
        }
    }

    /// Never the same tip twice in a row.
    pub(crate) fn next_tip(&mut self, cx: &mut Context<Self>) {
        let tips = own(&self.screen.read(cx).controller().moment()).tips.len();
        let on = 1 + cx.default_global::<Memory>().roll(tips - 1);
        self.tip = (self.tip + on) % tips;
        self.redraw(cx);
    }

    /// Asks for a favour, once a feature and one at a time.
    fn ask(&mut self, feature: Feature, window: &mut Window, cx: &mut Context<Self>) {
        if self.asking.is_some() || self.question.is_some() {
            return;
        }
        let memory = cx.default_global::<Memory>();
        if !memory.asked.insert(feature.key) {
            return;
        }
        let favour = if feature.pro {
            Favour::Alms
        } else {
            memory.turns += 1;
            if memory.turns % 2 == 1 {
                Favour::Star
            } else {
                Favour::Rating
            }
        };
        self.asking = Some(Asking { favour, feature });
        self.lit = None;
        self.take_focus(window, cx);
        self.redraw(cx);
    }

    /// Closes the favour. What was done stays done.
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.asking.take().is_some() {
            self.give_focus_back(window, cx);
            self.redraw(cx);
        }
    }

    /// Lights the stars up to the one the pointer is over.
    pub(crate) fn light(&mut self, stars: Option<usize>, cx: &mut Context<Self>) {
        if self.lit != stars {
            self.lit = stars;
            self.redraw(cx);
        }
    }

    pub(crate) fn toast(
        &mut self,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
        mood: Mood,
        cx: &mut Context<Self>,
    ) {
        self.serial += 1;
        let serial = self.serial;
        let expiry = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TOAST).await;
            // The window may be gone by then.
            let _ = this.update(cx, |this, cx| this.drop_toast(serial, cx));
        });
        self.toasts.push(Toast {
            serial,
            title: title.into(),
            body: body.into(),
            mood,
            _expiry: expiry,
        });
        if self.toasts.len() > TOASTS {
            self.toasts.remove(0);
        }
        self.redraw(cx);
    }

    pub(crate) fn drop_toast(&mut self, serial: u64, cx: &mut Context<Self>) {
        self.toasts.retain(|toast| toast.serial != serial);
        self.redraw(cx);
    }

    /// The page is the console's and is drawn again when the screen says so;
    /// the app keeps its last drawing until then ([`skin_console::Trim`]).
    /// A change made while watching the screen comes back here once more and
    /// finds nothing new.
    fn redraw(&self, cx: &mut Context<Self>) {
        self.screen.update(cx, |_, cx| cx.notify());
    }

    fn take_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focused = window.focused(cx);
        if self.came_from.is_none() && focused.as_ref() != Some(&self.first) {
            self.came_from = focused;
        }
        window.focus(&self.first, cx);
    }

    /// With nothing to go back to the keyboard is lost with the dialog, and
    /// the console takes it to its page.
    fn give_focus_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(focus) = self.came_from.take() {
            window.focus(&focus, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seed_gives_the_same_rolls_and_every_side_comes_up() {
        let rolls = |seed| {
            let mut memory = Memory {
                dice: seed,
                ..Memory::default()
            };
            (0..1000).map(|_| memory.roll(50)).collect::<Vec<_>>()
        };
        assert_eq!(rolls(7), rolls(7));
        assert_ne!(rolls(7), rolls(8));
        assert_eq!(rolls(7).into_iter().collect::<HashSet<_>>().len(), 50);
    }
}
