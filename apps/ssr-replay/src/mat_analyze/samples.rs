//! Search the excitation itself, never a particular packet structure. All offsets
//! and steps are in bytes in the deframer's coordinate system (before Swap16).
use super::{Frame, Truth, parallel, probe, sample_time};
use serde::Serialize;
use std::collections::BTreeMap;

const STATE: usize = 15;
const MIN_RUN: usize = STATE + 9;
const MAX_STEP: usize = 256;
const LAG_LIMIT: i64 = probe::RATE as i64 / 2;
/// Samples of a channel that pass while one MAT burst is sent: 61440 bytes of a
/// carrier of 192 kHz, eight channels and 16 bits, heard at 48 kHz.
const PER_BURST: i64 = 960;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub(super) enum Encoding {
    I16,
    I24,
    I32,
    F32,
    I20In24Left,
    I20In24Right,
    I20In32Left,
    I20In32Right,
    I24In32Left,
    I24In32Right,
}
use Encoding::*;
const ENCODINGS: [Encoding; 10] = [
    I16,
    I24,
    I32,
    F32,
    I20In24Left,
    I20In24Right,
    I20In32Left,
    I20In32Right,
    I24In32Left,
    I24In32Right,
];

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub(super) enum Order {
    Le,
    Be,
    Swap16,
}

impl Encoding {
    pub(super) fn width(self) -> usize {
        match self {
            I16 => 2,
            I24 | I20In24Left | I20In24Right => 3,
            _ => 4,
        }
    }

    fn decode(self, raw: u32) -> f64 {
        // Sign extend from the valid bits. Allow both sign and zero extension
        // above a right-justified sample, but not arbitrary adjacent bytes.
        let bits = match self {
            F32 => return f64::from(f32::from_bits(raw)),
            I16 => 16,
            I24 | I24In32Left | I24In32Right => 24,
            I32 => 32,
            _ => 20,
        };
        let container = self.width() * 8;
        let pad = container - bits;
        let word = match self {
            I20In24Left | I20In32Left | I24In32Left => {
                if raw & ((1 << pad) - 1) != 0 {
                    return 0.0;
                }
                raw >> pad
            }
            I20In24Right | I20In32Right | I24In32Right => {
                if raw >> bits != 0 && raw >> (bits - 1) != (1 << (pad + 1)) - 1 {
                    return 0.0;
                }
                raw
            }
            _ => raw,
        };
        (word << (32 - bits)) as i32 as f64 / 2147483648.0
    }
}

impl Order {
    pub(super) fn byte(self, offset: usize, width: usize, i: usize) -> usize {
        match self {
            Self::Le => offset + i,
            Self::Be => offset + width - 1 - i,
            Self::Swap16 => (offset + i) ^ 1,
        }
    }
}

fn value(bytes: &[u8], offset: usize, encoding: Encoding, order: Order) -> f64 {
    let width = encoding.width();
    let mut raw = 0;
    for i in 0..width {
        let Some(&byte) = bytes.get(order.byte(offset, width, i)) else {
            return 0.0;
        };
        raw |= u32::from(byte) << (8 * i);
    }
    let v = encoding.decode(raw);
    if v.abs() <= 1.0 && v.abs() >= f32::MIN_POSITIVE as f64 {
        v
    } else {
        0.0
    }
}

