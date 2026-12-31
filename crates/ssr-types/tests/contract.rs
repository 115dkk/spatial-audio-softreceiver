#![forbid(unsafe_code)]

//! Serde names still matter to saved settings, diagnostics and the guard,
//! even though the screen now receives Rust values directly.

use std::fmt::Debug;

use screen_fixtures::{intents, snapshot};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use ssr_types::app::{
    AppCaptureSettings, AppCaptureView, AsioLayout, AsioSettings, CaptureState, Entrance,
    HealthPart, Heartbeat, Language, MinuteState, NextAction, Phase, PluginFormat, RoutingSettings,
    SetupStep, Skin, Snapshot, SpeakerLayout, UpmixBypass, UpmixState,
};
use ssr_types::{
    Arch, BitstreamCodec, ClockStatus, DriverState, EngineFault, EngineStatus, OutputMode,
    Platform, PolicyState, SampleType, SceneSource, SecureBoot, UnsupportedReason,
};

fn assert_wire<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: T, expected: Value) {
    assert_eq!(serde_json::to_value(&value).unwrap(), expected);
    assert_eq!(serde_json::from_value::<T>(expected).unwrap(), value);
}

#[test]
fn asio_snapshot_contract_keeps_settings_separate_from_client_status() {
    for language in [Language::Ko, Language::En] {
        let mut snapshot = snapshot("setup-welcome", language).unwrap();
        snapshot.phase = Phase::Ready;
        assert_eq!(snapshot.asio, AsioSettings::default());
        let mut old = serde_json::to_value(&snapshot).unwrap();
        old.as_object_mut().unwrap().remove("asio");
        old.as_object_mut().unwrap().remove("health");
        old.as_object_mut().unwrap().remove("driver_unsupported");
        assert_eq!(serde_json::from_value::<Snapshot>(old).unwrap(), snapshot);
        for layout in AsioLayout::ALL {
            snapshot.asio.layout = layout;
            snapshot.engine = Some(EngineStatus {
                asio: Some(ssr_types::AsioStatus {
                    client_pid: 42,
                    client_exe: "test-daw.exe".into(),
                    sample_rate: 48_000,
                    buffer_frames: 256,
                    channels: ssr_types::channel_layout_preset(layout.name())
                        .unwrap()
                        .len() as u32,
                    layout,
                    underruns: 0,
                    generation: 1,
                    clock_fault: false,
                    fault_reason: None,
                }),
                ..Default::default()
            });
            let json = serde_json::to_value(&snapshot).unwrap();
            assert_eq!(json["asio"]["layout"], layout.name());
            assert_eq!(json["engine"]["asio"]["layout"], layout.name());
            assert_eq!(serde_json::from_value::<Snapshot>(json).unwrap(), snapshot);
        }
    }
}

#[test]
fn old_platform_json_defaults_the_computer_name() {
    let old =
        json!({"os_build": 26100, "arch": "x64", "test_signing": true, "secure_boot": "disabled"});
    assert_eq!(
        serde_json::from_value::<Platform>(old).unwrap(),
        Platform {
            computer_name: String::new(),
            os_build: 26_100,
            arch: Arch::X64,
            test_signing: true,
            secure_boot: SecureBoot::Disabled,
        }
    );
}

