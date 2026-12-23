//! The wall clock, for the status history alone.

use gpui_kit::{App, Global};
use jiff::{SignedDuration, ZonedDateTime};

/// One time of day, in milliseconds.
struct Held(i64);

impl Global for Held {}

/// Holds the status history's clock at `hour`:`minute`, so a picture is the
/// same whenever it is taken. For the gallery and tests; the app never calls
/// it.
pub fn hold_clock(cx: &mut App, hour: u8, minute: u8) {
    let minutes = i64::from(hour) * 60 + i64::from(minute);
    cx.set_global(Held(minutes * 60_000));
}

/// The local wall clock so many minutes ago, in milliseconds. Only its time of
/// day is meant.
pub(crate) fn local(cx: &App) -> impl Fn(usize) -> i64 + use<> {
    let held = cx.try_global::<Held>().map(|held| held.0);
    let now = ZonedDateTime::now();
    move |ago| {
        let ago = i64::try_from(ago).unwrap_or(0);
        if let Some(held) = held {
            return held - ago * 60_000;
        }
        let then = now.saturating_sub(SignedDuration::from_mins(ago));
        then.timestamp().as_millisecond() + i64::from(then.offset().seconds()) * 1000
    }
}
