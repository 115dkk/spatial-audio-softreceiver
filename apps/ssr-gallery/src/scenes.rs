//! The shooting script and the review issue share this ordered table (ADR 0048).

use std::collections::HashSet;

use anyhow::{Result, ensure};
use screen_kit::{Scheme, stage::Scene};
use screen_model::Tab::{self, *};
use ssr_types::app::{Language, Phase, Skin};

use Step::*;

pub const SKINS: [Skin; 4] = [Skin::Standard, Skin::Pedal, Skin::Console, Skin::Playground];
pub const LANGUAGES: [Language; 2] = [Language::Ko, Language::En];
const BOTH: &[Scheme] = &[Scheme::Light, Scheme::Dark];

pub fn skin_id(skin: Skin) -> &'static str {
    match skin {
        Skin::Standard => "standard",
        Skin::Pedal => "pedal",
        Skin::Console => "console",
        Skin::Playground => "playground",
    }
}

pub fn skin_name(skin: Skin) -> &'static str {
    match skin {
        Skin::Standard => "기본",
        Skin::Pedal => "이펙터",
        Skin::Console => "안전한 놀이터",
        Skin::Playground => "위험한 놀이터",
    }
}

pub fn language_id(language: Language) -> &'static str {
    match language {
        Language::Ko => "ko",
        Language::En => "en",
    }
}

