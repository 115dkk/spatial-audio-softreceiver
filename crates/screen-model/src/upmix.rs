//! The selected upmixer and the sound passing through it are distinct.
use crate::{Moment, Text, Tone, Word, format::one_decimal, profile::FileDialog};
use ssr_types::app::{
    EndpointUpmixView, Intent, Phase, PluginFormat, ProfileKind, Snapshot, UpmixBypass, UpmixState,
    UpmixerChoice,
};

pub const CHOICES: [UpmixerChoice; 3] = [
    UpmixerChoice::FirstParty,
    UpmixerChoice::Plugin,
    UpmixerChoice::Off,
];
/// The endpoint targeted by an in-flight upmix action.
pub fn sending_for(intent: Option<&Intent>) -> Option<u16> {
    match intent? {
        Intent::SetUpmixer(v) => Some(v.endpoint),
        Intent::ChoosePlugin(v) => Some(v.endpoint),
        Intent::OpenPluginEditor(i) => Some(*i),
        _ => None,
    }
}
/// The application switch for one output kind.
pub fn applies(s: &Snapshot, kind: ProfileKind) -> bool {
    match kind {
        ProfileKind::Headphones => s.upmix.headphones,
        ProfileKind::Speakers => s.upmix.speakers,
    }
}
/// The short selector label.
pub fn choice_name(t: &Text, choice: UpmixerChoice) -> &'static str {
    match choice {
        UpmixerChoice::FirstParty => t.upmix.first_party,
        UpmixerChoice::Plugin => t.upmix.plugin,
        UpmixerChoice::Off => t.upmix.off,
    }
}
/// Include the availability hint only on builds without the first-party upmixer.
pub fn choice_body(t: &Text, choice: UpmixerChoice, built: bool) -> String {
    let u = &t.upmix;
    match choice {
        UpmixerChoice::FirstParty if !built => {
            format!("{} {}", u.first_party_body, u.first_party_hint)
        }
        UpmixerChoice::FirstParty => u.first_party_body.into(),
        UpmixerChoice::Plugin => u.plugin_body.into(),
        UpmixerChoice::Off => u.off_body.into(),
    }
}
/// The global busy lock is separate from `blocked`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub choice: UpmixerChoice,
    pub name: &'static str,
    pub body: String,
    pub checked: bool,
    pub default_note: Option<&'static str>,
    pub blocked: Option<&'static str>,
}
/// Show a pending choice only for its own endpoint.
pub fn choices(m: &Moment, v: &EndpointUpmixView) -> [Choice; 3] {
    let built = m.snapshot.upmix.first_party_available;
    let shown = match m.sending.as_deref() {
        Some(Intent::SetUpmixer(next)) if next.endpoint == v.endpoint => next.choice,
        _ => v.effective,
    };
    CHOICES.map(|choice| Choice {
        choice,
        name: choice_name(m.t, choice),
        body: choice_body(m.t, choice, built),
        checked: choice == shown,
        default_note: (v.choice.is_none() && choice == v.effective)
            .then_some(m.t.upmix.default_note),
        blocked: (choice == UpmixerChoice::FirstParty && !built).then_some(m.t.upmix.not_built),
    })
}
/// Why this sound goes around a running upmixer.
pub fn bypass_reason(t: &Text, bypass: UpmixBypass) -> &'static str {
    match bypass {
        UpmixBypass::NativeSurround => t.upmix.bypass_native_surround,
        UpmixBypass::KindOff => t.upmix.bypass_kind_off,
        UpmixBypass::RateChange => t.upmix.bypass_rate_change,
    }
}
/// Plugin format as reported by the host.
pub fn format_name(t: &Text, f: PluginFormat) -> &'static str {
    match f {
        PluginFormat::Vst2 => t.upmix.format_names.vst2,
        PluginFormat::Vst3 => t.upmix.format_names.vst3,
    }
}
/// The editor needs a live host, including one playing fallback audio.
pub fn editor_open(v: &EndpointUpmixView) -> bool {
    matches!(v.state, UpmixState::Running | UpmixState::Fallback)
}
/// The delay cost below the selector, independent of a temporary bypass.
pub fn delay_hint(t: &Text, v: &EndpointUpmixView) -> Option<String> {
    if v.effective == UpmixerChoice::Off {
        return None;
    }
    Some((t.upmix.delay_hint)(&one_decimal(v.latency_ms?)))
}
/// Ordered facts for the selected plugin, omitting unknown input positions.
pub fn plugin_rows(t: &Text, v: &EndpointUpmixView) -> Vec<(&'static str, String)> {
    let Some(p) = &v.plugin else { return vec![] };
    let u = &t.upmix;
    let mut rows = vec![
        (u.plugin_name, p.name.clone()),
        (u.plugin_vendor, p.vendor.clone()),
        (u.plugin_format, format_name(t, p.format).into()),
    ];
    if !v.inputs.is_empty() {
        rows.push((u.plugin_inputs, v.inputs.join(" ")));
    }
    rows.push((u.plugin_path, p.path.clone()));
    rows
}

