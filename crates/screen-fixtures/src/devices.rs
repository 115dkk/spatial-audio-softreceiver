use ssr_types::app::{Entrance, Language, OutputChoice, RoutingView, RuleView};
use ssr_types::ports::PolicyState;
use ssr_types::{Arch, DeviceId, DriverState, Platform, SecureBoot};

fn choice(id: &str, name: &str) -> OutputChoice {
    OutputChoice {
        id: DeviceId(id.to_owned()),
        name: name.to_owned(),
    }
}

pub(crate) fn outputs(language: Language) -> Vec<OutputChoice> {
    let (speakers, headphones) = match language {
        Language::Ko => ("스피커 (Realtek(R) Audio)", "헤드폰 (USB Audio DAC)"),
        Language::En => ("Speakers (Realtek(R) Audio)", "Headphones (USB Audio DAC)"),
    };
    vec![
        choice(
            "{0.0.0.00000000}.{3f2504e0-4f89-11d3-9a0c-0305e82c3301}",
            speakers,
        ),
        choice(
            "{0.0.0.00000000}.{7c1c3e55-3a8c-4b1f-9d33-5a2a7b0d7e12}",
            "DENON AVR (NVIDIA High Definition Audio)",
        ),
        choice(
            "{0.0.0.00000000}.{a1b2c3d4-e5f6-4a5b-8c9d-0e1f2a3b4c5d}",
            headphones,
        ),
    ]
}

pub(crate) fn platform(test_signing: bool, secure_boot: SecureBoot) -> Platform {
    Platform {
        computer_name: "STUDIO-PC".to_owned(),
        os_build: 26_100,
        arch: Arch::X64,
        test_signing,
        secure_boot,
    }
}

pub(crate) fn installed(policy: PolicyState) -> DriverState {
    DriverState::Installed {
        problem_code: 0,
        service_running: true,
        exclusive_policy: policy,
    }
}

/// The built-in rules with one turned off, one changed and one rule of the
/// user's own, as the supervisor lists them.
pub(crate) fn rules_with_overrides() -> Vec<RuleView> {
    let mut rules = RoutingView::default().rules;
    for row in &mut rules {
        match row.exe.as_str() {
            "kodi.exe" => row.entrance = None,
            "mpc-hc.exe" => row.entrance = Some(Entrance::Main),
            _ => {}
        }
    }
    rules.push(RuleView {
        exe: "player.exe".into(),
        entrance: Some(Entrance::Music),
        built_in: None,
    });
    rules.sort_by(|left, right| left.exe.cmp(&right.exe));
    rules
}
