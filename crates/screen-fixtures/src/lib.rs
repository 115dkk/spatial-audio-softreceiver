#![forbid(unsafe_code)]

//! One snapshot per screen state, for tests and the gallery (ADR 0048).

mod devices;
mod engine;
mod health;
mod intents;
mod profiles;
mod scenes;
mod upmix;

pub use intents::intents;
use ssr_types::app::{Language, Snapshot};

const MIN_APP_BUILD: u32 = 20_348;

/// Every fixture's name, in the order of the old index.json.
pub const NAMES: &[&str] = &[
    "setup-welcome",
    "setup-apps-unsupported",
    "setup-apps-unsupported-old",
    "setup-choose-discard",
    "setup-choose-discard-empty",
    "ready-apps",
    "ready-apps-no-app",
    "ready-apps-not-running",
    "running-apps",
    "running-apps-exclusive",
    "running-apps-waiting",
    "setup-unsupported",
    "setup-not-test-signing",
    "setup-driver-not-installed",
    "setup-driver-problem",
    "setup-driver-declined",
    "setup-reboot-required",
    "setup-choose-output",
    "setup-output-missing",
    "setup-choose-output-empty",
    "ready",
    "ready-output-renamed",
    "running",
    "running-reconnecting",
    "faulted",
    "ready-headphones",
    "ready-speakers",
    "running-speakers",
    "ready-layout-unsupported",
    "ready-speakers-30-2",
    "ready-headphones-24-1-10",
    "running-headphones-22-2",
    "ready-upmix",
    "running-upmix",
    "running-upmix-fallback",
    "running-upmix-pass",
    "running-upmix-native-surround",
    "ready-upmix-failed",
    "ready-speakers-upmix-off",
    "ready-profile-file",
    "ready-brir-unreadable",
    "ready-start-failed",
    "ready-kernel-streaming",
    "ready-routing-unavailable",
    "ready-silent",
    "running-silent",
    "running-asio",
    "running-asio-clock-fault",
    "running-asio-fault",
    "ready-asio-off",
    "ready-asio-24-1-10",
    "quit",
];

/// The snapshot of one screen state; `None` for a name that does not exist.
pub fn snapshot(name: &str, language: Language) -> Option<Snapshot> {
    let mut snapshot = scenes::build(name, language)?;
    snapshot.app_capture.min_build = MIN_APP_BUILD;
    if let Some(platform) = &snapshot.platform {
        snapshot.app_capture.supported = platform.os_build >= MIN_APP_BUILD;
    }
    snapshot.app_capture.discards = snapshot
        .outputs
        .iter()
        .filter(|output| {
            snapshot.chosen_output.as_ref().map(|chosen| &chosen.id) != Some(&output.id)
        })
        .cloned()
        .collect();
    snapshot.health = health::fixture_health(name, &snapshot.phase);
    Some(snapshot)
}

/// All of them, in `NAMES` order.
pub fn snapshots(language: Language) -> Vec<(&'static str, Snapshot)> {
    NAMES
        .iter()
        .map(|&name| {
            let state =
                snapshot(name, language).unwrap_or_else(|| panic!("missing fixture: {name}"));
            (name, state)
        })
        .collect()
}
