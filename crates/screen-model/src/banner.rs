//! A kept explanation and a refused intent need different dismissal rules.
use crate::{Band, Moment, Text, Tone};
use ssr_types::app::{Intent, NextAction, Phase, SetupStep};

/// An intent or an action local to the window.
#[derive(Clone, Debug, PartialEq)]
pub enum BannerAction {
    Intent { intent: Intent, label: &'static str },
    ChooseOutput { label: &'static str },
    Dismiss { label: &'static str },
    Nothing,
}
/// Map the supervisor's next step before suppressing duplicate controls.
pub fn banner_action(t: &Text, phase: &Phase, next: NextAction) -> BannerAction {
    let b = &t.banner;
    let recheck = BannerAction::Intent {
        intent: Intent::Recheck,
        label: b.recheck,
    };
    match next {
        NextAction::Retry => match phase {
            Phase::Setup(SetupStep::Driver) => BannerAction::Intent {
                intent: Intent::InstallDriver,
                label: b.retry,
            },
            Phase::Ready => BannerAction::Intent {
                intent: Intent::Enable,
                label: b.retry,
            },
            Phase::Setup(_) | Phase::Faulted => recheck,
            Phase::Running | Phase::Quit => BannerAction::Nothing,
        },
        NextAction::Reboot => recheck,
        // The outputs are listed once the engine is looked at again.
        NextAction::OpenSettings if *phase == Phase::Faulted => recheck,
        NextAction::OpenSettings => BannerAction::ChooseOutput {
            label: b.choose_output,
        },
        NextAction::None if matches!(phase, Phase::Setup(_)) => BannerAction::Nothing,
        NextAction::None => BannerAction::Dismiss { label: b.dismiss },
    }
}
/// `dismissible` also allows closing a refusal that has a recovery action.
#[derive(Clone, Debug, PartialEq)]
pub struct Banner<'a> {
    pub message: &'a str,
    pub hint: Option<&'static str>,
    pub tone: Tone,
    pub action: BannerAction,
    pub dismissible: bool,
}
/// What to show after the body has registered its intents.
pub fn band<'a>(m: &Moment, band: &'a Band, offers: impl Fn(&Intent) -> bool) -> Banner<'a> {
    let next = band.error.next;
    let mut action = banner_action(m.t, &m.snapshot.phase, next);
    if let BannerAction::Intent { intent, .. } = &action
        && offers(intent)
    {
        action = BannerAction::Nothing;
    }
    if !band.kept && action == BannerAction::Nothing {
        action = BannerAction::Dismiss {
            label: m.t.banner.dismiss,
        };
    }
    Banner {
        message: &band.error.message,
        hint: (next == NextAction::Reboot).then_some(m.t.banner.reboot_hint),
        tone: if next == NextAction::None && m.is_running() {
            Tone::Warning
        } else {
            Tone::Error
        },
        dismissible: !band.kept || matches!(action, BannerAction::Dismiss { .. }),
        action,
    }
}