#[test]
fn older_snapshots_and_settings_keep_their_defaults() {
    let mut scene = snapshot("setup-welcome", Language::Ko).unwrap();
    let mut old = serde_json::to_value(&scene).unwrap();
    for key in [
        "skin",
        "entrance",
        "app_capture",
        "language_choice",
        "silent_endpoints",
    ] {
        old.as_object_mut().unwrap().remove(key).unwrap();
    }
    scene.app_capture = AppCaptureView::default();
    assert_eq!(
        serde_json::from_value::<Snapshot>(old.clone()).unwrap(),
        scene
    );
    old["skin"] = json!("panel");
    let panel: Snapshot = serde_json::from_value(old).unwrap();
    assert_eq!(panel.skin, Skin::Pedal);
    assert_eq!(serde_json::to_value(panel).unwrap()["skin"], "pedal");

    let routing: RoutingSettings =
        serde_json::from_value(json!({"rules":[{"exe":"game.exe","entrance":"main"}]})).unwrap();
    assert!(routing.enabled);
    assert_eq!(routing.rules[0].entrance, Some(Entrance::Main));
    assert_wire(
        routing,
        json!({"enabled":true,"rules":[{"exe":"game.exe","entrance":"main"}]}),
    );
    let capture: AppCaptureSettings =
        serde_json::from_value(json!({"main":{"exe":"game.exe","display_name":"Game"}})).unwrap();
    assert!(!capture.exclusive);
    assert_wire(
        capture,
        json!({"discard":null,"main":{"exe":"game.exe","display_name":"Game"},"music":null,"exclusive":false}),
    );
}

#[test]
fn guard_heartbeat_keeps_its_counter_names() {
    assert_wire(
        Heartbeat {
            running: true,
            output_periods: 1,
            capture_reads: 2,
        },
        json!({"running":true,"output_periods":1,"capture_reads":2}),
    );
}

#[test]
fn all_intents_keep_their_tags_and_payloads() {
    assert_wire(
        intents(),
        serde_json::from_str(r#"[
            {"kind": "set_language", "value": null},
            {"kind": "set_language", "value": "ko"},
            {"kind": "set_language", "value": "en"},
            {"kind": "set_skin", "value": "standard"},
            {"kind": "set_skin", "value": "pedal"},
            {"kind": "set_skin", "value": "console"},
            {"kind": "set_skin", "value": "playground"},
            {"kind": "set_output_path", "value": "kernel_streaming"},
            {"kind": "set_output_path", "value": "wasapi"},
            {"kind": "set_routing_enabled", "value": false},
            {"kind": "set_app_rule", "value": {"exe": "PLAYER.EXE", "entrance": "pass"}},
            {"kind": "set_app_rule", "value": {"exe": "kodi.exe", "entrance": null}},
            {"kind": "remove_app_rule", "value": "player.exe"},
            {"kind": "choose_entrance", "value": "driver"},
            {"kind": "choose_entrance", "value": "app_sound"},
            {"kind": "choose_discard", "value": "discard"},
            {"kind": "choose_capture_app", "value": {"lane": 0, "exe": "game.exe"}},
            {"kind": "choose_capture_app", "value": {"lane": 1, "exe": null}},
            {"kind": "set_app_capture_exclusive", "value": true},
            {"kind": "set_app_capture_exclusive", "value": false},
            {"kind": "begin_setup"},
            {"kind": "install_driver"},
            {"kind": "recheck"},
            {"kind": "choose_output", "value": "{0.0.0.00000000}.{7c1c3e55-3a8c-4b1f-9d33-5a2a7b0d7e12}"},
            {"kind": "restore_format", "value": 1},
            {"kind": "set_profile_kind", "value": "headphones"},
            {"kind": "set_profile_kind", "value": "speakers"},
            {"kind": "import_brir", "value": "C:\\Users\\me\\BRIR\\living-room"},
            {"kind": "set_speaker_layout", "value": "7.1.4"},
            {"kind": "import_correction", "value": "C:\\Users\\me\\Documents\\SECS_export\\2026-10-16 living room\\configs\\secs_mixed.yml"},
            {"kind": "clear_correction"},
            {"kind": "set_asio_enabled", "value": true},
            {"kind": "set_asio_enabled", "value": false},
            {"kind": "set_asio_layout", "value": "2.0"},
            {"kind": "set_asio_layout", "value": "5.1"},
            {"kind": "set_asio_layout", "value": "7.1"},
            {"kind": "set_asio_layout", "value": "7.1.4"},
            {"kind": "set_asio_layout", "value": "9.1"},
            {"kind": "set_asio_layout", "value": "9.1.4"},
            {"kind": "set_asio_layout", "value": "9.1.6"},
            {"kind": "set_asio_layout", "value": "13.1"},
            {"kind": "set_asio_layout", "value": "22.2"},
            {"kind": "set_asio_layout", "value": "24.1.10"},
            {"kind": "set_asio_layout", "value": "30.2"},
            {"kind": "set_asio_system_attenuation", "value": 0.0},
            {"kind": "set_asio_system_attenuation", "value": 60.0},
            {"kind": "set_gain", "value": -3.5},
            {"kind": "test_direction", "value": 7},
            {"kind": "set_upmixer", "value": {"endpoint": 1, "choice": "plugin"}},
            {"kind": "set_upmixer", "value": {"endpoint": 0, "choice": "off"}},
            {"kind": "choose_plugin", "value": {"endpoint": 1, "path": "C:\\Program Files\\Common Files\\VST3\\Example Upmixer.vst3"}},
            {"kind": "open_plugin_editor", "value": 1},
            {"kind": "set_upmix_apply", "value": {"kind": "speakers", "on": false}},
            {"kind": "enable"},
            {"kind": "disable"},
            {"kind": "start_diagnostic_recording"},
            {"kind": "quit"}
        ]"#).unwrap(),
    );
}

