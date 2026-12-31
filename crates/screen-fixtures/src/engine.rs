use crate::profiles::headphone_profile;
use ssr_types::app::{AsioLayout, Language};
use ssr_types::status::{
    ChainErrorCounts, ChainErrorKind, ClockStatus, EndpointStatus, LatencyStats, UnderrunSnapshot,
    UnsupportedReason,
};
use ssr_types::{
    BitstreamCodec, BitstreamFormat, EngineStatus, OutputMode, PcmFormat, SampleType, SceneObject,
    SourceFormat,
};

/// A 22.2 source's objects in the main lane: the front, two of the top
/// layer and the three below the ears, at the speakers' nominal angles.
pub(crate) fn scene_22_2() -> Vec<SceneObject> {
    let object = |index: u8, azimuth: f32, elevation: f32, level_dbfs: f32| {
        let (azimuth, elevation) = (azimuth.to_radians(), elevation.to_radians());
        // Adding 0.0 writes an axis that is zero as 0.0 rather than -0.0.
        let round = |value: f32| (value * 1000.0).round() / 1000.0 + 0.0;
        SceneObject {
            lane: 0,
            index,
            x: round(-azimuth.sin() * elevation.cos()),
            y: round(azimuth.cos() * elevation.cos()),
            z: round(elevation.sin()),
            level_dbfs,
        }
    };
    vec![
        object(2, 0.0, 0.0, -10.0),
        object(6, 30.0, 0.0, -14.0),
        object(7, -30.0, 0.0, -16.0),
        object(14, 0.0, 45.0, -20.0),
        object(15, 0.0, 90.0, -28.0),
        object(21, 0.0, -30.0, -18.0),
        object(22, 45.0, -30.0, -24.0),
        object(23, -45.0, -30.0, -26.0),
    ]
}

/// The running engine with the music endpoint playing `format`.
pub(crate) fn engine_with_music(language: Language, format: SourceFormat) -> EngineStatus {
    let mut engine = engine_status(language);
    engine.endpoints[1].format = Some(format);
    engine
}

/// The running engine with the PASS endpoint playing `format`, not muted.
pub(crate) fn engine_with_pass(language: Language, format: SourceFormat) -> EngineStatus {
    let mut engine = engine_status(language);
    let pass = &mut engine.endpoints[2];
    pass.format = Some(format);
    pass.muted = false;
    pass.unsupported = None;
    pass.chain_errors = ChainErrorCounts::default();
    engine
}

/// Stereo PCM at 48 kHz: what the example upmixer takes.
pub(crate) fn stereo_pcm() -> SourceFormat {
    SourceFormat::Pcm(PcmFormat {
        channels: 2,
        sample_rate: 48_000,
        bits_per_sample: 32,
        valid_bits: 32,
        sample_type: SampleType::Float,
        channel_mask: 0x3,
    })
}

/// An E-AC-3 stream with `channels` encoded channels.
pub(crate) fn eac3(channels: u32) -> SourceFormat {
    SourceFormat::Bitstream(BitstreamFormat {
        codec: BitstreamCodec::Eac3,
        container_rate: 192_000,
        container_channels: 2,
        encoded_rate: 48_000,
        encoded_channels: channels,
    })
}

pub(crate) fn app_engine_status(
    language: Language,
    captured_lanes: &[usize],
    exclusive: bool,
) -> EngineStatus {
    let mut engine = engine_status(language);
    for (lane, endpoint) in engine.endpoints.iter_mut().enumerate() {
        if !captured_lanes.contains(&lane) {
            *endpoint = EndpointStatus::default();
        }
    }
    engine
        .scene
        .retain(|object| captured_lanes.contains(&usize::from(object.lane)));
    engine.output_mode = if exclusive {
        OutputMode::Exclusive
    } else {
        OutputMode::Shared
    };
    engine
}