pub(super) fn sequence(seed: u16) -> (Vec<f64>, Vec<usize>) {
    let mut l = probe::Lfsr::new(seed).expect("validated truth");
    let signal: Vec<_> = (0..probe::PERIOD).map(|_| f64::from(l.sample())).collect();
    let mut phases = vec![0; 1 << STATE];
    let mut state = 0;
    for k in (0..probe::PERIOD + STATE - 1).rev() {
        state = (state << 1 | usize::from(signal[k % probe::PERIOD] > 0.0)) & 0x7fff;
        if k < probe::PERIOD {
            phases[state] = k;
        }
    }
    (signal, phases)
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub(super) struct Run {
    pub offset: usize,
    pub step: usize,
    pub encoding: Encoding,
    pub order: Order,
    pub samples: usize,
    pub phase: usize,
}
impl Run {
    fn end_phase(self) -> usize {
        (self.phase + self.samples) % probe::PERIOD
    }
    fn end(self) -> usize {
        self.offset + (self.samples - 1) * self.step + self.encoding.width()
    }
    pub fn mark(self, mask: &mut [bool]) {
        let w = self.encoding.width();
        for k in 0..self.samples {
            for i in 0..w {
                mask[self.order.byte(self.offset + k * self.step, w, i)] = true;
            }
        }
    }
}

#[derive(Debug, Serialize, Default)]
pub(super) struct NearMiss {
    pub burst: usize,
    pub offset: usize,
    pub step: usize,
    pub encoding: Option<Encoding>,
    pub order: Option<Order>,
    pub matched: usize,
    pub inspected: usize,
    pub nonzero: usize,
    pub in_band: usize,
    pub mean_gain: f64,
    pub cv: f64,
}

impl NearMiss {
    fn measure(&mut self, frame: &Frame) {
        self.burst = frame.index;
        let (Some(enc), Some(order)) = (self.encoding, self.order) else {
            return;
        };
        let mut sum = 0.0;
        let mut squares = 0.0;
        let a = value(&frame.content, self.offset, enc, order).abs();
        for k in 0..MIN_RUN {
            let p = self.offset + k * self.step;
            if p + enc.width() > frame.content.len() {
                break;
            }
            let v = value(&frame.content, p, enc, order).abs();
            self.inspected += 1;
            self.nonzero += usize::from(v > 0.0);
            self.in_band += usize::from(same(a, v));
            sum += v;
            squares += v * v;
        }
        if sum > 0.0 {
            self.mean_gain = sum / self.inspected as f64 / 0.25;
            self.cv = (squares * self.inspected as f64 / (sum * sum) - 1.0)
                .max(0.0)
                .sqrt();
        }
    }
}

#[derive(Debug, Serialize)]
pub(super) struct Observation {
    pub burst: usize,
    pub runs: Vec<Run>,
    // One non-overlapping interpretation. Decimations and narrower aliases of
    // the same signs are observations too, but must not inflate the count.
    pub chunks: Vec<Run>,
    pub bridged_fragments: Vec<Run>,
    pub samples: usize,
    pub chunk_samples: Option<usize>,
    pub chunk_distance: Option<usize>,
    pub chunks_continuous: Option<bool>,
    pub continuous_from_previous: Option<bool>,
    pub lag_samples: Option<i64>,
}

#[derive(Debug, Serialize)]
pub(super) struct ObjectResult {
    pub object: String,
    pub solo_observed: bool,
    pub observations: Vec<Observation>,
    pub representative: Option<usize>,
    pub offset_from_object_zero: Option<i64>,
    pub frames_continuous: Option<bool>,
    /// Where burst 0 would start in the stream's own count of samples. Exact,
    /// unlike the lag, which carries the jitter of the timestamps.
    pub burst_zero: Option<i64>,
    pub near_miss: Option<NearMiss>,
    pub fields: Vec<super::fields::FieldCandidate>,
}
impl ObjectResult {
    pub fn best(&self) -> Option<&Observation> {
        self.representative.map(|i| &self.observations[i])
    }
}

#[inline]
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= a * 0.001
}

// Once the first 15 signs are known, both the next and previous sign are
// determined. Reject extendible suffixes before walking a long run again.
pub(super) fn scan(frame: &Frame, signal: &[f64], phases: &[usize]) -> (Vec<Run>, NearMiss) {
    let mut runs = Vec::new();
    let mut miss = NearMiss::default();
    for encoding in ENCODINGS {
        let w = encoding.width();
        for order in [Order::Le, Order::Be, Order::Swap16] {
            let values: Vec<_> = (0..(frame.content.len() + 1).saturating_sub(w))
                .map(|p| value(&frame.content, p, encoding, order))
                .collect();
            for (offset, &v) in values.iter().enumerate() {
                if v == 0.0 {
                    continue;
                }
                let remaining = values.len() - 1 - offset;
                let min_samples = if runs.is_empty() {
                    (miss.matched + 1).max(2)
                } else {
                    MIN_RUN
                };
                for step in w..=MAX_STEP.min(remaining / (min_samples - 1)) {
                    let b = values[offset + step].abs();
                    let a = (v.abs() + b) * 0.5;
                    if !same(a, b) {
                        if miss.matched == 0 {
                            miss = NearMiss {
                                offset,
                                step,
                                encoding: Some(encoding),
                                order: Some(order),
                                matched: 1,
                                ..NearMiss::default()
                            };
                        }
                        continue;
                    }
                    let mut bits =
                        usize::from(v > 0.0) | (usize::from(values[offset + step] > 0.0) << 1);
                    let mut n = 2;
                    let mut p = offset + step * 2;
                    while n < STATE && p < values.len() && same(a, values[p].abs()) {
                        bits |= usize::from(values[p] > 0.0) << n;
                        p += step;
                        n += 1;
                    }
                    let phase = phases[bits];
                    if n == STATE && bits != 0 {
                        if offset >= step {
                            let prev = values[offset - step];
                            if same(a, prev.abs())
                                && (prev > 0.0)
                                    == (signal[(phase + probe::PERIOD - 1) % probe::PERIOD] > 0.0)
                            {
                                continue;
                            }
                        }
                        while p < values.len()
                            && same(a, values[p].abs())
                            && (values[p] > 0.0) == (signal[(phase + n) % probe::PERIOD] > 0.0)
                        {
                            p += step;
                            n += 1;
                        }
                    }
                    if n >= MIN_RUN {
                        runs.push(Run {
                            offset,
                            step,
                            encoding,
                            order,
                            samples: n,
                            phase,
                        });
                    } else if n > miss.matched {
                        miss = NearMiss {
                            offset,
                            step,
                            encoding: Some(encoding),
                            order: Some(order),
                            matched: n,
                            ..NearMiss::default()
                        };
                    }
                }
            }
        }
    }
    miss.measure(frame);
    (runs, miss)
}

