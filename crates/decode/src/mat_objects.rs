//! Offline trials only. No MAT offsets, sync assumptions or playback route here.
use crate::{
    timeline::EMPTY_UPDATE,
    truehd::{oamd_update, visit_oamd},
};
use serde::Serialize;
use truehd::{
    structs::{
        evolution::{EvoFrame, EvoPayloadConfig, EvoProtection},
        oamd::ObjectAudioMetadataPayload,
    },
    utils::bitstream_io::BsIoSliceReader as Reader,
};

#[derive(Debug, Serialize)]
pub struct ObjectMetadata {
    /// Absent for a bare payload. Sizes, including protection widths, are bytes.
    pub version: Option<u32>,
    pub key_id: Option<u32>,
    pub payloads: Vec<(u32, usize)>,
    pub bits: usize,
    pub protection_bytes: [usize; 2],
    pub object_count: usize,
    pub beds: usize,
    /// Indices in the parser's bed assignment, in the same order as TrueHD.
    pub bed_labels: Vec<usize>,
    pub dynamic: usize,
    pub updates: Vec<ObjectUpdate>,
}
#[derive(Debug, Serialize)]
pub struct ObjectUpdate {
    pub payload_index: usize,
    pub sample_offset: u64,
    pub ramp: u64,
    pub objects: Vec<Placement>,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Placement {
    pub active: bool,
    /// Room coordinates; beds and inactive objects have no position update.
    pub position: Option<[f32; 3]>,
    pub gain: f32,
    pub size: Option<f32>,
}

const OAMD: u32 = 11; // truehd::process::decode
fn reader(bytes: &[u8], bit: usize) -> Option<Reader<'_>> {
    let mut r = Reader::from_slice(bytes.get(bit / 8..)?);
    r.skip_n((bit % 8) as u32).ok()?;
    Some(r)
}
fn take(r: &mut Reader<'_>, n: u32) -> Option<u32> {
    r.get_n(n).ok()
}
fn extended(r: &mut Reader<'_>, n: u32, more: u32) -> Option<u32> {
    let v = take(r, n)?;
    if v == (1 << n) - 1 {
        Some(v + take(r, more)?)
    } else {
        Some(v)
    }
}
// Reject unterminated or overflowing variable-length fields before calling the
// upstream reader (which accumulates into a u32).
fn variable(r: &mut Reader<'_>, n: u32, groups: usize) -> Option<u32> {
    let mut v = 0u32;
    for _ in 0..groups {
        v = v.checked_add(take(r, n)?)?;
        if !r.get().ok()? {
            return Some(v);
        }
        v = v.checked_add(1)?.checked_mul(1 << n)?;
    }
    None
}

// TS 103 420 §§5.5.2–4, 5.6.4. The zero-copy envelope pass is needed
// because read(&[u8]) reports neither consumption nor skipped/truncated tails.
// Leave object syntax, differentials and precision to the shipped parser.
fn envelope(r: &mut Reader<'_>) -> Option<(usize, usize)> {
    let start = r.position().ok()?;
    if extended(r, 2, 3)? != 0 {
        return None;
    }
    let objects = extended(r, 5, 7)? as usize + 1;
    if objects > ssr_types::MAX_OBJECTS {
        return None;
    }
    if r.get().ok()? {
        r.skip_n(1).ok()?;
    } else {
        // The parser numbers array entries in transmission order, starting
        // at zero. These are four flags, not a big-endian integer.
        let reserved = r.get().ok()?;
        let dynamic = r.get().ok()?;
        let isf = r.get().ok()?;
        let bed = r.get().ok()?;
        if reserved || isf || !(bed || dynamic) {
            return None;
        }
        if bed {
            r.skip_n(1).ok()?;
            let beds = if r.get().ok()? { 2 + take(r, 3)? } else { 1 };
            for _ in 0..beds {
                if !r.get().ok()? {
                    let width = if r.get().ok()? { 10 } else { 17 };
                    r.skip_n(width).ok()?;
                }
            }
        }
        if dynamic && extended(r, 5, 7)? as usize >= objects {
            return None;
        }
    }
    if r.get().ok()? {
        return None;
    } // alternate object assignment
    let mut found = false;
    for _ in 0..extended(r, 4, 5)? {
        let id = take(r, 4)?;
        let size = 1 + variable(r, 4, 4)?;
        if !matches!(id, 1 | 2 | 5) {
            return None;
        }
        if id == 1 {
            if found || size as usize * 8 < 15 + 2 * objects {
                return None;
            }
            // sample_offset_code 3 is reserved (TS 103 420 §5.6.2.1).
            r.skip_n(1).ok()?;
            if take(r, 2)? == 3 {
                return None;
            }
            r.seek(-3).ok()?;
            found = true;
        }
        if id == 5 && !found {
            return None;
        }
        r.skip_n(size * 8).ok()?;
    }
    let bits = r.position().ok()? - start;
    let pad = (8 - bits % 8) % 8;
    if !found || (pad != 0 && take(r, pad as u32)? != 0) {
        return None;
    }
    Some((objects, bits.div_ceil(8) as usize))
}

