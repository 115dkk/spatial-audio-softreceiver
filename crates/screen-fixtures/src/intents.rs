use std::path::PathBuf;

use crate::devices::outputs;
use ssr_types::app::{
    AppRule, AsioLayout, CaptureAppChoice, Entrance, EntranceKind, Intent, Language, PluginChoice,
    ProfileKind, Skin, SpeakerLayout, UpmixApply, UpmixerChoice, UpmixerSetting,
};
use ssr_types::{DeviceId, DirectionId};

/// Every intent, as the screen must send it.
pub fn intents() -> Vec<Intent> {
    vec![
        Intent::SetLanguage(None),
        Intent::SetLanguage(Some(Language::Ko)),
        Intent::SetLanguage(Some(Language::En)),
        Intent::SetSkin(Skin::Standard),
        Intent::SetSkin(Skin::Pedal),
        Intent::SetSkin(Skin::Console),
        Intent::SetSkin(Skin::Playground),
        Intent::SetOutputPath(ssr_types::app::OutputPath::KernelStreaming),
        Intent::SetOutputPath(ssr_types::app::OutputPath::Wasapi),
        Intent::SetRoutingEnabled(false),
        Intent::SetAppRule(AppRule {
            exe: "PLAYER.EXE".into(),
            entrance: Some(Entrance::Pass),
        }),
        Intent::SetAppRule(AppRule {
            exe: "kodi.exe".into(),
            entrance: None,
        }),
        Intent::RemoveAppRule("player.exe".into()),
        Intent::ChooseEntrance(EntranceKind::Driver),
        Intent::ChooseEntrance(EntranceKind::AppSound),
        Intent::ChooseDiscard(DeviceId("discard".into())),
        Intent::ChooseCaptureApp(CaptureAppChoice {
            lane: 0,
            exe: Some("game.exe".into()),
        }),
        Intent::ChooseCaptureApp(CaptureAppChoice { lane: 1, exe: None }),
        Intent::SetAppCaptureExclusive(true),
        Intent::SetAppCaptureExclusive(false),
        Intent::BeginSetup,
        Intent::InstallDriver,
        Intent::Recheck,
        Intent::ChooseOutput(outputs(Language::Ko)[1].id.clone()),
        Intent::RestoreFormat(1),
        Intent::SetProfileKind(ProfileKind::Headphones),
        Intent::SetProfileKind(ProfileKind::Speakers),
        Intent::ImportBrir(PathBuf::from(r"C:\Users\me\BRIR\living-room")),
        Intent::SetSpeakerLayout(SpeakerLayout::Surround714),
        Intent::ImportCorrection(PathBuf::from(
            r"C:\Users\me\Documents\SECS_export\2026-10-16 living room\configs\secs_mixed.yml",
        )),
        Intent::ClearCorrection,
        Intent::SetAsioEnabled(true),
        Intent::SetAsioEnabled(false),
        Intent::SetAsioLayout(AsioLayout::Stereo),
        Intent::SetAsioLayout(AsioLayout::Surround51),
        Intent::SetAsioLayout(AsioLayout::Surround71),
        Intent::SetAsioLayout(AsioLayout::Surround714),
        Intent::SetAsioLayout(AsioLayout::Surround91),
        Intent::SetAsioLayout(AsioLayout::Surround914),
        Intent::SetAsioLayout(AsioLayout::Surround916),
        Intent::SetAsioLayout(AsioLayout::Surround131),
        Intent::SetAsioLayout(AsioLayout::Surround222),
        Intent::SetAsioLayout(AsioLayout::Surround24110),
        Intent::SetAsioLayout(AsioLayout::Surround302),
        Intent::SetAsioSystemAttenuation(0.0),
        Intent::SetAsioSystemAttenuation(60.0),
        Intent::SetGain(-3.5),
        Intent::TestDirection(DirectionId(7)),
        Intent::SetUpmixer(UpmixerSetting {
            endpoint: 1,
            choice: UpmixerChoice::Plugin,
        }),
        Intent::SetUpmixer(UpmixerSetting {
            endpoint: 0,
            choice: UpmixerChoice::Off,
        }),
        Intent::ChoosePlugin(PluginChoice {
            endpoint: 1,
            path: PathBuf::from(r"C:\Program Files\Common Files\VST3\Example Upmixer.vst3"),
        }),
        Intent::OpenPluginEditor(1),
        Intent::SetUpmixApply(UpmixApply {
            kind: ProfileKind::Speakers,
            on: false,
        }),
        Intent::Enable,
        Intent::Disable,
        Intent::StartDiagnosticRecording,
        Intent::Quit,
    ]
}
