//! Measure every PCM burst, independently of the most frequent record length.
use super::{Clocks, Frame, Truth, objects, probe, state_at};
use decode::{
    DecodeConfig, MatPart,
    mat::{self, MatPcmBack, MatPcmDecoded, MatPcmFront, Record},
};
use serde::Serialize;
use ssr_types::Position;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Instant,
};

#[derive(Debug, Default, Serialize)]
pub(super) struct Stats {
    pub starts: usize,
    pub parsed: usize,
    pub first_check: usize,
    /// Burst, payload bytes, why, the start of what was not decoded, and where
    /// its second section might be.
    pub refused: Vec<(usize, usize, String, String, String)>,
    pub tags: BTreeMap<String, usize>,
    pub formats: BTreeSet<String>,
    pub metadata: [usize; 2],
    pub updates: BTreeMap<String, usize>,
    pub decoded: usize,
    pub skipped: usize,
    pub front_us: Option<[f64; 2]>,
    pub objects: Vec<Comparison>,
    pub examples: Vec<(usize, [f32; 3], [f32; 3])>,
}
#[derive(Debug, Default, Serialize)]
pub(super) struct Comparison {
    pub name: String,
    pub samples: usize,
    pub sign_agreement: Option<f64>,
    pub rms: Option<f64>,
    pub degrees: [Option<[f32; 3]>; 2],
}
struct Track {
    signs: Vec<bool>,
    samples: usize,
    matches: usize,
    power: f64,
    errors: [Vec<f32>; 2],
}
impl Track {
    fn new(seed: u16) -> Self {
        let mut seq = probe::Lfsr::new(seed).expect("validated truth");
        Self {
            signs: (0..probe::PERIOD).map(|_| seq.sample() > 0.).collect(),
            samples: 0,
            matches: 0,
            power: 0.,
            errors: Default::default(),
        }
    }
    fn solo(&mut self, i: usize, time: i64, signal: &[f32], gain: f32) {
        let start = (probe::solo_start(i) as i64 - time).clamp(0, signal.len() as i64) as usize;
        let end = (probe::solo_start(i + 1) as i64 - time).clamp(0, signal.len() as i64) as usize;
        for (k, &x) in signal[start..end].iter().enumerate() {
            let x = x * gain;
            let phase = (time + start as i64 + k as i64) as usize % probe::PERIOD;
            self.samples += 1;
            self.matches += usize::from(x != 0. && (x > 0.) == self.signs[phase]);
            self.power += f64::from(x).powi(2);
        }
    }
    fn finish(self, name: String) -> Comparison {
        let n = self.samples as f64;
        Comparison {
            name,
            samples: self.samples,
            sign_agreement: (n > 0.).then(|| self.matches as f64 / n),
            rms: (n > 0.).then(|| (self.power / n).sqrt()),
            degrees: self.errors.map(|mut e| {
                e.sort_unstable_by(f32::total_cmp);
                (!e.is_empty()).then(|| [e[e.len() / 2], e[e.len() * 95 / 100], e[e.len() - 1]])
            }),
        }
    }
}

impl Stats {
    fn records(&mut self, bytes: &[u8]) {
        let _ = mat::walk(bytes, |r| {
            if let Record::Tag(tag, value) = r {
                *self
                    .tags
                    .entry(format!("{tag:02x}:{}", value.len()))
                    .or_default() += 1;
                if let (0x41, [a, b, ..]) = (tag, value) {
                    self.formats.insert(format!("{a:02x}{b:02x}"));
                }
            }
        });
    }
}

/// Where a frame that does not parse goes on after its sound first section: a
/// length whose words and check hold, looked for at every even distance.
fn second_section(b: &[u8]) -> String {
    let Ok(first) = mat::first_section(b) else {
        return "-".into();
    };
    let rest = &b[first.end..];
    let gap = (2..rest.len().saturating_sub(4)).step_by(2).find(|&at| {
        let words = usize::from(u16::from_be_bytes([rest[at], rest[at + 1]]));
        let end = at + 2 + words * 2;
        // A section is half of a burst; anything short is chance.
        words > 1000 && end + 2 <= rest.len() && mat::check(&rest[at..end]) == rest[end..end + 2]
    });
    let used = rest.iter().rposition(|&v| v != 0).map_or(0, |i| i + 1);
    format!(
        "{}\t{}\t{used}\t{}",
        first.end,
        gap.map_or("-".into(), |g| g.to_string()),
        super::hex(rest)
    )
}