fn mode(values: impl Iterator<Item = usize>) -> Option<usize> {
    let mut counts = BTreeMap::new();
    for v in values {
        *counts.entry(v).or_insert(0usize) += 1;
    }
    counts
        .into_iter()
        .max_by_key(|&(_, count)| count)
        .map(|(v, _)| v)
}

fn unwrap_phase(phase: usize, start: i64) -> i64 {
    start + (phase as i64 - start).rem_euclid(probe::PERIOD as i64)
}

pub(super) type Format = (usize, Encoding, Order);
fn tracks(runs: &[Run], time: i64, start: i64) -> BTreeMap<Format, Vec<Run>> {
    let mut tracks = BTreeMap::new();
    for &r in runs {
        let position = unwrap_phase(r.phase, start);
        if position + r.samples as i64 > start + LAG_LIMIT || (time - position).abs() > LAG_LIMIT {
            continue;
        }
        let chunks = tracks
            .entry((r.step, r.encoding, r.order))
            .or_insert_with(Vec::<Run>::new);
        if chunks.last().is_none_or(|last| last.end() <= r.offset) {
            chunks.push(r);
        }
    }
    tracks
}

fn score(chunks: &[Run]) -> (usize, usize) {
    let links = chunks
        .windows(2)
        .filter(|p| p[0].end_phase() == p[1].phase)
        .count();
    (chunks.iter().map(|r| r.samples).sum(), links)
}

// A silent neighbouring object can supply zero padding to a shifted alias.
// Resolve ties with support across *all* solos, not the object scanned first.
fn choose(tracks: BTreeMap<Format, Vec<Run>>, support: &BTreeMap<Format, usize>) -> Vec<Run> {
    tracks
        .into_iter()
        .rev()
        .max_by_key(|(format, chunks)| {
            (
                score(chunks),
                support.get(format).copied().unwrap_or(0),
                format.0 == format.1.width(),
            )
        })
        .map(|(_, runs)| runs)
        .unwrap_or_default()
}

fn observe(
    frame: &Frame,
    truth: &Truth,
    index: usize,
    signal: &[f64],
    phases: &[usize],
) -> (Observation, NearMiss) {
    let (runs, miss) = scan(frame, signal, phases);
    let time = sample_time(truth, frame.qpc);
    let start = probe::solo_start(index) as i64;
    let chunks = choose(tracks(&runs, time, start), &BTreeMap::new());
    let lag_samples = chunks.first().map(|r| time - unwrap_phase(r.phase, start));
    (
        Observation {
            burst: frame.index,
            runs,
            chunks,
            lag_samples,
            samples: 0,
            chunk_samples: None,
            chunk_distance: None,
            chunks_continuous: None,
            continuous_from_previous: None,
            bridged_fragments: Vec::new(),
        },
        miss,
    )
}

