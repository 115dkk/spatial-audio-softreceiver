//! Shared labels and pending settings for the entrance and ASIO controls.
use crate::{Moment, Text, entrance::app_mode, format::round};
use ssr_i18n::supervisor;
use ssr_types::app::{AsioSettings, Entrance, Intent, Language, Phase, RuleView, Snapshot};

/// DAWs list the registered English product name in both languages.
pub fn asio_device() -> &'static str {
    ssr_i18n::names::product(Language::En)
}
/// Show a pending ASIO setting without changing the other two.
pub fn asio_settings(m: &Moment) -> AsioSettings {
    let mut a = m.snapshot.asio;
    match m.sending.as_deref() {
        Some(Intent::SetAsioEnabled(on)) => a.enabled = *on,
        Some(Intent::SetAsioLayout(layout)) => a.layout = *layout,
        Some(Intent::SetAsioSystemAttenuation(db)) => a.system_attenuation_db = *db,
        _ => {}
    }
    a
}
/// At maximum attenuation the system signal is muted.
pub fn attenuation_text(t: &Text, db: f32) -> String {
    if db >= AsioSettings::MAX_SYSTEM_ATTENUATION_DB {
        t.status.muted.into()
    } else {
        format!("{} {}", round(db.into()), t.profile.gain_unit)
    }
}
/// Shared reason for locking the output path and discard output.
pub fn output_path_locked(t: &Text, s: &Snapshot) -> Option<&'static str> {
    (s.phase == Phase::Running).then(|| supervisor::disable_before_changing_output(t.language))
}
/// In app mode the kernel-streaming choice stays visible but unavailable.
pub fn output_path_hint(t: &Text, s: &Snapshot) -> &'static str {
    if app_mode(s) {
        supervisor::ks_not_for_app_capture(t.language)
    } else {
        t.settings.output_path_hint
    }
}
/// Routing can be unavailable even if saved rules exist.
pub fn routing_unavailable(t: &Text, s: &Snapshot) -> Option<&'static str> {
    (!s.routing.available).then(|| supervisor::entrance_routing_unavailable(t.language))
}
/// The Windows endpoint name, not the lane's purpose.
pub fn entrance_name(t: &Text, e: Entrance) -> &'static str {
    match e {
        Entrance::Main => t.names.endpoint_main,
        Entrance::Music => t.names.endpoint_music,
        Entrance::Pass => t.names.endpoint_pass,
    }
}
/// Unchanged defaults have no action. Both other actions remove an override.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleRow {
    pub entrance: &'static str,
    pub previous: Option<String>,
    pub label: &'static str,
    pub intent: Option<Intent>,
}
/// The saved destination and how to return to the factory rule.
pub fn rule_row(t: &Text, r: &RuleView) -> RuleRow {
    let s = &t.settings;
    let (label, previous, intent) = match r.built_in {
        Some(e) if r.entrance == Some(e) => (s.routing_built_in, None, None),
        Some(e) => (
            s.routing_restore,
            Some((s.routing_built_in_was)(&entrance_name(t, e))),
            Some(Intent::RemoveAppRule(r.exe.clone())),
        ),
        None => (
            s.routing_remove,
            None,
            Some(Intent::RemoveAppRule(r.exe.clone())),
        ),
    };
    RuleRow {
        entrance: r
            .entrance
            .map_or(s.routing_no_rule, |e| entrance_name(t, e)),
        previous,
        label,
        intent,
    }
}
