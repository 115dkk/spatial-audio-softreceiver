//! Our outputs that Windows left without sound: the format was changed to the
//! home theater one while spatial sound stayed off (ADR 0051).
use crate::{Text, entrance::app_mode, status::endpoint_name};
use ssr_types::app::{Intent, Phase, Snapshot};

/// One such output: what happened, why, and the way back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Silent {
    pub endpoint: u16,
    pub title: String,
    /// Said once, by the first: the reason is the same for all.
    pub detail: Option<&'static str>,
    pub action: &'static str,
}

impl Silent {
    /// Windows' setting changes only when this is asked for.
    pub fn intent(&self) -> Intent {
        Intent::RestoreFormat(self.endpoint)
    }
}

/// None before the setup is done, nor while the sound is taken from the apps,
/// which does not pass through these outputs.
pub fn silent(t: &Text, s: &Snapshot) -> Vec<Silent> {
    if app_mode(s) || matches!(s.phase, Phase::Setup(_) | Phase::Quit) {
        return Vec::new();
    }
    s.silent_endpoints
        .iter()
        .enumerate()
        .map(|(at, &endpoint)| Silent {
            endpoint,
            title: (t.silent.title)(&endpoint_name(t, endpoint)),
            detail: (at == 0).then_some(t.silent.detail),
            action: t.silent.action,
        })
        .collect()
}