#[test]
fn layout_and_codec_names_keep_their_digits_and_punctuation() {
    assert_wire(
        SpeakerLayout::ALL,
        json!([
            "2.0", "2.1", "4.0", "5.1", "7.1", "5.1.2", "5.1.4", "7.1.2", "7.1.4", "9.1", "9.1.4",
            "9.1.6", "13.1", "22.2", "24.1.10", "30.2"
        ]),
    );
    assert_wire(SpeakerLayout::Surround714, json!("7.1.4"));
    assert_wire(
        [Arch::X64, Arch::Arm64, Arch::Other],
        json!(["x64", "arm64", "other"]),
    );
    assert_wire(
        [PluginFormat::Vst2, PluginFormat::Vst3],
        json!(["vst2", "vst3"]),
    );
    use BitstreamCodec::*;
    assert_wire(
        [
            Ac3,
            Eac3,
            Eac3Joc,
            TrueHd,
            Mat20,
            Mat21,
            Dts,
            DtsHd,
            Other(42),
        ],
        json!(["ac3", "eac3", "eac3_joc", "true_hd", "mat20", "mat21", "dts", "dts_hd", {"other":42}]),
    );
    assert_wire(
        [
            SceneSource::DdpJoc,
            SceneSource::TrueHd,
            SceneSource::TrueHdObjects,
            SceneSource::MatPcm,
        ],
        json!(["ddp_joc", "true_hd", "truehd_objects", "mat_pcm"]),
    );
}

#[test]
fn setup_and_status_tags_keep_their_wire_names() {
    use SetupStep::*;
    assert_wire(
        [
            Welcome,
            Unsupported,
            NotTestSigning,
            Driver,
            RebootRequired,
            ChooseOutput,
            ChooseDiscard,
        ],
        json!([
            "welcome",
            "unsupported",
            "not_test_signing",
            "driver",
            "reboot_required",
            "choose_output",
            "choose_discard"
        ]),
    );
    assert_wire(
        [
            Phase::Setup(ChooseDiscard),
            Phase::Ready,
            Phase::Running,
            Phase::Faulted,
            Phase::Quit,
        ],
        json!([
            {"kind":"setup","value":"choose_discard"}, {"kind":"ready"}, {"kind":"running"}, {"kind":"faulted"}, {"kind":"quit"}
        ]),
    );
    assert_wire(
        [
            DriverState::NotInstalled,
            DriverState::Installed {
                problem_code: 52,
                service_running: false,
                exclusive_policy: PolicyState::Unknown,
            },
            DriverState::RebootRequired,
        ],
        json!([
            {"kind":"not_installed"}, {"kind":"installed","value":{"problem_code":52,"service_running":false,"exclusive_policy":"unknown"}}, {"kind":"reboot_required"}
        ]),
    );
    assert_wire(
        [
            PolicyState::Applied,
            PolicyState::Missing,
            PolicyState::Unknown,
        ],
        json!(["applied", "missing", "unknown"]),
    );
    assert_wire(
        [
            SecureBoot::Enabled,
            SecureBoot::Disabled,
            SecureBoot::Unsupported,
        ],
        json!(["enabled", "disabled", "unsupported"]),
    );
    assert_wire(
        [
            NextAction::Retry,
            NextAction::OpenSettings,
            NextAction::Reboot,
            NextAction::None,
        ],
        json!(["retry", "open_settings", "reboot", "none"]),
    );
    assert_wire(
        [
            CaptureState::NotRunning,
            CaptureState::Running,
            CaptureState::Capturing,
            CaptureState::Waiting,
        ],
        json!(["not_running", "running", "capturing", "waiting"]),
    );
    assert_wire(
        [Entrance::Main, Entrance::Music, Entrance::Pass],
        json!(["main", "music", "pass"]),
    );
}