pub(crate) fn engine_status(language: Language) -> EngineStatus {
    let mut endpoints: [EndpointStatus; 4] = Default::default();
    endpoints[0] = EndpointStatus {
        format: Some(SourceFormat::Pcm(PcmFormat {
            channels: 8,
            sample_rate: 48_000,
            bits_per_sample: 32,
            valid_bits: 32,
            sample_type: SampleType::Float,
            channel_mask: 0x63f,
        })),
        epoch: 3,
        layout: None,
        volume_db: -6.0,
        muted: false,
        unsupported: None,
        chain_errors: ChainErrorCounts::default(),
    };
    endpoints[1] = EndpointStatus {
        format: Some(SourceFormat::Bitstream(BitstreamFormat {
            codec: BitstreamCodec::Eac3,
            container_rate: 192_000,
            container_channels: 2,
            encoded_rate: 48_000,
            encoded_channels: 6,
        })),
        epoch: 1,
        layout: None,
        volume_db: 0.0,
        muted: false,
        unsupported: None,
        chain_errors: ChainErrorCounts::from_fn(|kind| match kind {
            ChainErrorKind::DecoderBehind => 2,
            _ => 0,
        }),
    };
    endpoints[2] = EndpointStatus {
        format: Some(SourceFormat::Pcm(PcmFormat {
            channels: 12,
            sample_rate: 96_000,
            bits_per_sample: 24,
            valid_bits: 24,
            sample_type: SampleType::Int,
            channel_mask: 0,
        })),
        epoch: 2,
        layout: None,
        volume_db: 0.0,
        muted: true,
        unsupported: Some(UnsupportedReason::DirectLayout),
        chain_errors: ChainErrorCounts::from_fn(|kind| match kind {
            ChainErrorKind::MissingDirectLayout => 41,
            _ => 0,
        }),
    };
    EngineStatus {
        asio: None,
        directions: headphone_profile(language).directions,
        scene: vec![
            SceneObject {
                lane: 0,
                index: 0,
                x: -0.5,
                y: 0.866,
                z: 0.0,
                level_dbfs: -12.0,
            },
            SceneObject {
                lane: 0,
                index: 1,
                x: 0.5,
                y: 0.866,
                z: 0.0,
                level_dbfs: -18.0,
            },
            SceneObject {
                lane: 1,
                index: 0,
                x: 0.0,
                y: -1.0,
                z: 0.0,
                level_dbfs: -24.0,
            },
            SceneObject {
                lane: 2,
                index: 3,
                x: 0.25,
                y: 0.433,
                z: 0.866,
                level_dbfs: -30.0,
            },
        ],
        endpoints,
        unattributed_chain_errors: ChainErrorCounts::default(),
        skipped_records: 0,
        latency: LatencyStats {
            p50_ms: 12.4,
            p99_ms: 18.9,
            samples: 300,
        },
        handoff_latency: LatencyStats {
            p50_ms: 8.4,
            p99_ms: 14.9,
            samples: 300,
        },
        device_latency: LatencyStats {
            p50_ms: 4.0,
            p99_ms: 4.0,
            samples: 300,
        },
        ring_level_ms: 9.6,
        underruns: 1,
        last_underrun: Some(UnderrunSnapshot {
            ring_frames: 96,
            marker_frames: 96,
            layout_frames: 480,
            needed_frames: 480,
            produced_frames: 96,
            since_block_ms: 31.5,
        }),
        output_periods: 12_345,
        capture_reads: 6_789,
        output_restarts: 0,
        output_late_resyncs: 0,
        output_backlog_drops: 0,
        output_rate: 48_000,
        output_period_frames: 480,
        trim_available: true,
        output_channels: 2,
        output_channel_mask: 3,
        output_reopens: 1,
        output_reconnects: 0,
        output_reconnect_attempts: 0,
        output_mode: OutputMode::Exclusive,
        output_fell_back: false,
        output_ks_fallback: false,
        output_ks_fallback_reason: None,
        output_ks_fallback_code: 0,
        output_mix_channels: 0,
        output_cadence_ratio: 1.001,
        output_cadence_faults: 0,
        lost_bytes: 0,
        lane_underrun_frames: 1_920,
        dropped_frames: 0,
        decode_refused: 2,
        volume_transitions_coalesced: 0,
        output_overflow_frames: 0,
        idle_blocks: 1_204,
        dropped_events: 0,
        clock: ClockStatus::Asrc,
        clock_ppm: -37.5,
        fault: None,
    }
}

/// A DAW holding the ASIO input (ADR 0025) at the output's 48 kHz.
pub(crate) fn asio_client(layout: AsioLayout, buffer_frames: u32) -> ssr_types::AsioStatus {
    ssr_types::AsioStatus {
        client_pid: 9_120,
        client_exe: "reaper.exe".into(),
        sample_rate: 48_000,
        buffer_frames,
        channels: ssr_types::channel_layout_preset(layout.name())
            .unwrap()
            .len() as u32,
        layout,
        underruns: 0,
        generation: 1,
        clock_fault: false,
        fault_reason: None,
    }
}

/// The ASIO input whose start failed and has no DAW, as the engine reports it
/// (crates/engine/src/asio.rs `AsioShared::status`): the counters at rest,
/// the clock marked faulty and the transport's reason.
pub(crate) fn asio_fault(reason: &str) -> ssr_types::AsioStatus {
    ssr_types::AsioStatus {
        client_pid: 0,
        client_exe: String::new(),
        sample_rate: 0,
        buffer_frames: 0,
        channels: 0,
        layout: AsioLayout::Surround714,
        underruns: 0,
        generation: 0,
        clock_fault: true,
        fault_reason: Some(reason.to_owned()),
    }
}
