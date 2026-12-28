//! Regress only outside the union of observed sample bytes. A candidate is
//! decoded once for all objects sharing the same set of usable frame times.
use super::{Frame, Truth, parallel, probe, samples::ObjectResult};
use serde::Serialize;
use std::collections::BTreeMap;

const AXES: [&str; 4] = ["x", "y", "z", "volume"];
const BLOCK: usize = 16;
const MIN_R: f64 = 0.8;

#[derive(Clone, Debug, Serialize)]
pub(super) struct FieldCandidate {
    pub axis: &'static str,
    pub offset: usize,
    pub bit: usize,
    pub format: &'static str,
    pub correlation: f64,
    pub scale: f64,
    pub intercept: f64,
    pub observations: usize,
    pub low_confidence: bool,
    pub bytes: usize,
}

type Best = Vec<FieldCandidate>;
fn retain(best: &mut Best, f: FieldCandidate) {
    // Padding next to an aligned field can create identical shifted fits.
    // Break numerical ties in favour of the smaller, aligned observation.
    let rank = |f: &FieldCandidate| {
        (
            (f.correlation.abs() * 1e12).round() as u64,
            std::cmp::Reverse((f.bytes, f.bit, f.offset)),
        )
    };
    let i = best.partition_point(|b| rank(b) >= rank(&f));
    if i < 3 {
        best.insert(i, f);
        best.truncate(3);
    }
}

#[derive(Clone, Copy)]
struct Field {
    format: &'static str,
    bit: usize,
    width: usize,
    be: bool,
    signed: bool,
}
impl Field {
    fn bytes(self) -> usize {
        (self.bit + self.width).div_ceil(8)
    }
    // Bit zero denotes the first bit in stream order: MSB for BE, LSB for LE.
    fn read(self, le: u32) -> f64 {
        let word = if self.be { le.swap_bytes() } else { le };
        if self.width == 32 {
            return f64::from(f32::from_bits(word));
        }
        let shift = if self.be {
            32 - self.width - self.bit
        } else {
            self.bit
        };
        let v = word >> shift;
        if self.signed {
            ((v << (32 - self.width)) as i32 >> (32 - self.width)) as f64
        } else {
            (v & ((1 << self.width) - 1)) as f64
        }
    }
}
fn formats() -> Vec<Field> {
    let mut formats = Vec::new();
    for (width, le, be, signed) in [
        (8, "u8", "", false),
        (8, "i8", "", true),
        (16, "u16_le", "u16_be", false),
        (16, "i16_le", "i16_be", true),
        (32, "f32_le", "f32_be", false),
        (10, "u10_le", "u10_be", false),
        (12, "u12_le", "u12_be", false),
        (15, "u15_le", "u15_be", false),
        (10, "i10_le", "i10_be", true),
        (12, "i12_le", "i12_be", true),
        (15, "i15_le", "i15_be", true),
    ] {
        for bit in 0..if matches!(width, 10 | 12 | 15) { 8 } else { 1 } {
            for (format, be) in [(le, false), (be, true)] {
                if !format.is_empty() {
                    formats.push(Field {
                        format,
                        bit,
                        width,
                        be,
                        signed,
                    });
                }
            }
        }
    }
    formats
}

struct Axis {
    object: usize,
    component: usize,
    mean: f64,
    centered: Vec<f64>,
    norm: f64,
    block_means: Vec<f64>,
    residual: f64,
}
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
impl Axis {
    fn new(object: usize, component: usize, mut y: Vec<f64>) -> Option<Self> {
        if y.len() < 3 || y.iter().all(|v| *v == y[0]) {
            return None;
        }
        let mean = y.iter().sum::<f64>() / y.len() as f64;
        for v in &mut y {
            *v -= mean;
        }
        let norm = dot(&y, &y).sqrt();
        let mut residual = 0.0;
        let block_means = y
            .chunks(BLOCK)
            .map(|b| {
                let m = b.iter().sum::<f64>() / b.len() as f64;
                residual += b.iter().map(|v| (v - m).powi(2)).sum::<f64>();
                m
            })
            .collect();
        Some(Self {
            object,
            component,
            mean,
            centered: y,
            norm,
            block_means,
            residual: residual.sqrt(),
        })
    }
}

fn aligned(
    truth: &Truth,
    frames: &[&Frame],
    objects: &[ObjectResult],
    clocks: &super::Clocks,
    half: usize,
) -> BTreeMap<Vec<usize>, Vec<Axis>> {
    let mut groups = BTreeMap::new();
    for (index, object) in objects.iter().enumerate() {
        let lag = object.best().and_then(|s| s.lag_samples).unwrap_or(0);
        let delay = i128::from(lag) * i128::from(truth.qpc_frequency) / i128::from(probe::RATE);
        let mut indices = Vec::new();
        let mut targets = [const { Vec::new() }; 4];
        for (i, frame) in frames.iter().enumerate() {
            let state = if let Some(sample) = clocks.sample(frame, half) {
                let Some(state) = super::state_at(truth, index, sample) else {
                    continue;
                };
                state
            } else {
                let qpc = i128::from(frame.qpc) - delay;
                let Some(j) = truth
                    .events
                    .partition_point(|e| i128::from(e.qpc) <= qpc)
                    .checked_sub(1)
                else {
                    continue;
                };
                let event = &truth.events[j];
                let state = event.objects[index];
                if !state.active
                    || qpc - i128::from(event.qpc) > i128::from(truth.qpc_frequency) / 20
                {
                    continue;
                }
                state
            };
            indices.push(i);
            for (target, v) in targets
                .iter_mut()
                .zip(state.position.into_iter().chain([state.volume]))
            {
                target.push(f64::from(v));
            }
        }
        let axes = groups.entry(indices).or_insert_with(Vec::new);
        for (c, y) in targets.into_iter().enumerate() {
            if let Some(axis) = Axis::new(index, c, y) {
                axes.push(axis);
            }
        }
    }
    groups
}