#[test]
fn engine_and_health_tags_keep_their_wire_names() {
    assert_wire(
        [
            UpmixState::Stopped,
            UpmixState::Starting,
            UpmixState::Running,
            UpmixState::Fallback,
            UpmixState::Failed("detail".into()),
        ],
        json!([
            {"kind":"stopped"}, {"kind":"starting"}, {"kind":"running"}, {"kind":"fallback"}, {"kind":"failed","value":"detail"}
        ]),
    );
    assert_wire(
        [
            UpmixBypass::NativeSurround,
            UpmixBypass::KindOff,
            UpmixBypass::RateChange,
        ],
        json!(["native_surround", "kind_off", "rate_change"]),
    );
    assert_wire(
        [
            EngineFault::CaptureLost("detail".into()),
            EngineFault::OutputLost("detail".into()),
        ],
        json!([
            {"kind":"capture_lost","value":"detail"}, {"kind":"output_lost","value":"detail"}
        ]),
    );
    assert_wire(
        [ClockStatus::Trim, ClockStatus::Asrc],
        json!(["trim", "asrc"]),
    );
    assert_wire(
        [SampleType::Float, SampleType::Int],
        json!(["float", "int"]),
    );
    assert_wire(
        [
            OutputMode::Shared,
            OutputMode::Exclusive,
            OutputMode::KernelStreaming,
        ],
        json!(["shared", "exclusive", "kernel_streaming"]),
    );
    assert_wire(
        [
            UnsupportedReason::Format,
            UnsupportedReason::SourceRate,
            UnsupportedReason::DirectLayout,
        ],
        json!(["format", "source_rate", "direct_layout"]),
    );
    assert_wire(
        [
            HealthPart::Driver,
            HealthPart::Engine,
            HealthPart::Output,
            HealthPart::Plugins,
        ],
        json!(["driver", "engine", "output", "plugins"]),
    );
    assert_wire(
        [
            MinuteState::NoRecord,
            MinuteState::Idle,
            MinuteState::Good,
            MinuteState::Degraded,
            MinuteState::Down,
        ],
        json!(["no_record", "idle", "good", "degraded", "down"]),
    );
}

// Check names independently of field order, translations and meter values.
fn fields(object: &Value, expected: &str) {
    let mut actual: Vec<_> = object
        .as_object()
        .expect("expected a JSON object")
        .keys()
        .map(String::as_str)
        .collect();
    actual.sort_unstable();
    assert_eq!(actual, expected.split_whitespace().collect::<Vec<_>>());
}

