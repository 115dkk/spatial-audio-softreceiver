//! Keep the supervisor's gaps distinct from padding before observation began.
use crate::{
    Text, Tone, Word,
    entrance::app_mode,
    format::{count, one_decimal},
};
use ssr_types::app::{HealthMinute, HealthPart, MinuteState, Snapshot};
use std::cmp::Reverse;

pub const PARTS: [HealthPart; 4] = [
    HealthPart::Driver,
    HealthPart::Engine,
    HealthPart::Output,
    HealthPart::Plugins,
];
pub const SLOTS: usize = 90;

/// App capture does not use the driver.
pub fn part_name(t: &Text, part: HealthPart, apps: bool) -> &'static str {
    let c = &t.console;
    match part {
        HealthPart::Driver if apps => c.part_driver_unused,
        HealthPart::Driver => c.part_driver,
        HealthPart::Engine => c.engine,
        HealthPart::Output => c.device,
        HealthPart::Plugins => c.part_plugins,
    }
}
/// One minute's state in words.
pub fn state_word(t: &Text, state: MinuteState) -> &'static str {
    let c = &t.console;
    match state {
        MinuteState::NoRecord => c.minute_no_record,
        MinuteState::Idle => c.minute_idle,
        MinuteState::Good => c.minute_good,
        MinuteState::Degraded => c.minute_degraded,
        MinuteState::Down => c.minute_down,
    }
}
/// Both idle and an unobserved minute have a quiet tone.
pub fn state_tone(state: MinuteState) -> Tone {
    match state {
        MinuteState::NoRecord | MinuteState::Idle => Tone::Off,
        MinuteState::Good => Tone::On,
        MinuteState::Degraded => Tone::Warning,
        MinuteState::Down => Tone::Error,
    }
}
fn state_of(m: &HealthMinute, part: HealthPart) -> MinuteState {
    match part {
        HealthPart::Driver => m.driver,
        HealthPart::Engine => m.engine,
        HealthPart::Output => m.output,
        HealthPart::Plugins => m.plugins,
    }
}
/// Percentage up among minutes in use. Degraded still counts as up.
pub fn uptime(minutes: &[HealthMinute], part: HealthPart) -> Option<f64> {
    let mut up = 0;
    let mut down = 0;
    for m in minutes {
        match state_of(m, part) {
            MinuteState::Good | MinuteState::Degraded => up += 1,
            MinuteState::Down => down += 1,
            _ => {}
        }
    }
    (up + down > 0).then(|| f64::from(up) / f64::from(up + down) * 100.)
}
/// The local wall clock so many minutes ago, in milliseconds. It is asked for
/// each time by itself: the clocks may have been put forward or back since.
pub type Clock<'a> = &'a dyn Fn(usize) -> i64;
/// The time of day so many minutes ago.
pub fn at(t: &Text, ago: usize, clock: Clock<'_>) -> String {
    let minute = clock(ago).div_euclid(60_000).rem_euclid(1440);
    let when = if ago == 0 {
        t.console.check_now.into()
    } else {
        (t.console.minutes_ago)(&ago)
    };
    format!("{:02}:{:02} ({when})", minute / 60, minute % 60)
}
/// The worst part in use in the most recent minute; ties follow `PARTS`.
pub fn summary(t: &Text, minutes: &[HealthMinute], apps: bool) -> Word {
    let c = &t.console;
    let Some(last) = minutes.last() else {
        return Word::new(c.history_empty, Tone::Off);
    };
    for state in [MinuteState::Down, MinuteState::Degraded, MinuteState::Good] {
        if let Some(part) = PARTS.into_iter().find(|&p| state_of(last, p) == state) {
            if state == MinuteState::Good {
                return Word::new(c.history_good, Tone::On);
            }
            return Word::new(
                (c.part_state)(&part_name(t, part, apps), &state_word(t, state)),
                state_tone(state),
            );
        }
    }
    Word::new(c.history_idle, Tone::Off)
}
/// Zero minutes ago means the minute in progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HistorySelection {
    pub part: HealthPart,
    pub ago: usize,
}
/// Read the selected minute; padded slots have no synthetic counters.
pub fn readout(t: &Text, s: &Snapshot, sel: HistorySelection, clock: Clock<'_>) -> String {
    let c = &t.console;
    let minute = s.health.minutes.iter().rev().take(SLOTS).nth(sel.ago);
    let state = minute.map_or(MinuteState::NoRecord, |m| state_of(m, sel.part));
    let line = (c.readout_state)(
        &at(t, sel.ago, clock),
        &part_name(t, sel.part, app_mode(s)),
        &state_word(t, state),
    );
    let Some(m) = minute else { return line };
    format!(
        "{line} {}",
        (c.readout_counts)(
            &count(m.underruns.into()),
            &count(m.output_recoveries.into())
        )
    )
}
/// One component, oldest minute first. The last slot is current.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryRow {
    pub part: HealthPart,
    pub name: &'static str,
    pub slots: [MinuteState; SLOTS],
    pub uptime: String,
    pub label: String,
}
/// Incident indices refer to the visible window, before left padding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncidentRow {
    pub part: HealthPart,
    pub first: usize,
    pub last: usize,
    pub title: Word,
    pub state: Word,
    pub start: String,
    pub end: String,
    pub duration: String,
    pub counts: String,
}
/// All four parts and the supervisor's incidents, newest incident first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History {
    pub summary: Word,
    pub rows: [HistoryRow; 4],
    pub incidents: Vec<IncidentRow>,
}
/// Clip incidents to the last 90 minutes without inventing observations.
pub fn history(t: &Text, s: &Snapshot, clock: Clock<'_>) -> History {
    let c = &t.console;
    let apps = app_mode(s);
    let shift = s.health.minutes.len().saturating_sub(SLOTS);
    let minutes = &s.health.minutes[shift..];
    let rows = PARTS.map(|part| {
        let name = part_name(t, part, apps);
        let mut slots = [MinuteState::NoRecord; SLOTS];
        for (slot, m) in slots[SLOTS - minutes.len()..].iter_mut().zip(minutes) {
            *slot = state_of(m, part);
        }
        let uptime =
            uptime(minutes, part).map_or_else(|| "-".into(), |p| format!("{}%", one_decimal(p)));
        let n = |state| slots.iter().filter(|&&v| v == state).count();
        let label = (c.row_label)(
            &name,
            &state_word(t, slots[SLOTS - 1]),
            &uptime,
            &n(MinuteState::Degraded),
            &n(MinuteState::Down),
        );
        HistoryRow {
            part,
            name,
            slots,
            uptime,
            label,
        }
    });
    let mut incidents: Vec<_> = s
        .health
        .incidents
        .iter()
        .filter_map(|i| {
            let first = (i.first as usize).saturating_sub(shift);
            let last = (i.last as usize).checked_sub(shift)?;
            if last >= minutes.len() || first > last {
                return None;
            }
            let time = |index| at(t, minutes.len() - 1 - index, clock);
            let tone = state_tone(i.worst);
            let mut counts = vec![];
            if i.underruns > 0 {
                counts.push((t.status.asio_underruns)(&count(i.underruns.into())));
            }
            if i.output_recoveries > 0 {
                counts.push((c.recoveries)(&count(i.output_recoveries.into())));
            }
            Some(IncidentRow {
                part: i.part,
                first,
                last,
                title: Word::new(
                    (c.part_state)(&part_name(t, i.part, apps), &state_word(t, i.worst)),
                    tone,
                ),
                state: if i.open {
                    Word::new(c.incident_open, tone)
                } else {
                    Word::new(c.incident_closed, Tone::On)
                },
                start: time(first),
                end: if i.open {
                    c.check_now.into()
                } else {
                    time(last)
                },
                duration: (c.duration_minutes)(&(last - first + 1)),
                counts: if counts.is_empty() {
                    "-".into()
                } else {
                    counts.join(", ")
                },
            })
        })
        .collect();
    incidents.sort_by_key(|i| Reverse((i.last, i.first)));
    History {
        summary: summary(t, minutes, apps),
        rows,
        incidents,
    }
}
