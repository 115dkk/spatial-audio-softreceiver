use ssr_i18n::supervisor as text;
use ssr_types::app::{
    AppCaptureView, AsioLayout, AsioSettings, CaptureAppView, CaptureLaneView, CaptureState,
    Entrance, EntranceKind, Language, NextAction, OutputPath, Phase, RoutedApp, RoutingView,
    SetupStep, Skin, Snapshot, SpeakerLayout, UpmixBypass, UpmixState, UpmixView, UserError,
};
use ssr_types::{
    AsioStatus, DeviceId, DriverState, EngineFault, EngineStatus, OutputError, PcmFormat, Platform,
    PolicyState, SampleType, SecureBoot, SourceFormat,
};

use crate::MIN_APP_BUILD;
use crate::devices::{installed, outputs, platform, rules_with_overrides};
use crate::engine::{
    app_engine_status, asio_client, asio_fault, eac3, engine_status, engine_with_music,
    engine_with_pass, scene_22_2, stereo_pcm,
};
use crate::profiles::{
    headphone_profile, layout_file_profile, profile_file, speaker_layout_named,
    speaker_layout_profile, speaker_profile, stereo_profile,
};
use crate::upmix::{default_upmix, music_upmix, plugin_upmix};

fn error(message: impl Into<String>, next: NextAction) -> Option<UserError> {
    Some(UserError {
        message: message.into(),
        next,
    })
}

fn blank(language: Language, phase: Phase) -> Snapshot {
    Snapshot {
        language,
        language_choice: None,
        skin: Skin::Standard,
        entrance: EntranceKind::Driver,
        app_capture: AppCaptureView {
            supported: true,
            ..AppCaptureView::default()
        },
        output_path: OutputPath::Wasapi,
        phase,
        profile: stereo_profile(language),
        upmix: default_upmix(),
        routing: RoutingView::default(),
        asio: AsioSettings::default(),
        engine: None,
        health: Default::default(),
        silent_endpoints: Vec::new(),
        outputs: Vec::new(),
        chosen_output: None,
        driver: None,
        platform: None,
        driver_unsupported: None,
        roles_taken: false,
        error: None,
        notes: Vec::new(),
    }
}

fn app_sound(language: Language, phase: Phase, state: Option<CaptureState>) -> Snapshot {
    let outputs = outputs(language);
    Snapshot {
        entrance: EntranceKind::AppSound,
        app_capture: AppCaptureView {
            discard: Some(outputs[0].clone()),
            main: state.map(|state| CaptureLaneView {
                exe: "game.exe".into(),
                display_name: "Game".into(),
                state,
            }),
            music: None,
            apps: vec![CaptureAppView {
                exe: "game.exe".into(),
                display_name: "Game".into(),
                active: state.is_some_and(|state| state != CaptureState::NotRunning),
            }],
            ..AppCaptureView::default()
        },
        chosen_output: Some(outputs[1].clone()),
        outputs,
        platform: Some(platform(true, SecureBoot::Disabled)),
        ..blank(language, phase)
    }
}

fn ready(language: Language) -> Snapshot {
    let output_choices = outputs(language);
    Snapshot {
        routing: RoutingView {
            apps: vec![
                RoutedApp {
                    exe: "applemusic.exe".into(),
                    display_name: "Apple Music".into(),
                    entrance_now: Some(Entrance::Main),
                    rule: Some(Entrance::Music),
                    moved: true,
                },
                RoutedApp {
                    exe: "browser.exe".into(),
                    display_name: "Browser".into(),
                    entrance_now: Some(Entrance::Main),
                    rule: None,
                    moved: false,
                },
            ],
            rules: rules_with_overrides(),
            ..RoutingView::default()
        },
        chosen_output: Some(output_choices[1].clone()),
        outputs: output_choices,
        driver: Some(installed(PolicyState::Applied)),
        platform: Some(platform(true, SecureBoot::Disabled)),
        ..blank(language, Phase::Ready)
    }
}

fn running(language: Language) -> Snapshot {
    Snapshot {
        phase: Phase::Running,
        roles_taken: true,
        profile: headphone_profile(language),
        ..ready(language)
    }
}

