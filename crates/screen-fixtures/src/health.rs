use ssr_types::app::{HealthHistory, HealthIncident, HealthMinute, HealthPart, MinuteState, Phase};

fn minute(state: MinuteState, plugins: MinuteState) -> HealthMinute {
    HealthMinute {
        driver: state,
        engine: state,
        output: state,
        plugins,
        underruns: 0,
        output_recoveries: 0,
    }
}

pub(crate) fn fixture_health(name: &str, phase: &Phase) -> HealthHistory {
    if name.starts_with("setup-") {
        return HealthHistory::default();
    }
    if *phase != Phase::Running && *phase != Phase::Faulted {
        let mut minutes = vec![minute(MinuteState::NoRecord, MinuteState::NoRecord); 30];
        minutes.extend((0..60).map(|_| HealthMinute {
            driver: MinuteState::Good,
            engine: MinuteState::Idle,
            output: MinuteState::Idle,
            plugins: MinuteState::Idle,
            underruns: 0,
            output_recoveries: 0,
        }));
        return HealthHistory {
            minutes,
            incidents: Vec::new(),
        };
    }

    let plugin_running = name.contains("upmix");
    let mut minutes = vec![minute(MinuteState::NoRecord, MinuteState::NoRecord); 25];
    minutes.extend((0..5).map(|_| HealthMinute {
        driver: MinuteState::Good,
        engine: MinuteState::Idle,
        output: MinuteState::Idle,
        plugins: MinuteState::Idle,
        underruns: 0,
        output_recoveries: 0,
    }));
    minutes.extend((0..60).map(|_| HealthMinute {
        driver: MinuteState::Good,
        engine: MinuteState::Good,
        output: MinuteState::Good,
        plugins: if plugin_running {
            MinuteState::Good
        } else {
            MinuteState::Idle
        },
        underruns: 0,
        output_recoveries: 0,
    }));
    minutes[49].engine = MinuteState::Degraded;
    minutes[49].output = MinuteState::Degraded;
    minutes[49].underruns = 1;
    let mut incidents = vec![
        HealthIncident {
            part: HealthPart::Engine,
            worst: MinuteState::Degraded,
            first: 49,
            last: 49,
            open: false,
            underruns: 1,
            output_recoveries: 0,
        },
        HealthIncident {
            part: HealthPart::Output,
            worst: MinuteState::Degraded,
            first: 49,
            last: 49,
            open: false,
            underruns: 0,
            output_recoveries: 0,
        },
    ];

    if name == "running-upmix-fallback" {
        for entry in &mut minutes[87..] {
            entry.plugins = MinuteState::Degraded;
        }
        incidents.push(HealthIncident {
            part: HealthPart::Plugins,
            worst: MinuteState::Degraded,
            first: 87,
            last: 89,
            open: true,
            underruns: 0,
            output_recoveries: 0,
        });
    }
    if name == "running-reconnecting" {
        for entry in &mut minutes[88..] {
            entry.output = MinuteState::Down;
        }
        incidents.push(HealthIncident {
            part: HealthPart::Output,
            worst: MinuteState::Down,
            first: 88,
            last: 89,
            open: true,
            underruns: 0,
            output_recoveries: 0,
        });
    }
    if *phase == Phase::Faulted {
        for entry in &mut minutes[87..] {
            entry.engine = MinuteState::Down;
            entry.output = MinuteState::Down;
        }
        incidents.extend([
            HealthIncident {
                part: HealthPart::Engine,
                worst: MinuteState::Down,
                first: 87,
                last: 89,
                open: true,
                underruns: 0,
                output_recoveries: 0,
            },
            HealthIncident {
                part: HealthPart::Output,
                worst: MinuteState::Down,
                first: 87,
                last: 89,
                open: true,
                underruns: 0,
                output_recoveries: 0,
            },
        ]);
    }

    if name.starts_with("running-apps") {
        for minute in &mut minutes {
            if minute.driver != MinuteState::NoRecord {
                minute.driver = MinuteState::Idle;
            }
        }
    }

    HealthHistory { minutes, incidents }
}