fn parse(
    bytes: &[u8],
    objects: usize,
    offset: u32,
    payload_index: usize,
) -> Option<ObjectMetadata> {
    let mut p = ObjectAudioMetadataPayload::read(bytes).ok()?;
    p.evo_sample_offset = u64::from(offset);
    let a = &p.program_assignment;
    if p.object_count != objects
        || objects == 0
        || a.num_bed_objects + a.num_dynamic_objects != objects
        || a.num_isf_objects != 0
        || p.b_alternate_object_data_present
    {
        return None;
    }
    let bed_labels: Vec<_> = a
        .bed_assignment
        .iter()
        .flat_map(|bed| {
            bed.0
                .iter()
                .enumerate()
                .filter_map(|(i, &present)| present.then_some(i))
        })
        .collect();
    if bed_labels.len() != a.num_bed_objects {
        return None;
    }
    let element = p.object_element.as_ref()?;
    let mut updates = Vec::new();
    visit_oamd(&p, |block, sample_offset, ramp| {
        let mut rows = Vec::with_capacity(objects);
        for (channel, blocks) in element.object_data.iter().enumerate() {
            let mut u = EMPTY_UPDATE;
            oamd_update(&p, channel, block, &mut u)?;
            rows.push(Placement {
                active: !blocks[block].b_object_not_active,
                position: u.room.map(|v| [v.x, v.y, v.z]),
                gain: u.gain.unwrap_or_default(),
                size: u.spread,
            });
        }
        updates.push(ObjectUpdate {
            payload_index,
            sample_offset,
            ramp,
            objects: rows,
        });
        Ok(())
    })
    .ok()?;
    Some(ObjectMetadata {
        version: None,
        key_id: None,
        payloads: vec![(OAMD, bytes.len())],
        bits: bytes.len() * 8,
        protection_bytes: [0; 2],
        object_count: objects,
        beds: a.num_bed_objects,
        bed_labels,
        dynamic: a.num_dynamic_objects,
        updates,
    })
}

/// Try a byte-sized bare OAMD payload beginning at any MSB-first bit.
pub fn payload_at(bytes: &[u8], bit: usize) -> Option<ObjectMetadata> {
    let mut r = reader(bytes, bit)?;
    let (objects, len) = envelope(&mut r)?;
    let mut r = reader(bytes, bit)?;
    let data: Vec<u8> = (0..len).map(|_| r.get_n(8).ok()).collect::<Option<_>>()?;
    std::panic::catch_unwind(|| parse(&data, objects, 0, 0)).ok()?
}

// EvoFrame::read stops on *either* payload error or id 0. Require an actual
// terminator, skip unrelated bodies without allocating, and check the end.
fn evolution_length(r: &mut Reader<'_>) -> Option<usize> {
    let start = r.position().ok()?;
    // TS 102 366 H.2.2.2.2 defines this syntax only for version zero.
    if take(r, 2)? != 0 {
        return None;
    }
    if take(r, 3)? == 7 {
        variable(r, 3, 10)?.checked_add(7)?;
    }
    let mut found = false;
    loop {
        let id = take(r, 5)?;
        if id == 0 {
            break;
        }
        let config = EvoPayloadConfig::read(r).ok()?;
        let size = variable(r, 8, 4)?;
        if size == 0 || size > u32::MAX / 8 {
            return None;
        }
        if id == OAMD {
            if config.smploffst.unwrap_or(0) > 65535 {
                return None;
            }
            let pos = r.position().ok()?;
            let (_, len) = envelope(r)?;
            if len != size as usize || r.position().ok()? != pos + u64::from(size) * 8 {
                return None;
            }
            found = true;
        } else {
            r.skip_n(size * 8).ok()?;
        }
    }
    if !found {
        return None;
    }
    EvoProtection::read(r).ok()?;
    Some((r.position().ok()? - start) as usize)
}

/// Try an Evolution frame without a sync word. Only report protection widths.
pub fn evolution_at(bytes: &[u8], bit: usize) -> Option<ObjectMetadata> {
    std::panic::catch_unwind(|| {
        let bits = evolution_length(&mut reader(bytes, bit)?)?;
        let mut r = reader(bytes, bit)?;
        let evo = EvoFrame::read(&mut r).ok()?;
        if r.position().ok()? as usize != bits + bit % 8 {
            return None;
        }
        let mut result: Option<ObjectMetadata> = None;
        for (index, p) in evo
            .evo_payloads
            .iter()
            .enumerate()
            .filter(|(_, p)| p.evo_payload_id == OAMD)
        {
            let data = &p.evo_payload_byte;
            let (objects, _) = envelope(&mut reader(data, 0)?)?;
            let part = parse(
                data,
                objects,
                p.evo_payload_config.smploffst.unwrap_or(0),
                index,
            )?;
            if let Some(m) = &mut result {
                if m.bed_labels != part.bed_labels || m.dynamic != part.dynamic {
                    return None;
                }
                m.updates.extend(part.updates);
            } else {
                result = Some(part)
            }
        }
        let mut m = result?;
        m.version = Some(evo.evo_version);
        m.key_id = Some(evo.key_id);
        m.bits = bits;
        m.payloads = evo
            .evo_payloads
            .iter()
            .map(|p| (p.evo_payload_id, p.evo_payload_byte.len()))
            .collect();
        let p = evo.evo_protection;
        m.protection_bytes = [p.protection_length_primary, p.protection_length_secondary]
            .map(|n| EvoProtection::SIZE[n as usize]);
        Some(m)
    })
    .ok()?
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    #[test]
    fn random_offsets_never_panic() {
        let mut state = 6467u32;
        for _ in 0..1000 {
            let mut data = [0u8; 192];
            for b in &mut data {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                *b = state as u8;
            }
            for bit in 0..data.len() * 8 {
                let _ = (payload_at(&data, bit), evolution_at(&data, bit));
            }
        }
    }
    proptest! {
        #[test]
        fn arbitrary_object_trials_are_bounded(data in proptest::collection::vec(any::<u8>(),0..256), bit in 0usize..16) {
            for b in [bit,usize::MAX] {
                let _ = (payload_at(&data,b),evolution_at(&data,b));
            }
        }
    }
}