pub fn scheme_id(scheme: Scheme) -> &'static str {
    match scheme {
        Scheme::Light => "light",
        Scheme::Dark => "dark",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Click(&'static str),
    Focus(&'static str),
    /// Open the select only if its option isn't in sight yet.
    Choose(&'static str, &'static str),
    Shows(&'static str),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shell {
    #[default]
    Normal,
    Hold,
    UpdateReady,
    RefuseRecording,
}

#[derive(Debug)]
pub struct Scenario {
    pub name: &'static str,
    pub group: &'static str,
    pub title: &'static str,
    pub fixture: &'static str,
    pub tab: Option<Tab>,
    pub size: (u16, u16),
    /// Windows' text size, in percent.
    pub text: u16,
    pub schemes: &'static [Scheme],
    pub shell: Shell,
    steps: &'static [Step],
    pedal: Option<&'static [Step]>,
    only: Option<Skin>,
    skip: Option<Skin>,
}

const fn scene(
    name: &'static str,
    group: &'static str,
    title: &'static str,
    fixture: &'static str,
    tab: Option<Tab>,
) -> Scenario {
    Scenario {
        name,
        group,
        title,
        fixture,
        tab,
        size: (1280, 800),
        text: 100,
        schemes: BOTH,
        shell: Shell::Normal,
        steps: &[],
        pedal: None,
        only: None,
        skip: None,
    }
}

impl Scenario {
    pub fn steps(&self, skin: Skin) -> Option<&'static [Step]> {
        if self.only.is_some_and(|only| skin != only) || self.skip == Some(skin) {
            return None;
        }
        if skin == Skin::Pedal
            && let Some(steps) = self.pedal
        {
            return Some(steps);
        }
        Some(self.steps)
    }

    pub fn stage(&self, skin: Skin, language: Language, scheme: Scheme) -> Scene {
        let mut scene = Scene::fixture(self.fixture, language, skin)
            .tab(self.tab.unwrap_or_default())
            .size(self.size.0.into(), self.size.1.into())
            .text_scale(f32::from(self.text) / 100.);
        scene.scheme = scheme;
        scene.hold = self.shell == Shell::Hold;
        if self.shell == Shell::UpdateReady {
            scene.autostart = Some(true);
            scene.update.ready = Some("0.16.0".into());
        }
        scene
    }

    pub fn file(&self, language: Language, scheme: Scheme) -> String {
        format!(
            "{}.{}.{}.png",
            self.name,
            language_id(language),
            scheme_id(scheme)
        )
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub scene: &'static Scenario,
    pub skin: Skin,
    pub language: Language,
    pub scheme: Scheme,
}

impl Shot {
    pub fn path(self) -> String {
        format!(
            "{}/{}",
            skin_id(self.skin),
            self.scene.file(self.language, self.scheme)
        )
    }
}

pub fn shots() -> Vec<Shot> {
    let mut shots = Vec::new();
    for skin in SKINS {
        for scene in SCENES.iter().filter(|scene| scene.steps(skin).is_some()) {
            for language in LANGUAGES {
                for &scheme in scene.schemes {
                    shots.push(Shot {
                        scene,
                        skin,
                        language,
                        scheme,
                    });
                }
            }
        }
    }
    shots
}

pub fn validate() -> Result<()> {
    let mut names = HashSet::new();
    for scene in SCENES {
        let name = scene.name;
        ensure!(names.insert(name), "scene {name} is listed twice");
        ensure!(
            name.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
                && name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "invalid scene name {name}"
        );
        ensure!(
            GROUPS.iter().any(|&(id, _)| id == scene.group),
            "{name}: unknown group {}",
            scene.group
        );
        ensure!(
            screen_fixtures::NAMES.contains(&scene.fixture),
            "{name}: unknown fixture {}",
            scene.fixture
        );
        ensure!(
            SKINS.iter().any(|&skin| scene.steps(skin).is_some()),
            "{name}: no skin"
        );
        ensure!(
            !scene.schemes.is_empty()
                && scene
                    .schemes
                    .iter()
                    .enumerate()
                    .all(|(i, s)| !scene.schemes[..i].contains(s)),
            "{name}: missing or repeated palette"
        );
        for language in LANGUAGES {
            let snapshot = screen_fixtures::snapshot(scene.fixture, language);
            let Some(snapshot) = snapshot.filter(|s| s.language == language) else {
                anyhow::bail!("{name}: missing {language:?} fixture");
            };
            let main = matches!(
                snapshot.phase,
                Phase::Ready | Phase::Running | Phase::Faulted
            );
            ensure!(
                main == scene.tab.is_some(),
                "{name}: tab does not fit {:?}",
                snapshot.phase
            );
        }
    }
    for &fixture in screen_fixtures::NAMES {
        ensure!(
            SCENES.iter().any(|s| s.fixture == fixture),
            "fixture {fixture} is in no scene"
        );
    }
    for &(group, _) in GROUPS {
        ensure!(
            SCENES.iter().any(|s| s.group == group),
            "group {group} has no scene"
        );
    }
    for tab in Tab::ALL {
        ensure!(
            SCENES.iter().any(|s| s.tab == Some(tab)),
            "no scene for {tab:?}"
        );
    }
    Ok(())
}

pub const GROUPS: &[(&str, &str)] = &[
    ("wizard", "처음 설정"),
    ("status", "상태"),
    ("apps", "앱 소리 입구"),
    ("profile", "프로필"),
    ("upmix", "업믹스"),
    ("asio", "ASIO 입구"),
    ("settings", "설정"),
    ("quit", "종료"),
    ("window", "작은 창"),
    ("playground", "위험한 놀이터의 경고와 모달"),
];

#[rustfmt::skip]
pub static SCENES: &[Scenario] = &[
    scene("setup-welcome", "wizard", "환영(입구 고르기)", "setup-welcome", None),
    scene("setup-apps-unsupported", "wizard", "앱 소리 입구를 쓸 수 없는 Windows(드라이버 입구로 바꾸기)", "setup-apps-unsupported", None),
    scene("setup-apps-unsupported-old", "wizard", "앱 소리 입구도 드라이버 입구도 쓸 수 없는 Windows", "setup-apps-unsupported-old", None),
    scene("setup-choose-discard", "wizard", "버리는 출력 고르기", "setup-choose-discard", None),
    scene("setup-choose-discard-empty", "wizard", "고를 버리는 출력이 없음", "setup-choose-discard-empty", None),
    scene("setup-unsupported", "wizard", "지원하지 않는 Windows", "setup-unsupported", None),
    scene("setup-not-test-signing", "wizard", "시험서명 모드가 꺼짐", "setup-not-test-signing", None),
    scene("setup-driver-not-installed", "wizard", "드라이버 설치 전", "setup-driver-not-installed", None),
    Scenario {
        shell: Shell::Hold,
        steps: &[Click("install"), Shows("install")],
        ..scene("setup-driver-installing", "wizard", "드라이버를 설치하는 중", "setup-driver-not-installed", None)
    },
    scene("setup-driver-problem", "wizard", "드라이버 문제(문제 코드 52)", "setup-driver-problem", None),
    scene("setup-driver-declined", "wizard", "관리자 승인을 취소함", "setup-driver-declined", None),
    scene("setup-reboot-required", "wizard", "다시 시작해야 함", "setup-reboot-required", None),
    scene("setup-choose-output", "wizard", "출력 장치 고르기", "setup-choose-output", None),
    scene("setup-output-missing", "wizard", "저장된 출력 장치가 없음", "setup-output-missing", None),
    scene("setup-choose-output-empty", "wizard", "고를 출력 장치가 없음", "setup-choose-output-empty", None),

    scene("ready", "status", "꺼짐", "ready", Some(Status)),
    Scenario {
        steps: &[Click("outputs-toggle"), Shows("output-list")],
        ..scene("ready-outputs-open", "status", "출력 목록을 연 상태", "ready", Some(Status))
    },
    Scenario {
        shell: Shell::Hold,
        steps: &[Click("power"), Shows("power")],
        ..scene("ready-turning-on", "status", "켜는 중", "ready", Some(Status))
    },
    scene("ready-start-failed", "status", "켜지 못함(다시 시도)", "ready-start-failed", Some(Status)),
    scene("ready-output-renamed", "status", "출력 장치를 이름으로 다시 찾음", "ready-output-renamed", Some(Status)),
    scene("running", "status", "켜짐(입구 셋과 계측)", "running", Some(Status)),
    scene("running-reconnecting", "status", "출력에 다시 연결하는 중", "running-reconnecting", Some(Status)),
    scene("faulted", "status", "다시 연결하지 못해 멈춤", "faulted", Some(Status)),

    scene("ready-apps", "apps", "꺼짐, 주 차선에 앱 하나", "ready-apps", Some(Status)),
    Scenario {
        steps: &[Focus("capture-app-1")],
        pedal: Some(&[Click("capture-app-1"), Shows("capture-apps-1")]),
        ..scene("ready-apps-picker", "apps", "음악 차선의 앱 고르기(이펙터는 앱 이름 단추 줄)", "ready-apps", Some(Status))
    },
    scene("ready-apps-no-app", "apps", "받을 앱을 고르지 않고 켬", "ready-apps-no-app", Some(Status)),
    scene("ready-apps-not-running", "apps", "고른 앱이 실행 중이 아님", "ready-apps-not-running", Some(Status)),
    scene("running-apps", "apps", "켜짐, 앱의 소리를 받는 중(고르기 잠김)", "running-apps", Some(Status)),
    scene("running-apps-waiting", "apps", "받던 앱이 끝나 다시 실행되기를 기다림", "running-apps-waiting", Some(Status)),
    scene("running-apps-exclusive", "apps", "켜짐, 출력 장치를 독점으로 엶", "running-apps-exclusive", Some(Status)),
    scene("running-apps-exclusive-settings", "apps", "켜짐, 독점 켜짐(다음에 켤 때 바뀜)", "running-apps-exclusive", Some(Settings)),
    scene("ready-apps-settings", "apps", "설정: 입구, 버리는 출력, 독점 켜기, 커널 스트리밍 없음", "ready-apps", Some(Settings)),
    scene("running-apps-settings", "apps", "켜짐, 입구와 버리는 출력은 끈 뒤에 바꿈", "running-apps", Some(Settings)),

    scene("ready-profile", "profile", "스피커 2.0, 처음 상태", "ready", Some(Profile)),
    Scenario {
        steps: &[Click("profile-tab-headphones"), Shows("profile-headphones")],
        ..scene("ready-profile-headphones-tab", "profile", "헤드폰 탭, BRIR 없음", "ready", Some(Profile))
    },
    scene("ready-headphones-profile", "profile", "헤드폰 사용 중, 꺼짐", "ready-headphones", Some(Profile)),
    Scenario {
        steps: &[Click("profile-tab-speakers"), Shows("profile-speakers")],
        ..scene("ready-headphones-speakers-tab", "profile", "헤드폰 사용 중, 스피커 탭(7.1 배치가 남아 있음)", "ready-headphones", Some(Profile))
    },
    scene("ready-speakers-profile", "profile", "스피커, SECS 2R 보정", "ready-speakers", Some(Profile)),
    scene("ready-layout-unsupported", "profile", "스피커 7.1.4, 장치가 배치를 받지 않음", "ready-layout-unsupported", Some(Profile)),
    scene("running-speakers-profile", "profile", "켜짐, SECS 보정 객체 지도", "running-speakers", Some(Profile)),
    scene("ready-profile-file", "profile", "profile.toml이 정한 프로필", "ready-profile-file", Some(Profile)),
    scene("ready-brir-unreadable", "profile", "BRIR 세트를 읽지 못함", "ready-brir-unreadable", Some(Profile)),
    scene("running-profile", "profile", "켜짐, 헤드폰 객체 지도", "running", Some(Profile)),
    scene("faulted-profile", "profile", "멈춘 상태의 프로필", "faulted", Some(Profile)),
    scene("running-headphones-22-2", "profile", "켜짐, 22.2 배치 파일로 가져온 헤드폰(귀 아래 방향 셋, 귀 아래 객체)", "running-headphones-22-2", Some(Profile)),
    scene("ready-headphones-24-1-10", "profile", "헤드폰, 24.1.10 배치 파일(방향 34개), 꺼짐", "ready-headphones-24-1-10", Some(Profile)),
    scene("ready-speakers-30-2", "profile", "스피커 30.2 배치(채널 32개, 서브우퍼 둘)", "ready-speakers-30-2", Some(Profile)),

    scene("ready-upmix-default", "upmix", "업믹스, 처음 상태", "ready", Some(Upmix)),
    scene("ready-upmix", "upmix", "음악 엔드포인트에 VST 업믹서를 고름, 꺼짐", "ready-upmix", Some(Upmix)),
    scene("running-upmix", "upmix", "켜짐, VST 업믹서가 도는 중", "running-upmix", Some(Upmix)),
    scene("running-upmix-fallback", "upmix", "VST 업믹서가 응답하지 않아 원래 스테레오", "running-upmix-fallback", Some(Upmix)),
    scene("running-upmix-pass", "upmix", "PASS에 VST 업믹서, 2.0 비트스트림을 업믹스하는 중", "running-upmix-pass", Some(Upmix)),
    scene("running-upmix-native-surround", "upmix", "PASS의 5.1 비트스트림은 업믹스하지 않음", "running-upmix-native-surround", Some(Upmix)),
    Scenario {
        steps: &[Focus("upmix-info"), Shows("upmix-info-tip")],
        pedal: Some(&[Click("manual")]),
        ..scene("upmix-info-open", "upmix", "(i) 툴팁을 키보드 초점으로 연 상태(이펙터는 설명서 단추를 켠 상태)", "running-upmix-pass", Some(Upmix))
    },
    scene("ready-upmix-failed", "upmix", "세 번 멈춰 꺼짐", "ready-upmix-failed", Some(Upmix)),
    Scenario {
        steps: &[Click("profile-tab-headphones"), Shows("upmix-apply-headphones")],
        ..scene("ready-upmix-profile-headphones", "upmix", "프로필 헤드폰 탭의 '업믹스 적용' 켜짐", "ready-upmix", Some(Profile))
    },
    scene("ready-speakers-upmix-off", "upmix", "스피커에서 업믹스 적용 꺼짐", "ready-speakers-upmix-off", Some(Profile)),
    Scenario {
        size: (720, 480),
        ..scene("running-upmix-720x480", "upmix", "업믹스, 720×480", "running-upmix", Some(Upmix))
    },
    scene("running-upmix-fallback-status", "upmix", "상태 화면의 업믹스 줄, 원래 스테레오", "running-upmix-fallback", Some(Status)),
    scene("running-upmix-native-surround-status", "upmix", "상태 화면의 업믹스 줄, 모노·스테레오가 아니라 업믹스하지 않음", "running-upmix-native-surround", Some(Status)),

    scene("ready-silent-status", "status", "Windows에서 홈 시어터를 선택해 출력 하나에 소리가 오지 않음, 꺼짐", "ready-silent", Some(Status)),
    scene("running-silent-status", "status", "Windows에서 홈 시어터를 선택해 출력 둘에 소리가 오지 않음, 켜짐", "running-silent", Some(Status)),
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("running-silent-720x480", "status", "출력 둘에 소리가 오지 않음, 720×480", "running-silent", Some(Status))
    },

    scene("running-asio-status", "asio", "상태 화면의 ASIO 줄, DAW가 7.1.4로 연결됨", "running-asio", Some(Status)),
    scene("running-asio-clock-fault-status", "asio", "출력 장치 클럭이 멈춰 대체 클럭이 DAW를 구동함", "running-asio-clock-fault", Some(Status)),
    scene("running-asio-fault-status", "asio", "ASIO 입구를 시작하지 못함(이유는 엔진 문장 그대로)", "running-asio-fault", Some(Status)),
    scene("running-asio-settings", "asio", "설정의 ASIO 패널, 켜짐(7.1.4, 시스템 소리 12 dB 줄임)", "running-asio", Some(Settings)),
    scene("ready-asio-off-settings", "asio", "설정의 ASIO 패널, 꺼짐(배치와 슬라이더 잠김)", "ready-asio-off", Some(Settings)),
    scene("ready-asio-24-1-10-settings", "asio", "설정의 ASIO 패널, 24.1.10(35채널)을 고름", "ready-asio-24-1-10", Some(Settings)),
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("running-asio-720x480", "asio", "상태 화면의 ASIO 줄, 720×480", "running-asio", Some(Status))
    },

    scene("ready-settings", "settings", "설정(WASAPI 독점, 재생 중인 앱 둘, 업데이트 없음)", "ready", Some(Settings)),
    scene("ready-settings-kernel-streaming", "settings", "커널 스트리밍을 고름, 재생 중인 앱 없음", "ready-kernel-streaming", Some(Settings)),
    scene("running-settings", "settings", "켜짐, 출력 방식은 끈 뒤에 바꿈", "running", Some(Settings)),
    scene("ready-settings-routing-unavailable", "settings", "앱별 출력 장치를 정할 수 없는 Windows", "ready-routing-unavailable", Some(Settings)),
    Scenario {
        shell: Shell::UpdateReady,
        ..scene("ready-settings-update-ready", "settings", "받아 둔 업데이트가 있음, 로그인 때 시작", "ready", Some(Settings))
    },
    Scenario {
        shell: Shell::RefuseRecording,
        steps: &[Click("record"), Shows("error-band")],
        ..scene("ready-settings-record-refused", "settings", "거절된 의도의 띠(진단 녹음)", "ready", Some(Settings))
    },

    scene("quit", "quit", "종료한 뒤", "quit", None),

    Scenario {
        size: (960, 640),
        schemes: &[Scheme::Light],
        ..scene("running-960x640", "window", "상태, 960×640", "running", Some(Status))
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("running-720x480", "window", "상태, 720×480", "running", Some(Status))
    },
    Scenario {
        size: (960, 640),
        schemes: &[Scheme::Light],
        ..scene("running-profile-960x640", "window", "프로필, 960×640", "running", Some(Profile))
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("running-profile-720x480", "window", "프로필, 720×480", "running", Some(Profile))
    },
    scene("running-headphones-22-2-status", "window", "켜짐, 22.2 헤드폰의 상태 화면(지도가 있는 스킨)", "running-headphones-22-2", Some(Status)),
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("running-headphones-22-2-720x480", "window", "22.2 헤드폰 프로필, 720×480", "running-headphones-22-2", Some(Profile))
    },
    Scenario {
        size: (960, 640),
        schemes: &[Scheme::Light],
        ..scene("ready-headphones-24-1-10-960x640", "window", "24.1.10 헤드폰 프로필(방향 34개), 960×640", "ready-headphones-24-1-10", Some(Profile))
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("ready-headphones-24-1-10-720x480", "window", "24.1.10 헤드폰 프로필(방향 34개), 720×480", "ready-headphones-24-1-10", Some(Profile))
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("ready-speakers-30-2-720x480", "window", "스피커 30.2 배치, 720×480", "ready-speakers-30-2", Some(Profile))
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("ready-speakers-profile-720x480", "window", "스피커 보정 프로필, 720×480", "ready-speakers", Some(Profile))
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        steps: &[Focus("upmix-info"), Shows("upmix-info-tip")],
        pedal: Some(&[Click("manual")]),
        ..scene("upmix-info-open-720x480", "window", "업믹스 (i) 툴팁, 720×480", "running-upmix-pass", Some(Upmix))
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("ready-settings-720x480", "window", "설정, 720×480", "ready", Some(Settings))
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("setup-choose-output-720x480", "window", "출력 고르기, 720×480", "setup-choose-output", None)
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("setup-welcome-720x480", "window", "입구 고르기, 720×480", "setup-welcome", None)
    },
    Scenario {
        size: (720, 480),
        schemes: &[Scheme::Light],
        ..scene("running-apps-720x480", "window", "앱 소리 입구, 켜짐, 720×480", "running-apps", Some(Status))
    },

    Scenario {
        text: 150,
        schemes: &[Scheme::Light],
        ..scene("running-text-150", "window", "상태, Windows의 텍스트 크기 150%", "running", Some(Status))
    },
    Scenario {
        text: 225,
        schemes: &[Scheme::Light],
        ..scene("running-profile-text-225", "window", "프로필, Windows의 텍스트 크기 225%(이 창에는 178%까지 들어감)", "running", Some(Profile))
    },
    Scenario {
        text: 225,
        schemes: &[Scheme::Light],
        ..scene("ready-settings-text-225", "window", "설정, Windows의 텍스트 크기 225%(이 창에는 178%까지 들어감)", "ready", Some(Settings))
    },

    Scenario {
        only: Some(Skin::Pedal),
        steps: &[Click("manual")],
        ..scene("settings-manual-open", "settings", "이펙터의 설명서 단추를 켠 설정 면", "running", Some(Settings))
    },

    Scenario {
        only: Some(Skin::Playground),
        steps: &[Click("nav-upmix"), Shows("playground-beg")],
        ..scene("playground-beg", "playground", "PRO 기능을 쓴 뒤의 구걸 모달", "running", Some(Status))
    },
    Scenario {
        only: Some(Skin::Playground),
        steps: &[Click("nav-profile"), Shows("playground-yesno")],
        ..scene("playground-star", "playground", "스타를 조르는 모달", "ready", Some(Status))
    },
    Scenario {
        only: Some(Skin::Playground),
        steps: &[Click("nav-profile"), Shows("playground-yesno"), Click("playground-close"), Click("nav-settings"), Shows("playground-stars")],
        ..scene("playground-rating", "playground", "별점을 조르는 모달", "ready", Some(Status))
    },
    Scenario {
        steps: &[Choose("skin", "playground"), Shows("playground-warning")],
        skip: Some(Skin::Playground),
        pedal: Some(&[Click("skin-playground"), Shows("playground-warning")]),
        ..scene("playground-warning", "playground", "위험한 놀이터로 바꾸기 전의 경고", "running", Some(Settings))
    },
    Scenario {
        only: Some(Skin::Playground),
        steps: &[Choose("skin", "console"), Shows("playground-stay")],
        ..scene("playground-stay", "playground", "위험한 놀이터를 떠나려 할 때 붙잡는 모달", "running", Some(Settings))
    },
    Scenario {
        only: Some(Skin::Playground),
        steps: &[Choose("skin", "console"), Shows("playground-stay"), Click("playground-leave"), Shows("playground-offer")],
        ..scene("playground-offer", "playground", "그래도 떠나려 할 때 한 번 더 붙잡는 모달", "running", Some(Settings))
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fixture_in_both_languages_and_every_main_tab() {
        validate().unwrap();
        assert_eq!(LANGUAGES.map(language_id), ["ko", "en"]);
        assert_eq!(
            SKINS.map(skin_id),
            ["standard", "pedal", "console", "playground"]
        );
        assert!(SKINS.iter().all(|&skin| !skin_name(skin).is_empty()));
        assert_eq!(
            GROUPS.iter().map(|g| g.0).collect::<HashSet<_>>().len(),
            GROUPS.len()
        );
        let paths = shots().into_iter().map(Shot::path).collect::<HashSet<_>>();
        assert_eq!(paths.len(), shots().len());
        assert!(paths.contains("pedal/settings-manual-open.en.dark.png"));
        assert!(!paths.contains("standard/settings-manual-open.en.dark.png"));
        assert!(!paths.contains("playground/playground-warning.ko.light.png"));
        assert!(paths.contains("playground/playground-offer.ko.light.png"));
    }
}
