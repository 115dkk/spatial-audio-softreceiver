//! Observational hypotheses and an independent pass through the ADR 0049 decoder.
mod fields;
mod objects;
mod pcm;
mod records;
mod report;
mod samples;

use decode::{
    mat_frame as mat,
    mat_probe::{self as probe, Truth},
};
use samples::ObjectResult;
use serde::Serialize;
use ssr_types::{BitstreamCodec, SourceFormat};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
    thread,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct Signature {
    pc: u16,
    payload_bytes: usize,
    start: bool,
    middle: bool,
    end: bool,
}
#[derive(Debug, Serialize)]
struct Group {
    #[serde(flatten)]
    signature: Signature,
    count: usize,
    first: usize,
    last: usize,
    truehd_frames: usize,
}
#[derive(Debug)]
struct Frame {
    index: usize,
    signature: Signature,
    truehd: bool,
    qpc: u64,
    epoch: u32,
    content: Vec<u8>,
}
impl Frame {
    fn from_burst(
        burst: bitstream::Burst<'_>,
        index: usize,
        qpc: u64,
        epoch: u32,
        storage: &mut [u8; mat::MAT_CONTENT_BYTES],
    ) -> Self {
        let b = burst.payload;
        let signature = Signature {
            pc: burst.pc,
            payload_bytes: b.len(),
            start: b.starts_with(&mat::START_MARKER),
            middle: b.get(mat::MIDDLE_MARKER_OFFSET..mat::FIRST_READY_BYTES)
                == Some(&mat::MIDDLE_MARKER),
            end: b.get(mat::END_MARKER_OFFSET..mat::MAT_PAYLOAD_BYTES) == Some(&mat::END_MARKER),
        };
        // Keep the strict TrueHD adapter and its concatenated content spans.
        // Rejection here is evidence about framing, not a dropped observation.
        let (content, truehd) = match mat::extract(&burst, storage) {
            Ok(mat::MatPayload::TrueHd(bytes)) => (bytes, true),
            Ok(mat::MatPayload::Unknown(bytes)) => (bytes, false),
            Err(_) => (b, false),
        };
        Self {
            index,
            signature,
            truehd,
            qpc,
            epoch,
            content: content.to_vec(),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
struct Span {
    offset: usize,
    length: usize,
}
impl Span {
    fn end(self) -> usize {
        self.offset + self.length
    }
}
#[derive(Debug, Serialize)]
struct Constant {
    #[serde(flatten)]
    span: Span,
    hex_prefix: String,
}
#[derive(Debug, Serialize)]
struct SilentRecords {
    content_bytes: usize,
    frames: usize,
    /// `hex_prefix` only where all of them agree.
    records: Vec<(Span, Option<String>)>,
}
#[derive(Debug, Serialize)]
struct Residual {
    #[serde(flatten)]
    span: Span,
    entropy_bits_per_byte: f64,
    counter: Option<Counter>,
    unique_per_frame: bool,
    possible_checksum: bool,
}
#[derive(Clone, Copy, Debug, Serialize)]
struct Counter {
    order: &'static str,
    delta: u64,
}
#[derive(Default, Debug, Serialize)]
struct Analysis {
    schema_version: u32,
    groups: Vec<Group>,
    frames: usize,
    excluded_frames: usize,
    content_bytes: usize,
    truehd: bool,
    silence_frames: usize,
    objects: Vec<ObjectResult>,
    /// Every channel at once, where all objects sound together.
    together: Vec<samples::Together>,
    /// The bytes that are not zero where nothing sounds.
    silent_records: Vec<SilentRecords>,
    uncovered: Vec<Span>,
    constants: Vec<Constant>,
    silence_only: Vec<Span>,
    residual: Vec<Residual>,
    metadata: objects::Search,
    records: records::Measurements,
    pcm: pcm::Stats,
    warnings: Vec<&'static str>,
}

// A recorder gap invalidates the phase anchor. Vote within each segment so
// that a partial run cannot displace the full-length solo observations.
#[derive(Default)]
struct Clocks(BTreeMap<u32, i64>);
impl Clocks {
    fn new(frames: &[&Frame], objects: &[ObjectResult]) -> Self {
        let mut votes = BTreeMap::new();
        for o in objects {
            if let (Some(z), Some(b)) = (o.burst_zero, o.best()) {
                let epoch = frames[frames.partition_point(|f| f.index < b.burst)].epoch;
                *votes
                    .entry(epoch)
                    .or_insert_with(BTreeMap::new)
                    .entry(z)
                    .or_insert(0usize) += 1;
            }
        }
        Self(
            votes
                .into_iter()
                .filter_map(|(k, v)| Some((k, v.into_iter().max_by_key(|&(_, n)| n)?.0)))
                .collect(),
        )
    }
    fn sample(&self, f: &Frame, half: usize) -> Option<i64> {
        Some(self.0.get(&f.epoch)? + 960 * f.index as i64 + 480 * half as i64)
    }
    fn estimate(&self, f: &Frame, truth: &Truth, lag: i64) -> i64 {
        self.sample(f, 0)
            .unwrap_or_else(|| sample_time(truth, f.qpc) - lag)
    }
}
fn state_at(truth: &Truth, index: usize, sample: i64) -> Option<probe::ObjectState> {
    let sample = u64::try_from(sample).ok()?;
    let j = truth
        .events
        .partition_point(|e| e.objects[index].first_sample <= sample)
        .checked_sub(1)?;
    let e = &truth.events[j];
    let s = e.objects[index];
    (s.active && sample - s.first_sample < u64::from(e.frames)).then_some(s)
}

fn sample_time(truth: &Truth, qpc: u64) -> i64 {
    // Leave room to subtract a lag even for malformed timestamps.
    let samples = (i128::from(qpc) - i128::from(truth.start_qpc)) * i128::from(probe::RATE)
        / i128::from(truth.qpc_frequency);
    samples.clamp(i128::from(i64::MIN / 2), i128::from(i64::MAX / 2)) as i64
}

// A bounded set of scoped workers; reduce in input order even when work
// distribution varies. The reader retains ownership of all frame buffers.
fn parallel<T: Send>(count: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    if count == 0 {
        return Vec::new();
    }
    let workers = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(4)
        .min(count);
    thread::scope(|scope| {
        let work = &work;
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                scope.spawn(move || {
                    (w..count)
                        .step_by(workers)
                        .map(|i| (i, work(i)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut results: Vec<_> = handles
            .into_iter()
            .flat_map(|h| h.join().expect("MAT analysis worker"))
            .collect();
        results.sort_unstable_by_key(|p| p.0);
        results.into_iter().map(|(_, t)| t).collect()
    })
}

fn ranges(len: usize, include: impl Fn(usize) -> bool) -> Vec<Span> {
    let mut result = Vec::new();
    let mut offset = 0;
    while offset < len {
        if !include(offset) {
            offset += 1;
            continue;
        }
        let mut end = offset + 1;
        while end < len && include(end) {
            end += 1;
        }
        result.push(Span {
            offset,
            length: end - offset,
        });
        offset = end;
    }
    result
}

fn changes(frames: &[&Frame]) -> Vec<bool> {
    let first = &frames[0].content;
    let mut varying = vec![false; first.len()];
    for frame in &frames[1..] {
        for ((changed, a), b) in varying.iter_mut().zip(first).zip(&frame.content) {
            *changed |= a != b;
        }
    }
    varying
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut text = String::new();
    for b in &bytes[..bytes.len().min(32)] {
        write!(&mut text, "{b:02x}").unwrap();
    }
    text
}

/// With no sound in them, what is not zero is the format's own.
fn silent_records<'a>(silent: impl Iterator<Item = &'a Frame>) -> Vec<SilentRecords> {
    let mut lengths: BTreeMap<usize, Vec<&Frame>> = BTreeMap::new();
    for f in silent {
        lengths.entry(f.content.len()).or_default().push(f);
    }
    lengths
        .into_iter()
        .map(|(len, frames)| {
            let varying = changes(&frames);
            let first = &frames[0].content;
            // Preserve the original silent-record table for JSON, but never
            // include signal bytes in a hex prefix, even on a noisy solo edge.
            let mut sample = vec![false; len];
            for layout in frames
                .iter()
                .filter_map(|f| records::Layout::observe(&f.content))
            {
                for s in layout.samples {
                    sample[s.offset..s.end()].fill(true);
                }
            }
            // Zeros inside a record do not split it, a run of four does.
            let used = |p: usize| !sample[p] && frames.iter().any(|f| f.content[p] != 0);
            let filled = |p: usize| {
                !sample[p]
                    && (used(p)
                        || (p.saturating_sub(3)..p).any(used) && (p + 1..len.min(p + 4)).any(used))
            };
            let records = ranges(len, filled)
                .into_iter()
                .map(|s| {
                    let same = !varying[s.offset..s.end()].contains(&true);
                    (s, same.then(|| hex(&first[s.offset..s.end()])))
                })
                .collect();
            SilentRecords {
                content_bytes: len,
                frames: frames.len(),
                records,
            }
        })
        .collect()
}

fn counter(frames: &[&Frame], span: Span) -> Option<Counter> {
    if frames.len() < 3 || span.length > 8 {
        return None;
    }
    let mask = u64::MAX >> (64 - span.length * 8);
    for order in ["le", "be"] {
        let read = |frame: &Frame| {
            let bytes = &frame.content[span.offset..span.end()];
            if order == "le" {
                bytes.iter().rev().fold(0u64, |n, &v| n << 8 | u64::from(v))
            } else {
                bytes.iter().fold(0u64, |n, &v| n << 8 | u64::from(v))
            }
        };
        let mut deltas = frames
            .windows(2)
            .filter(|p| p[0].epoch == p[1].epoch && p[0].index + 1 == p[1].index)
            .map(|p| read(p[1]).wrapping_sub(read(p[0])) & mask);
        if let Some(delta) = deltas.next()
            && delta != 0
            && deltas.next() == Some(delta)
            && deltas.all(|d| d == delta)
        {
            return Some(Counter { order, delta });
        }
    }
    None
}

fn residual(frames: &[&Frame], span: Span) -> Residual {
    let mut counts = [0usize; 256];
    let mut unique = HashSet::new();
    for f in frames {
        let bytes = &f.content[span.offset..span.end()];
        unique.insert(bytes);
        for &b in bytes {
            counts[b as usize] += 1;
        }
    }
    let entropy_bits_per_byte = counts
        .into_iter()
        .filter(|&n| n > 0)
        .map(|n| {
            let p = n as f64 / (frames.len() * span.length) as f64;
            -p * p.log2()
        })
        .sum();
    let counter = counter(frames, span);
    let unique_per_frame = unique.len() == frames.len();
    Residual {
        span,
        entropy_bits_per_byte,
        counter,
        unique_per_frame,
        possible_checksum: counter.is_none() && unique_per_frame && frames.len() >= 3,
    }
}

fn analyze(all: &[Frame], truth: &Truth) -> Analysis {
    let mut grouped = BTreeMap::new();
    for f in all {
        let g = grouped.entry(f.signature).or_insert(Group {
            signature: f.signature,
            count: 0,
            first: f.index,
            last: f.index,
            truehd_frames: 0,
        });
        g.count += 1;
        g.last = f.index;
        g.truehd_frames += usize::from(f.truehd);
    }
    let mut groups: Vec<_> = grouped.into_values().collect();
    groups.sort_by_key(|g| (std::cmp::Reverse(g.count), g.first));
    let mut result = Analysis {
        schema_version: 2,
        groups,
        ..Analysis::default()
    };
    if !truth.completed {
        result.warnings.push("incomplete_probe");
    }
    let Some(group) = result.groups.first() else {
        result.warnings.push("no_mat");
        return result;
    };
    let frames: Vec<_> = all
        .iter()
        .filter(|f| f.signature == group.signature)
        .collect();
    result.frames = frames.len();
    result.excluded_frames = all.len() - frames.len();
    result.content_bytes = frames[0].content.len();
    result.truehd = group.truehd_frames > 0;
    if result.truehd {
        // A start-up burst may be MLP. Never exclude the other groups
        // from the decoder pass even if MLP is the largest group.
        let candidates: Vec<_> = all
            .iter()
            .filter(|f| decode::mat::starts_as_pcm(&f.content))
            .collect();
        if !candidates.is_empty() {
            let runs = samples::objects(&candidates, truth);
            result.pcm = pcm::measure(all, truth, &Clocks::new(&candidates, &runs), None);
        }
        return result;
    }
    result.warnings.push("hypotheses_only");
    let len = result.content_bytes;
    // The length changes with what a frame says about its objects, so the solos
    // can all be in other groups than the largest.
    let pcm: Vec<_> = all
        .iter()
        .filter(|f| !f.truehd && f.signature.pc == group.signature.pc)
        .collect();
    result.objects = samples::objects(&pcm, truth);
    let lag = result
        .objects
        .iter()
        .find_map(|o| o.best()?.lag_samples)
        .unwrap_or(0);
    result.together = samples::together(&pcm, truth, lag, &result.objects);
    let clocks = Clocks::new(&pcm, &result.objects);
    let layouts: Vec<_> = pcm
        .iter()
        .map(|f| records::Layout::observe(&f.content))
        .collect();
    result.metadata = objects::search(&pcm, &layouts, &clocks, truth, lag);
    result.pcm = pcm::measure(all, truth, &clocks, result.metadata.delay);
    result.records = records::measure(&pcm, &layouts, &clocks, truth, &result.objects, lag);
    let is_silent = |f: &&Frame| (4800..38400).contains(&clocks.estimate(f, truth, lag));
    result.silent_records = silent_records(pcm.iter().copied().filter(|f| is_silent(f)));
    let silent: Vec<_> = frames.iter().copied().filter(|f| is_silent(f)).collect();
    result.silence_frames = result.silent_records.iter().map(|s| s.frames).sum();
    let mut sample_mask = vec![false; len];
    // Do not regress a ramping channel or the short LFE as metadata just
    // because neither yielded a constant-magnitude run.
    let mut split = len;
    for (f, layout) in pcm.iter().zip(&layouts) {
        if f.signature == group.signature
            && let Some(layout) = layout
        {
            split = split.min(layout.middle());
            for span in &layout.samples {
                sample_mask[span.offset..span.end()].fill(true);
            }
        }
    }
    let varying = changes(&frames);
    if frames.len() >= 2 {
        for span in ranges(len, |p| !varying[p] && !sample_mask[p])
            .into_iter()
            .filter(|r| r.length >= 4)
        {
            let hex_prefix = hex(&frames[0].content[span.offset..span.end()]);
            result.constants.push(Constant { span, hex_prefix });
        }
    }
    if silent.len() >= 2 {
        let changes_in_silence = changes(&silent);
        result.silence_only = ranges(len, |p| varying[p] && !changes_in_silence[p]);
    } else {
        result.warnings.push("too_few_silent_frames");
    }
    let mut used = vec![false; len];
    for o in &result.objects {
        for obs in &o.observations {
            // Positions in a frame of another length say nothing about this one.
            let seen = pcm[pcm.partition_point(|f| f.index < obs.burst)];
            if seen.content.len() != len {
                continue;
            }
            for run in obs.runs.iter().chain(&obs.bridged_fragments) {
                run.mark(&mut used);
            }
        }
    }
    for t in result.together.iter().filter(|t| t.content_bytes == len) {
        for run in &t.runs {
            run.run.mark(&mut used);
        }
    }
    result.uncovered = ranges(len, |p| !used[p]);
    for (flag, is_sample) in used.iter_mut().zip(sample_mask) {
        *flag |= is_sample;
    }
    fields::find(
        &frames,
        truth,
        &mut result.objects,
        &used,
        &varying,
        &clocks,
        split,
    );
    for o in &result.objects {
        for field in &o.fields {
            used[field.offset..field.offset + field.bytes].fill(true);
        }
    }
    result.residual = ranges(len, |p| !used[p] && varying[p])
        .into_iter()
        .map(|span| residual(&frames, span))
        .collect();
    result
}

fn analyze_dump(bytes: &[u8], truth: &Truth) -> Result<Analysis, String> {
    let (header, stream) = ssr_abi::split_dump(bytes).map_err(|e| e.to_string())?;
    if header.qpc_frequency != truth.qpc_frequency || !truth.validate() {
        return Err(ssr_i18n::replay::mat_invalid_truth(ssr_i18n::cli_language()).into());
    }
    let mut frames = Vec::new();
    let mut warnings = Vec::new();
    let mut deframer = bitstream::Deframer::new();
    let mut format = None;
    let mut content = [0; mat::MAT_CONTENT_BYTES];
    let mut origin = None;
    let mut expected_pos = None;
    let mut segment = 0u32;
    // Never carry a partial burst across a lost READ, and don't use adjacent
    // observations across a gap to infer phase continuity or a counter.
    for read in ssr_abi::reads(&header, stream) {
        if read.lost_bytes != 0 {
            deframer.reset();
            origin = None;
            expected_pos = None;
            segment += 1;
            warnings.push("recorder_gap");
        }
        for record in ssr_abi::records(read.bytes) {
            let record = record.map_err(|e| e.to_string())?;
            if record.endpoint() != truth.endpoint {
                continue;
            }
            match record {
                ssr_abi::Record::FormatChange {
                    epoch, format: new, ..
                } => {
                    if format != Some((epoch, new)) {
                        deframer.reset();
                        origin = None;
                        expected_pos = None;
                        segment += 1;
                    }
                    format = Some((epoch, new));
                }
                ssr_abi::Record::Data {
                    epoch,
                    qpc,
                    pos,
                    bytes,
                    flags,
                    ..
                } => {
                    let Some((current, SourceFormat::Bitstream(f))) = format else {
                        continue;
                    };
                    if epoch != current
                        || !matches!(
                            f.codec,
                            BitstreamCodec::Mat20 | BitstreamCodec::Mat21 | BitstreamCodec::TrueHd
                        )
                    {
                        continue;
                    }
                    if flags & ssr_abi::RECORD_FLAG_DISCONTINUITY != 0
                        || expected_pos.is_some_and(|p| p != pos)
                    {
                        deframer.reset();
                        origin = None;
                        segment += 1;
                        warnings.push("discontinuity");
                    }
                    expected_pos = pos.checked_add(bytes.len() as u64);
                    let byte_rate = SourceFormat::Bitstream(f).bytes_per_second() as u64;
                    if byte_rate == 0 {
                        continue;
                    }
                    let base = *origin.get_or_insert(qpc);
                    deframer.push(bytes, &mut |burst| {
                        if burst.data_type == bitstream::DataType::Mat {
                            let qpc = base.saturating_add(
                                (u128::from(burst.start) * u128::from(header.qpc_frequency)
                                    / u128::from(byte_rate)) as u64,
                            );
                            frames.push(Frame::from_burst(
                                burst,
                                frames.len(),
                                qpc,
                                segment,
                                &mut content,
                            ));
                        }
                    });
                }
                ssr_abi::Record::Overrun { .. } | ssr_abi::Record::StreamStop { .. } => {
                    deframer.reset();
                    origin = None;
                    expected_pos = None;
                    segment += 1;
                    warnings.push("stream_interrupted");
                }
                _ => {}
            }
        }
    }
    let mut result = analyze(&frames, truth);
    result.warnings.extend(warnings);
    Ok(result)
}

pub fn run(dump: &Path, truth_path: &Path, json: Option<&Path>) -> Result<(), String> {
    let truth: Truth =
        serde_json::from_slice(&std::fs::read(truth_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let result = analyze_dump(&std::fs::read(dump).map_err(|e| e.to_string())?, &truth)?;
    println!("{}", report::render(&result, ssr_i18n::cli_language()));
    if let Some(path) = json {
        std::fs::write(
            path,
            serde_json::to_vec_pretty(&result).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use probe::{DeviceInfo, ProbeEvent, ProbeObject};
    use samples::{Encoding, Order, sequence};
    use ssr_types::app::Language;

    mod excitation;

    // Invented containers only. None describes or derives from real MAT.
    const BASE: usize = 320;
    const HEADER: usize = 7;
    const SAMPLES: usize = 960;
    struct Layout {
        encoding: Encoding,
        order: Order,
        chunk: usize,
        interleaved: bool,
        slots: Vec<usize>,
        split: bool,
        length: usize,
    }
    impl Layout {
        fn planar() -> Self {
            Self {
                encoding: Encoding::I24,
                order: Order::Be,
                chunk: 40,
                interleaved: false,
                slots: vec![0, 1],
                split: false,
                length: 0,
            }
        }
        fn stereo() -> Self {
            Self {
                encoding: Encoding::I16,
                order: Order::Le,
                chunk: SAMPLES,
                interleaved: true,
                ..Self::planar()
            }
        }
        fn period(&self) -> usize {
            HEADER + self.slots.len() * self.chunk * self.encoding.width()
        }
        fn offset(&self, object: usize, k: usize) -> usize {
            let slot = self.slots[object];
            let n = if self.interleaved {
                (k % self.chunk) * self.slots.len() + slot
            } else {
                slot * self.chunk + k % self.chunk
            };
            BASE + (k / self.chunk) * self.period() + HEADER + n * self.encoding.width()
        }
    }
    fn synthetic(layout: &Layout, ticks: usize) -> (Vec<Frame>, Truth) {
        let count = layout.slots.len();
        let objects: Vec<_> = (0..count)
            .map(|i| ProbeObject {
                kind: format!("dynamic_{i}"),
                audio_object_type: 1,
                seed: probe::seed(i, count),
                static_position: None,
            })
            .collect();
        let signals: Vec<_> = objects.iter().map(|o| sequence(o.seed).0).collect();
        let mut truth = Truth {
            version: 1,
            endpoint: 0,
            sample_rate: probe::RATE,
            qpc_frequency: 48000,
            start_qpc: 100000,
            requested_seconds: ticks as f64 / 50.0,
            device: DeviceInfo::default(),
            objects,
            events: Vec::new(),
            completed: true,
            error: None,
        };
        let mut frames = Vec::new();
        let w = layout.encoding.width();
        for tick in 0..ticks {
            let sample = tick * SAMPLES;
            let states: Vec<_> = truth
                .objects
                .iter()
                .enumerate()
                .map(|(i, o)| probe::state(i, count, sample as u64, o))
                .collect();
            let mut content = vec![
                0;
                layout
                    .length
                    .max(BASE + SAMPLES / layout.chunk * layout.period() + 16)
            ];
            content[..20].fill(0x53);
            content[20..24].copy_from_slice(&(tick as u32).to_le_bytes());
            content[28..32]
                .copy_from_slice(&(tick as u32).wrapping_mul(19).rotate_right(7).to_le_bytes());
            // BE 15-bit x, starting at bit 3. Unrelated bits on both sides
            // change even in silence; byte stability must not gate regression.
            let x = ((states[0].position[0] + 1.0) * 16000.0).round() as u32;
            let packed = ((tick as u32 % 8) << 21) | (x << 6) | (tick as u32 % 64);
            content[36..39].copy_from_slice(&packed.to_be_bytes()[1..]);
            for k in (0..SAMPLES).step_by(layout.chunk) {
                let p = BASE + k / layout.chunk * layout.period();
                content[p..p + HEADER].fill(0x4d);
                content[p + 1] = tick as u8;
            }
            for (i, state) in states.iter().enumerate() {
                for (axis, position) in state.position.iter().enumerate() {
                    let v = (position * 10000.0).round() as i16;
                    let p = 48 + i * 10 + axis * 2;
                    content[p..p + 2].copy_from_slice(&v.to_le_bytes());
                }
                content[48 + i * 10 + 6] = (state.volume * 100.0) as u8;
                if !probe::audible(i, count, sample as u64) {
                    continue;
                }
                for k in 0..SAMPLES {
                    let v = signals[i][(sample + k) % probe::PERIOD];
                    let raw = match layout.encoding {
                        Encoding::I16 => (v * 32768.0) as i32,
                        Encoding::I24 => (v * 8388608.0) as i32,
                        Encoding::I20In24Left => ((v * 452972.0) as i32) << 4,
                        _ => unreachable!(),
                    };
                    let p = layout.offset(i, k);
                    for (b, byte) in raw.to_le_bytes().into_iter().take(w).enumerate() {
                        content[layout.order.byte(p, w, b)] = byte;
                    }
                }
            }
            if layout.split {
                let p = layout.offset(0, 12 * layout.chunk + layout.chunk / 2);
                content.splice(p..p, [0x7c; 13]);
            }
            let qpc = truth.start_qpc + sample as u64;
            truth.events.push(ProbeEvent {
                qpc,
                frames: SAMPLES as u32,
                available_dynamic: count as u32,
                objects: states,
            });
            frames.push(Frame {
                index: tick,
                signature: Signature {
                    pc: 22,
                    payload_bytes: content.len(),
                    start: false,
                    middle: false,
                    end: false,
                },
                truehd: false,
                qpc,
                epoch: 1,
                content,
            });
        }
        (frames, truth)
    }
    #[test]
    fn mat_pcm_analysis_checks_both_sections_and_solo_signs() {
        use crate::mat_fixture::{frame, metadata, section};
        let (mut frames, mut truth) = synthetic(
            &Layout {
                slots: vec![0],
                ..Layout::planar()
            },
            100,
        );
        let signal = sequence(truth.objects[0].seed).0;
        let m = metadata([0.5, 0., 0.], false);
        for (f, event) in frames.iter_mut().zip(&mut truth.events) {
            let start = f.index * 960;
            if f.index >= 75 {
                event.objects[0].position = [0., 1., 0.];
            }
            let part = |h: u8, meta| {
                section(h, meta, 1, None, |_, k| {
                    let t = start + 480 * usize::from(h - 1) + k;
                    if probe::audible(0, 1, t as u64) {
                        (signal[t % probe::PERIOD] * 32768.) as i16
                    } else {
                        0
                    }
                })
            };
            f.content = frame(
                &part(1, Some(&m)),
                &part(2, (f.index % 2 == 0).then_some(m.as_slice())),
            );
            f.signature.payload_bytes = f.content.len();
        }
        let a = analyze(&frames, &truth);
        let s = &a.pcm;
        assert_eq!(
            (s.starts, s.first_check, s.parsed, s.decoded),
            (100, 100, 100, 200)
        );
        assert_eq!(s.metadata, [150, 50]);
        assert!(s.refused.is_empty(), "{:?}", s.refused);
        assert_eq!(s.tags["41:962"], 200);
        assert!(s.formats.contains("082f"));
        assert_eq!(s.updates.values().sum::<usize>(), 150);
        let o = &s.objects[0];
        assert_eq!(o.samples, 24000);
        assert_eq!(o.sign_agreement, Some(1.));
        assert_eq!(o.rms, Some(0.25));
        assert_eq!(o.degrees[0].unwrap()[0], 0.);
        assert_eq!(o.degrees[1].unwrap()[0], 90.);
        assert_eq!(s.examples.len(), 10);
        assert!(s.front_us.is_some());
        assert!(report::render(&a, Language::En).lines().count() <= 400);
    }
    fn recover(layout: Layout) -> Analysis {
        let (frames, truth) = synthetic(&layout, 300);
        let result = analyze(&frames, &truth);
        assert_eq!(result.objects.len(), layout.slots.len());
        for (i, object) in result.objects.iter().enumerate() {
            let s = object.best().expect("sample hypothesis");
            let base = layout.offset(i, 0);
            let step = layout.offset(i, 1) - base;
            assert!(
                s.runs.iter().any(|r| r.offset == base
                    && r.step == step
                    && r.encoding == layout.encoding
                    && r.order == layout.order
                    && r.samples == layout.chunk
                    && r.phase == s.burst * SAMPLES % probe::PERIOD),
                "missing exact run for object {i}"
            );
            assert_eq!(
                object.offset_from_object_zero,
                Some(base as i64 - layout.offset(0, 0) as i64)
            );
            assert_eq!(s.chunk_samples, Some(layout.chunk));
            assert_eq!(s.samples, SAMPLES, "object {i}: {:?}", s.chunks);
            assert_eq!(object.frames_continuous, Some(true));
            if layout.chunk < SAMPLES {
                assert_eq!(s.chunk_distance, Some(layout.period()));
                assert_eq!(s.chunks_continuous, Some(true));
            }
            assert_eq!(s.lag_samples, Some(0));
            assert_eq!(object.burst_zero, Some(0));
            assert!(
                object.fields.iter().any(|f| f.axis == "x"
                    && f.offset == 48 + i * 10
                    && f.correlation.abs() > 0.99),
                "object {i}: {:?}",
                object.fields
            );
            assert!(
                object
                    .fields
                    .iter()
                    .any(|f| f.axis == "volume" && f.offset == 54 + i * 10)
            );
        }
        result
    }
    #[test]
    fn synthetic_be24_planar_layout_and_fields() {
        let a = recover(Layout::planar());
        let fields = &a.objects[0].fields;
        assert_eq!(fields.iter().filter(|f| f.axis == "x").count(), 3);
        assert!(
            fields.iter().any(|f| f.axis == "x"
                && f.offset == 36
                && f.bit == 3
                && f.format == "u15_be"
                && f.correlation > 0.99999),
            "{fields:?}"
        );
        assert!(
            a.constants.iter().any(|c| c.span.offset == 0
                && c.span.length == 20
                && c.hex_prefix == "53".repeat(20))
        );
        assert!(a.constants.iter().all(|c| c.hex_prefix.len() <= 64));
        assert!(a.silence_only.iter().any(|s| s.offset == BASE + HEADER));
        assert!(
            a.residual.iter().any(|r| r.span.offset == 20
                && r.counter.is_some_and(|c| c.delta == 1 && c.order == "le"))
        );
        assert!(
            a.uncovered
                .iter()
                .any(|s| s.offset == BASE + Layout::planar().period() && s.length == HEADER)
        );
    }
    #[test]
    fn synthetic_le16_interleaved_layout_and_fields() {
        recover(Layout::stereo());
    }
    #[test]
    fn fixed_amplitude_aliases_keep_permuted_relative_offsets() {
        recover(Layout {
            slots: vec![1, 0],
            ..Layout::planar()
        });
    }
    #[test]
    fn synthetic_permuted_left_justified_chunks_and_middle_record() {
        let result = recover(Layout {
            encoding: Encoding::I20In24Left,
            slots: vec![1, 2, 0],
            split: true,
            ..Layout::planar()
        });
        let best = result.objects[0].best().unwrap();
        assert_eq!(
            best.bridged_fragments
                .iter()
                .map(|f| f.samples)
                .collect::<Vec<_>>(),
            [20, 20]
        );
    }
    #[test]
    fn phase_discontinuities_are_not_bridged_across_gaps() {
        let layout = Layout::planar();
        let (mut frames, truth) = synthetic(&layout, 100);
        for f in &mut frames {
            let p = layout.offset(0, 4 * layout.chunk);
            let q = layout.offset(0, 7 * layout.chunk);
            for b in 0..layout.chunk * 3 {
                f.content.swap(p + b, q + b);
            }
        }
        frames.swap(61, 62);
        for (i, f) in frames.iter_mut().enumerate() {
            f.index = i;
            f.qpc = truth.start_qpc + (i * SAMPLES) as u64;
        }
        let refs = frames.iter().collect::<Vec<_>>();
        let o = samples::objects(&refs, &truth);
        assert_eq!(o[0].best().unwrap().chunks_continuous, Some(false));
        assert_eq!(o[0].frames_continuous, Some(false));
        for (i, f) in frames.iter_mut().enumerate() {
            f.epoch = i as u32;
        }
        let refs = frames.iter().collect::<Vec<_>>();
        let o = samples::objects(&refs, &truth);
        assert_eq!(o[0].frames_continuous, None);
    }
    #[test]
    fn synthetic_delay_over_half_mls_period_is_unwrapped() {
        let (mut frames, truth) = synthetic(&Layout::stereo(), 180);
        for f in &mut frames {
            f.qpc += 20000;
        }
        let result = analyze(&frames, &truth);
        for o in result.objects {
            assert_eq!(o.best().unwrap().lag_samples, Some(20000));
        }
    }
    #[test]
    fn truehd_and_missing_intervals_are_not_layout_claims() {
        let (frames, truth) = synthetic(&Layout::stereo(), 20);
        let result = analyze(&frames, &truth);
        assert!(
            result
                .objects
                .iter()
                .all(|o| !o.solo_observed && o.best().is_none())
        );
        let stream =
            include_bytes!("../../../crates/decode/tests/fixtures/truehd/tones-5.1-48k.spdif");
        let a = analyze_dump(&dump(stream, &truth), &truth).unwrap();
        assert!(a.truehd && a.objects.is_empty());
        assert_eq!(a.groups[0].truehd_frames, 3);
        assert_eq!(a.content_bytes, mat::MAT_CONTENT_BYTES);
        assert!(report::render(&a, Language::En).contains("TrueHD"));
    }
    fn dump(stream: &[u8], truth: &Truth) -> Vec<u8> {
        let format =
            ssr_abi::wave_format_bytes(&SourceFormat::Bitstream(ssr_types::BitstreamFormat {
                codec: BitstreamCodec::Mat21,
                container_rate: 192000,
                container_channels: 8,
                encoded_rate: 48000,
                encoded_channels: 0,
            }));
        let mut bytes = ssr_abi::dump_header_bytes(truth.qpc_frequency);
        let header = bytes.len();
        bytes.resize(header + stream.len() + 256, 0);
        let mut writer = ssr_abi::RecordWriter::new(&mut bytes[header..]);
        assert!(writer.format_change(1, truth.start_qpc, &format));
        assert!(writer.data(1, 0, truth.start_qpc, stream));
        let len = writer.len();
        bytes.truncate(header + len);
        bytes
    }
    #[test]
    fn unknown_records_and_two_sizes_select_the_largest_group() {
        let (_, truth) = synthetic(&Layout::stereo(), 2);
        let mut stream = Vec::new();
        let mut b = vec![0; mat::MAT_PAYLOAD_BYTES];
        b[mat::MIDDLE_MARKER_OFFSET..mat::FIRST_READY_BYTES].copy_from_slice(&mat::MIDDLE_MARKER);
        for payload in [&b[..], &b[..17], &b[..]] {
            bitstream::frame_burst(bitstream::DataType::Mat, payload, 61440, &mut stream);
        }
        let a = analyze_dump(&dump(&stream, &truth), &truth).unwrap();
        assert_eq!((a.frames, a.excluded_frames, a.groups.len()), (2, 1, 2));
        let g = &a.groups[0];
        assert_eq!((g.signature.pc, g.first, g.last), (22, 0, 2));
        assert!(g.signature.middle && !g.signature.start && !g.signature.end);
        assert_eq!(a.content_bytes, b.len());
        assert_eq!(a.constants[0].span.length, b.len());
    }
    /// The first real recording: frames grow by a few bytes once all objects
    /// sound, so no solo is in the largest group.
    #[test]
    fn solos_are_found_in_frames_of_another_length() {
        let layout = Layout {
            slots: vec![2, 0, 1],
            ..Layout::planar()
        };
        let (mut frames, truth) = synthetic(&layout, 400);
        let together = probe::together_start(3) as usize / SAMPLES;
        for f in &mut frames[together..] {
            f.content.splice(BASE..BASE, [0x11; 12]);
            f.signature.payload_bytes = f.content.len();
        }
        let a = analyze(&frames, &truth);
        assert_eq!(a.frames, 400 - together);
        for (i, object) in a.objects.iter().enumerate() {
            let best = object.best().expect("the solo is in the other group");
            assert!(best.burst < together);
            assert_eq!(best.samples, SAMPLES);
            assert_eq!(
                object.offset_from_object_zero,
                Some(layout.offset(i, 0) as i64 - layout.offset(0, 0) as i64)
            );
        }
        assert_eq!(a.silence_frames, 35);
    }
    #[test]
    fn one_frame_with_all_objects_shows_every_channel() {
        let layout = Layout {
            slots: vec![3, 0, 2, 1],
            ..Layout::planar()
        };
        let (frames, truth) = synthetic(&layout, 400);
        let a = analyze(&frames, &truth);
        assert_eq!(a.together.len(), 2);
        for t in &a.together {
            assert!(t.exact);
            assert_eq!(t.formats[0].0, (3, Encoding::I24, Order::Be));
            assert_eq!(t.runs.len(), 4 * SAMPLES / 40);
            for (at, heard) in t.runs.iter().enumerate() {
                let object = layout.slots.iter().position(|&s| s == at % 4).unwrap();
                assert_eq!(heard.object, object);
                // The last samples of the chunk before can continue this
                // object's sequence backwards by chance.
                let before = (layout.offset(object, at / 4 * 40) - heard.run.offset) / 3;
                assert!(before < 12 && heard.run.samples >= 40 + before);
                assert_eq!(heard.sample, (at / 4 * 40) as i64 - before as i64);
            }
        }
    }
    #[test]
    fn silence_shows_the_records_and_hides_what_changes() {
        let (frames, truth) = synthetic(&Layout::planar(), 300);
        let a = analyze(&frames, &truth);
        let [silent] = &a.silent_records[..] else {
            panic!("one length: {:?}", a.silent_records);
        };
        let at = |offset| silent.records.iter().find(|r| r.0.offset == offset);
        // A chunk header of the invented layout, whose second byte counts.
        let (header, hex) = at(BASE + Layout::planar().period()).expect("a header");
        assert_eq!((header.length, hex), (HEADER, &None));
        // Both objects' positions and volumes, which hold still in silence. The
        // three zeros between them do not end the record.
        let (still, hex) = at(52).expect("the fields");
        assert_eq!(still.length, 13);
        assert_eq!(hex.as_deref(), Some("f0d864000000ea108813b4e264"));
    }
    #[test]
    fn synthetic_container_orders_and_arbitrary_byte_steps() {
        use Encoding::*;
        let (mut frames, truth) = synthetic(&Layout::stereo(), 70);
        let f = &mut frames[62];
        f.content = vec![0; 24 * 256 + 128];
        let cases = [
            (I20In24Right, Order::Be, 7, 0x3a127),
            (I20In32Left, Order::Le, 11, 0x3a127000),
            (I20In32Right, Order::Swap16, 15, 0x3a127),
            (I24In32Left, Order::Be, 19, 0x2b93ad00),
            (I24In32Right, Order::Le, 23, 0x2b93ad),
            (I32, Order::Swap16, 27, 0x23456123),
            (F32, Order::Le, 31, 0),
            (I16, Order::Be, 256, 0x26ab),
        ];
        let (signal, phases) = sequence(truth.objects[0].seed);
        for (enc, order, step, amp) in cases {
            f.content.fill(0);
            for k in 0..24 {
                let pos = 5 + k * step;
                let v = signal[(62 * SAMPLES + k) % probe::PERIOD];
                let raw = if enc == F32 {
                    (v as f32).to_bits()
                } else if v > 0.0 {
                    amp
                } else {
                    0u32.wrapping_sub(amp)
                };
                for b in 0..enc.width() {
                    let byte = match order {
                        Order::Be => pos + enc.width() - 1 - b,
                        Order::Le => pos + b,
                        Order::Swap16 => (pos + b) ^ 1,
                    };
                    f.content[byte] = raw.to_le_bytes()[b];
                }
            }
            let (runs, _) = samples::scan(f, &signal, &phases);
            assert!(
                runs.iter().any(|r| r.encoding == enc
                    && r.order == order
                    && r.offset == 5
                    && r.step == step
                    && r.phase == 62 * SAMPLES % probe::PERIOD
                    && r.samples == 24),
                "{enc:?} {order:?} {step}"
            );
        }
    }
    #[test]
    fn random_bytes_yield_no_run() {
        let (mut frames, truth) = synthetic(&Layout::stereo(), 70);
        let mut x = 7u32;
        for f in &mut frames {
            f.content.resize(512, 0);
            f.signature.payload_bytes = 512;
            for b in &mut f.content {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                *b = x as u8;
            }
        }
        let a = analyze(&frames, &truth);
        assert!(a.objects[0].observations.iter().all(|o| o.runs.is_empty()));
        assert!(a.objects[0].near_miss.as_ref().unwrap().nonzero > 0);
        assert!(
            a.residual
                .iter()
                .any(|r| r.possible_checksum && r.entropy_bits_per_byte > 7.9)
        );
    }
    #[test]
    fn bounded_report_keeps_both_ends_and_json_keeps_every_entry() {
        let (mut frames, truth) = synthetic(&Layout::stereo(), 20);
        for (i, f) in frames.iter_mut().enumerate() {
            f.content.fill(0);
            for v in f.content.iter_mut().step_by(8) {
                *v = i as u8;
            }
        }
        let a = analyze(&frames, &truth);
        for lang in [Language::En, Language::Ko] {
            let report = report::render(&a, lang);
            assert!(report.lines().count() <= 400);
            assert!(report.contains(&ssr_i18n::replay::mat_omitted(lang, a.constants.len() - 20)));
            assert!(report.contains(&format!("\n{}\t", a.constants.last().unwrap().span.offset)));
        }
        let json = serde_json::to_value(&a).unwrap();
        assert_eq!(
            json["constants"].as_array().unwrap().len(),
            a.constants.len()
        );
        assert!(!json.to_string().contains("content\":"));
    }
    #[test]
    #[ignore = "full 80 s synthetic capture; run explicitly in release mode"]
    fn synthetic_four_thousand_frame_budget() {
        let layout = Layout {
            slots: (0..20).collect(),
            length: 61424,
            ..Layout::planar()
        };
        let (frames, truth) = synthetic(&layout, 4000);
        let mut stream = Vec::with_capacity(4000 * 61440);
        let noise = std::env::var_os("SSR_MAT_BENCH_NOISE").is_some();
        let mut state = 71u32;
        for mut f in frames {
            assert_eq!(f.content.len(), 61424);
            if noise {
                for b in &mut f.content {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    *b = state as u8;
                }
            }
            bitstream::frame_burst(bitstream::DataType::Mat, &f.content, 61440, &mut stream);
        }
        let bytes = dump(&stream, &truth);
        drop(stream);
        let truth_json = serde_json::to_vec(&truth).unwrap();
        let start = std::time::Instant::now();
        let parsed = serde_json::from_slice(&truth_json).unwrap();
        let result = analyze_dump(&bytes, &parsed).unwrap();
        let report = report::render(&result, Language::En);
        let json = serde_json::to_vec_pretty(&result).unwrap();
        let elapsed = start.elapsed();
        eprintln!(
            "4000 x 61424, 20 objects, {} cores: {elapsed:?}, {} lines, {} JSON bytes",
            thread::available_parallelism().unwrap(),
            report.lines().count(),
            json.len()
        );
        assert_eq!(result.frames, 4000);
        assert_eq!(result.objects.len(), 20);
        if noise {
            assert!(result.objects.iter().all(|o| o.best().is_none()));
        } else {
            assert!(
                result
                    .objects
                    .iter()
                    .all(|o| o.best().is_some_and(|s| s.samples == 960))
            );
        }
        assert!(report.lines().count() <= 400);
        assert!(elapsed.as_secs() < 180);
    }
}
