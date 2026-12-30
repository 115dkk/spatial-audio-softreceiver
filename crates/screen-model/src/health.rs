//! Current health, the supervisor's minute history and the window's own traces.
mod history;
mod trace;
use crate::{
    Moment, Tab, Text, Tone,
    banner::{BannerAction, banner_action},
    entrance::{
        CAPTURE_LANES, app_label, app_mode, capture_state_word, lane_name, lane_view, switch_target,
    },
    format::{describe_output_mode, describe_unsupported},
    power::lit_lanes,
    profile::kind_name,
    silent::silent,
    status::endpoint_name,
};
pub use history::*;
use ssr_types::{
    app::{
        CaptureState, EntranceKind, Intent, NextAction, Phase, ProfileKind, SetupStep, Snapshot,
        UpmixState,
    },
    ports::DriverState,
    status::{EngineFault, EngineStatus},
};
pub use trace::*;

/// Recovery on the health line never dismisses an error band.
#[derive(Clone, Debug, PartialEq)]
pub enum HealthAction {
    Intent {
        intent: Intent,
        label: &'static str,
    },
    ChooseOutput {
        label: &'static str,
    },
    Go {
        tab: Tab,
        section: Option<&'static str>,
        label: String,
    },
}
/// One headline, optional context and the next action.
#[derive(Clone, Debug, PartialEq)]
pub struct Health {
    pub tone: Tone,
    pub title: String,
    pub detail: Option<String>,
    pub action: Option<HealthAction>,
}
/// A current problem and where to inspect it, or what to do about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub title: String,
    pub detail: Option<String>,
    pub go: Option<(Tab, Option<&'static str>)>,
    pub fix: Option<(Intent, &'static str)>,
}

/// Kind plus the active BRIR basename, correction title or speaker layout.
pub fn listening(t: &Text, s: &Snapshot) -> String {
    let p = &s.profile;
    let kind = kind_name(t, p.kind);
    if p.kind == ProfileKind::Headphones {
        let Some(path) = &p.headphones.brir else {
            return kind.into();
        };
        let name = path
            .rsplit(['\\', '/'])
            .find(|part| !part.is_empty())
            .unwrap_or(path);
        return format!("{kind} (BRIR {name})");
    }
    if let Some(c) = &p.speakers.correction {
        return format!("{kind} ({})", c.title);
    }
    p.speakers
        .layout
        .map_or_else(|| kind.into(), |l| format!("{kind} {}", l.name()))
}

/// Current problems only, most important first. Cumulative counters are not faults.
pub fn issues(t: &Text, s: &Snapshot, engine: Option<&EngineStatus>) -> Vec<Issue> {
    // An output nothing comes through goes before whatever is only worse.
    let mut found: Vec<_> = silent(t, s)
        .into_iter()
        .map(|it| Issue {
            fix: Some((it.intent(), it.action)),
            title: it.title,
            detail: it.detail.map(Into::into),
            go: None,
        })
        .collect();
    let running = s.phase == Phase::Running;
    let live = engine.filter(|_| running);
    if s.asio.enabled
        && let Some(a) = live.and_then(|e| e.asio.as_ref())
    {
        if let Some(reason) = &a.fault_reason {
            found.push(Issue {
                title: format!("{}: {}", t.asio, t.status.asio_failed),
                detail: Some(reason.clone()),
                go: Some((Tab::Settings, Some("cn-sec-asio"))),
                fix: None,
            });
        } else if a.clock_fault {
            found.push(Issue {
                title: format!("{}: {}", t.asio, t.console.clock_stand_in),
                detail: Some(t.status.asio_clock_fault.into()),
                go: None,
                fix: None,
            });
        }
    }
    let apps = app_mode(s);
    let name = |lane| {
        if apps && lane < 3 {
            lane_name(t, lane)
        } else {
            endpoint_name(t, lane)
        }
    };
    if let Some(e) = live {
        for lane in lit_lanes(s) {
            if let Some(reason) = e.endpoints[usize::from(lane)].unsupported {
                found.push(Issue {
                    title: (t.console.issue_unsupported)(&name(lane)),
                    detail: Some(describe_unsupported(t, reason).into()),
                    go: None,
                    fix: None,
                });
            }
        }
    }
    if running && apps {
        for lane in CAPTURE_LANES {
            if let Some(v) = lane_view(s, lane)
                && matches!(v.state, CaptureState::Waiting | CaptureState::NotRunning)
            {
                found.push(Issue {
                    title: format!("{}: {}", name(lane), capture_state_word(t, v.state)),
                    detail: Some(app_label(&v.exe, &v.display_name)),
                    go: None,
                    fix: None,
                });
            }
        }
    }
    for v in &s.upmix.endpoints {
        let message = match &v.state {
            UpmixState::Fallback => t.upmix.state_fallback,
            UpmixState::Failed(error) => error,
            _ => continue,
        };
        found.push(Issue {
            title: format!("{}: {message}", name(v.endpoint)),
            detail: None,
            go: Some((Tab::Upmix, None)),
            fix: None,
        });
    }
    if let Some(e) = live
        && (e.output_fell_back || e.output_ks_fallback)
    {
        found.push(Issue {
            title: format!("{}: {}", t.meters.output_mode, describe_output_mode(t, e)),
            detail: None,
            go: None,
            fix: None,
        });
    }
    found
}
fn issue_health(m: &Moment, fallback: Option<String>) -> Option<Health> {
    let t = m.t;
    let mut found = issues(t, &m.snapshot, m.engine.as_deref()).into_iter();
    let first = found.next()?;
    let more = (found.len() > 0).then(|| (t.console.more_issues)(&found.len()));
    let mut detail = first.detail.or(fallback).unwrap_or_default();
    if let Some(more) = more {
        // An error's own words, such as a device's code, may have no full stop.
        if detail.ends_with(char::is_alphanumeric) {
            detail.push('.');
        }
        if !detail.is_empty() {
            detail.push(' ');
        }
        detail += &more;
    }
    let fix = first
        .fix
        .map(|(intent, label)| HealthAction::Intent { intent, label });
    let show = first.go.map(|(tab, section)| {
        let name = match tab {
            Tab::Status => t.console.overview,
            Tab::Profile => t.nav.profile,
            Tab::Settings => t.nav.settings,
            Tab::Upmix => t.nav.upmix,
        };
        HealthAction::Go {
            tab,
            section,
            label: (t.console.show)(&name),
        }
    });
    Some(Health {
        tone: Tone::Warning,
        title: first.title,
        detail: (!detail.is_empty()).then_some(detail),
        action: fix.or(show),
    })
}
fn error_action(m: &Moment) -> Option<HealthAction> {
    match banner_action(m.t, &m.snapshot.phase, m.errors.first()?.error.next) {
        BannerAction::Intent { intent, label } => Some(HealthAction::Intent { intent, label }),
        BannerAction::ChooseOutput { label } => Some(HealthAction::ChooseOutput { label }),
        _ => None,
    }
}
fn setup_health(m: &Moment, step: SetupStep) -> Health {
    let s = &m.snapshot;
    let w = &m.t.wizard;
    let c = &m.t.console;
    let problem = if m.errors.is_empty() {
        Tone::Warning
    } else {
        Tone::Error
    };
    let (tone, title) = match step {
        SetupStep::Welcome => (Tone::Off, c.setup_welcome),
        SetupStep::Unsupported => (
            Tone::Error,
            if switch_target(m.t, s) == Some(EntranceKind::Driver) {
                w.app_unsupported_title
            } else {
                w.unsupported_title
            },
        ),
        SetupStep::NotTestSigning => (Tone::Error, w.test_signing_title),
        SetupStep::Driver => (
            problem,
            if matches!(s.driver, Some(DriverState::Installed { .. })) {
                c.setup_driver_problem
            } else {
                c.setup_driver
            },
        ),
        SetupStep::RebootRequired => (Tone::Warning, w.reboot_title),
        SetupStep::ChooseOutput => (problem, w.output_title),
        SetupStep::ChooseDiscard => (problem, w.discard_title),
    };
    Health {
        tone,
        title: title.into(),
        detail: (step == SetupStep::Welcome).then(|| c.setup_welcome_detail.into()),
        action: None,
    }
}
/// The detail of a state whose error stands below the line.
fn check_below(t: &Text, detail: Option<String>) -> Option<String> {
    Some(match detail {
        Some(detail) => format!("{} {detail}", t.console.check_below),
        None => t.console.check_below.to_owned(),
    })
}

/// First line of every console page, using live meters where available.
pub fn health(m: &Moment) -> Health {
    let t = m.t;
    let s = &m.snapshot;
    let c = &t.console;
    let device = s
        .chosen_output
        .as_ref()
        .map_or(t.status.no_output, |v| v.name.as_str());
    let line = |tone, title: &str, detail, action| Health {
        tone,
        title: title.into(),
        detail,
        action,
    };
    match s.phase {
        Phase::Quit => line(
            Tone::Off,
            t.wizard.quit_title,
            Some(t.wizard.quit_body.into()),
            None,
        ),
        Phase::Setup(step) => setup_health(m, step),
        Phase::Faulted => line(
            Tone::Error,
            c.health_faulted,
            None,
            error_action(m).or(Some(HealthAction::Intent {
                intent: Intent::Recheck,
                label: t.banner.recheck,
            })),
        ),
        Phase::Ready => {
            let plan = Some((c.health_plan)(&listening(t, s), &device));
            if m.is_sending(|i| matches!(i, Intent::Enable)) {
                return line(Tone::Busy, c.health_turning_on, plan, None);
            }
            if let Some(first) = m.errors.first() {
                let tone = if first.error.next == NextAction::None {
                    Tone::Warning
                } else {
                    Tone::Error
                };
                return line(tone, c.health_off, check_below(t, plan), error_action(m));
            }
            if s.chosen_output.is_none() {
                return line(
                    Tone::Warning,
                    c.health_no_output,
                    None,
                    Some(HealthAction::ChooseOutput {
                        label: t.banner.choose_output,
                    }),
                );
            }
            issue_health(m, plan.clone())
                .unwrap_or_else(|| line(Tone::Off, c.health_off, plan, None))
        }
        Phase::Running => {
            if m.is_sending(|i| matches!(i, Intent::Disable)) {
                return line(Tone::Busy, c.health_turning_off, None, None);
            }
            if let Some(EngineFault::CaptureLost(reason) | EngineFault::OutputLost(reason)) =
                m.engine.as_ref().and_then(|e| e.fault.as_ref())
            {
                return line(
                    Tone::Warning,
                    c.health_reconnecting,
                    Some(reason.clone()),
                    None,
                );
            }
            let playing = Some((c.health_playing)(&listening(t, s), &device));
            if m.errors.iter().any(|band| band.kept) {
                return line(
                    Tone::Warning,
                    c.health_on,
                    check_below(t, playing),
                    error_action(m),
                );
            }
            issue_health(m, None).unwrap_or_else(|| line(Tone::On, c.health_good, playing, None))
        }
    }
}
