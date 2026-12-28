//! Search the observed gaps independently of the field regression. A syntax
//! match is not evidence of motion until it agrees with the excitation.
use super::{
    Clocks, Frame, Truth, parallel, probe,
    records::{Layout, Mean},
    state_at,
};
use decode::mat_objects::{ObjectMetadata, Placement, evolution_at, payload_at};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Syntax {
    Evolution,
    Bare,
}
impl Syntax {
    fn read(self, bytes: &[u8], bit: usize) -> Option<ObjectMetadata> {
        match self {
            Self::Evolution => evolution_at(bytes, bit),
            Self::Bare => payload_at(bytes, bit),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub(super) struct Key {
    pub half: usize,
    pub bit: usize,
    pub count: usize,
    pub syntax: Syntax,
}
#[derive(Default, Debug, Serialize)]
pub(super) struct Search {
    pub sampled: Vec<usize>,
    pub groups: Vec<Group>,
    pub selected: Vec<Key>,
    pub decoded: Vec<Decoded>,
    pub delay: Option<i64>,
    pub delay_range: Option<[i64; 2]>,
    pub cube: bool,
    pub rmse: Option<[f64; 2]>,
    pub matches: Vec<Match>,
    pub examples: Vec<Example>,
    pub gains: [Mean; 2],
    pub confirmed: bool,
}
#[derive(Debug, Serialize)]
pub(super) struct Group {
    #[serde(flatten)]
    pub key: Key,
    pub bursts: Vec<usize>,
    pub payloads: Vec<Vec<(u32, usize)>>,
}
#[derive(Debug, Serialize)]
pub(super) struct Decoded {
    pub burst: usize,
    pub key: Key,
    pub sample: Option<i64>,
    pub metadata: ObjectMetadata,
}
#[derive(Debug, Serialize)]
pub(super) struct Match {
    pub index: usize,
    pub probe: Option<usize>,
    pub r: [Option<f64>; 4],
    pub max_error: Option<f64>,
    pub observations: usize,
}
#[derive(Debug, Serialize)]
pub(super) struct Example {
    pub burst: usize,
    pub half: usize,
    pub index: usize,
    pub probe: usize,
    pub truth: [f32; 3],
    pub read: [f32; 3],
}

fn spread<T>(items: &[T], n: usize) -> impl Iterator<Item = &T> {
    let n = n.min(items.len());
    (0..n).map(move |i| &items[(2 * i + 1) * items.len() / (2 * n)])
}
fn scan(frame: &Frame, layout: &Layout) -> Vec<(Key, Vec<(u32, usize)>)> {
    let mut hits = Vec::new();
    for gap in layout.gaps.iter().filter(|s| s.length >= 32) {
        let half = usize::from(gap.offset >= layout.middle());
        let origin = half * layout.middle();
        let bytes = &frame.content[gap.offset..gap.end()];
        for bit in 0..bytes.len() * 8 {
            for syntax in [Syntax::Evolution, Syntax::Bare] {
                if let Some(m) = syntax.read(bytes, bit) {
                    hits.push((
                        Key {
                            half,
                            bit: (gap.offset - origin) * 8 + bit,
                            count: m.object_count,
                            syntax,
                        },
                        m.payloads,
                    ));
                }
            }
        }
    }
    hits
}
fn read(frame: &Frame, layout: &Layout, key: Key, clock: &Clocks) -> Option<Decoded> {
    let bit = key.half * layout.middle() * 8 + key.bit;
    let gap = layout.gaps.iter().find(|s| {
        usize::from(s.offset >= layout.middle()) == key.half
            && s.length >= 32
            && (s.offset * 8..s.end() * 8).contains(&bit)
    })?;
    let metadata = key.syntax.read(&frame.content[..gap.end()], bit)?;
    (metadata.object_count == key.count).then(|| Decoded {
        burst: frame.index,
        key,
        sample: clock.sample(frame, key.half),
        metadata,
    })
}

pub(super) fn search(
    frames: &[&Frame],
    layouts: &[Option<Layout>],
    clock: &Clocks,
    truth: &Truth,
    lag: i64,
) -> Search {
    let mut result = Search::default();
    let mut phases = [const { Vec::new() }; 3];
    for (&f, l) in frames.iter().zip(layouts) {
        if let Some(l) = l {
            let t = clock.estimate(f, truth, lag);
            let phase = usize::from(t >= probe::RATE as i64)
                + usize::from(t >= probe::together_start(truth.objects.len()) as i64);
            phases[phase].push((f, l));
        }
    }
    let mut quotas = [0; 3];
    for j in 0..40 {
        let Some(k) = (0..3)
            .map(|k| (j + k) % 3)
            .find(|&k| quotas[k] < phases[k].len())
        else {
            break;
        };
        quotas[k] += 1;
    }
    let trials: Vec<_> = phases
        .iter()
        .zip(quotas)
        .flat_map(|(v, n)| spread(v, n).copied())
        .collect();
    result.sampled = trials.iter().map(|(f, _)| f.index).collect();
    let mut groups = BTreeMap::new();
    for (hits, &burst) in parallel(trials.len(), |i| scan(trials[i].0, trials[i].1))
        .into_iter()
        .zip(&result.sampled)
    {
        for (key, payloads) in hits {
            let g = groups.entry(key).or_insert_with(|| Group {
                key,
                bursts: Vec::new(),
                payloads: Vec::new(),
            });
            g.bursts.push(burst);
            if !g.payloads.contains(&payloads) {
                g.payloads.push(payloads);
            }
        }
    }
    result.groups = groups.into_values().collect();
    result.groups.sort_by_key(|g| {
        (
            std::cmp::Reverse(g.bursts.len()),
            g.key.syntax,
            std::cmp::Reverse(g.key.count),
            g.key.bit,
        )
    });
    // A bare copy nested in the frame loses its sample offset. Prefer the
    // enclosing syntax on ties. Permit several stable offsets per half, but
    // never count duplicate interpretations of the same half as more evidence.
    let Some(best) = result.groups.first() else {
        return result;
    };
    let count = best.key.count;
    for half in 0..2 {
        let mut covered = std::collections::BTreeSet::new();
        let mut keys = Vec::new();
        for g in &result.groups {
            if g.key.half == half
                && g.key.count == count
                && g.bursts.len() >= 3
                && g.bursts.iter().any(|b| !covered.contains(b))
            {
                covered.extend(g.bursts.iter().copied());
                keys.push(g.key);
            }
        }
        if covered.len() * 4 >= trials.len() * 3 {
            result.selected.extend(keys);
        }
    }
    if result.selected.is_empty() {
        return result;
    }
    for (&f, l) in frames.iter().zip(layouts) {
        let Some(l) = l else { continue };
        for half in 0..2 {
            if let Some(d) = result
                .selected
                .iter()
                .filter(|k| k.half == half)
                .find_map(|&k| read(f, l, k, clock))
            {
                result.decoded.push(d);
            }
        }
    }
    compare(&mut result, truth);
    result
}

const LIMIT: i64 = 4800;
const N: usize = 2 * LIMIT as usize + 1;
fn room([x, y, z]: [f32; 3], cube: bool) -> [f32; 3] {
    // Of the direction: the probe also moves objects at other distances.
    let scale = if cube {
        x.abs().max(y.abs()).max(z.abs())
    } else {
        x.hypot(y).hypot(z)
    }
    .max(f32::EPSILON);
    [(1. + x / scale) * 0.5, (1. + z / scale) * 0.5, y / scale]
}
#[derive(Clone, Copy)]
struct Observation {
    t: i64,
    placement: Placement,
}

// Truth is piecewise constant between calls to the spatial API. For a read
// at t and a truth interval [a,b), all integer delays in (t-b,t-a] have
// identical cost. Add each interval once, then prefix-sum all 9601 scores.
// This is exact even for irregular event sizes and non-aligned update times.
struct Cost {
    squared: [Vec<f64>; 2],
    counts: Vec<i64>,
}
impl Cost {
    fn new() -> Self {
        Self {
            squared: [vec![0.; N + 1], vec![0.; N + 1]],
            counts: vec![0; N + 1],
        }
    }
    fn add(&mut self, obs: &[Observation], truth: &Truth, i: usize) {
        self.counts.fill(0);
        for row in &mut self.squared {
            row.fill(0.);
        }
        for o in obs {
            let Some(pos) = o.placement.position else {
                continue;
            };
            let t = o.t + LIMIT;
            let j = truth.events.partition_point(|e| {
                i128::from(e.objects[i].first_sample) + i128::from(e.frames)
                    <= i128::from(o.t - LIMIT)
            });
            for e in &truth.events[j..] {
                let state = e.objects[i];
                if i128::from(state.first_sample) > i128::from(t) {
                    break;
                }
                if !state.active {
                    continue;
                }
                let end = t - state.first_sample as i64 + 1;
                let a = (end - i64::from(e.frames)).max(0) as usize;
                let b = end.min(N as i64) as usize;
                if a >= b {
                    continue;
                }
                self.counts[a] += 1;
                self.counts[b] -= 1;
                for (j, row) in self.squared.iter_mut().enumerate() {
                    let predicted = room(state.position, j == 1);
                    let err = pos
                        .iter()
                        .zip(predicted)
                        .map(|(&x, y)| f64::from(x - y).powi(2))
                        .sum::<f64>();
                    row[a] += err;
                    row[b] -= err;
                }
            }
        }
    }
}
struct Best {
    errors: Vec<f64>,
    probes: Vec<usize>,
}
fn costs(obs: &[Observation], truth: &Truth) -> [Best; 2] {
    let mut cost = Cost::new();
    let mut best = std::array::from_fn(|_| Best {
        errors: vec![f64::INFINITY; N],
        probes: vec![0; N],
    });
    for (i, obj) in truth.objects.iter().enumerate() {
        // A fixed speaker can also be carried as an explicit position.
        // No static position from Windows means there is no target to fit.
        if obj.audio_object_type != 1 && obj.static_position.is_none() {
            continue;
        }
        cost.add(obs, truth, i);
        let mut n = 0;
        let mut sums = [0.; 2];
        for k in 0..N {
            n += cost.counts[k];
            for j in 0..2 {
                sums[j] += cost.squared[j][k];
                if n >= 3 && n * 2 >= obs.len() as i64 {
                    let mse = sums[j].max(0.) / n as f64;
                    if mse < best[j].errors[k] {
                        best[j].errors[k] = mse;
                        best[j].probes[k] = i;
                    }
                }
            }
        }
    }
    best
}
#[derive(Default, Clone, Copy)]
struct Pearson {
    n: usize,
    x: f64,
    y: f64,
    xx: f64,
    yy: f64,
    xy: f64,
}
impl Pearson {
    fn add(&mut self, x: f32, y: f32) {
        let (x, y) = (f64::from(x), f64::from(y));
        self.n += 1;
        let dx = x - self.x;
        let dy = y - self.y;
        self.x += dx / self.n as f64;
        self.y += dy / self.n as f64;
        self.xx += dx * (x - self.x);
        self.yy += dy * (y - self.y);
        self.xy += dx * (y - self.y);
    }
    fn r(self) -> Option<f64> {
        let norm = (self.xx * self.yy).sqrt();
        (self.n >= 3 && norm > 0.).then(|| (self.xy / norm).abs().min(1.))
    }
}
// Beds have labels, not changing room positions. Do not invent a coordinate
// correlation or infer a bed identity from the ambiguous three-volume cycle.
pub(super) fn bed_probe(truth: &Truth, label: usize) -> Option<usize> {
    let name = *[
        "FrontLeft",
        "FrontRight",
        "FrontCenter",
        "LowFrequency",
        "SideLeft",
        "SideRight",
        "BackLeft",
        "BackRight",
        "TopFrontLeft",
        "TopFrontRight",
        "TopSideLeft",
        "TopSideRight",
        "TopBackLeft",
        "TopBackRight",
        "WideLeft",
        "WideRight",
        "LowFrequency2",
    ]
    .get(label)?;
    truth
        .objects
        .iter()
        .position(|o| o.kind.strip_prefix("AudioObjectType_") == Some(name))
}

fn compare(result: &mut Search, truth: &Truth) {
    let Some(first) = result.decoded.first() else {
        return;
    };
    let count = first.key.count;
    let mut tracks = vec![Vec::new(); count];
    for d in &result.decoded {
        let Some(start) = d.sample else { continue };
        for update in &d.metadata.updates {
            for (track, &placement) in tracks.iter_mut().zip(&update.objects) {
                if placement.active {
                    track.push(Observation {
                        t: start + update.sample_offset as i64,
                        placement,
                    });
                }
            }
        }
    }
    let fits = parallel(count, |i| {
        let track = &tracks[i];
        track
            .iter()
            .any(|o| o.placement.position.is_some())
            .then(|| costs(track, truth))
    });
    let mut total = [vec![0.; N], vec![0.; N]];
    let mut n = 0;
    for fit in fits.iter().flatten() {
        if fit[0].errors.iter().all(|v| !v.is_finite()) {
            continue;
        }
        n += 1;
        for (sum, best) in total.iter_mut().zip(fit) {
            for (s, e) in sum.iter_mut().zip(&best.errors) {
                *s += e;
            }
        }
    }
    if n == 0 {
        return;
    }
    let minima = total
        .each_ref()
        .map(|row| row.iter().copied().fold(f64::INFINITY, f64::min));
    if !minima[0].is_finite() {
        return;
    }
    result.rmse = Some(minima.map(|x| (x / n as f64).sqrt()));
    result.cube = minima[1] < minima[0];
    let model = usize::from(result.cube);
    let mut ties = total[model]
        .iter()
        .enumerate()
        .filter(|(_, e)| **e <= minima[model] + 1e-12)
        .map(|(k, _)| k as i64 - LIMIT);
    let Some(lo) = ties.next() else { return };
    let mut hi = lo;
    for d in ties {
        if d != hi + 1 {
            break;
        }
        hi = d;
    }
    // The upper edge aligns a reported update with the first sample carrying
    // its state. Report the plateau too: sub-event delays may be unknowable.
    result.delay_range = Some([lo, hi]);
    result.delay = Some(hi);
    let k = (hi + LIMIT) as usize;
    for (index, track) in tracks.iter().enumerate() {
        let bed = first
            .metadata
            .bed_labels
            .get(index)
            .and_then(|&label| bed_probe(truth, label));
        let probe = bed.or_else(|| {
            fits[index].as_ref().and_then(|fit| {
                fit[model].errors[k]
                    .is_finite()
                    .then_some(fit[model].probes[k])
            })
        });
        let mut corr = [Pearson::default(); 4];
        let mut max_error = None::<f64>;
        if let Some(i) = probe {
            for o in track {
                let Some(s) = state_at(truth, i, o.t - hi) else {
                    continue;
                };
                corr[3].add(o.placement.gain, s.volume);
                let Some(p) = o.placement.position else {
                    continue;
                };
                let predicted = room(s.position, result.cube);
                for (axis, room_axis) in [0, 2, 1].into_iter().enumerate() {
                    corr[axis].add(p[room_axis], s.position[axis]);
                    let error = f64::from((predicted[room_axis] - p[room_axis]).abs());
                    max_error = Some(max_error.unwrap_or_default().max(error));
                }
                if [1., 0.5].contains(&s.volume)
                    && s.first_sample >= probe::together_start(truth.objects.len())
                {
                    result.gains[usize::from(s.volume == 0.5)].add(o.placement.gain.into());
                }
            }
        }
        result.matches.push(Match {
            index,
            probe,
            r: corr.map(Pearson::r),
            observations: corr[3].n,
            max_error,
        });
    }
    let moving: Vec<_> = result
        .matches
        .iter()
        .filter(|m| {
            m.max_error.is_some()
                && m.probe
                    .is_some_and(|i| truth.objects[i].audio_object_type == 1)
        })
        .collect();
    result.confirmed = !moving.is_empty()
        && moving
            .iter()
            .filter(|m| {
                m.observations >= 10
                    && m.r[0].is_some_and(|r| r >= 0.9)
                    && m.r[2].is_some_and(|r| r >= 0.9)
            })
            .count()
            * 2
            > moving.len();
    let mut frames = Vec::new();
    for d in &result.decoded {
        if d.sample
            .is_some_and(|t| t - hi >= probe::together_start(truth.objects.len()) as i64)
            && frames.last().is_none_or(|f: &&Decoded| f.burst != d.burst)
        {
            frames.push(d);
        }
    }
    // Every object: they differ in distance and elevation.
    for &d in spread(&frames, 2) {
        for &m in &moving {
            let Some(i) = m.probe else { continue };
            for update in &d.metadata.updates {
                if let Some(read) = update.objects[m.index].position
                    && let Some(s) = state_at(
                        truth,
                        i,
                        d.sample.unwrap() + update.sample_offset as i64 - hi,
                    )
                {
                    result.examples.push(Example {
                        burst: d.burst,
                        half: d.key.half,
                        index: m.index,
                        probe: i,
                        truth: s.position,
                        read,
                    });
                    break;
                }
            }
        }
    }
}
