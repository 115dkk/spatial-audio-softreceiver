//! The same facts appear in setup and settings.
use crate::Text;
use ssr_types::ports::{Arch, DriverState, Platform, PolicyState, SecureBoot};

/// Machine and boot configuration, in display order.
pub fn platform_rows(t: &Text, p: &Platform) -> Vec<(&'static str, String)> {
    let f = &t.facts;
    let arch = match p.arch {
        Arch::X64 => f.arch_names.x64,
        Arch::Arm64 => f.arch_names.arm64,
        Arch::Other => f.arch_names.other,
    };
    let boot = match p.secure_boot {
        SecureBoot::Enabled => f.secure_boot_names.enabled,
        SecureBoot::Disabled => f.secure_boot_names.disabled,
        SecureBoot::Unsupported => f.secure_boot_names.unsupported,
    };
    vec![
        (
            f.computer_name,
            if p.computer_name.is_empty() {
                f.computer_name_unknown.into()
            } else {
                p.computer_name.clone()
            },
        ),
        (f.os_build, p.os_build.to_string()),
        (f.arch, arch.into()),
        (
            f.test_signing,
            if p.test_signing { f.on } else { f.off }.into(),
        ),
        (f.secure_boot, boot.into()),
    ]
}
/// Only an installed driver reports a problem code, service and policy.
pub fn driver_rows(t: &Text, driver: &DriverState) -> Vec<(&'static str, String)> {
    let f = &t.facts;
    match driver {
        DriverState::NotInstalled => vec![(f.driver_state, f.driver_not_installed.into())],
        DriverState::RebootRequired => vec![(f.driver_state, f.driver_reboot_required.into())],
        DriverState::Installed {
            problem_code,
            service_running,
            exclusive_policy,
        } => {
            let policy = match exclusive_policy {
                PolicyState::Applied => f.policy_names.applied,
                PolicyState::Missing => f.policy_names.missing,
                PolicyState::Unknown => f.policy_names.unknown,
            };
            vec![
                (f.driver_state, f.driver_installed.into()),
                (
                    f.problem_code,
                    if *problem_code == 0 {
                        f.problem_none.into()
                    } else {
                        problem_code.to_string()
                    },
                ),
                (
                    f.service,
                    if *service_running {
                        f.service_running
                    } else {
                        f.service_stopped
                    }
                    .into(),
                ),
                (f.exclusive_policy, policy.into()),
            ]
        }
    }
}