pub(crate) fn build(name: &str, language: Language) -> Option<Snapshot> {
    let setup = |step| blank(language, Phase::Setup(step));
    Some(match name {
        "setup-welcome" => setup(SetupStep::Welcome),
        "setup-apps-unsupported" => Snapshot {
            entrance: EntranceKind::AppSound,
            platform: Some(Platform {
                os_build: 19_045,
                ..platform(false, SecureBoot::Enabled)
            }),
            error: error(
                text::app_capture_os_requirement(language, MIN_APP_BUILD),
                NextAction::None,
            ),
            ..setup(SetupStep::Unsupported)
        },
        "setup-apps-unsupported-old" | "setup-unsupported" => {
            let message = text::os_requirement_19041(language);
            Snapshot {
                entrance: if name == "setup-unsupported" {
                    EntranceKind::Driver
                } else {
                    EntranceKind::AppSound
                },
                platform: Some(Platform {
                    os_build: 18_363,
                    ..platform(false, SecureBoot::Enabled)
                }),
                driver_unsupported: Some(message.into()),
                error: error(message, NextAction::None),
                ..setup(SetupStep::Unsupported)
            }
        }
        "setup-choose-discard" | "setup-choose-discard-empty" => {
            let mut scene = app_sound(language, Phase::Setup(SetupStep::ChooseDiscard), None);
            scene.app_capture.discard = None;
            if name == "setup-choose-discard-empty" {
                scene.outputs = vec![scene.outputs[1].clone()];
                scene.error = error(text::no_discard_output(language), NextAction::Retry);
            }
            scene
        }
        "ready-apps" => app_sound(language, Phase::Ready, Some(CaptureState::Running)),
        "ready-apps-no-app" => Snapshot {
            error: error(text::capture_app_first(language), NextAction::None),
            ..app_sound(language, Phase::Ready, None)
        },
        "ready-apps-not-running" => Snapshot {
            error: error(
                text::capture_app_not_running(language, "Game"),
                NextAction::Retry,
            ),
            ..app_sound(language, Phase::Ready, Some(CaptureState::NotRunning))
        },
        "running-apps" | "running-apps-exclusive" | "running-apps-waiting" => {
            let exclusive = name == "running-apps-exclusive";
            let waiting = name == "running-apps-waiting";
            let state = if waiting {
                CaptureState::Waiting
            } else {
                CaptureState::Capturing
            };
            let mut scene = app_sound(language, Phase::Running, Some(state));
            scene.app_capture.exclusive = exclusive;
            scene.engine = Some(app_engine_status(language, &[0], exclusive));
            if waiting {
                scene
                    .notes
                    .push(text::app_capture_waiting(language, "Game"));
            }
            scene
        }
        "setup-not-test-signing" => Snapshot {
            platform: Some(platform(false, SecureBoot::Enabled)),
            error: error(
                format!(
                    "{}{}",
                    text::test_signing_disabled(language),
                    text::test_signing_secure_boot(language)
                ),
                NextAction::Reboot,
            ),
            ..setup(SetupStep::NotTestSigning)
        },
        "setup-driver-not-installed" | "setup-driver-declined" => Snapshot {
            platform: Some(platform(true, SecureBoot::Disabled)),
            driver: Some(DriverState::NotInstalled),
            error: if name == "setup-driver-declined" {
                error(text::admin_approval_cancelled(language), NextAction::Retry)
            } else {
                None
            },
            ..setup(SetupStep::Driver)
        },
        "setup-driver-problem" => Snapshot {
            platform: Some(platform(true, SecureBoot::Disabled)),
            driver: Some(DriverState::Installed {
                problem_code: 52,
                service_running: false,
                exclusive_policy: PolicyState::Unknown,
            }),
            error: error(text::driver_signature_rejected(language), NextAction::Retry),
            ..setup(SetupStep::Driver)
        },
        "setup-reboot-required" => Snapshot {
            platform: Some(platform(true, SecureBoot::Disabled)),
            driver: Some(DriverState::RebootRequired),
            error: error(text::reboot_required(language), NextAction::Reboot),
            ..setup(SetupStep::RebootRequired)
        },
        "setup-choose-output" | "setup-output-missing" | "setup-choose-output-empty" => {
            let mut scene = Snapshot {
                driver: Some(installed(PolicyState::Applied)),
                platform: Some(platform(true, SecureBoot::Disabled)),
                ..setup(SetupStep::ChooseOutput)
            };
            if name != "setup-choose-output-empty" {
                scene.outputs = outputs(language);
            }
            if name == "setup-output-missing" {
                let missing = scene.outputs.remove(1);
                scene.error = error(
                    text::stored_output_missing(language, &missing.name),
                    NextAction::OpenSettings,
                );
                scene.chosen_output = Some(missing);
            }
            scene
        }
        "ready" => ready(language),
        "ready-output-renamed" => {
            let mut scene = ready(language);
            let output = &mut scene.outputs[1];
            output.id =
                DeviceId("{0.0.0.00000000}.{5e8a2c44-74fb-4e6d-b257-82ea4b12f649}".to_owned());
            scene
                .notes
                .push(text::output_id_changed(language, &output.name));
            scene.chosen_output = Some(output.clone());
            scene
        }
        "running" => Snapshot {
            engine: Some(engine_status(language)),
            notes: vec![text::reconnected(language).to_owned()],
            ..running(language)
        },
        "running-reconnecting" => Snapshot {
            engine: Some(EngineStatus {
                fault: Some(EngineFault::OutputLost(OutputError::Removed.to_string())),
                ..engine_status(language)
            }),
            ..running(language)
        },
        "faulted" => Snapshot {
            error: error(
                text::reconnect_timed_out_output(language, 15, OutputError::Removed),
                NextAction::Retry,
            ),
            phase: Phase::Faulted,
            ..ready(language)
        },
        "ready-headphones" => Snapshot {
            profile: headphone_profile(language),
            ..ready(language)
        },
        "ready-speakers" => Snapshot {
            profile: speaker_profile(language),
            ..ready(language)
        },
        "running-speakers" => Snapshot {
            profile: speaker_profile(language),
            // The engine plays the correction's inputs and opens its 13
            // device channels direct (two subwoofers: no Windows mask).
            engine: Some(EngineStatus {
                directions: speaker_profile(language).directions,
                output_channels: 13,
                output_channel_mask: 0,
                ..engine_status(language)
            }),
            ..running(language)
        },
        "ready-layout-unsupported" => Snapshot {
            profile: speaker_layout_profile(language),
            error: error(
                text::layout_unsupported(language, "7.1.4", 12),
                NextAction::None,
            ),
            ..ready(language)
        },
        // Speakers by the 30.2 layout: 32 device channels, two of them
        // subwoofers, and three directions below the ears (ADR 0042).
        "ready-speakers-30-2" => Snapshot {
            profile: speaker_layout_named(language, SpeakerLayout::Surround302),
            ..ready(language)
        },
        // Headphones through a 24.1.10 layout file: 34 directions.
        "ready-headphones-24-1-10" => Snapshot {
            profile: layout_file_profile("mix-stage", SpeakerLayout::Surround24110),
            ..ready(language)
        },
        // Headphones through a 22.2 layout file while a 22.2 source
        // plays direct (24 channels, no mask); three directions and three
        // objects are below the ears.
        "running-headphones-22-2" => Snapshot {
            profile: layout_file_profile("hall", SpeakerLayout::Surround222),
            engine: Some({
                let mut engine = engine_status(language);
                engine.endpoints[0].format = Some(SourceFormat::Pcm(PcmFormat {
                    channels: 24,
                    sample_rate: 48_000,
                    bits_per_sample: 32,
                    valid_bits: 32,
                    sample_type: SampleType::Float,
                    channel_mask: 0,
                }));
                EngineStatus {
                    directions: layout_file_profile("hall", SpeakerLayout::Surround222).directions,
                    scene: scene_22_2(),
                    ..engine
                }
            }),
            ..running(language)
        },
        "ready-upmix" => Snapshot {
            upmix: music_upmix(UpmixState::Stopped),
            ..ready(language)
        },
        "running-upmix" => Snapshot {
            upmix: music_upmix(UpmixState::Running),
            engine: Some(engine_with_music(language, stereo_pcm())),
            ..running(language)
        },
        "running-upmix-fallback" => Snapshot {
            upmix: music_upmix(UpmixState::Fallback),
            engine: Some(engine_with_music(language, stereo_pcm())),
            ..running(language)
        },
        "running-upmix-pass" => Snapshot {
            upmix: plugin_upmix(2, UpmixState::Running),
            engine: Some(engine_with_pass(language, eac3(2))),
            ..running(language)
        },
        "running-upmix-native-surround" => Snapshot {
            upmix: {
                let mut upmix = plugin_upmix(2, UpmixState::Running);
                upmix.endpoints[2].bypass = Some(UpmixBypass::NativeSurround);
                upmix
            },
            engine: Some(engine_with_pass(language, eac3(6))),
            ..running(language)
        },
        "ready-upmix-failed" => Snapshot {
            upmix: music_upmix(UpmixState::Failed(text::plugin_disabled(
                language,
                "Example Upmixer",
            ))),
            ..ready(language)
        },
        "ready-speakers-upmix-off" => Snapshot {
            profile: speaker_profile(language),
            upmix: UpmixView {
                speakers: false,
                ..music_upmix(UpmixState::Stopped)
            },
            ..ready(language)
        },
        "ready-profile-file" => Snapshot {
            profile: profile_file(language),
            ..ready(language)
        },
        "ready-brir-unreadable" => {
            let brir_detail =
                r"C:\Users\me\BRIR\studio\hesuvi.wav has 2 tracks, which matches no HeSuVi layout";
            Snapshot {
                error: error(
                    text::brir_read_failed(language, brir_detail),
                    NextAction::None,
                ),
                ..ready(language)
            }
        }
        "ready-start-failed" => {
            // The launcher's error detail is data, not a translated sentence.
            let busy = format!(
                "the output device could not be opened: {}",
                OutputError::Busy
            );
            Snapshot {
                error: error(text::engine_start_failed(language, busy), NextAction::Retry),
                ..ready(language)
            }
        }
        // Kernel streaming chosen, and no app with sound at the moment.
        "ready-kernel-streaming" => Snapshot {
            output_path: OutputPath::KernelStreaming,
            routing: RoutingView::default(),
            ..ready(language)
        },
        // Windows without the per-app output setting: the supervisor
        // lists no app (routing.rs clears them) but keeps the rules.
        "ready-routing-unavailable" => Snapshot {
            routing: RoutingView {
                available: false,
                ..RoutingView::default()
            },
            ..ready(language)
        },
        // A DAW plays 7.1.4 into the ASIO input; system sound 12 dB down.
        "running-asio" => Snapshot {
            asio: AsioSettings {
                enabled: true,
                layout: AsioLayout::Surround714,
                system_attenuation_db: 12.0,
            },
            engine: Some(EngineStatus {
                asio: Some(asio_client(AsioLayout::Surround714, 256)),
                ..engine_status(language)
            }),
            ..running(language)
        },
        // Home theater chosen in Windows' format list, which turned nothing
        // on: no sound comes through that output (ADR 0051).
        "ready-silent" => Snapshot {
            silent_endpoints: vec![0],
            ..ready(language)
        },
        // On two outputs, one after the other put right.
        "running-silent" => Snapshot {
            silent_endpoints: vec![0, 1],
            ..running(language)
        },
        // The output clock stopped under a 5.1 DAW: the stand-in clock
        // drives it and the output found its queue empty meanwhile.
        "running-asio-clock-fault" => Snapshot {
            asio: AsioSettings {
                layout: AsioLayout::Surround51,
                ..AsioSettings::default()
            },
            engine: Some(EngineStatus {
                asio: Some(AsioStatus {
                    underruns: 37,
                    generation: 2,
                    clock_fault: true,
                    ..asio_client(AsioLayout::Surround51, 128)
                }),
                ..engine_status(language)
            }),
            ..running(language)
        },
        "running-asio-fault" => {
            // The transport error is reported by the engine even without a DAW.
            let reason = "ASIO transport failed: owner_exists";
            Snapshot {
                engine: Some(EngineStatus {
                    asio: Some(asio_fault(reason)),
                    ..engine_status(language)
                }),
                notes: vec![text::asio_unavailable(language, reason)],
                ..running(language)
            }
        }
        // The ASIO input off; its layout and attenuation are kept.
        "ready-asio-off" => Snapshot {
            asio: AsioSettings {
                enabled: false,
                layout: AsioLayout::Stereo,
                system_attenuation_db: 20.0,
            },
            ..ready(language)
        },
        // A DAW may send 24.1.10, 35 channels, through the ASIO input.
        "ready-asio-24-1-10" => Snapshot {
            asio: AsioSettings {
                layout: AsioLayout::Surround24110,
                ..AsioSettings::default()
            },
            ..ready(language)
        },
        "quit" => Snapshot {
            phase: Phase::Quit,
            ..ready(language)
        },
        _ => return None,
    })
}
