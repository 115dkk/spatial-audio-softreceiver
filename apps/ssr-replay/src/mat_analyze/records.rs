//! Test the probe's own observations, not a playback format (ADR 0005).
use super::{Clocks, Frame, ObjectResult, Span, Truth, parallel, probe, samples, state_at};
use serde::Serialize;
use std::collections::BTreeMap;

pub(super) struct Layout {
    pub samples: Vec<Span>,
    pub gaps: Vec<Span>,
}
impl Layout {
    pub fn middle(&self) -> usize {
        self.samples[self.samples.len() / 2 - 1].end()
    }
    pub fn observe(bytes: &[u8]) -> Option<Self> {
        // Match the observed size field, NOT the gain-dependent last two
        // bytes or a fixed channel count. Walk past entire sample areas.
        let mut samples = Vec::new();
        let mut gaps = Vec::new();
        let mut cursor = 0;
        let mut p = 0;
        while p + 7 <= bytes.len() {
            let n = match &bytes[p..p + 5] {
                [0xc3, _, _, 0x43, 0xc2] => 960,
                [0xc3, _, _, 0x40, 0xf2] => 240,
                _ => {
                    p += 1;
                    continue;
                }
            };
            if p + 7 + n > bytes.len() {
                return None;
            }
            if p > cursor {
                gaps.push(Span {
                    offset: cursor,
                    length: p - cursor,
                });
            }
            samples.push(Span {
                offset: p + 7,
                length: n,
            });
            p += 7 + n;
            cursor = p;
        }
        if cursor < bytes.len() {
            gaps.push(Span {
                offset: cursor,
                length: bytes.len() - cursor,
            });
        }
        if samples.is_empty() || !samples.len().is_multiple_of(2) {
            return None;
        }
        let (a, b) = samples.split_at(samples.len() / 2);
        if !a.iter().zip(b).all(|(a, b)| a.length == b.length) {
            return None;
        }
        Some(Self { samples, gaps })
    }
    fn headers(&self) -> Vec<(Span, usize)> {
        let mut headers = Vec::new();
        for &s in &self.gaps {
            let limit = if s.offset == 0 || s.offset == self.middle() {
                192
            } else {
                32
            };
            headers.push((s, limit));
        }
        headers.extend(self.samples.iter().map(|s| {
            (
                Span {
                    offset: s.offset - 7,
                    length: 7,
                },
                32,
            )
        }));
        headers.sort_by_key(|(s, _)| s.offset);
        headers
    }
}

#[derive(Default, Debug, Serialize)]
pub(super) struct Measurements {
    pub recognized: usize,
    pub patterns: Vec<Pattern>,
    pub stereo: Vec<(usize, usize, usize)>, // index, nonzero, inspected
    pub levels: [Mean; 2],                  // volume 1, 0.5
    pub lfe: Vec<FilterFit>,
}
#[derive(Default, Debug, Serialize)]
pub(super) struct Mean {
    pub chunks: usize,
    pub mean: f64,
}
impl Mean {
    pub fn add(&mut self, x: f64) {
        self.chunks += 1;
        self.mean += (x - self.mean) / self.chunks as f64;
    }
}
#[derive(Debug, Serialize)]
pub(super) struct Pattern {
    pub silent: bool,
    pub length: usize,
    pub frames: usize,
    pub count: usize,
    pub first: Span,
    pub masked: String,
}
#[derive(Debug, Serialize)]
pub(super) struct FilterFit {
    pub cutoff: usize,
    pub lag: i64,
    pub r: f64,
    pub samples: usize,
}

// Align by record ordinal, not absolute byte: two bursts of the same size
// need not divide their metadata bytes identically between the halves.
fn patterns(group: &[(&Frame, &Layout)], silent: bool) -> Vec<Pattern> {
    type Mask = (Span, Vec<Option<u8>>, usize);
    let mut masks: BTreeMap<(usize, usize), Mask> = BTreeMap::new();
    for (f, layout) in group {
        for (i, (s, limit)) in layout.headers().into_iter().enumerate() {
            let data = &f.content[s.offset..s.offset + s.length.min(limit)];
            let (_, mask, n) = masks
                .entry((i, s.length))
                .or_insert_with(|| (s, data.iter().copied().map(Some).collect(), 0));
            *n += 1;
            for (v, &b) in mask.iter_mut().zip(data) {
                if *v != Some(b) {
                    *v = None
                }
            }
        }
    }
    let mut out: Vec<Pattern> = Vec::new();
    for (first, mask, frames) in masks.into_values() {
        let masked: String = mask
            .into_iter()
            .map(|b| b.map_or_else(|| "..".into(), |v| format!("{v:02x}")))
            .collect();
        if let Some(p) = out
            .iter_mut()
            .find(|p| p.first.length == first.length && p.masked == masked && p.frames == frames)
        {
            p.count += 1;
        } else {
            out.push(Pattern {
                silent,
                length: group[0].0.content.len(),
                frames,
                count: 1,
                first,
                masked,
            });
        }
    }
    out
}

