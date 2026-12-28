//! What a knob's turn has made of its value until that is sent. The box keeps
//! it, not the painted frame and not the knob's element: several events come
//! between two frames, and the face can change before the wheel rests.

use std::mem;
use std::time::Duration;

use gpui_kit::{App, Context, Entity, Pixels, Point, ScrollDelta, Task};
use screen_kit::{Screen, design};
use screen_model::Moment;
use screen_model::profile::{GAIN_MAX, GAIN_MIN, GAIN_STEP, gain};
use screen_model::settings::asio_settings;
use ssr_types::app::{AsioSettings, Intent};

use crate::Pedal;
use crate::frame::takes;

/// How long after the wheel last ran the value is sent.
const WHEEL_REST: Duration = Duration::from_millis(450);
/// What the wheel has to run for a step, in lines and in pixels. A mouse's
/// notch is more than one of them and turns one step; a touchpad sends the
/// same way in many small pieces, and a step for each would run the volume
/// off.
const NOTCH: (f32, f32) = (1., 20.);
/// How far the hand moves for a step, in pixels.
const PULL: f32 = 4.;

/// The knobs that are turned to a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dial {
    /// LEVEL.
    Gain,
    /// The ASIO input's attenuation of the system's sound.
    Attenuation,
}

impl Dial {
    pub(crate) const ALL: [Self; 2] = [Self::Gain, Self::Attenuation];
    /// The keys that turn it.
    pub(crate) const KEYS: [&str; 8] = [
        "up", "down", "left", "right", "pageup", "pagedown", "home", "end",
    ];

    /// The least, the most and a step.
    pub(crate) fn scale(self) -> (f32, f32, f32) {
        match self {
            Self::Gain => (GAIN_MIN, GAIN_MAX, GAIN_STEP),
            Self::Attenuation => (0., AsioSettings::MAX_SYSTEM_ATTENUATION_DB, 1.),
        }
    }

    /// The snapshot's value, or the one in flight.
    pub(crate) fn settled(self, moment: &Moment) -> f32 {
        match self {
            Self::Gain => gain(moment),
            Self::Attenuation => asio_settings(moment).system_attenuation_db,
        }
    }

    pub(crate) fn intent(self, value: f32) -> Intent {
        match self {
            Self::Gain => Intent::SetGain(value),
            Self::Attenuation => Intent::SetAsioSystemAttenuation(value),
        }
    }

    fn snap(self, value: f32) -> f32 {
        let (min, max, step) = self.scale();
        ((value / step).round() * step).clamp(min, max)
    }

    /// Sends the value if it is not the one that stands. The box takes none
    /// in the setup and while it quits.
    fn send(self, value: f32, screen: &Entity<Screen>, cx: &mut App) {
        let moment = screen.read(cx).controller().moment();
        if takes(&moment.snapshot.phase) && value != self.settled(&moment) {
            screen.update(cx, |screen, cx| screen.send(self.intent(value), cx));
        }
    }
}

/// One knob's turn, from the first touch to the send.
#[derive(Debug, Default)]
pub(crate) struct Turn {
    /// What it was turned to.
    value: Option<f32>,
    /// Where the hand took hold, and the value there.
    from: Option<(Point<Pixels>, f32)>,
    /// What the wheel ran since the last step.
    run: f32,
    /// Ends the turn once the wheel rests.
    rest: Option<Task<()>>,
    /// Let go of; the value waits for the intent in flight.
    over: bool,
}

impl Turn {
    /// Something still turns the knob.
    pub(crate) fn runs(&self) -> bool {
        self.shown().is_some() && !self.over
    }

    /// What the knob shows instead of the snapshot's value.
    pub(crate) fn shown(&self) -> Option<f32> {
        self.value.or(self.from.map(|(_, start)| start))
    }
}

fn busy(screen: &Entity<Screen>, cx: &App) -> bool {
    screen.read(cx).controller().moment().busy()
}

/// How far the wheel ran, in steps, from its last piece and what was over
/// from those before it. Gives the step to turn, and what is over now.
fn wheel(over: f32, delta: ScrollDelta) -> (f32, f32) {
    let run = match delta {
        ScrollDelta::Lines(by) => by.y / NOTCH.0,
        ScrollDelta::Pixels(by) => f32::from(by.y) / NOTCH.1,
    };
    // A turn the other way starts afresh.
    let run = if run * over < 0. { run } else { over + run };
    if run.abs() < 1. {
        (0., run)
    } else {
        (run.signum(), 0.)
    }
}

impl Pedal {
    pub(crate) fn dial(&self, dial: Dial) -> &Turn {
        match dial {
            Dial::Gain => &self.gain,
            Dial::Attenuation => &self.attenuation,
        }
    }

    fn dial_mut(&mut self, dial: Dial) -> &mut Turn {
        match dial {
            Dial::Gain => &mut self.gain,
            Dial::Attenuation => &mut self.attenuation,
        }
    }

    /// Where a turn goes on from. Nothing begins while an intent is in
    /// flight, which the last frame may not show yet.
    fn standing(&self, dial: Dial, cx: &App) -> Option<f32> {
        self.dial(dial).shown().or_else(|| {
            let moment = self.screen.read(cx).controller().moment();
            (!moment.busy()).then(|| dial.settled(&moment))
        })
    }

    fn turn_to(&mut self, dial: Dial, to: impl FnOnce(f32) -> f32, cx: &mut Context<Self>) {
        let Some(value) = self.standing(dial, cx) else {
            return;
        };
        let to = dial.snap(to(value));
        let turn = self.dial_mut(dial);
        turn.over = false;
        if to != value {
            turn.value = Some(to);
            cx.notify();
        }
    }