#[test]
fn snapshot_and_engine_dump_field_names_are_stable() {
    let scene = |name| serde_json::to_value(snapshot(name, Language::En).unwrap()).unwrap();
    let running = &scene("running-asio");
    fields(
        running,
        "app_capture asio chosen_output driver driver_unsupported engine entrance error health
        language language_choice notes output_path outputs phase platform profile roles_taken
        routing silent_endpoints skin upmix",
    );
    fields(
        &running["profile"],
        "directions from_file gain_db headphones kind name speakers",
    );
    fields(
        &running["profile"]["directions"][0],
        "azimuth_deg elevation_deg id name",
    );
    fields(&running["profile"]["headphones"], "brir");
    fields(
        &running["profile"]["speakers"],
        "channels correction layout",
    );
    fields(
        &running["profile"]["speakers"]["channels"][0],
        "channel name subwoofer",
    );
    fields(&running["routing"], "apps available enabled rules");
    fields(
        &running["routing"]["apps"][0],
        "display_name entrance_now exe moved rule",
    );
    fields(&running["routing"]["rules"][0], "built_in entrance exe");
    fields(
        &running["platform"],
        "arch computer_name os_build secure_boot test_signing",
    );
    fields(&running["chosen_output"], "id name");
    fields(&running["asio"], "enabled layout system_attenuation_db");
    fields(&running["health"], "incidents minutes");
    fields(
        &running["health"]["minutes"][0],
        "driver engine output output_recoveries plugins underruns",
    );
    fields(
        &running["health"]["incidents"][0],
        "first last open output_recoveries part underruns worst",
    );
    let engine = &running["engine"];
    fields(
        engine,
        "asio capture_reads clock clock_ppm decode_refused device_latency directions
        dropped_events dropped_frames endpoints fault handoff_latency idle_blocks
        lane_underrun_frames last_underrun latency lost_bytes output_backlog_drops output_cadence_faults
        output_cadence_ratio output_channel_mask output_channels output_fell_back
        output_ks_fallback output_ks_fallback_code output_ks_fallback_reason
        output_late_resyncs output_mix_channels output_mode output_overflow_frames
        output_period_frames output_periods output_rate output_reconnect_attempts
        output_reconnects output_reopens output_restarts ring_level_ms scene skipped_records
        trim_available unattributed_chain_errors underruns volume_transitions_coalesced",
    );
    fields(
        &engine["asio"],
        "buffer_frames channels client_exe client_pid clock_fault fault_reason generation
        layout sample_rate underruns",
    );
    fields(&engine["scene"][0], "index lane level_dbfs x y z");
    fields(
        &engine["endpoints"][0],
        "chain_errors epoch format layout muted unsupported volume_db",
    );
    fields(
        &engine["endpoints"][0]["chain_errors"],
        "bad_format_record bad_record_length bad_volume_record corrupt_payload decoder_behind
        missing_direct_layout missing_format truncated_record unsupported_codec
        unsupported_format unsupported_scene_rate wrong_route",
    );
    fields(&engine["latency"], "p50_ms p99_ms samples");
    fields(
        &engine["last_underrun"],
        "layout_frames marker_frames needed_frames produced_frames ring_frames since_block_ms",
    );
    assert_eq!(
        engine["endpoints"][0]["format"],
        json!({"kind":"pcm","value":{
            "channels":8, "sample_rate":48000, "bits_per_sample":32, "valid_bits":32, "sample_type":"float", "channel_mask":1599
        }})
    );
    assert_eq!(
        engine["endpoints"][1]["format"],
        json!({"kind":"bitstream","value":{
            "codec":"eac3", "container_rate":192000, "container_channels":2, "encoded_rate":48000, "encoded_channels":6
        }})
    );
    let capture = &scene("running-apps")["app_capture"];
    fields(
        capture,
        "apps discard discards exclusive main min_build music supported",
    );
    fields(&capture["apps"][0], "active display_name exe");
    fields(&capture["main"], "display_name exe state");
    let upmix = &scene("running-upmix")["upmix"];
    fields(upmix, "endpoints first_party_available headphones speakers");
    fields(
        &upmix["endpoints"][1],
        "bypass choice effective endpoint inputs latency_ms outputs plugin state",
    );
    fields(&upmix["endpoints"][1]["plugin"], "format name path vendor");
    let speakers = &scene("ready-speakers")["profile"]["speakers"];
    fields(&speakers["correction"], "path title");
    let faulted = &scene("faulted");
    fields(&faulted["error"], "message next");
}
