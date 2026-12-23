//! Input choices and setup steps (ADR 0043). Serde supplies old settings' defaults.
use crate::{Text, Tone};
use ssr_i18n::supervisor;
use ssr_types::app::{
    AppCaptureView, CaptureAppChoice, CaptureLaneView, CaptureState, EntranceKind, Intent, Phase,
    SetupStep, Snapshot,
};

pub const ENTRANCE_KINDS: [EntranceKind; 2] = [EntranceKind::Driver, EntranceKind::AppSound];
pub const CAPTURE_LANES: [u16; 2] = [0, 1];
pub const PASS_LANE: u16 = 2;

/// The entrance selected by the supervisor.
pub fn entrance_of(s: &Snapshot) -> EntranceKind {
    s.entrance
}
/// Whether inputs come from process loopback.
pub fn app_mode(s: &Snapshot) -> bool {
    s.entrance == EntranceKind::AppSound
}
/// App selections, including those not currently active.
pub fn capture_of(s: &Snapshot) -> &AppCaptureView {
    &s.app_capture
}
/// The name on the entrance selector.
pub fn entrance_name(t: &Text, kind: EntranceKind) -> &'static str {
    match kind {
        EntranceKind::Driver => t.entrance.driver,
        EntranceKind::AppSound => t.entrance.app_sound,
    }
}
/// Stable shared handle (ADR 0041).
pub fn entrance_key(kind: EntranceKind) -> &'static str {
    match kind {
        EntranceKind::Driver => "entrance-driver",
        EntranceKind::AppSound => "entrance-app-sound",
    }
}
/// What this entrance receives.
pub fn entrance_gets(t: &Text, kind: EntranceKind) -> &'static str {
    match kind {
        EntranceKind::Driver => t.entrance.driver_gets,
        EntranceKind::AppSound => t.entrance.app_sound_gets,
    }
}
/// Requirements, including the minimum build once known.
pub fn entrance_needs(t: &Text, kind: EntranceKind, s: &Snapshot) -> Vec<String> {
    let e = &t.entrance;
    if kind == EntranceKind::Driver {
        return vec![e.driver_needs.into()];
    }
    let mut needs = vec![];
    if s.app_capture.min_build > 0 {
        needs.push((e.app_sound_build)(&s.app_capture.min_build));
    }
    needs.push(e.app_sound_discard.into());
    needs
}
/// Do not promise that the driver works when both inputs are unavailable.
pub fn app_sound_blocked(t: &Text, s: &Snapshot) -> Option<String> {
    let v = &s.app_capture;
    if v.supported || s.platform.is_none() || v.min_build == 0 {
        return None;
    }
    Some(if s.driver_unsupported.is_some() {
        (t.entrance.app_sound_build)(&v.min_build)
    } else {
        supervisor::app_capture_os_requirement(t.language, v.min_build)
    })
}
/// A running engine locks both choices, ahead of platform restrictions.
pub fn entrance_blocked(t: &Text, s: &Snapshot, kind: EntranceKind) -> Option<String> {
    if s.phase == Phase::Running {
        return Some(supervisor::disable_before_changing_entrance(t.language).into());
    }
    match kind {
        EntranceKind::Driver => s.driver_unsupported.clone(),
        EntranceKind::AppSound => app_sound_blocked(t, s),
    }
}
/// The other entrance if the wizard can offer it.
pub fn switch_target(t: &Text, s: &Snapshot) -> Option<EntranceKind> {
    let other = if app_mode(s) {
        EntranceKind::Driver
    } else {
        EntranceKind::AppSound
    };
    entrance_blocked(t, s, other).is_none().then_some(other)
}
/// Progress labels for this route through setup.
pub fn step_labels(t: &Text, entrance: EntranceKind) -> &'static [&'static str] {
    match entrance {
        EntranceKind::Driver => t.wizard.steps,
        EntranceKind::AppSound => t.wizard.app_steps,
    }
}
/// Zero-based index in `step_labels`.
pub fn step_index(step: SetupStep, entrance: EntranceKind) -> usize {
    use SetupStep::*;
    match (entrance, step) {
        (_, Welcome) | (EntranceKind::AppSound, Unsupported) => 0,
        (EntranceKind::AppSound, ChooseOutput) | (_, Unsupported | NotTestSigning) => 1,
        (EntranceKind::AppSound, ChooseDiscard) | (_, Driver | RebootRequired) => 2,
        (_, ChooseOutput | ChooseDiscard) => 3,
    }
}
/// Lane label, retaining unknown lane numbers.
pub fn lane_name(t: &Text, lane: u16) -> String {
    t.entrance
        .lanes
        .get(usize::from(lane))
        .map_or_else(|| lane.to_string(), |s| (*s).into())
}
/// PASS never has an app.
pub fn lane_view(s: &Snapshot, lane: u16) -> Option<&CaptureLaneView> {
    match lane {
        0 => s.app_capture.main.as_ref(),
        1 => s.app_capture.music.as_ref(),
        _ => None,
    }
}
/// The supervisor's capture state in words.
pub fn capture_state_word(t: &Text, state: CaptureState) -> &'static str {
    let e = &t.entrance;
    match state {
        CaptureState::NotRunning => e.state_not_running,
        CaptureState::Running => e.state_running,
        CaptureState::Capturing => e.state_capturing,
        CaptureState::Waiting => e.state_waiting,
    }
}
/// Running without capture is ready, not a warning.
pub fn capture_tone(state: CaptureState) -> Tone {
    match state {
        CaptureState::Capturing => Tone::On,
        CaptureState::Running => Tone::Off,
        CaptureState::NotRunning | CaptureState::Waiting => Tone::Warning,
    }
}
/// Show the executable only once when it is also the display name.
pub fn app_label(exe: &str, display_name: &str) -> String {
    if display_name.is_empty() || display_name == exe {
        exe.into()
    } else {
        format!("{display_name} ({exe})")
    }
}

/// A missing executable clears the music lane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerOption {
    pub exe: Option<String>,
    pub label: String,
    pub blocked: Option<&'static str>,
}
/// Keep the selected closed app and explain disabled duplicates.
pub fn picker_options(t: &Text, s: &Snapshot, lane: u16) -> Vec<PickerOption> {
    let apps = &s.app_capture.apps;
    let mut options = Vec::new();
    if lane != 0 {
        options.push(PickerOption {
            exe: None,
            label: t.profile.none.into(),
            blocked: None,
        });
    }
    if let Some(own) = lane_view(s, lane)
        && !apps.iter().any(|app| app.exe == own.exe)
    {
        options.push(PickerOption {
            exe: Some(own.exe.clone()),
            label: app_label(&own.exe, &own.display_name),
            blocked: None,
        });
    }
    let other = lane_view(s, u16::from(lane == 0));
    options.extend(apps.iter().map(|app| {
        PickerOption {
            exe: Some(app.exe.clone()),
            label: app_label(&app.exe, &app.display_name),
            blocked: other
                .is_some_and(|it| it.exe == app.exe)
                .then(|| supervisor::capture_same_app(t.language)),
        }
    }));
    options
}
/// Stable app picker handle.
pub fn picker_key(lane: u16) -> String {
    format!("capture-app-{lane}")
}
/// Why an app cannot be changed now.
pub fn pickers_locked(t: &Text, s: &Snapshot) -> Option<&'static str> {
    (s.phase == Phase::Running).then(|| supervisor::disable_before_changing_apps(t.language))
}
/// Intent for a picker selection.
pub fn choose_app(lane: u16, exe: Option<String>) -> Intent {
    Intent::ChooseCaptureApp(CaptureAppChoice { lane, exe })
}