// A record can cut a chunk into pieces too short for discovery. Only bridge
// between two independently verified phases, requiring the same byte positions
// and predicted signs in several solo frames. Never seed a run this way.
fn bridge(obs: &mut [Observation], frames: &[&Frame], signal: &[f64]) {
    if obs.len() < 2 {
        return;
    }
    let chunks = obs[0].chunks.clone();
    for pair in chunks.windows(2) {
        let (left, right) = (pair[0], pair[1]);
        let gap = (right.phase + probe::PERIOD - left.end_phase()) % probe::PERIOD;
        let space = right.offset - left.end();
        if gap == 0 || gap > 2 * (MIN_RUN - 1) || gap * left.encoding.width() > space {
            continue;
        }
        let anchors: Vec<_> = obs
            .iter()
            .zip(frames)
            .filter_map(|(o, frame)| {
                let pair = o.chunks.windows(2).find(|p| {
                    p[0].offset == left.offset
                        && p[0].end() == left.end()
                        && p[1].offset == right.offset
                        && p[0].encoding == left.encoding
                        && p[0].order == left.order
                        && p[0].step == left.step
                        && (p[0].end_phase() + gap) % probe::PERIOD == p[1].phase
                })?;
                Some((
                    pair[0].end_phase(),
                    value(&frame.content, left.offset, left.encoding, left.order).abs(),
                ))
            })
            .collect();
        if anchors.len() != obs.len() {
            continue;
        }
        let mut fragments = Vec::new();
        let mut next = left.end();
        let mut count = 0;
        while count < gap {
            let mut best = (0, 0);
            let mut tied = false;
            for offset in next..=right.offset.saturating_sub(left.encoding.width()) {
                let mut n = 0;
                while count + n < gap
                    && offset + n * left.step + left.encoding.width() <= right.offset
                    && anchors.iter().zip(frames).all(|(&(phase, a), frame)| {
                        let v = value(
                            &frame.content,
                            offset + n * left.step,
                            left.encoding,
                            left.order,
                        );
                        same(a, v.abs())
                            && (v > 0.0) == (signal[(phase + count + n) % probe::PERIOD] > 0.0)
                    })
                {
                    n += 1;
                }
                if n > best.1 {
                    best = (offset, n);
                    tied = false;
                } else if n == best.1 {
                    tied = true;
                }
            }
            if best.1 == 0 || tied || best.1 * anchors.len() < 9 {
                break;
            }
            fragments.push((count, best));
            count += best.1;
            next = best.0 + (best.1 - 1) * left.step + left.encoding.width();
        }
        if count == gap {
            for (o, &(phase, _)) in obs.iter_mut().zip(&anchors) {
                for &(k, (offset, samples)) in &fragments {
                    o.bridged_fragments.push(Run {
                        offset,
                        samples,
                        phase: (phase + k) % probe::PERIOD,
                        ..left
                    });
                }
            }
        }
    }
}

fn summarize(obs: &mut [Observation], frames: &[&Frame]) {
    for o in obs.iter_mut() {
        o.chunks.extend_from_slice(&o.bridged_fragments);
        o.chunks.sort_by_key(|r| r.offset);
        o.samples = o.chunks.iter().map(|r| r.samples).sum();
        o.chunk_samples = mode(o.chunks.iter().map(|r| r.samples));
        o.chunk_distance = mode(o.chunks.windows(2).map(|p| p[1].offset - p[0].offset));
        o.chunks_continuous = (o.chunks.len() > 1)
            .then(|| o.chunks.windows(2).all(|p| p[0].end_phase() == p[1].phase));
    }
    for i in 1..obs.len() {
        if frames[i].epoch == frames[i - 1].epoch
            && frames[i].index == frames[i - 1].index + 1
            && let (Some(a), Some(b)) = (obs[i - 1].chunks.last(), obs[i].chunks.first())
        {
            obs[i].continuous_from_previous = Some(a.end_phase() == b.phase);
        }
    }
}