// Mean-centred least squares. The block means form an orthogonal projection:
// Cauchy-Schwarz bounds the omitted covariance by the two residual norms.
// This rejects noise cheaply without dropping frames or approximating a fit.
fn regress(
    x: &mut [f64],
    sums: &mut Vec<f64>,
    axes: &[Axis],
    offset: usize,
    field: Field,
    best: &mut [Best],
) {
    if x.iter().all(|&v| v == x[0]) {
        return;
    }
    let mean = x.iter().sum::<f64>() / x.len() as f64;
    if !mean.is_finite() {
        return;
    }
    sums.clear();
    let mut xx = 0.0;
    let mut projected = 0.0;
    for chunk in x.chunks_mut(BLOCK) {
        let mut sum = 0.0;
        for v in chunk.iter_mut() {
            *v -= mean;
            sum += *v;
            xx += *v * *v;
        }
        sums.push(sum);
        projected += sum * sum / chunk.len() as f64;
    }
    if xx < 1e-20 {
        return;
    }
    let residual = (xx - projected).max(0.0).sqrt();
    let norm = xx.sqrt();
    let coarse = projected.sqrt();
    for axis in axes {
        let winners = &mut best[4 * axis.object + axis.component];
        let threshold = winners.get(2).map_or(MIN_R, |b| b.correlation.abs());
        let needed = (threshold - 1e-6) * norm * axis.norm - residual * axis.residual;
        if coarse * axis.norm < needed || dot(sums, &axis.block_means).abs() < needed {
            continue;
        }
        let xy = dot(x, &axis.centered);
        let r = (xy / (norm * axis.norm)).clamp(-1.0, 1.0);
        if r.abs() <= MIN_R || r.abs() + 1e-12 < threshold {
            continue;
        }
        let scale = xy / xx;
        retain(
            winners,
            FieldCandidate {
                axis: AXES[axis.component],
                offset,
                bit: field.bit,
                format: field.format,
                correlation: r,
                scale,
                intercept: axis.mean - scale * mean,
                observations: x.len(),
                low_confidence: r.abs() < 0.98 || x.len() < 20,
                bytes: field.bytes(),
            },
        );
    }
}

pub(super) fn find(
    frames: &[&Frame],
    truth: &Truth,
    objects: &mut [ObjectResult],
    used: &[bool],
    varying: &[bool],
    clocks: &super::Clocks,
    split: usize,
) {
    let formats = formats();
    let n = objects.len() * 4;
    let mut winners = vec![Best::new(); n];
    for (half, range) in [0..split, split..used.len()].into_iter().enumerate() {
        if range.is_empty() {
            continue;
        }
        for (indices, axes) in aligned(truth, frames, objects, clocks, half) {
            if axes.is_empty() {
                continue;
            }
            let offsets: Vec<_> = range
                .clone()
                .filter(|&p| !used[p] && varying[p..(p + 4).min(used.len())].contains(&true))
                .collect();
            let count = offsets.len().min(16);
            let blocks = parallel(count, |block| {
                let mut best = vec![Best::new(); n];
                let mut words = vec![0; indices.len()];
                let mut x = vec![0.0; indices.len()];
                let mut sums = Vec::new();
                for &p in
                    &offsets[block * offsets.len() / count..(block + 1) * offsets.len() / count]
                {
                    let len = used[p..].iter().take(4).take_while(|&&u| !u).count();
                    for (w, &i) in words.iter_mut().zip(&indices) {
                        let mut bytes = [0; 4];
                        bytes[..len].copy_from_slice(&frames[i].content[p..p + len]);
                        *w = u32::from_le_bytes(bytes);
                    }
                    for &field in &formats {
                        let size = field.bytes();
                        if size > len || !varying[p..p + size].contains(&true) {
                            continue;
                        }
                        for (v, &w) in x.iter_mut().zip(&words) {
                            *v = field.read(w);
                        }
                        regress(&mut x, &mut sums, &axes, p, field, &mut best);
                    }
                }
                best
            });
            for block in blocks {
                for (best, candidates) in winners.iter_mut().zip(block) {
                    for f in candidates {
                        retain(best, f);
                    }
                }
            }
        }
    }
    for (i, candidates) in winners.into_iter().enumerate() {
        objects[i / 4].fields.extend(candidates);
    }
}
