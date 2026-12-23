#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use screen_fixtures::{NAMES, snapshot, snapshots};
use ssr_types::app::{Language, Phase, SetupStep, Skin, Snapshot};

#[test]
fn every_name_is_unique_and_available_in_order_in_both_languages() {
    assert_eq!(NAMES.iter().collect::<BTreeSet<_>>().len(), NAMES.len());
    for language in [Language::Ko, Language::En] {
        assert_eq!(snapshot("unknown", language), None);
        let all = snapshots(language);
        assert!(all.iter().map(|(name, _)| *name).eq(NAMES.iter().copied()));
        for (name, scene) in all {
            assert_eq!(scene.language, language, "{name}");
            assert_eq!(scene.language_choice, None, "{name}");
            assert_eq!(scene.skin, Skin::Standard, "{name}");
            assert_eq!(snapshot(name, language).as_ref(), Some(&scene), "{name}");
            let json = serde_json::to_string(&scene).unwrap();
            assert_eq!(
                serde_json::from_str::<Snapshot>(&json).unwrap(),
                scene,
                "{name}"
            );
        }
    }
}

#[test]
fn every_phase_and_setup_step_is_represented() {
    for language in [Language::Ko, Language::En] {
        let all = snapshots(language);
        for phase in [
            Phase::Setup(SetupStep::Welcome),
            Phase::Setup(SetupStep::Unsupported),
            Phase::Setup(SetupStep::NotTestSigning),
            Phase::Setup(SetupStep::Driver),
            Phase::Setup(SetupStep::RebootRequired),
            Phase::Setup(SetupStep::ChooseOutput),
            Phase::Setup(SetupStep::ChooseDiscard),
            Phase::Ready,
            Phase::Running,
            Phase::Faulted,
            Phase::Quit,
        ] {
            assert!(
                all.iter().any(|(_, scene)| scene.phase == phase),
                "missing {phase:?} in {language:?}"
            );
        }
    }
}

#[test]
fn english_snapshots_contain_no_hangul_even_in_device_names() {
    for (name, scene) in snapshots(Language::En) {
        let json = serde_json::to_string(&scene).unwrap();
        assert!(!json.chars().any(|c| matches!(c as u32,
            0x1100..=0x11ff | 0x3130..=0x318f | 0xa960..=0xa97f | 0xac00..=0xd7ff | 0xffa0..=0xffdc
        )), "{name} contains Hangul");
    }
}
