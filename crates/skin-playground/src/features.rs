//! What the playground calls each thing a viewer did, and which of them are
//! "PRO" (법칙 3): using one begs for alms, the others take turns asking for a
//! star and a rating. All of it is free.

use screen_model::Tab;
use ssr_i18n::screen::OwnFeatures;
use ssr_types::app::Intent;

/// Something a viewer can have used.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Feature {
    /// It has asked once when this is remembered.
    pub key: &'static str,
    /// The words are looked up when they are shown: the language may have
    /// been what was changed.
    pub name: fn(&'static OwnFeatures) -> &'static str,
    pub pro: bool,
}

macro_rules! feature {
    ($field:ident) => {
        Feature {
            key: stringify!($field),
            name: |features| features.$field,
            pro: false,
        }
    };
    (pro $field:ident) => {
        Feature {
            pro: true,
            ..feature!($field)
        }
    };
}

/// `None` for what ends the page or the app: nothing is asked after it.
pub(crate) fn of_intent(intent: &Intent) -> Option<Feature> {
    Some(match intent {
        Intent::SetSkin(_) | Intent::Quit => return None,
        Intent::SetLanguage(_) => feature!(set_language),
        Intent::SetOutputPath(_) => feature!(set_output_path),
        Intent::SetRoutingEnabled(_) => feature!(set_routing_enabled),
        Intent::SetAppRule(_) => feature!(set_app_rule),
        Intent::RemoveAppRule(_) => feature!(remove_app_rule),
        Intent::ChooseEntrance(_) => feature!(choose_entrance),
        Intent::ChooseDiscard(_) => feature!(choose_discard),
        Intent::ChooseCaptureApp(_) => feature!(choose_capture_app),
        Intent::SetAppCaptureExclusive(_) => feature!(set_app_capture_exclusive),
        Intent::BeginSetup => feature!(begin_setup),
        Intent::InstallDriver => feature!(install_driver),
        Intent::Recheck => feature!(recheck),
        Intent::RestoreFormat(_) => feature!(restore_format),
        Intent::ChooseOutput(_) => feature!(pro choose_output),
        Intent::SetProfileKind(_) => feature!(pro set_profile_kind),
        Intent::ImportBrir(_) => feature!(import_brir),
        Intent::SetSpeakerLayout(_) => feature!(pro set_speaker_layout),
        Intent::ImportCorrection(_) => feature!(import_correction),
        Intent::ClearCorrection => feature!(clear_correction),
        Intent::SetGain(_) => feature!(pro set_gain),
        Intent::TestDirection(_) => feature!(test_direction),
        Intent::SetUpmixer(_) => feature!(pro set_upmixer),
        Intent::ChoosePlugin(_) => feature!(choose_plugin),
        Intent::OpenPluginEditor(_) => feature!(open_plugin_editor),
        Intent::SetUpmixApply(_) => feature!(set_upmix_apply),
        Intent::SetAsioEnabled(_) => feature!(set_asio_enabled),
        Intent::SetAsioLayout(_) => feature!(set_asio_layout),
        Intent::SetAsioSystemAttenuation(_) => feature!(set_asio_system_attenuation),
        Intent::Enable => feature!(enable),
        Intent::Disable => feature!(disable),
        Intent::StartDiagnosticRecording => feature!(pro start_diagnostic_recording),
    })
}

pub(crate) fn of_page(tab: Tab) -> Feature {
    match tab {
        Tab::Status => feature!(nav_status),
        Tab::Profile => feature!(nav_profile),
        Tab::Upmix => feature!(pro nav_upmix),
        Tab::Settings => feature!(nav_settings),
    }
}

/// The controls that wear a PRO chip, by their handles.
pub(crate) fn wears_pro(handle: &str) -> bool {
    matches!(
        handle,
        "nav-upmix" | "profile-tab-speakers" | "record" | "outputs-toggle"
    )
}