pub(super) fn measure(
    frames: &[&Frame],
    layouts: &[Option<Layout>],
    clock: &Clocks,
    truth: &Truth,
    objects: &[ObjectResult],
    lag: i64,
) -> Measurements {
    let mut m = Measurements::default();
    let mut groups = BTreeMap::new();
    let mut slots = BTreeMap::new();
    for (i, o) in objects.iter().enumerate() {
        let Some(obs) = o.best() else { continue };
        let k = frames.partition_point(|f| f.index < obs.burst);
        if let Some(l) = &layouts[k]
            && let Some(slot) = l
                .samples
                .iter()
                .position(|s| s.offset.abs_diff(obs.chunks[0].offset) <= 1 && s.length == 960)
        {
            slots.insert(slot, i);
        }
    }
    let index = |name: &str| truth.objects.iter().position(|o| o.kind.ends_with(name));
    let lfe = index("LowFrequency");
    m.stereo = ["StereoLeft", "StereoRight"]
        .iter()
        .filter_map(|s| Some((index(s)?, 0, 0)))
        .collect();
    let mut low = Vec::new();
    for (&f, l) in frames.iter().zip(layouts) {
        let Some(layout) = l else { continue };
        m.recognized += 1;
        let t = clock.estimate(f, truth, lag);
        let silent = (4800..38400).contains(&t);
        if silent || t >= probe::RATE as i64 {
            groups
                .entry((silent, f.content.len()))
                .or_insert_with(Vec::new)
                .push((f, layout));
        }
        for (half, spans) in layout.samples.chunks(layout.samples.len() / 2).enumerate() {
            let Some(start) = clock.sample(f, half) else {
                continue;
            };
            for (slot, &s) in spans.iter().enumerate() {
                let data = &f.content[s.offset..s.end()];
                let solo = |i| {
                    let a = probe::solo_start(i) as i64;
                    let b = probe::solo_start(i + 1) as i64;
                    let step = 480 / (s.length / 2) as i64;
                    let at = |x: i64| ((x - start + step - 1) / step).clamp(0, 480 / step) as usize;
                    at(a)..at(b)
                };
                for (i, n, total) in &mut m.stereo {
                    let range = solo(*i);
                    let part = &data[range.start * 2..range.end * 2];
                    *n += part.iter().filter(|&&b| b != 0).count();
                    *total += part.len();
                }
                let value =
                    |k: usize| f64::from(i16::from_be_bytes([data[2 * k], data[2 * k + 1]]));
                if s.length == 240
                    && let Some(i) = lfe
                {
                    low.extend(solo(i).map(|k| (start + 4 * k as i64, value(k))));
                } else if s.length == 960
                    && start >= probe::together_start(objects.len()) as i64
                    && let Some(&i) = slots.get(&slot)
                    && let Some(state) = state_at(truth, i, start)
                    && [1.0, 0.5].contains(&state.volume)
                {
                    let level = (0..480).map(|k| value(k).abs()).sum::<f64>() / (480.0 * 8192.0);
                    m.levels[usize::from(state.volume == 0.5)].add(level);
                }
            }
        }
    }
    let largest = groups
        .iter()
        .filter(|((silent, _), _)| !*silent)
        .max_by_key(|(_, g)| g.len())
        .map(|(k, _)| *k);
    for (key, g) in groups {
        if key.0 || Some(key) == largest {
            m.patterns.extend(patterns(&g, key.0));
        }
    }
    if let Some(i) = lfe
        && low.len() >= 120
    {
        m.lfe = filters(&low, truth.objects[i].seed, i);
    }
    m
}

// Symmetric Hann-windowed sinc. Keep all four phases by evaluating the
// filtered reference at the original rate and sampling every fourth point
// at each trial lag. Out-of-solo input was zero, not a cyclic extension.
fn filters(low: &[(i64, f64)], seed: u16, i: usize) -> Vec<FilterFit> {
    use std::f64::consts::PI;
    let (signal, _) = samples::sequence(seed);
    let start = probe::solo_start(i) as i64;
    let length = (probe::RATE / 2) as usize;
    const R: usize = 512;
    const LIMIT: usize = 4800;
    let mut padded = vec![0.; length + 2 * (LIMIT + R)];
    for k in 0..length {
        padded[LIMIT + R + k] = signal[(k + start as usize) % probe::PERIOD];
    }
    let n = low.len() as f64;
    let mean = low.iter().map(|p| p.1).sum::<f64>() / n;
    let observed: Vec<_> = low
        .iter()
        .map(|&(t, y)| ((t - start) as usize, y - mean))
        .collect();
    let yy = observed.iter().map(|(_, y)| y * y).sum::<f64>();
    if yy == 0. {
        return Vec::new();
    }
    let mut fits = parallel(5, |j| {
        let cutoff = [120, 250, 1000, 3000, 5500][j];
        let w = 2. * PI * cutoff as f64 / probe::RATE as f64;
        let impulse: Vec<_> = (0..=2 * R)
            .map(|k| {
                let t = k as f64 - R as f64;
                if t == 0. {
                    w
                } else {
                    (w * t).sin() / t * (0.5 + 0.5 * (PI * t / R as f64).cos())
                }
            })
            .collect();
        let reference: Vec<f64> = padded
            .windows(impulse.len())
            .map(|chunk| chunk.iter().zip(&impulse).map(|(v, h)| v * h).sum())
            .collect();
        let mut best = FilterFit {
            cutoff,
            lag: 0,
            r: 0.,
            samples: low.len(),
        };
        for shift in 0..=2 * LIMIT {
            let (mut x, mut xx, mut xy) = (0., 0., 0.);
            for &(t, y) in &observed {
                let v = reference[t + shift];
                x += v;
                xx += v * v;
                xy += v * y;
            }
            let norm = ((xx - x * x / n) * yy).sqrt();
            if norm > 0. && (xy / norm).abs() > best.r.abs() {
                best.r = xy / norm;
                best.lag = LIMIT as i64 - shift as i64;
            }
        }
        best
    });
    fits.sort_by(|a, b| b.r.abs().total_cmp(&a.r.abs()));
    fits
}