fn search(frames: &[&Frame], truth: &Truth, index: usize, lag: i64) -> ObjectResult {
    let start = probe::solo_start(index);
    let solo_observed = truth.events.iter().any(|e| {
        let s = e.objects[index];
        s.active
            && s.first_sample < probe::solo_start(index + 1)
            && s.first_sample.saturating_add(e.frames as u64) > start
    });
    let mut result = ObjectResult {
        object: truth.objects[index].kind.clone(),
        solo_observed,
        observations: Vec::new(),
        representative: None,
        offset_from_object_zero: None,
        frames_continuous: None,
        burst_zero: None,
        near_miss: None,
        fields: Vec::new(),
    };
    if !solo_observed {
        return result;
    }
    let (signal, phases) = sequence(truth.objects[index].seed);
    // Calibrate against the first solo (preceded by silence). Half a second
    // exceeds half a period, so a nearest-phase unwrap would give a wrong lag.
    let mut probed = Vec::new();
    // Stay on the near side of the next solo even when trying the edges:
    // its generator is just a cyclic shift and could masquerade as this one.
    let shifts = if index == 0 {
        &[0, 10000, -10000][..]
    } else {
        &[lag][..]
    };
    for &shift in shifts {
        let middle = start as i64 + LAG_LIMIT / 2 + shift;
        let mut candidates: Vec<_> = frames
            .iter()
            .copied()
            .filter(|f| {
                let t = sample_time(truth, f.qpc);
                (t - middle).abs() < LAG_LIMIT / 2
                    && !probed.iter().any(|p: &&Frame| p.index == f.index)
            })
            .collect();
        candidates.sort_by_key(|f| (sample_time(truth, f.qpc) - middle).abs());
        candidates.truncate(3);
        candidates.sort_by_key(|f| f.index);
        let mut observations = Vec::new();
        for f in &candidates {
            let (observation, miss) = observe(f, truth, index, &signal, &phases);
            if result
                .near_miss
                .as_ref()
                .is_none_or(|m| m.matched < miss.matched)
            {
                result.near_miss = Some(miss);
            }
            observations.push(observation);
        }
        probed.extend(candidates);
        result.observations.extend(observations);
        if result.observations.iter().any(|o| !o.chunks.is_empty()) {
            break;
        }
    }
    result
}

fn select(
    result: &mut ObjectResult,
    frames: &[&Frame],
    truth: &Truth,
    index: usize,
    support: &BTreeMap<Format, usize>,
) {
    let start = probe::solo_start(index) as i64;
    let mut observed = Vec::new();
    for o in &mut result.observations {
        let f = frames[frames.partition_point(|f| f.index < o.burst)];
        let time = sample_time(truth, f.qpc);
        o.chunks = choose(tracks(&o.runs, time, start), support);
        o.lag_samples = o
            .chunks
            .first()
            .map(|r| time - unwrap_phase(r.phase, start));
        observed.push(f);
    }
    // Earlier calibration attempts may have been silent. They are still in
    // the evidence, but cannot be used as anchors for short fragments.
    if let Some(begin) = result
        .observations
        .iter()
        .position(|o| !o.chunks.is_empty())
    {
        let (signal, _) = sequence(truth.objects[index].seed);
        bridge(
            &mut result.observations[begin..],
            &observed[begin..],
            &signal,
        );
        result.near_miss = None;
    }
    summarize(&mut result.observations, &observed);
    result.representative = result
        .observations
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, o)| o.samples > 0)
        .max_by_key(|(_, o)| o.samples)
        .map(|(i, _)| i);
    result.burst_zero = result.best().and_then(|o| {
        let first = o
            .chunks
            .iter()
            .map(|r| unwrap_phase(r.phase, start))
            .min()?;
        Some(first - PER_BURST * o.burst as i64)
    });
    result.frames_continuous = result
        .observations
        .iter()
        .filter_map(|o| o.continuous_from_previous)
        .reduce(|a, b| a && b);
}

pub(super) fn objects(frames: &[&Frame], truth: &Truth) -> Vec<ObjectResult> {
    let first = search(frames, truth, 0, 0);
    let lag = first
        .observations
        .iter()
        .find_map(|o| o.lag_samples)
        .unwrap_or(0);
    let mut objects = vec![first];
    objects.extend(parallel(truth.objects.len() - 1, |i| {
        search(frames, truth, i + 1, lag)
    }));
    let mut support = BTreeMap::new();
    for (i, object) in objects.iter().enumerate() {
        for o in &object.observations {
            let f = frames[frames.partition_point(|f| f.index < o.burst)];
            let best = score(&o.chunks);
            for (format, chunks) in tracks(
                &o.runs,
                sample_time(truth, f.qpc),
                probe::solo_start(i) as i64,
            ) {
                if score(&chunks) == best {
                    *support.entry(format).or_default() += 1;
                }
            }
        }
    }
    for (i, object) in objects.iter_mut().enumerate() {
        select(object, frames, truth, i, &support);
    }
    let origin = objects[0].best().map(|o| o.chunks[0].offset as i64);
    for object in &mut objects {
        object.offset_from_object_zero = origin
            .zip(object.best())
            .map(|(base, o)| o.chunks[0].offset as i64 - base);
    }
    objects
}

#[derive(Debug, Serialize)]
pub(super) struct Heard {
    pub run: Run,
    /// The object whose signal this is, and which of its samples in this burst
    /// the run starts with.
    pub object: usize,
    pub sample: i64,
}

