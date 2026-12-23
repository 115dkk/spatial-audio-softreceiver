use ssr_types::app::{
    CorrectionView, HeadphonesView, Language, ProfileKind, ProfileView, SpeakerChannelView,
    SpeakerLayout, SpeakersView,
};
use ssr_types::{DirectionId, DirectionView, Speaker};

fn direction(id: u16, name: &str, azimuth_deg: f32, elevation_deg: f32) -> DirectionView {
    DirectionView {
        id: DirectionId(id),
        name: name.to_owned(),
        azimuth_deg,
        elevation_deg,
    }
}

/// A speaker layout as the supervisor shows it: every device channel. 22.2
/// and 30.2 have two subwoofers, `LFE` and `LFE2` (ADR 0042).
fn layout_channels(layout: SpeakerLayout) -> Vec<SpeakerChannelView> {
    layout
        .speakers()
        .iter()
        .enumerate()
        .map(|(channel, speaker)| SpeakerChannelView {
            name: speaker.name().to_owned(),
            channel: u16::try_from(channel).unwrap(),
            subwoofer: matches!(speaker, Speaker::Lfe | Speaker::Lfe2),
        })
        .collect()
}

fn speakers_view(layout: SpeakerLayout) -> SpeakersView {
    SpeakersView {
        layout: Some(layout),
        correction: None,
        channels: layout_channels(layout),
    }
}

/// The speakers of a layout as test-tone directions (the subwoofer is none).
fn speaker_directions(layout: SpeakerLayout) -> Vec<DirectionView> {
    layout
        .speakers()
        .iter()
        .filter_map(|speaker| speaker.angles().map(|angles| (speaker.name(), angles)))
        .enumerate()
        .map(|(id, (name, (azimuth, elevation)))| {
            direction(u16::try_from(id).unwrap(), name, azimuth, elevation)
        })
        .collect()
}

/// The first day's profile: speakers 2.0 without correction, the same sound
/// as the old default stereo.
pub(crate) fn stereo_profile(_language: Language) -> ProfileView {
    ProfileView {
        kind: ProfileKind::Speakers,
        name: "2.0".to_owned(),
        gain_db: 0.0,
        directions: speaker_directions(SpeakerLayout::Stereo),
        from_file: false,
        headphones: HeadphonesView { brir: None },
        speakers: speakers_view(SpeakerLayout::Stereo),
    }
}

/// Headphones in use; the speaker settings stay for when speakers return.
pub(crate) fn headphone_profile(language: Language) -> ProfileView {
    ProfileView {
        kind: ProfileKind::Headphones,
        name: match language {
            Language::Ko => "거실 7.1.4 헤드폰",
            Language::En => "Living room 7.1.4 headphones",
        }
        .to_owned(),
        gain_db: -3.5,
        directions: vec![
            // 7.1.4 has eleven render directions: LFE is routed separately and
            // therefore is not a BRIR direction or a test-tone target.
            direction(0, "FL", 30.0, 0.0),
            direction(1, "FR", -30.0, 0.0),
            direction(2, "FC", 0.0, 0.0),
            direction(3, "SL", 90.0, 0.0),
            direction(4, "SR", -90.0, 0.0),
            direction(5, "BL", 150.0, 0.0),
            direction(6, "BR", -150.0, 0.0),
            direction(7, "TFL", 30.0, 45.0),
            direction(8, "TFR", -30.0, 45.0),
            direction(9, "TBL", 150.0, 45.0),
            direction(10, "TBR", -150.0, 45.0),
        ],
        from_file: false,
        headphones: HeadphonesView {
            brir: Some(r"C:\Users\me\BRIR\living-room".to_owned()),
        },
        speakers: speakers_view(SpeakerLayout::Surround71),
    }
}

/// Speakers 7.1.4 by layout, without correction.
pub(crate) fn speaker_layout_profile(language: Language) -> ProfileView {
    ProfileView {
        kind: ProfileKind::Speakers,
        name: "7.1.4".to_owned(),
        gain_db: -6.0,
        directions: speaker_directions(SpeakerLayout::Surround714),
        from_file: false,
        speakers: speakers_view(SpeakerLayout::Surround714),
        ..headphone_profile(language)
    }
}