/// `delay` is what the search found between metadata and sound: Windows does
/// not hand both to the encoder in the same period every time.
pub(super) fn measure(all: &[Frame], truth: &Truth, clock: &Clocks, delay: Option<i64>) -> Stats {
    let mut stats = Stats::default();
    if !all.iter().any(|f| mat::starts_as_pcm(&f.content)) {
        return stats;
    }
    let mut front = MatPcmFront::new();
    let mut back = MatPcmBack::new(DecodeConfig::default());
    let mut decoded = MatPcmDecoded::default();
    let mut times = Vec::new();
    let mut tracks: Vec<_> = truth.objects.iter().map(|o| Track::new(o.seed)).collect();
    let dynamic: Vec<_> = truth
        .objects
        .iter()
        .enumerate()
        .filter_map(|(i, o)| (o.audio_object_type == 1).then_some(i))
        .collect();
    let mut epoch = None;
    for f in all {
        let b = &f.content;
        if epoch != Some(f.epoch) || !mat::starts_as_pcm(b) {
            front.reset();
            back.reset();
        }
        epoch = Some(f.epoch);
        let refused = |e: decode::DecodeError| {
            let rest = second_section(b);
            (f.index, b.len(), e.to_string(), super::hex(b), rest)
        };
        let parsed = mat::parse(b);
        stats.parsed += usize::from(parsed.is_ok());
        if let Err(e) = parsed {
            stats.refused.push(refused(e));
        }
        if !mat::starts_as_pcm(b) {
            continue;
        }
        stats.starts += 1;
        stats.first_check += usize::from(mat::first_check_ok(b));
        let Ok(first) = mat::first_section(b) else {
            let _ = front.decode(MatPart::Whole, b, &mut decoded);
            back.reset();
            continue;
        };
        stats.records(&b[4..first.start - 4]);
        // The check between the sections ends the first part and begins the rest.
        let (head, tail) = (&b[..first.end + 2], &b[first.end..]);
        for (half, (part, bytes, body)) in [
            (MatPart::First, head, Some(&b[first])),
            (
                MatPart::Rest,
                tail,
                tail.get(4..tail.len().saturating_sub(2)),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(body) = body {
                stats.records(body);
                if let Ok(section) = mat::Section::parse(body) {
                    stats.metadata[usize::from(section.metadata.is_none())] += 1;
                }
            }
            let now = Instant::now();
            let result = front.decode(part, bytes, &mut decoded);
            let us = now.elapsed().as_secs_f64() * 1e6;
            if let Err(e) = result {
                // A sound frame whose metadata the decoder cannot use.
                if stats.refused.last().is_none_or(|r| r.0 != f.index) {
                    stats.refused.push(refused(e));
                }
                back.reset();
                break;
            }
            stats.skipped += decoded.skipped_sections();
            if decoded.frames() == 0 {
                continue;
            }
            stats.decoded += 1;
            times.push(us);
            for (offset, ramp) in decoded.updates() {
                *stats.updates.entry(format!("{offset}:{ramp}")).or_default() += 1;
            }
            let mut mapping = Vec::new();
            let mut lfe = None;
            for label in decoded.bed_labels() {
                let i = objects::bed_probe(truth, label);
                if label == 3 || label == 16 {
                    lfe = i;
                } else {
                    mapping.push(i);
                }
            }
            mapping.extend(dynamic.iter().copied().map(Some));
            // Only an MLS phase vote, never a recorder timestamp estimate,
            // is accurate enough to compare individual signs across a gap.
            let mut sample = clock.sample(f, half);
            let mut high = Vec::new();
            let placed = back.place(&decoded, f.qpc, f.epoch, &mut |scene| {
                let Some(t) = sample else { return };
                if let (Some(i), Some(signal)) = (lfe, scene.lfe) {
                    tracks[i].solo(i, t - mat::LFE_DELAY as i64, signal, 1.);
                }
                for (slot, (object, &probe)) in scene.objects.iter().zip(&mapping).enumerate() {
                    let Some(i) = probe else { continue };
                    let track = &mut tracks[i];
                    track.solo(i, t, object.signal, object.gain);
                    if truth.objects[i].audio_object_type != 1
                        || object.gain == 0.
                        || !probe::audible(i, truth.objects.len(), t.max(0) as u64)
                    {
                        continue;
                    }
                    let Some(state) = state_at(truth, i, t - delay.unwrap_or(0)) else {
                        continue;
                    };
                    let [x, y, z] = state.position;
                    let (Some(a), Some(b)) = (
                        object.position.direction(),
                        Position::new(x, -z, y).direction(),
                    ) else {
                        continue;
                    };
                    let error = a
                        .iter()
                        .zip(b)
                        .map(|(x, y)| x * y)
                        .sum::<f32>()
                        .clamp(-1., 1.)
                        .acos()
                        .to_degrees();
                    let above = b[2].abs() > std::f32::consts::FRAC_1_SQRT_2;
                    track.errors[usize::from(above)].push(error);
                    // Allow for the 6/6/4-bit position quantization.
                    if above && error > 5. && stats.examples.len() + high.len() < 10 {
                        high.push((i, slot, state.position));
                    }
                }
                sample = Some(t + scene.frames as i64);
            });
            if placed.is_err() {
                front.reset();
                break;
            }
            for (i, slot, p) in high {
                if let Some(room) = back.layout().room[slot] {
                    stats.examples.push((i, p, room));
                }
            }
        }
    }
    times.sort_unstable_by(f64::total_cmp);
    stats.front_us =
        (!times.is_empty()).then(|| [times[times.len() / 2], times[times.len() * 99 / 100]]);
    stats.objects = tracks
        .into_iter()
        .zip(&truth.objects)
        .map(|(t, o)| t.finish(o.kind.clone()))
        .collect();
    stats
}