#[derive(Debug, Serialize)]
pub(super) struct Together {
    pub burst: usize,
    pub content_bytes: usize,
    /// Whether `sample` counts from a solo's phase. From the timestamps it can
    /// be off by their jitter.
    pub exact: bool,
    /// (step, encoding, order), its runs and all samples in them, best first.
    pub formats: Vec<(Format, usize, usize)>,
    /// The runs of the best format in the order they are stored.
    pub runs: Vec<Heard>,
}

/// All objects play the same cyclic sequence, each from a point of its own, so
/// one frame in which all of them sound shows every channel at once, and the
/// phase of a run tells whose it is.
pub(super) fn together(
    frames: &[&Frame],
    truth: &Truth,
    lag: i64,
    objects: &[ObjectResult],
) -> Vec<Together> {
    let epoch = |burst| frames[frames.partition_point(|f| f.index < burst)].epoch;
    let clock = objects
        .iter()
        .find_map(|o| Some((o.burst_zero?, epoch(o.best()?.burst))));
    let begin = probe::together_start(truth.objects.len()) as i64 + lag;
    let (signal, phases) = sequence(truth.objects[0].seed);
    let starts: Vec<_> = truth
        .objects
        .iter()
        .map(|o| {
            let (own, _) = sequence(o.seed);
            let state = (0..STATE).fold(0, |s, k| s | usize::from(own[k] > 0.0) << k);
            phases[state] as i64
        })
        .collect();
    // In the middle of a half second the volumes hold.
    let wanted = [begin + LAG_LIMIT / 2, begin + 3 * LAG_LIMIT / 2];
    parallel(wanted.len(), |i| {
        let frame = *frames
            .iter()
            .min_by_key(|f| (sample_time(truth, f.qpc) - wanted[i]).abs())?;
        let time = sample_time(truth, frame.qpc);
        if (time - wanted[i]).abs() > LAG_LIMIT / 2 {
            return None;
        }
        let (runs, _) = scan(frame, &signal, &phases);
        let mut formats: BTreeMap<Format, (usize, usize)> = BTreeMap::new();
        for r in &runs {
            let f = formats.entry((r.step, r.encoding, r.order)).or_default();
            f.0 += 1;
            f.1 += r.samples;
        }
        let mut formats: Vec<_> = formats.into_iter().map(|(f, (n, s))| (f, n, s)).collect();
        // Every second sample of a channel is a run too, half as long. The top
        // bytes of a wider sample are one just as long: prefer what leaves no
        // byte between two samples, as `choose` does.
        formats.sort_by_key(|&(f, n, s)| (std::cmp::Reverse(s), f.0 != f.1.width(), n, f));
        let best = formats.first().map(|f| f.0);
        let clock = clock.filter(|&(_, epoch)| epoch == frame.epoch);
        let now = clock.map_or(time - lag, |(zero, _)| {
            zero + PER_BURST * frame.index as i64
        });
        let period = probe::PERIOD as i64;
        let mut runs: Vec<_> = runs
            .into_iter()
            .filter(|r| Some((r.step, r.encoding, r.order)) == best)
            .collect();
        // Where two chunks touch, the end of one and the start of the next pass
        // for a short run of the same sequence once in 512 times. Such a run has
        // no sample that a longer one does not have.
        runs.sort_by_key(|r| (std::cmp::Reverse(r.samples), r.offset));
        let mut taken = vec![false; frame.content.len()];
        runs.retain(|r| {
            let mut own = false;
            for k in 0..r.samples {
                own |= !std::mem::replace(&mut taken[r.offset + k * r.step], true);
            }
            own
        });
        let mut runs: Vec<_> = runs
            .into_iter()
            .map(|run| {
                // Count from the middle: the samples before a chunk can continue
                // its sequence backwards by chance.
                let half = run.samples as i64 / 2;
                let (middle, object) = starts
                    .iter()
                    .enumerate()
                    .map(|(k, start)| {
                        let sample = run.phase as i64 + half - start - now;
                        (sample.rem_euclid(period), k)
                    })
                    .min()
                    .expect("validated truth has objects");
                Heard {
                    run,
                    object,
                    sample: middle - half,
                }
            })
            .collect();
        runs.sort_by_key(|h| h.run.offset);
        Some(Together {
            burst: frame.index,
            content_bytes: frame.content.len(),
            exact: clock.is_some(),
            formats,
            runs,
        })
    })
    .into_iter()
    .flatten()
    .collect()
}
