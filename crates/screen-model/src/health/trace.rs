//! Meter history belongs to the window, not the supervisor.
use std::collections::{HashMap, VecDeque};

pub const WINDOW_MS: u64 = 60_000;
pub const SAMPLE_MS: u64 = 250;

/// One minute of samples per series, including both ends of the window.
#[derive(Debug, Default, Clone)]
pub struct Traces {
    series: HashMap<String, VecDeque<(u64, f64)>>,
    last: Option<u64>,
}
impl Traces {
    /// Sample all series together, at most four times a second. Time is monotonic ms.
    pub fn sample<'a>(
        &mut self,
        now: u64,
        values: impl IntoIterator<Item = (&'a str, Option<f64>)>,
    ) -> bool {
        if self
            .last
            .is_some_and(|last| now.saturating_sub(last) < SAMPLE_MS)
        {
            return false;
        }
        self.last = Some(now);
        for list in self.series.values_mut() {
            while list.front().is_some_and(|&(t, _)| now - t > WINDOW_MS) {
                list.pop_front();
            }
        }
        for (key, value) in values {
            let Some(v) = value.filter(|v| v.is_finite()) else {
                continue;
            };
            let list = if let Some(list) = self.series.get_mut(key) {
                list
            } else {
                self.series.entry(key.into()).or_default()
            };
            if let Some((t, previous)) = list.back_mut()
                && *t == now
            {
                *previous = v;
            } else {
                list.push_back((now, v));
            }
        }
        true
    }
    /// Drop all observations when the window closes or the engine stops.
    pub fn clear(&mut self) {
        self.series.clear();
        self.last = None;
    }
    /// Polyline points in drawing units, with now at the right edge. Flat lines are centred.
    pub fn points(&self, key: &str, now: u64, width: f64, height: f64) -> Option<Vec<(f64, f64)>> {
        let list = self.series.get(key)?;
        let visible = list
            .iter()
            .filter(|&&(t, _)| now.saturating_sub(t) <= WINDOW_MS);
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut n = 0;
        for &(_, v) in visible.clone() {
            low = low.min(v);
            high = high.max(v);
            n += 1;
        }
        if n < 2 {
            return None;
        }
        Some(
            visible
                .map(|&(t, v)| {
                    let x = width - now.saturating_sub(t) as f64 / WINDOW_MS as f64 * width;
                    let y = if high == low {
                        height / 2.
                    } else {
                        2. + (1. - (v - low) / (high - low)) * (height - 4.)
                    };
                    (x, y)
                })
                .collect(),
        )
    }
}