/// The inputs of a SECS 2R 7.1.4 export with two subwoofers, as render
/// directions: SECS's side surrounds `Ls/Rs` sit at the Windows side angles
/// because the layout has back surrounds `Lb/Rb` (ADR 0034).
const SECS_INPUTS: &[(&str, f32, f32)] = &[
    ("L", 30.0, 0.0),
    ("R", -30.0, 0.0),
    ("C", 0.0, 0.0),
    ("Ls", 90.0, 0.0),
    ("Rs", -90.0, 0.0),
    ("Lb", 150.0, 0.0),
    ("Rb", -150.0, 0.0),
    ("Tfl", 45.0, 45.0),
    ("Tfr", -45.0, 45.0),
    ("Tbl", 135.0, 45.0),
    ("Tbr", -135.0, 45.0),
];

/// Speakers in use through an imported SECS 2R correction; the stored layout
/// and the BRIR set stay for later.
pub(crate) fn speaker_profile(language: Language) -> ProfileView {
    let outputs = SECS_INPUTS
        .iter()
        .map(|(name, _, _)| (*name, false))
        .chain([("SW1", true), ("SW2", true)]);
    ProfileView {
        kind: ProfileKind::Speakers,
        name: "SECS 2 mixed (8.0 ms)".to_owned(),
        gain_db: -6.0,
        directions: SECS_INPUTS
            .iter()
            .enumerate()
            .map(|(id, (name, azimuth, elevation))| {
                direction(u16::try_from(id).unwrap(), name, *azimuth, *elevation)
            })
            .collect(),
        from_file: false,
        speakers: SpeakersView {
            layout: Some(SpeakerLayout::Surround714),
            correction: Some(CorrectionView {
                path: r"C:\Users\me\Documents\SECS_export\2026-10-16 living room\configs\secs_mixed.yml"
                    .to_owned(),
                title: "SECS 2 mixed (8.0 ms)".to_owned(),
            }),
            channels: outputs
                .enumerate()
                .map(|(channel, (name, subwoofer))| SpeakerChannelView {
                    name: name.to_owned(),
                    channel: u16::try_from(channel).unwrap(),
                    subwoofer,
                })
                .collect(),
        },
        ..headphone_profile(language)
    }
}

/// Speakers by `layout`, without correction, the name the layout's.
pub(crate) fn speaker_layout_named(language: Language, layout: SpeakerLayout) -> ProfileView {
    ProfileView {
        name: layout.name().to_owned(),
        directions: speaker_directions(layout),
        speakers: speakers_view(layout),
        ..speaker_layout_profile(language)
    }
}

/// Headphones through an Impulcifer 3.x layout file (ADR 0042): one
/// direction per channel but the LFEs, named and placed as the layout's
/// speakers, in channel order. The profile is named after the folder.
pub(crate) fn layout_file_profile(folder: &str, layout: SpeakerLayout) -> ProfileView {
    ProfileView {
        kind: ProfileKind::Headphones,
        name: folder.to_owned(),
        gain_db: -3.0,
        directions: speaker_directions(layout),
        from_file: false,
        headphones: HeadphonesView {
            brir: Some(format!(r"C:\Users\me\BRIR\{folder}\{}.wav", layout.name())),
        },
        speakers: speakers_view(SpeakerLayout::Surround714),
    }
}

pub(crate) fn profile_file(language: Language) -> ProfileView {
    ProfileView {
        kind: ProfileKind::Headphones,
        name: match language {
            Language::Ko => "작업실 7.1.4",
            Language::En => "Studio 7.1.4",
        }
        .to_owned(),
        gain_db: 0.0,
        directions: headphone_profile(language).directions,
        from_file: true,
        headphones: HeadphonesView {
            brir: Some(r"C:\Users\me\BRIR\studio\hesuvi.wav".to_owned()),
        },
        speakers: speakers_view(SpeakerLayout::Stereo),
    }
}
