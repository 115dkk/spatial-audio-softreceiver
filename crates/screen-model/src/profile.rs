//! Profile controls and their readouts, not the output policy.
use crate::{Moment, Text, ViewState};
use ssr_types::app::{Intent, Phase, ProfileKind, Snapshot, SpeakerLayout, UpmixerChoice};

/// Gain slider endpoints and resolution in dB.
pub const GAIN_MIN: f32 = -20.;
pub const GAIN_MAX: f32 = 10.;
pub const GAIN_STEP: f32 = 0.5;
pub const KINDS: [ProfileKind; 2] = [ProfileKind::Headphones, ProfileKind::Speakers];
pub const LAYOUTS: [SpeakerLayout; 16] = SpeakerLayout::ALL;

/// Show the value being sent until the new snapshot lands.
pub fn gain(m: &Moment) -> f32 {
    match m.sending.as_deref() {
        Some(Intent::SetGain(db)) => *db,
        _ => m.snapshot.profile.gain_db,
    }
}
/// Opening a tab does not switch the active output.
pub fn profile_tab(s: &Snapshot, view: &ViewState) -> ProfileKind {
    view.profile_tab.unwrap_or(s.profile.kind)
}
/// The kind alone, without layout or correction.
pub fn kind_name(t: &Text, kind: ProfileKind) -> &'static str {
    match kind {
        ProfileKind::Headphones => t.profile.kind_names.headphones,
        ProfileKind::Speakers => t.profile.kind_names.speakers,
    }
}
/// File precedence and a missing BRIR disable switching; running does not.
pub fn use_blocked(t: &Text, s: &Snapshot, kind: ProfileKind) -> Option<&'static str> {
    if s.profile.from_file {
        Some(t.common.profile_file_takes_precedence)
    } else if kind == ProfileKind::Headphones && s.profile.headphones.brir.is_none() {
        Some(ssr_i18n::supervisor::import_brir_first(t.language))
    } else {
        None
    }
}
/// Explain changes under a file override or while running.
pub fn change_hint(t: &Text, s: &Snapshot) -> Option<&'static str> {
    if s.profile.from_file {
        Some(t.common.profile_file_takes_precedence)
    } else if s.phase == Phase::Running {
        Some(t.profile.import_running)
    } else {
        None
    }
}
/// A correction supplies its own channel layout.
pub fn layout_locked(s: &Snapshot) -> bool {
    s.profile.from_file
        || s.profile.speakers.layout.is_none()
        || s.profile.speakers.correction.is_some()
}
/// Even file profiles may change this switch when an upmixer is configured.
pub fn show_upmix_apply(s: &Snapshot) -> bool {
    s.upmix
        .endpoints
        .iter()
        .any(|v| v.effective != UpmixerChoice::Off)
}

/// Per-kind switch while the supervisor is accepting a change.
pub fn upmix_apply(m: &Moment, kind: ProfileKind) -> Option<bool> {
    show_upmix_apply(&m.snapshot).then(|| match m.sending.as_deref() {
        Some(Intent::SetUpmixApply(change)) if change.kind == kind => change.on,
        _ => crate::upmix::applies(&m.snapshot, kind),
    })
}

/// The applying hint takes precedence over the reason a layout is fixed.
pub fn layout_hint(m: &Moment) -> Option<&'static str> {
    if m.is_sending(|i| matches!(i, Intent::SetSpeakerLayout(_))) {
        Some(m.t.profile.applying)
    } else {
        let p = &m.snapshot.profile;
        (!p.from_file && p.speakers.correction.is_some())
            .then_some(m.t.profile.layout_by_correction)
    }
}

/// A native picker request; no filter and no extensions means a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileDialog {
    pub title: &'static str,
    pub filter: Option<&'static str>,
    pub extensions: &'static [&'static str],
}
/// BRIR sets can be loaded as a directory or as a WAV file.
pub fn brir_dialog(t: &Text, folder: bool) -> FileDialog {
    let p = &t.profile;
    if folder {
        FileDialog {
            title: p.brir_folder_dialog,
            filter: None,
            extensions: &[],
        }
    } else {
        FileDialog {
            title: p.brir_file_dialog,
            filter: Some(p.brir_filter),
            extensions: &["wav"],
        }
    }
}
/// The correction picker takes a configuration, not the FIR files.
pub fn correction_dialog(t: &Text) -> FileDialog {
    FileDialog {
        title: t.profile.correction_dialog,
        filter: Some(t.profile.correction_filter),
        extensions: &["yml", "yaml"],
    }
}
/// Only an imported correction has a name row.
pub fn correction_rows<'a>(t: &Text, s: &'a Snapshot) -> Vec<(&'static str, &'a str)> {
    let p = &t.profile;
    match &s.profile.speakers.correction {
        Some(c) => vec![(p.correction_file, &c.path), (p.correction_name, &c.title)],
        None => vec![(p.correction_file, p.none)],
    }
}
/// Device channel number (one-based), signal name and optional subwoofer tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelRow<'a> {
    pub channel: u32,
    pub name: &'a str,
    pub tag: Option<&'static str>,
}
/// Preserve the correction's order rather than sorting by device channel.
pub fn channel_table<'a>(t: &Text, s: &'a Snapshot) -> Vec<ChannelRow<'a>> {
    s.profile
        .speakers
        .channels
        .iter()
        .map(|v| ChannelRow {
            channel: u32::from(v.channel) + 1,
            name: &v.name,
            tag: v.subwoofer.then_some(t.profile.subwoofer),
        })
        .collect()
}
