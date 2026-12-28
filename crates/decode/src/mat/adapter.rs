use super::{CODEC, FRAMES, Section, corrupt, first_section, second_section};
use crate::{
    DecodeConfig, DecodeError, MatPart, SceneBuffers,
    mat_objects::{ObjectMetadata, evolution_at},
    timeline::{EMPTY_UPDATE, Event, Room, Timeline},
    truehd::oamd_bed_speaker,
};
use ssr_types::{
    MAX_OBJECTS, ObjectRole, SceneBlock, SceneLayoutTable, SceneSource, Speaker,
    windows_room_to_direction,
};

/// 81-tap linear-phase low-pass at 48 kHz, 40 samples (0.833 ms) on LFE only.
pub const LFE_DELAY: usize = 40;
const TAPS: usize = LFE_DELAY * 2 + 1;
#[derive(Debug)]
struct Interpolator {
    taps: [f32; TAPS],
    past: [f32; TAPS.div_ceil(4)],
}
impl Default for Interpolator {
    fn default() -> Self {
        use std::f64::consts::PI;
        // Blackman-Harris windowed sinc at 3.5 kHz. Normalize the DC gain
        // to four to compensate for the three inserted zeros per sample.
        let kernel: [f64; TAPS] = std::array::from_fn(|i| {
            let x = i as f64 - LFE_DELAY as f64;
            let a = PI * x / LFE_DELAY as f64;
            let window =
                0.35875 + 0.48829 * a.cos() + 0.14128 * (2. * a).cos() + 0.01168 * (3. * a).cos();
            let f = 7000. / 48000.;
            window
                * if x == 0. {
                    f
                } else {
                    (PI * f * x).sin() / (PI * x)
                }
        });
        let scale = 4. / kernel.iter().sum::<f64>();
        Self {
            taps: kernel.map(|v| (v * scale) as f32),
            past: [0.; TAPS.div_ceil(4)],
        }
    }
}
impl Interpolator {
    fn push(&mut self, x: f32) -> [f32; 4] {
        self.past.rotate_right(1);
        self.past[0] = x;
        std::array::from_fn(|phase| {
            self.taps[phase..]
                .iter()
                .step_by(4)
                .zip(self.past.iter())
                .map(|(h, x)| h * x)
                .sum()
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Shape {
    channels: usize,
    speakers: [Option<Speaker>; 17],
    lfe: Option<usize>,
}
impl Shape {
    fn from_metadata(m: &ObjectMetadata) -> Result<Self, DecodeError> {
        let mut shape = Self {
            channels: m.object_count,
            ..Self::default()
        };
        for (i, &label) in m.bed_labels.iter().enumerate() {
            let speaker = oamd_bed_speaker(label).ok_or(corrupt("unknown bed label"))?;
            *shape
                .speakers
                .get_mut(i)
                .ok_or(corrupt("too many bed channels"))? = Some(speaker);
            if speaker.position().is_none() && shape.lfe.replace(i).is_some() {
                return Err(corrupt("multiple LFE channels"));
            }
        }
        Ok(shape)
    }
    fn objects(self) -> usize {
        self.channels - usize::from(self.lfe.is_some())
    }
    fn output(self, i: usize) -> Option<usize> {
        if self.lfe == Some(i) {
            None
        } else {
            Some(i - usize::from(self.lfe.is_some_and(|l| l < i)))
        }
    }
    fn layout(self) -> SceneLayoutTable {
        let mut table = SceneLayoutTable {
            source: SceneSource::MatPcm,
            lfe: self.lfe.is_some(),
            objects: self.objects() as u8,
            ..SceneLayoutTable::EMPTY
        };
        for i in 0..self.channels {
            if let Some(o) = self.output(i) {
                table.roles[o] = self
                    .speakers
                    .get(i)
                    .copied()
                    .flatten()
                    .map_or(ObjectRole::Dynamic, ObjectRole::Bed)
            }
        }
        table
    }
}

#[derive(Debug, Default)]
struct Group {
    shape: Shape,
    samples: Vec<f32>,
    events: Vec<Event>,
}
impl Group {
    fn update(&mut self, m: &ObjectMetadata) {
        for row in &m.updates {
            let mut event = Event {
                sample: row.sample_offset,
                ramp: row.ramp,
                reset: false,
                objects: self.shape.objects(),
                updates: [EMPTY_UPDATE; MAX_OBJECTS],
            };
            for (i, placement) in row.objects.iter().enumerate() {
                let Some(output) = self.shape.output(i) else {
                    continue;
                };
                let u = &mut event.updates[output];
                u.gain = Some(placement.gain);
                u.room = placement.position.map(|[x, y, z]| Room { x, y, z });
                u.spread = placement.size;
            }
            self.events.push(event);
        }
    }
}

/// The two group slots retain their high water marks across job reuse.
#[derive(Debug, Default)]
pub struct MatPcmDecoded {
    groups: [Group; 2],
    count: usize,
    error: Option<DecodeError>,
    skipped: usize,
}
impl MatPcmDecoded {
    pub fn clear(&mut self) {
        self.count = 0;
        self.error = None;
        self.skipped = 0;
    }
    pub fn frames(&self) -> usize {
        self.count * FRAMES
    }
    /// The original label indices, including LFE, for probe comparisons.
    pub fn bed_labels(&self) -> impl Iterator<Item = usize> + '_ {
        self.groups[..self.count].iter().flat_map(|g| {
            g.shape
                .speakers
                .iter()
                .flatten()
                .filter_map(|&s| (0..17).find(|&i| oamd_bed_speaker(i) == Some(s)))
        })
    }
    pub fn skipped_sections(&self) -> usize {
        self.skipped
    }
    pub fn updates(&self) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.groups[..self.count]
            .iter()
            .flat_map(|g| g.events.iter().map(|e| (e.sample, e.ramp)))
    }
}

#[derive(Debug, Default)]
pub struct MatPcmFront {
    shape: Option<Shape>,
    lfe: Interpolator,
    first_crc: Option<u16>,
}
impl MatPcmFront {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn reset(&mut self) {
        self.shape = None;
        self.first_crc = None;
        self.lfe.past.fill(0.)
    }
    /// First carries the header through the end of the first section. Rest
    /// begins at the next check. Whole opens sections in order so a corrupt
    /// second section cannot erase a completed first one.
    pub fn decode(
        &mut self,
        part: MatPart,
        bytes: &[u8],
        into: &mut MatPcmDecoded,
    ) -> Result<(), DecodeError> {
        into.clear();
        let result = self.decode_parts(part, bytes, into);
        if let Err(e) = result {
            self.reset();
            into.error = Some(e)
        }
        result
    }
    fn decode_parts(
        &mut self,
        part: MatPart,
        mut bytes: &[u8],
        into: &mut MatPcmDecoded,
    ) -> Result<(), DecodeError> {
        if part != MatPart::Rest {
            let first = first_section(bytes)?;
            self.section(&bytes[first.clone()], into)?;
            self.first_crc =
                super::PROVEN_COVERAGE.map(|c| c.section_crc(&bytes[super::CHECK..first.end]));
            bytes = &bytes[first.end..];
        }
        if part != MatPart::First {
            let second = second_section(bytes)?;
            if let Some(c) = super::PROVEN_COVERAGE
                && self
                    .first_crc
                    .take()
                    .is_none_or(|v| c.compare(v, bytes) != [true, true])
            {
                return Err(corrupt("section check mismatch"));
            }
            self.section(second, into)?;
        }
        Ok(())
    }
    fn section(&mut self, bytes: &[u8], into: &mut MatPcmDecoded) -> Result<(), DecodeError> {
        let section = Section::parse(bytes)?;
        let group = &mut into.groups[into.count];
        group.events.clear();
        if let Some(value) = section.metadata {
            let m = evolution_at(value, 0).ok_or(corrupt("invalid Evolution/OAMD"))?;
            let shape = Shape::from_metadata(&m)?;
            if self.shape != Some(shape) {
                self.reset();
                self.shape = Some(shape);
            }
            group.shape = shape;
            group.update(&m);
        } else if let Some(shape) = self.shape {
            group.shape = shape;
        } else {
            into.skipped += 1;
            return Ok(());
        }
        let shape = group.shape;
        if section.channels().len() != shape.channels {
            return Err(corrupt("channel count differs from OAMD"));
        }
        group.samples.resize(shape.channels * FRAMES, 0.);
        for (i, channel) in section.channels().iter().enumerate() {
            let output = shape.output(i);
            if (channel.len() == FRAMES / 2) != output.is_none() {
                return Err(corrupt("quarter-rate channel differs from OAMD LFE"));
            }
            let start = output.unwrap_or(shape.objects()) * FRAMES;
            let dst = &mut group.samples[start..start + FRAMES];
            let samples = channel
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&s| f32::from(i16::from_be_bytes(s)) / 32768.);
            if output.is_some() {
                for (d, x) in dst.iter_mut().zip(samples) {
                    *d = x;
                }
            } else {
                for (d, x) in dst.as_chunks_mut::<4>().0.iter_mut().zip(samples) {
                    d.copy_from_slice(&self.lfe.push(x));
                }
            }
        }
        into.count += 1;
        Ok(())
    }
}

#[derive(Debug)]
pub struct MatPcmBack {
    buffers: SceneBuffers,
    timeline: Timeline,
    shape: Option<Shape>,
    epoch: Option<u32>,
    layout: SceneLayoutTable,
}
impl MatPcmBack {
    pub fn new(config: DecodeConfig) -> Self {
        Self {
            buffers: SceneBuffers::new(config.max_frames),
            timeline: Timeline::with_direction(CODEC, |r| windows_room_to_direction(r.x, r.y, r.z)),
            shape: None,
            epoch: None,
            layout: SceneLayoutTable::EMPTY,
        }
    }
    pub fn reset(&mut self) {
        self.timeline.reset();
        self.shape = None;
        self.epoch = None;
        self.layout = SceneLayoutTable::EMPTY;
        self.buffers.set_layout(0, false);
    }
    pub fn layout(&self) -> &SceneLayoutTable {
        &self.layout
    }
    pub fn place(
        &mut self,
        decoded: &MatPcmDecoded,
        qpc: u64,
        epoch: u32,
        out: &mut dyn FnMut(&SceneBlock<'_>),
    ) -> Result<(), DecodeError> {
        if self.epoch != Some(epoch) {
            self.reset();
            self.epoch = Some(epoch);
        }
        let result = decoded.groups[..decoded.count]
            .iter()
            .try_for_each(|group| self.write(group, qpc, epoch, out))
            .and_then(|()| decoded.error.map_or(Ok(()), Err));
        if result.is_err() {
            self.reset()
        }
        result
    }
    fn write(
        &mut self,
        g: &Group,
        qpc: u64,
        epoch: u32,
        out: &mut dyn FnMut(&SceneBlock<'_>),
    ) -> Result<(), DecodeError> {
        if self.buffers.max_frames() == 0 {
            return Err(DecodeError::Unsupported {
                codec: CODEC,
                detail: "max_frames is zero",
            });
        }
        let shape = g.shape;
        if self.shape != Some(shape) {
            // A discontinuity can discard a delivery already in flight.
            // Do not place a metadata-free continuation into a cold timeline.
            if g.events.is_empty() {
                return Ok(());
            }
            self.timeline.reset();
            self.shape = Some(shape);
            self.layout = shape.layout();
            self.buffers.set_layout(shape.objects(), self.layout.lfe);
            let mut beds = Event {
                sample: 0,
                ramp: 0,
                reset: false,
                objects: shape.objects(),
                updates: [EMPTY_UPDATE; MAX_OBJECTS],
            };
            for (update, &role) in beds.updates.iter_mut().zip(&self.layout.roles) {
                if let ObjectRole::Bed(s) = role {
                    update.speaker = s.position();
                }
            }
            self.timeline.insert(beds)?;
        }
        for &event in &g.events {
            self.timeline.insert(event)?;
        }
        for i in 0..shape.objects() {
            if self.layout.roles[i] == ObjectRole::Dynamic {
                self.layout.room[i] = self.timeline.latest_room(i);
            }
        }
        for start in (0..FRAMES).step_by(self.buffers.max_frames()) {
            let n = (FRAMES - start).min(self.buffers.max_frames());
            for (i, src) in g.samples.as_chunks::<FRAMES>().0.iter().enumerate() {
                let dst = if i == shape.objects() {
                    self.buffers.lfe_mut(n)
                } else {
                    self.buffers.signal_mut(i, n)
                };
                dst.copy_from_slice(&src[start..start + n]);
            }
            self.timeline
                .emit(&mut self.buffers, n, epoch, 48000, qpc, out);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lfe_interpolator_passband_and_images() {
        let mut fir = Interpolator::default();
        let response: Vec<_> = (0..TAPS.div_ceil(4))
            .flat_map(|i| fir.push(if i == 0 { 1. } else { 0. }))
            .collect();
        assert_eq!(&response[..TAPS], &fir.taps);
        for hz in (0..=24000).step_by(10) {
            let w = std::f64::consts::TAU * hz as f64 / 48000.;
            let gain = response
                .iter()
                .enumerate()
                .map(|(i, &h)| f64::from(h) * (w * (i as f64 - LFE_DELAY as f64)).cos())
                .sum::<f64>()
                .abs()
                / 4.;
            if hz <= 1000 {
                assert!((20. * gain.log10()).abs() < 0.1)
            }
            if hz >= 6000 {
                assert!(gain < 0.0001)
            }
        }
    }
}