    /// The hand takes hold at `at`. Says whether the knob can be turned.
    pub(crate) fn grab(&mut self, dial: Dial, at: Point<Pixels>, cx: &App) -> bool {
        let Some(value) = self.standing(dial, cx) else {
            return false;
        };
        let turn = self.dial_mut(dial);
        turn.from = Some((at, value));
        turn.rest = None;
        turn.over = false;
        true
    }

    /// The hand moves, on the knob or off it. Up or right turns it up.
    pub(crate) fn pull(&mut self, dial: Dial, at: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some((from, start)) = self.dial(dial).from {
            let moved = at - from;
            let steps = design(moved.x - moved.y) / PULL;
            self.turn_to(dial, |_| start + steps * dial.scale().2, cx);
        }
    }

    /// One of [`Dial::KEYS`] goes down.
    pub(crate) fn press(&mut self, dial: Dial, key: &str, cx: &mut Context<Self>) {
        let (min, max, step) = dial.scale();
        // The key coming up ends the turn now.
        self.dial_mut(dial).rest = None;
        self.turn_to(
            dial,
            |value| match key {
                "up" | "right" => value + step,
                "down" | "left" => value - step,
                "pageup" => value + 10. * step,
                "pagedown" => value - 10. * step,
                "home" => min,
                "end" => max,
                _ => value,
            },
            cx,
        );
    }

    /// The wheel runs over the knob.
    pub(crate) fn roll(&mut self, dial: Dial, delta: ScrollDelta, cx: &mut Context<Self>) {
        if self.standing(dial, cx).is_none() {
            return;
        }
        let rest = cx.spawn(async move |pedal, cx| {
            cx.background_executor().timer(WHEEL_REST).await;
            // The box may be gone by then.
            let _ = pedal.update(cx, |pedal, cx| {
                // Ending the turn drops this task, which still runs.
                if let Some(rest) = pedal.dial_mut(dial).rest.take() {
                    rest.detach();
                }
                pedal.finish(dial, cx);
            });
        });
        let turn = self.dial_mut(dial);
        let (by, over) = wheel(turn.run, delta);
        turn.run = over;
        turn.rest = Some(rest);
        self.turn_to(dial, |value| value + by * dial.scale().2, cx);
    }

    /// The keys or the wheel are done. The hand, if it is on the knob, goes
    /// on with the turn.
    pub(crate) fn finish(&mut self, dial: Dial, cx: &mut Context<Self>) {
        let turn = self.dial_mut(dial);
        if turn.from.is_some() {
            return;
        }
        turn.rest = None;
        turn.over = true;
        self.flush(cx);
    }

    /// The keyboard is not on the knob, so no key coming up ends the turn.
    /// The hand and the wheel do without it.
    pub(crate) fn unwatched(&mut self, dial: Dial, cx: &mut Context<Self>) {
        if self.dial(dial).rest.is_none() {
            self.finish(dial, cx);
        }
    }

    /// The button comes up, wherever the pointer is.
    pub(crate) fn release(&mut self, dial: Dial, cx: &mut Context<Self>) {
        if self.dial(dial).from.is_some() {
            self.let_go(dial, cx);
        }
    }

    /// Whatever turned the knob is gone.
    pub(crate) fn let_go(&mut self, dial: Dial, cx: &mut Context<Self>) {
        self.dial_mut(dial).from = None;
        self.finish(dial, cx);
    }

    /// Sends what was let go of, once nothing else is in flight, and forgets
    /// it.
    pub(crate) fn flush(&mut self, cx: &mut Context<Self>) {
        for dial in Dial::ALL {
            let turn = self.dial(dial);
            if !turn.over || turn.value.is_some() && busy(&self.screen, cx) {
                continue;
            }
            if let Some(value) = mem::take(self.dial_mut(dial)).value {
                dial.send(value, &self.screen, cx);
            }
            cx.notify();
        }
    }

    /// The box goes, with its window or for another skin, and the screen
    /// stays.
    pub(crate) fn leave(&mut self, cx: &mut App) {
        for dial in Dial::ALL {
            let Some(value) = mem::take(self.dial_mut(dial)).value else {
                continue;
            };
            if !busy(&self.screen, cx) {
                dial.send(value, &self.screen, cx);
                continue;
            }
            let mut value = Some(value);
            cx.observe(&self.screen, move |screen, cx| {
                if !busy(&screen, cx)
                    && let Some(value) = value.take()
                {
                    dial.send(value, &screen, cx);
                }
            })
            .detach();
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::point;
    use screen_kit::px;

    use super::*;

    #[test]
    fn a_notch_is_a_step_and_a_touchpads_pieces_add_up_to_one() {
        let lines = |y: f32| ScrollDelta::Lines(point(0., y));
        assert_eq!(wheel(0., lines(3.)), (1., 0.));
        assert_eq!(wheel(0., lines(-3.)), (-1., 0.));
        let (mut turned, mut over) = (0., 0.);
        for _ in 0..40 {
            let (by, left) = wheel(over, lines(0.075));
            turned += by;
            over = left;
        }
        assert_eq!(turned, 2.);
        // The other way, what was over is forgotten.
        assert_eq!(wheel(0.9, lines(-0.2)), (0., -0.2));
        let pixels = |y: f32| ScrollDelta::Pixels(point(px(0.), px(y)));
        assert_eq!(wheel(0., pixels(4.)), (0., 0.2));
    }
}