/// Status of the action pending on this endpoint only.
pub fn pending_label(m: &Moment, endpoint: u16) -> Option<&'static str> {
    let intent = m.sending.as_deref();
    if sending_for(intent)? != endpoint {
        return None;
    }
    match intent? {
        Intent::ChoosePlugin(_) => Some(m.t.upmix.scanning),
        Intent::OpenPluginEditor(_) => Some(m.t.upmix.opening),
        Intent::SetUpmixer(_) => Some(m.t.profile.applying),
        _ => None,
    }
}

/// Either a plugin binary or a bundle folder.
pub fn plugin_dialog(t: &Text, folder: bool) -> FileDialog {
    if folder {
        FileDialog {
            title: t.upmix.folder_dialog,
            filter: None,
            extensions: &[],
        }
    } else {
        FileDialog {
            title: t.upmix.file_dialog,
            filter: Some(t.upmix.file_filter),
            extensions: &["vst3", "dll"],
        }
    }
}
/// The compact console word names a bypass instead of the host state. An
/// input whose upmixer is not chosen is off and does not start with the engine.
pub fn upmix_state(t: &Text, s: &Snapshot, v: &EndpointUpmixView, with_latency: bool) -> Word {
    let u = &t.upmix;
    match &v.state {
        UpmixState::Stopped => Word::new(
            if v.effective == UpmixerChoice::Plugin && v.plugin.is_none() {
                u.no_plugin
            } else if v.effective == UpmixerChoice::Off || s.phase == Phase::Running {
                u.state_off
            } else {
                u.state_after_enable
            },
            Tone::Off,
        ),
        UpmixState::Starting => Word::new(u.state_starting, Tone::Off),
        UpmixState::Running => {
            if let Some(b) = v.bypass {
                return Word::new(bypass_reason(t, b), Tone::Off);
            }
            if with_latency && let Some(ms) = v.latency_ms {
                return Word::new(
                    format!("{} · {}", u.state_running, (u.latency)(&one_decimal(ms))),
                    Tone::On,
                );
            }
            Word::new(u.state_running, Tone::On)
        }
        UpmixState::Fallback => Word::new(u.state_fallback, Tone::Warning),
        UpmixState::Failed(error) => Word::new(error, Tone::Error),
    }
}
/// Full state line: bypass and latency are mutually exclusive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateLine {
    pub word: Word,
    pub reason: Option<&'static str>,
    pub latency: Option<String>,
    pub outputs: Option<String>,
}
/// The detailed view preserves the host state even when audio bypasses it.
pub fn state(t: &Text, s: &Snapshot, v: &EndpointUpmixView) -> StateLine {
    let u = &t.upmix;
    let mut line = StateLine {
        word: upmix_state(t, s, v, false),
        reason: None,
        latency: None,
        outputs: None,
    };
    match v.state {
        UpmixState::Stopped => {
            if (v.effective == UpmixerChoice::Plugin && v.plugin.is_none())
                || s.phase == Phase::Running
            {
                line.word = Word::new(u.state_off, Tone::Off);
            } else if v.effective != UpmixerChoice::Off && !applies(s, s.profile.kind) {
                line.reason = Some(u.bypass_kind_off);
            }
        }
        UpmixState::Starting => line.word.tone = Tone::Busy,
        UpmixState::Running => {
            line.word = Word::new(u.state_running, Tone::On);
            line.reason = v.bypass.map(|b| bypass_reason(t, b));
            if line.reason.is_none() {
                line.latency = v.latency_ms.map(|ms| (u.latency)(&one_decimal(ms)));
            }
            if !v.outputs.is_empty() {
                line.outputs = Some((u.outputs)(&v.outputs.join(" ")));
            }
        }
        UpmixState::Fallback | UpmixState::Failed(_) => {}
    }
    line
}
