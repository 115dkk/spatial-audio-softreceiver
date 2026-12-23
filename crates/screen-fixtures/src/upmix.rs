use ssr_types::app::{
    EndpointUpmixView, PluginFormat, PluginView, UpmixState, UpmixView, UpmixerChoice,
};

/// No upmixer chosen anywhere: all endpoints follow the default, which is
/// off until the first-party upmixer exists (ADR 0035).
pub(crate) fn default_upmix() -> UpmixView {
    UpmixView {
        endpoints: (0..3)
            .map(|endpoint| EndpointUpmixView {
                endpoint,
                choice: None,
                effective: UpmixerChoice::Off,
                plugin: None,
                state: UpmixState::Stopped,
                bypass: None,
                latency_ms: None,
                inputs: Vec::new(),
                outputs: Vec::new(),
            })
            .collect(),
        headphones: true,
        speakers: true,
        first_party_available: false,
    }
}

/// A made-up VST 3 upmixer that takes stereo and returns 5.1.
fn example_plugin() -> PluginView {
    PluginView {
        path: r"C:\Program Files\Common Files\VST3\Example Upmixer.vst3".to_owned(),
        format: PluginFormat::Vst3,
        name: "Example Upmixer".to_owned(),
        vendor: "Example Audio".to_owned(),
    }
}

/// The music endpoint goes through the example plugin; the others are
/// explicitly off.
pub(crate) fn music_upmix(state: UpmixState) -> UpmixView {
    plugin_upmix(1, state)
}

/// `endpoint` goes through the example plugin; the others are explicitly off.
pub(crate) fn plugin_upmix(endpoint: usize, state: UpmixState) -> UpmixView {
    let mut upmix = default_upmix();
    for view in &mut upmix.endpoints {
        view.choice = Some(UpmixerChoice::Off);
    }
    let running = matches!(state, UpmixState::Running | UpmixState::Fallback);
    let music = &mut upmix.endpoints[endpoint];
    music.choice = Some(UpmixerChoice::Plugin);
    music.effective = UpmixerChoice::Plugin;
    music.plugin = Some(example_plugin());
    music.state = state;
    music.latency_ms = running.then_some(23.3);
    music.inputs = ["L", "R"].map(str::to_owned).to_vec();
    music.outputs = ["L", "R", "C", "LFE", "Ls", "Rs"]
        .map(str::to_owned)
        .to_vec();
    upmix
}
