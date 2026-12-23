//! Power and the independent lamps beside it.
use crate::{
    Text, Tone, Word,
    entrance::{app_mode, lane_view},
    upmix::applies,
};
use ssr_types::{
    app::{Intent, Phase, ProfileKind, Snapshot, UpmixerChoice},
    status::EngineStatus,
};

pub const LANES: usize = 3;
pub const ASIO_LANE: usize = 3;

/// Navigation follows the snapshot; the lamp can follow faster meter updates.
pub fn power_state(t: &Text, s: &Snapshot, pending: Option<&Intent>) -> Word {
    let tone = power_lamp(s, pending, None);
    let label = if matches!(pending, Some(Intent::Enable)) {
        t.status.power_turning_on
    } else {
        power_word(t, tone, s)
    };
    Word::new(label, tone)
}
/// An enable in flight takes precedence over the previous power state.
pub fn power_lamp(s: &Snapshot, pending: Option<&Intent>, engine: Option<&EngineStatus>) -> Tone {
    if matches!(pending, Some(Intent::Enable)) {
        return Tone::Warning;
    }
    match s.phase {
        Phase::Running
            if engine
                .or(s.engine.as_ref())
                .is_some_and(|e| e.fault.is_some()) =>
        {
            Tone::Warning
        }
        Phase::Running => Tone::On,
        Phase::Faulted => Tone::Error,
        _ => Tone::Off,
    }
}
/// Spoken label of the power lamp.
pub fn power_word(t: &Text, lamp: Tone, s: &Snapshot) -> &'static str {
    match lamp {
        Tone::Warning if s.phase == Phase::Running => t.status.reconnecting,
        Tone::Warning | Tone::Busy => t.status.power_turning_on,
        Tone::On => t.status.on,
        Tone::Error => t.status.stopped,
        Tone::Off => t.status.off,
    }
}
/// The configured upmixer, regardless of temporary bypass.
pub fn upmix_applied(s: &Snapshot) -> bool {
    applies(s, s.profile.kind)
        && s.upmix.endpoints.iter().any(|v| match v.effective {
            UpmixerChoice::FirstParty => true,
            UpmixerChoice::Plugin => v.plugin.is_some(),
            UpmixerChoice::Off => false,
        })
}
/// File profiles can supply their own BRIR.
pub fn brir_in_use(s: &Snapshot) -> bool {
    s.profile.kind == ProfileKind::Headphones
        && (s.profile.from_file || s.profile.headphones.brir.is_some())
}

/// A format may be present even with no audible object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Sound,
    Idle,
    None,
}

/// App mode excludes PASS and lanes without an app.
pub fn lit_lanes(s: &Snapshot) -> Vec<u16> {
    (0..LANES as u16)
        .filter(|&lane| !app_mode(s) || lane_view(s, lane).is_some())
        .collect()
}
/// The three inputs followed by ASIO, which has its own clock state.
pub fn signals(engine: Option<&EngineStatus>, lit: &[u16]) -> [Signal; 4] {
    let mut states = [Signal::None; 4];
    let Some(e) = engine else { return states };
    for (i, ep) in e.endpoints.iter().take(LANES).enumerate() {
        if lit.contains(&(i as u16)) && ep.format.is_some() {
            states[i] = Signal::Idle;
        }
    }
    for obj in &e.scene {
        if usize::from(obj.lane) < LANES && lit.contains(&u16::from(obj.lane)) {
            states[usize::from(obj.lane)] = Signal::Sound;
        }
    }
    if let Some(a) = &e.asio
        && a.fault_reason.is_none()
    {
        states[ASIO_LANE] = if a.clock_fault {
            Signal::Idle
        } else {
            Signal::Sound
        };
    }
    states
}
/// Peak object RMS in a lane, or negative infinity when silent.
pub fn loudest(engine: &EngineStatus, lane: u16) -> f32 {
    engine
        .scene
        .iter()
        .filter(|o| u16::from(o.lane) == lane)
        .map(|o| o.level_dbfs)
        .fold(f32::NEG_INFINITY, f32::max)
}
