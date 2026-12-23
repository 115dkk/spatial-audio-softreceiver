// Generated from i18n/*.toml and i18n/playground/*.toml. Do not edit by hand.
// Regenerate with `SSR_I18N_BLESS=1 cargo test -p ssr-i18n`.

use core::fmt::Display;
use ssr_types::app::Language;

#[derive(Debug)]
pub struct Text {
    pub language: Language,
    pub names: Names,
    pub common: Common,
    #[doc = "ASIO 입력"]
    pub asio: &'static str,
    pub banner: Banner,
    pub bridge: Bridge,
    pub chain_error_kinds: ChainErrorKinds,
    pub codecs: Codecs,
    pub console: Console,
    pub endpoints: &'static [EndpointsItem],
    pub entrance: Entrance,
    pub facts: Facts,
    pub format: Format,
    pub gallery: Gallery,
    pub meters: Meters,
    pub nav: Nav,
    pub pedal: Pedal,
    pub profile: Profile,
    pub settings: Settings,
    pub skins: Skins,
    pub status: Status,
    pub unsupported: Unsupported,
    pub upmix: Upmix,
    pub wizard: Wizard,
}

#[derive(Debug)]
pub struct Names {
    #[doc = "공간 소프트리시버 가상 오디오 장치"]
    pub driver_device: &'static str,
    #[doc = "공간 소프트리시버 드라이버 디스크"]
    pub driver_disk: &'static str,
    #[doc = "공간 소프트리시버 가상 오디오 드라이버"]
    pub driver_service: &'static str,
    #[doc = "공간 소프트리시버"]
    pub endpoint_main: &'static str,
    #[doc = "공간 소프트리시버 음악"]
    pub endpoint_music: &'static str,
    #[doc = "공간 소프트리시버 PASS"]
    pub endpoint_pass: &'static str,
    #[doc = "공간 소프트리시버"]
    pub product: &'static str,
}

#[derive(Debug)]
pub struct Common {
    #[doc = "상태 폴더의 profile.toml이 우선합니다. 그 파일을 지우거나 고치십시오."]
    pub profile_file_takes_precedence: &'static str,
    #[doc = "켠 뒤에 시험용 신호를 재생할 수 있습니다."]
    pub test_after_enable: &'static str,
    #[doc = "끄기"]
    pub turn_off: &'static str,
    #[doc = "켜기"]
    pub turn_on: &'static str,
}

#[derive(Debug)]
pub struct Banner {
    #[doc = "출력 선택"]
    pub choose_output: &'static str,
    #[doc = "닫기"]
    pub dismiss: &'static str,
    #[doc = "오류"]
    pub error_label: &'static str,
    #[doc = "알림"]
    pub notes_label: &'static str,
    #[doc = "Windows를 다시 시작한 뒤 다시 확인하십시오."]
    pub reboot_hint: &'static str,
    #[doc = "다시 확인"]
    pub recheck: &'static str,
    #[doc = "다시 시도"]
    pub retry: &'static str,
}

#[derive(Debug)]
pub struct Bridge {
    #[doc = "앱이 보낸 상태를 화면이 읽지 못했습니다. 앱을 다시 시작해 보십시오. ({detail})"]
    pub bad_snapshot: fn(&dyn Display) -> String,
    #[doc = "앱과 연결하지 못했습니다: {detail}"]
    pub unreachable: fn(&dyn Display) -> String,
}

#[derive(Debug)]
pub struct ChainErrorKinds {
    #[doc = "잘못된 형식 기록"]
    pub bad_format_record: &'static str,
    #[doc = "길이가 틀린 기록"]
    pub bad_record_length: &'static str,
    #[doc = "잘못된 볼륨 기록"]
    pub bad_volume_record: &'static str,
    #[doc = "깨진 데이터"]
    pub corrupt_payload: &'static str,
    #[doc = "소리 변환이 늦어 처리하지 못한 데이터"]
    pub decoder_behind: &'static str,
    #[doc = "채널별 스피커 위치가 정해져 있지 않음"]
    pub missing_direct_layout: &'static str,
    #[doc = "형식을 모르는 데이터"]
    pub missing_format: &'static str,
    #[doc = "잘린 기록"]
    pub truncated_record: &'static str,
    #[doc = "지원하지 않는 코덱"]
    pub unsupported_codec: &'static str,
    #[doc = "지원하지 않는 형식"]
    pub unsupported_format: &'static str,
    #[doc = "바꿀 수 없는 표본율"]
    pub unsupported_scene_rate: &'static str,
    #[doc = "경로가 맞지 않는 데이터"]
    pub wrong_route: &'static str,
}

#[derive(Debug)]
pub struct Codecs {
    #[doc = "AC-3"]
    pub ac3: &'static str,
    #[doc = "DTS"]
    pub dts: &'static str,
    #[doc = "DTS-HD"]
    pub dts_hd: &'static str,
    #[doc = "DD+"]
    pub eac3: &'static str,
    #[doc = "DD+ JOC"]
    pub eac3_joc: &'static str,
    #[doc = "MAT 2.0"]
    pub mat20: &'static str,
    #[doc = "MAT 2.1"]
    pub mat21: &'static str,
    #[doc = "TrueHD"]
    pub true_hd: &'static str,
}

#[derive(Debug)]
pub struct Console {
    #[doc = "조절"]
    pub adjust: &'static str,
    #[doc = "전체 측정값"]
    pub all_metrics: &'static str,
    #[doc = "ASIO 입력 꺼짐"]
    pub asio_off: &'static str,
    #[doc = "DAW의 ASIO 출력"]
    pub asio_purpose: &'static str,
    #[doc = "엔진이 꺼져 있음"]
    pub basis_off: &'static str,
    #[doc = "엔진을 켠 뒤"]
    pub basis_since_on: &'static str,
    #[doc = "최근 측정 구간"]
    pub basis_window: &'static str,
    #[doc = "다른 명령 처리 중"]
    pub busy: &'static str,
    #[doc = "아래 오류를 확인하십시오."]
    pub check_below: &'static str,
    #[doc = "항목"]
    pub check_item: &'static str,
    #[doc = "지금"]
    pub check_now: &'static str,
    #[doc = "문제"]
    pub check_problem: &'static str,
    #[doc = "설정 점검"]
    pub check_title: &'static str,
    #[doc = "확인 결과"]
    pub check_value: &'static str,
    #[doc = "Windows 지원"]
    pub check_windows: &'static str,
    #[doc = "대체 클럭으로 구동 중"]
    pub clock_stand_in: &'static str,
    #[doc = "횟수"]
    pub col_counts: &'static str,
    #[doc = "끝"]
    pub col_end: &'static str,
    #[doc = "지속 시간"]
    pub col_length: &'static str,
    #[doc = "시작"]
    pub col_start: &'static str,
    #[doc = "컴퓨터"]
    pub computer: &'static str,
    #[doc = "연결됨"]
    pub connected: &'static str,
    #[doc = "복사했습니다"]
    pub copied: &'static str,
    #[doc = "복사"]
    pub copy: &'static str,
    #[doc = "경로 복사"]
    pub copy_path: &'static str,
    #[doc = "진단 정보 복사"]
    pub copy_report: &'static str,
    #[doc = "지금 열려 있는 화면입니다."]
    pub current: &'static str,
    #[doc = "디코드·업믹스"]
    pub decode: &'static str,
    #[doc = "지연"]
    pub delay: &'static str,
    #[doc = "출력 장치"]
    pub device: &'static str,
    #[doc = "방향 {n}개"]
    pub directions: fn(&dyn Display) -> String,
    #[doc = "버린 프레임"]
    pub dropped_frames: &'static str,
    #[doc = "{n}분"]
    pub duration_minutes: fn(&dyn Display) -> String,
    #[doc = "엔진"]
    pub engine: &'static str,
    #[doc = "처리 흐름"]
    pub flow_title: &'static str,
    #[doc = "프레임"]
    pub frames: &'static str,
    #[doc = "출력 음량"]
    pub gain: &'static str,
    #[doc = "일반"]
    pub general: &'static str,
    #[doc = "이동: {name}"]
    pub go_to: fn(&dyn Display) -> String,
    #[doc = "엔진 중단"]
    pub health_faulted: &'static str,
    #[doc = "엔진 정상 작동 중"]
    pub health_good: &'static str,
    #[doc = "상태 요약"]
    pub health_label: &'static str,
    #[doc = "출력 장치 선택 안 함"]
    pub health_no_output: &'static str,
    #[doc = "엔진 꺼짐"]
    pub health_off: &'static str,
    #[doc = "엔진 켜짐"]
    pub health_on: &'static str,
    #[doc = "켜면 {listen} 소리를 {device}에서 재생합니다."]
    pub health_plan: fn(&dyn Display, &dyn Display) -> String,
    #[doc = "{listen} 소리를 {device}에서 재생하고 있습니다."]
    pub health_playing: fn(&dyn Display, &dyn Display) -> String,
    #[doc = "출력 장치에 다시 연결 중"]
    pub health_reconnecting: &'static str,
    #[doc = "엔진 끄는 중"]
    pub health_turning_off: &'static str,
    #[doc = "엔진 켜는 중"]
    pub health_turning_on: &'static str,
    #[doc = "앱을 켠 뒤의 최근 90분을 1분 단위로 보입니다. 기록하지 못한 시간(앱을 켜기 전, PC가 잠든 동안)은 '기록 없음'으로 남고, 앱을 다시 시작하면 처음부터 다시 모읍니다."]
    pub history_basis: &'static str,
    #[doc = "아직 기록이 없습니다."]
    pub history_empty: &'static str,
    #[doc = "사용 중인 구성 요소가 모두 정상입니다"]
    pub history_good: &'static str,
    #[doc = "사용 중인 구성 요소가 없습니다."]
    pub history_idle: &'static str,
    #[doc = "가동 기록"]
    pub history_title: &'static str,
    #[doc = "복구됨"]
    pub incident_closed: &'static str,
    #[doc = "진행 중"]
    pub incident_open: &'static str,
    #[doc = "장애"]
    pub incident_part: &'static str,
    #[doc = "최근 90분의 기록에 장애가 없습니다."]
    pub incidents_none: &'static str,
    #[doc = "지난 장애"]
    pub incidents_title: &'static str,
    #[doc = "{entrance}의 소리를 재생하지 못합니다."]
    pub issue_unsupported: fn(&dyn Display) -> String,
    #[doc = "오류 {n}건"]
    pub issues: fn(&dyn Display) -> String,
    #[doc = "주요 측정값"]
    pub kpi_title: &'static str,
    #[doc = "커널 스트리밍을 사용하지 못한 이유"]
    pub ks_fallback: &'static str,
    #[doc = "늦은 재동기화"]
    pub late_resyncs: &'static str,
    #[doc = "업데이트와 진단"]
    pub maintenance: &'static str,
    #[doc = "메뉴"]
    pub menu: &'static str,
    #[doc = "측정 항목"]
    pub metric: &'static str,
    #[doc = "엔진이 꺼져 있어 측정값이 없습니다."]
    pub metrics_off: &'static str,
    #[doc = "불안정"]
    pub minute_degraded: &'static str,
    #[doc = "중단"]
    pub minute_down: &'static str,
    #[doc = "정상"]
    pub minute_good: &'static str,
    #[doc = "사용 안 함"]
    pub minute_idle: &'static str,
    #[doc = "기록 없음"]
    pub minute_no_record: &'static str,
    #[doc = "{n}분 전"]
    pub minutes_ago: fn(&dyn Display) -> String,
    #[doc = "그 밖에 확인할 것이 {n}건 있습니다."]
    pub more_issues: fn(&dyn Display) -> String,
    #[doc = "재생 안 됨"]
    pub not_played: &'static str,
    #[doc = "출력 장치 {n}개를 찾았습니다"]
    pub outputs_found: fn(&dyn Display) -> String,
    #[doc = "개요"]
    pub overview: &'static str,
    #[doc = "맞는 명령이 없습니다."]
    pub palette_empty: &'static str,
    #[doc = "↑↓ 선택 · Enter 실행 · Esc 닫기"]
    pub palette_hint: &'static str,
    #[doc = "명령 이름"]
    pub palette_input: &'static str,
    #[doc = "명령 찾기"]
    pub palette_open: &'static str,
    #[doc = "명령 팔레트"]
    pub palette_title: &'static str,
    #[doc = "가상 장치 드라이버"]
    pub part_driver: &'static str,
    #[doc = "가상 장치 드라이버 (앱 소리 입력에서 사용 안 함)"]
    pub part_driver_unused: &'static str,
    #[doc = "플러그인 호스트"]
    pub part_plugins: &'static str,
    #[doc = "{part} {state}"]
    pub part_state: fn(&dyn Display, &dyn Display) -> String,
    #[doc = "프로필 이름"]
    pub profile_name: &'static str,
    #[doc = "용도"]
    pub purpose: &'static str,
    #[doc = "끊김 {underruns}회, 출력 복구 {recoveries}회."]
    pub readout_counts: fn(&dyn Display, &dyn Display) -> String,
    #[doc = "막대에 포인터를 올리면 그 1분의 기록이 보입니다. 키보드에서는 Tab으로 줄을 선택하고 좌우 화살표로 시간을 옮깁니다."]
    pub readout_hint: &'static str,
    #[doc = "{at}, {part} {state}."]
    pub readout_state: fn(&dyn Display, &dyn Display, &dyn Display) -> String,
    #[doc = "수신 중"]
    pub receiving: &'static str,
    #[doc = "다시 연결 시도"]
    pub reconnect_attempts: &'static str,
    #[doc = "다시 연결"]
    pub reconnects: &'static str,
    #[doc = "출력 복구 {n}회"]
    pub recoveries: fn(&dyn Display) -> String,
    #[doc = "렌더링"]
    pub render: &'static str,
    #[doc = "기본 장치 역할"]
    pub roles: &'static str,
    #[doc = "설정 안 됨"]
    pub roles_no: &'static str,
    #[doc = "설정됨"]
    pub roles_yes: &'static str,
    #[doc = "{part}, 현재 {state}, 가동률 {uptime}, 불안정 {degraded}분, 중단 {down}분. 좌우 화살표로 확인할 시간을 선택하십시오."]
    #[allow(clippy::type_complexity)]
    pub row_label:
        fn(&dyn Display, &dyn Display, &dyn Display, &dyn Display, &dyn Display) -> String,
    #[doc = "이 화면의 구역"]
    pub sections_label: &'static str,
    #[doc = "드라이버가 설치되지 않았습니다."]
    pub setup_driver: &'static str,
    #[doc = "드라이버에 문제가 있습니다."]
    pub setup_driver_problem: &'static str,
    #[doc = "초기 설정이 필요합니다."]
    pub setup_welcome: &'static str,
    #[doc = "소리를 받기 전에 아래 항목을 확인하고 설정하십시오."]
    pub setup_welcome_detail: &'static str,
    #[doc = "{page} 보기"]
    pub show: fn(&dyn Display) -> String,
    #[doc = "본문으로 건너뛰기"]
    pub skip: &'static str,
    #[doc = "지금 할 일"]
    pub step_title: &'static str,
    #[doc = "최근 60초"]
    pub trace_label: &'static str,
    #[doc = "이 화면을 연 뒤의 최근 60초입니다. 엔진을 끄거나 화면을 다시 불러오면 처음부터 다시 그립니다."]
    pub trace_note: &'static str,
    #[doc = "입력을 알 수 없는 소리 처리 오류"]
    pub unattributed_errors: &'static str,
    #[doc = "단위"]
    pub unit: &'static str,
    #[doc = "업데이트 받음"]
    pub update_ready: &'static str,
    #[doc = "입력별 업믹서"]
    pub upmix_all: &'static str,
    #[doc = "출력 채널"]
    pub upmix_outputs: &'static str,
    #[doc = "가동률"]
    pub uptime: &'static str,
    #[doc = "값"]
    pub value: &'static str,
    #[doc = "버전 {version}"]
    pub version: fn(&dyn Display) -> String,
    #[doc = "대기"]
    pub waiting: &'static str,
}

#[derive(Debug)]
pub struct EndpointsItem {
    #[doc = "게임과 일반 앱"]
    pub purpose: &'static str,
}

#[derive(Debug)]
pub struct Entrance {
    #[doc = "앱 소리 입력"]
    pub app_sound: &'static str,
    #[doc = "Windows 빌드 {build} 이상이 필요합니다."]
    pub app_sound_build: fn(&dyn Display) -> String,
    #[doc = "버리는 출력은 듣지 않는 장치입니다. 앱의 원래 소리를 이곳으로 보내 두 번 들리지 않게 합니다. 사용하지 않는 HDMI 출력이나 가상 케이블이 하나 더 필요합니다."]
    pub app_sound_discard: &'static str,
    #[doc = "선택한 앱 하나나 둘의 소리만 PCM으로 받습니다. 드라이버는 설치하지 않습니다."]
    pub app_sound_gets: &'static str,
    #[doc = "소리를 받을 앱"]
    pub apps_title: &'static str,
    #[doc = "앱 선택"]
    pub choose_app: &'static str,
    #[doc = "앱 소리 입력으로 시작"]
    pub choose_app_sound: &'static str,
    #[doc = "드라이버 입력으로 시작"]
    pub choose_driver: &'static str,
    #[doc = "받던 앱을 먼저 종료하면 이 프로그램을 꺼도 그 앱의 출력은 버리는 출력으로 남습니다. 이 프로그램이 열린 상태에서 그 앱을 다시 실행할 때까지 그대로입니다."]
    pub closed_app: &'static str,
    #[doc = "버리는 출력"]
    pub discard: &'static str,
    #[doc = "앱의 원래 소리를 보내 두 번 들리지 않게 합니다. 듣지 않는 장치를 선택하십시오."]
    pub discard_hint: &'static str,
    #[doc = "드라이버 입력"]
    pub driver: &'static str,
    #[doc = "Windows가 재생하는 모든 소리를 받습니다. 공간음향 객체와 비트스트림도 받습니다."]
    pub driver_gets: &'static str,
    #[doc = "가상 오디오 장치 드라이버를 설치합니다. 시험서명 모드를 켜고 보안 부팅을 꺼야 합니다. 설치할 때 Windows가 관리자 권한을 한 번 묻습니다."]
    pub driver_needs: &'static str,
    #[doc = "드라이버 입력에서만 사용합니다."]
    pub driver_only: &'static str,
    #[doc = "출력 장치 독점 사용"]
    pub exclusive: &'static str,
    #[doc = "켜면 지연이 줄어듭니다. 켜 둔 동안 같은 출력 장치로 재생하는 다른 앱의 소리는 나지 않습니다. 기본은 꺼짐입니다."]
    pub exclusive_hint: &'static str,
    #[doc = "출력 장치를 다른 앱과 함께 사용합니다(기본값). 켜면 지연이 줄어듭니다."]
    pub exclusive_off: &'static str,
    #[doc = "지연이 줄어듭니다. 켜 둔 동안 같은 출력 장치로 재생하는 다른 앱의 소리는 나지 않습니다."]
    pub exclusive_on: &'static str,
    #[doc = "바꾼 설정은 다음에 소리 처리를 켤 때 적용됩니다."]
    pub exclusive_when: &'static str,
    #[doc = "받는 소리"]
    pub gets: &'static str,
    #[doc = "입력 방식"]
    pub label: &'static str,
    #[doc = "입력"]
    pub lane: &'static str,
    pub lanes: &'static [&'static str],
    #[doc = "필요한 것"]
    pub needs: &'static str,
    #[doc = "버리는 출력 선택 안 함"]
    pub no_discard: &'static str,
    #[doc = "수신 중"]
    pub state_capturing: &'static str,
    #[doc = "실행 안 함"]
    pub state_not_running: &'static str,
    #[doc = "실행 중"]
    pub state_running: &'static str,
    #[doc = "소리 대기 중"]
    pub state_waiting: &'static str,
    #[doc = "사용할 수 없음"]
    pub unavailable: &'static str,
    #[doc = "일반 오디오 출력 (기본)"]
    pub wasapi: &'static str,
}

#[derive(Debug)]
pub struct Facts {
    #[doc = "PC 종류"]
    pub arch: &'static str,
    pub arch_names: FactsArchNames,
    #[doc = "컴퓨터 이름"]
    pub computer_name: &'static str,
    #[doc = "알 수 없음"]
    pub computer_name_unknown: &'static str,
    #[doc = "설치됨"]
    pub driver_installed: &'static str,
    #[doc = "설치 안 됨"]
    pub driver_not_installed: &'static str,
    #[doc = "다시 시작해야 설치가 끝남"]
    pub driver_reboot_required: &'static str,
    #[doc = "상태"]
    pub driver_state: &'static str,
    #[doc = "독점 정책"]
    pub exclusive_policy: &'static str,
    #[doc = "꺼짐"]
    pub off: &'static str,
    #[doc = "켜짐"]
    pub on: &'static str,
    #[doc = "Windows 빌드"]
    pub os_build: &'static str,
    pub policy_names: FactsPolicyNames,
    #[doc = "문제 코드"]
    pub problem_code: &'static str,
    #[doc = "없음"]
    pub problem_none: &'static str,
    #[doc = "Secure Boot"]
    pub secure_boot: &'static str,
    pub secure_boot_names: FactsSecureBootNames,
    #[doc = "서비스"]
    pub service: &'static str,
    #[doc = "실행 중"]
    pub service_running: &'static str,
    #[doc = "멈춤"]
    pub service_stopped: &'static str,
    #[doc = "시험서명 모드"]
    pub test_signing: &'static str,
}

#[derive(Debug)]
pub struct FactsArchNames {
    #[doc = "ARM64"]
    pub arm64: &'static str,
    #[doc = "기타"]
    pub other: &'static str,
    #[doc = "x64"]
    pub x64: &'static str,
}

#[derive(Debug)]
pub struct FactsPolicyNames {
    #[doc = "적용됨"]
    pub applied: &'static str,
    #[doc = "빠짐"]
    pub missing: &'static str,
    #[doc = "아직 모름"]
    pub unknown: &'static str,
}

#[derive(Debug)]
pub struct FactsSecureBootNames {
    #[doc = "꺼짐"]
    pub disabled: &'static str,
    #[doc = "켜짐"]
    pub enabled: &'static str,
    #[doc = "없음(레거시 BIOS)"]
    pub unsupported: &'static str,
}

#[derive(Debug)]
pub struct Format {
    #[doc = "{n}채널"]
    pub channels: fn(&dyn Display) -> String,
    #[doc = "전송"]
    pub container: &'static str,
    #[doc = "직접 출력"]
    pub direct: &'static str,
    #[doc = "알 수 없는 코덱 {code}"]
    pub other_codec: fn(&dyn Display) -> String,
    #[doc = "PCM"]
    pub pcm: &'static str,
}

#[derive(Debug)]
pub struct Gallery {
    #[doc = "화면 갤러리"]
    pub title: &'static str,
}

#[derive(Debug)]
pub struct Meters {
    #[doc = "ASRC"]
    pub asrc: &'static str,
    #[doc = "바이트"]
    pub bytes: &'static str,
    #[doc = "클럭"]
    pub clock: &'static str,
    #[doc = "소리 변환 지연으로 건너뛴 횟수"]
    pub decode_refused: &'static str,
    #[doc = "독점"]
    pub exclusive: &'static str,
    #[doc = "공유로 대체됨"]
    pub fell_back: &'static str,
    #[doc = "공유로 대체됨, 믹스 {mix}채널"]
    pub fell_back_mix: fn(&dyn Display) -> String,
    #[doc = "커널 스트리밍"]
    pub kernel_streaming: &'static str,
    #[doc = "독점 (커널 스트리밍이 열리지 않음)"]
    pub ks_fell_back: &'static str,
    #[doc = "지연 (중앙값)"]
    pub latency_p50: &'static str,
    #[doc = "지연 (99%가 이 값 이하)"]
    pub latency_p99: &'static str,
    #[doc = "손실 바이트"]
    pub lost_bytes: &'static str,
    #[doc = "ms"]
    pub ms: &'static str,
    #[doc = "출력 형식"]
    pub output: &'static str,
    #[doc = "출력 모드"]
    pub output_mode: &'static str,
    #[doc = "출력 재시작"]
    pub output_restarts: &'static str,
    #[doc = "ppm"]
    pub ppm: &'static str,
    #[doc = "재생 대기 분량 (최솟값)"]
    pub ring_level: &'static str,
    #[doc = "공유"]
    pub shared: &'static str,
    #[doc = "입력 번호가 범위를 벗어난 기록"]
    pub skipped_records: &'static str,
    #[doc = "회"]
    pub times: &'static str,
    #[doc = "트림"]
    pub trim: &'static str,
    #[doc = "끊김"]
    pub underruns: &'static str,
}

#[derive(Debug)]
pub struct Nav {
    #[doc = "화면 이동"]
    pub label: &'static str,
    #[doc = "프로필"]
    pub profile: &'static str,
    #[doc = "설정"]
    pub settings: &'static str,
    #[doc = "상태"]
    pub status: &'static str,
    #[doc = "업믹스"]
    pub upmix: &'static str,
}

#[derive(Debug)]
pub struct Pedal {
    #[doc = "BRIR"]
    pub brir_lamp: &'static str,
    #[doc = "채널"]
    pub channels_unit: &'static str,
    #[doc = "세부 측정값"]
    pub details: &'static str,
    #[doc = "출력 장치"]
    pub device: &'static str,
    #[doc = "볼륨 노브는 현재 출력의 음량을 조절합니다. 노브를 놓으면 적용합니다. 헤드폰과 스피커의 음량은 따로 저장합니다."]
    pub gain_body: &'static str,
    #[doc = "표시등"]
    pub indicators: &'static str,
    #[doc = "소리 없음"]
    pub lamp_idle: &'static str,
    #[doc = "소리 있음"]
    pub lamp_sound: &'static str,
    pub lamps: &'static [&'static str],
    #[doc = "잭 옆의 LED는 그 입력에 소리가 들어오면 밝게 켜집니다. 입력 형식만 있거나 ASIO가 대체 클럭으로 작동하면 흐리게 켜집니다."]
    pub lamps_hint: &'static str,
    #[doc = "입력 신호"]
    pub lamps_label: &'static str,
    #[doc = "잠금"]
    pub lock: &'static str,
    #[doc = "설명서"]
    pub manual: &'static str,
    #[doc = "위에서 본 평면도입니다. 위쪽은 앞, 가운데는 듣는 위치입니다. 소리가 나는 위치의 LED는 해당 입력의 색으로 켜집니다."]
    pub map_body: &'static str,
    #[doc = "방향 단추를 누르면 그 방향에서 시험용 신호를 재생합니다."]
    pub map_test: &'static str,
    #[doc = "옵션"]
    pub options: &'static str,
    #[doc = "전원"]
    pub power: &'static str,
    #[doc = "아래로 넘기기"]
    pub scroll_down: &'static str,
    #[doc = "위로 넘기기"]
    pub scroll_up: &'static str,
    #[doc = "켜면 재생할 장치"]
    pub standby_device: &'static str,
    #[doc = "업믹스"]
    pub upmix_lamp: &'static str,
}

#[derive(Debug)]
pub struct Profile {
    #[doc = "방위 {azimuth}°, 높이 {elevation}°"]
    pub angles: fn(&dyn Display, &dyn Display) -> String,
    #[doc = "적용 중"]
    pub applying: &'static str,
    #[doc = "BRIR 세트"]
    pub brir: &'static str,
    #[doc = "헤드폰에 사용할 BRIR 세트입니다. 방향별 WAV 폴더, hesuvi.wav, hrir.wav 또는 Impulcifer 3.x의 배치별 BRIR 파일을 선택하십시오."]
    pub brir_body: &'static str,
    #[doc = "BRIR 파일 선택"]
    pub brir_file: &'static str,
    #[doc = "BRIR 파일"]
    pub brir_file_dialog: &'static str,
    #[doc = "BRIR WAV"]
    pub brir_filter: &'static str,
    #[doc = "폴더 선택"]
    pub brir_folder: &'static str,
    #[doc = "BRIR 세트 폴더"]
    pub brir_folder_dialog: &'static str,
    #[doc = "채널"]
    pub channel: &'static str,
    #[doc = "출력 장치 채널"]
    pub channels_title: &'static str,
    #[doc = "SECS 2R이나 SECS 2에서 내보낸 CamillaDSP 설정 파일(.yml)을 선택하십시오. FIR WAV 파일은 보정 파일에 지정된 경로에 두십시오."]
    pub correction_body: &'static str,
    #[doc = "보정 지우기"]
    pub correction_clear: &'static str,
    #[doc = "SECS 2R 보정 파일"]
    pub correction_dialog: &'static str,
    #[doc = "파일"]
    pub correction_file: &'static str,
    #[doc = "CamillaDSP 설정"]
    pub correction_filter: &'static str,
    #[doc = "보정 파일 선택"]
    pub correction_import: &'static str,
    #[doc = "제목"]
    pub correction_name: &'static str,
    #[doc = "SECS 2R 보정"]
    pub correction_title: &'static str,
    #[doc = "profile.toml"]
    pub from_file_tag: &'static str,
    #[doc = "현재 출력의 소리 크기를 조절합니다. 헤드폰과 스피커의 설정은 따로 저장됩니다. 슬라이더를 놓으면 적용됩니다."]
    pub gain_body: &'static str,
    #[doc = "출력 음량 조절"]
    pub gain_label: &'static str,
    #[doc = "출력 음량 조절"]
    pub gain_title: &'static str,
    #[doc = "dB"]
    pub gain_unit: &'static str,
    #[doc = "출력이 켜져 있을 때 출력 종류나 설정을 바꾸면 적용하는 데 몇 초 걸릴 수 있습니다."]
    pub import_running: &'static str,
    #[doc = "가져오는 중"]
    pub importing: &'static str,
    #[doc = "사용 중"]
    pub in_use: &'static str,
    pub kind_names: ProfileKindNames,
    #[doc = "스피커 배치"]
    pub layout: &'static str,
    #[doc = "보정 파일에 지정된 배치와 출력 장치 채널을 사용합니다. 보정을 지우면 저장된 배치를 다시 사용합니다."]
    pub layout_by_correction: &'static str,
    #[doc = "profile.toml의 배치"]
    pub layout_from_file: &'static str,
    #[doc = "아래쪽"]
    pub legend_down: &'static str,
    #[doc = "수평"]
    pub legend_flat: &'static str,
    #[doc = "범례"]
    pub legend_label: &'static str,
    #[doc = "위쪽"]
    pub legend_up: &'static str,
    #[doc = "위에서 내려다본 그림입니다. 위쪽이 앞이고 가운데가 듣는 위치입니다. 원이 클수록 소리가 큽니다."]
    pub map_body: &'static str,
    #[doc = "지금 들리는 소리의 위치를 위에서 내려다본 그림"]
    pub map_label: &'static str,
    #[doc = "소리 위치 {n}곳"]
    pub map_objects_many: fn(&dyn Display) -> String,
    #[doc = "지금 들리는 소리가 없습니다."]
    pub map_objects_none: &'static str,
    #[doc = "소리 위치 1곳"]
    pub map_objects_one: &'static str,
    #[doc = "켜면 소리의 위치가 보입니다."]
    pub map_off: &'static str,
    #[doc = "소리 위치"]
    pub map_title: &'static str,
    #[doc = "이 프로필에는 방향이 없습니다."]
    pub no_directions: &'static str,
    #[doc = "없음"]
    pub none: &'static str,
    #[doc = "출력 종류"]
    pub output_title: &'static str,
    #[doc = "스피커"]
    pub speaker: &'static str,
    #[doc = "서브우퍼"]
    pub subwoofer: &'static str,
    #[doc = "변경 중"]
    pub switching: &'static str,
    #[doc = "한 방향에서만 시험용 신호를 재생해, 소리가 그 방향에서 들리는지 확인합니다."]
    pub test_body: &'static str,
    #[doc = "시험용 신호를 재생할 방향"]
    pub test_label: &'static str,
    #[doc = "방향별 시험용 신호"]
    pub test_title: &'static str,
    #[doc = "프로필"]
    pub title: &'static str,
    #[doc = "업믹스 적용"]
    pub upmix_apply: &'static str,
    #[doc = "업믹스 탭에서 입력마다 선택한 업믹서를 이 출력에 적용합니다. 끄면 소리를 지연 없이 들어온 그대로 재생하고, 플러그인은 종료하지 않고 준비된 상태로 둡니다."]
    pub upmix_apply_hint: &'static str,
    #[doc = "헤드폰 사용"]
    pub use_headphones: &'static str,
    #[doc = "스피커 사용"]
    pub use_speakers: &'static str,
    #[doc = "헤드폰 출력 사용 중"]
    pub using_headphones: &'static str,
    #[doc = "스피커 출력 사용 중"]
    pub using_speakers: &'static str,
}

#[derive(Debug)]
pub struct ProfileKindNames {
    #[doc = "헤드폰"]
    pub headphones: &'static str,
    #[doc = "스피커"]
    pub speakers: &'static str,
}

#[derive(Debug)]
pub struct Settings {
    #[doc = "ASIO 재생 중 시스템 소리 줄이기"]
    pub asio_attenuation: &'static str,
    #[doc = "DAW가 ASIO 입력을 사용하는 동안 시스템 소리를 이만큼 줄입니다. 60 dB에서는 음소거합니다. 슬라이더를 놓으면 적용됩니다."]
    pub asio_attenuation_hint: &'static str,
    #[doc = "DAW의 소리를 ASIO로 받기"]
    pub asio_enabled: &'static str,
    #[doc = "DAW의 오디오 장치 설정에서 ASIO 장치로 {device}를 선택하면, 공간 소프트리시버가 켜져 있는 동안 DAW의 소리를 시스템 소리와 함께 헤드폰이나 스피커로 재생합니다."]
    pub asio_hint: fn(&dyn Display) -> String,
    #[doc = "DAW 출력 배치"]
    pub asio_layout: &'static str,
    #[doc = "배치를 바꾸면 DAW 쪽 채널 수가 바뀌므로 DAW가 장치를 다시 엽니다."]
    pub asio_layout_hint: &'static str,
    #[doc = "샘플레이트는 지금 출력 장치의 샘플레이트만, 버퍼 크기는 64~2048프레임 가운데 2의 거듭제곱만 사용할 수 있습니다."]
    pub asio_limits: &'static str,
    #[doc = "DAW의 소리를 ASIO로 받지 않습니다."]
    pub asio_off: &'static str,
    #[doc = "로그인할 때 시작"]
    pub autostart: &'static str,
    #[doc = "Windows에 로그인하면 공간 소프트리시버를 함께 엽니다."]
    pub autostart_hint: &'static str,
    #[doc = "Windows에 로그인해도 공간 소프트리시버를 열지 않습니다."]
    pub autostart_off: &'static str,
    #[doc = "앱 안에서만 바꿀 수 있습니다."]
    pub autostart_unavailable: &'static str,
    #[doc = "진단"]
    pub diagnostics: &'static str,
    #[doc = "드라이버"]
    pub driver: &'static str,
    #[doc = "언어"]
    pub language: &'static str,
    #[doc = "자동 (Windows 설정)"]
    pub language_auto: &'static str,
    #[doc = "영어"]
    pub language_en: &'static str,
    #[doc = "자동은 Windows 표시 언어를 따릅니다. 바꾸면 화면과 알림이 바로 바뀝니다."]
    pub language_hint: &'static str,
    #[doc = "한국어"]
    pub language_ko: &'static str,
    #[doc = "출력 방식"]
    pub output_path: &'static str,
    #[doc = "커널 스트리밍을 사용하면 공간 소프트리시버가 켜져 있는 동안 출력 장치를 Windows 소리 설정에서 사용 안 함으로 두어 다른 앱이 그 장치를 선택하지 못하게 합니다. 끄거나 끝내면 장치를 다시 사용으로 돌려놓습니다. 이 방식으로 열리지 않는 장치는 WASAPI 독점으로 재생합니다."]
    pub output_path_hint: &'static str,
    #[doc = "WASAPI 독점 (기본)"]
    pub output_path_wasapi: &'static str,
    #[doc = "이 PC"]
    pub platform: &'static str,
    #[doc = "진단 기록 시작"]
    pub record: &'static str,
    #[doc = "드라이버가 보낸 데이터를 파일로 기록합니다. 문제를 알릴 때 이 파일을 첨부하십시오."]
    pub record_hint: &'static str,
    #[doc = "앱별 입력"]
    pub routing: &'static str,
    #[doc = "앱"]
    pub routing_app: &'static str,
    #[doc = "지금 재생 중인 앱"]
    pub routing_apps: &'static str,
    #[doc = "기본값"]
    pub routing_built_in: &'static str,
    #[doc = "기본값: {entrance}"]
    pub routing_built_in_was: fn(&dyn Display) -> String,
    #[doc = "앱을 알맞은 입력으로 보내기"]
    pub routing_enabled: &'static str,
    #[doc = "실행 파일"]
    pub routing_exe: &'static str,
    #[doc = "공간 소프트리시버가 켜져 있는 동안 입력을 정한 앱은 Windows의 앱별 출력 장치 설정으로 그 입력에 보냅니다. 입력을 정하지 않은 앱이 {pass}에서 재생되면 {main}로 옮깁니다."]
    pub routing_hint: fn(&dyn Display, &dyn Display) -> String,
    #[doc = "공간 소프트리시버가 설정함"]
    pub routing_moved: &'static str,
    #[doc = "지금 재생 중인 앱이 없습니다."]
    pub routing_no_apps: &'static str,
    #[doc = "따로 정하지 않음"]
    pub routing_no_rule: &'static str,
    #[doc = "현재 입력"]
    pub routing_now: &'static str,
    #[doc = "앱의 출력 장치는 변경하지 않습니다. 각 앱은 Windows에서 정한 출력 장치로 재생합니다."]
    pub routing_off: &'static str,
    #[doc = "다른 앱에 정해 둔 입력"]
    pub routing_others: &'static str,
    #[doc = "지우기"]
    pub routing_remove: &'static str,
    #[doc = "기본값으로 되돌리기"]
    pub routing_restore: &'static str,
    #[doc = "보낼 입력"]
    pub routing_rule: &'static str,
    #[doc = "시작"]
    pub startup: &'static str,
    #[doc = "설정"]
    pub title: &'static str,
    #[doc = "아직 확인하지 않음"]
    pub unknown: &'static str,
    #[doc = "업데이트"]
    pub update: &'static str,
    #[doc = "다시 시작해 적용"]
    pub update_apply: &'static str,
    #[doc = "지금 버전 {version}"]
    pub update_current: fn(&dyn Display) -> String,
    #[doc = "내려받은 업데이트가 없습니다. 여섯 시간마다 확인합니다."]
    pub update_none: &'static str,
    #[doc = "새 버전 {version}을 받았습니다. 다시 시작하면 적용됩니다."]
    pub update_ready: fn(&dyn Display) -> String,
    #[doc = "앱 안에서만 확인합니다."]
    pub update_unavailable: &'static str,
    #[doc = "아직 확인하지 않음"]
    pub update_unknown: &'static str,
}

#[derive(Debug)]
pub struct Skins {
    #[doc = "안전한 놀이터"]
    pub console: &'static str,
    #[doc = "화면 모양을 바꿔도 기능은 같습니다. 바꾸면 화면을 다시 불러옵니다."]
    pub hint: &'static str,
    #[doc = "화면 모양"]
    pub label: &'static str,
    #[doc = "이펙터"]
    pub pedal: &'static str,
    #[doc = "위험한 놀이터"]
    pub playground: &'static str,
    #[doc = "기본"]
    pub standard: &'static str,
}

#[derive(Debug)]
pub struct Status {
    #[doc = "버퍼 {frames}프레임 ({ms}\u{a0}ms)"]
    pub asio_buffer: fn(&dyn Display, &dyn Display) -> String,
    #[doc = "출력 장치의 클럭이 멈춰 대체 클럭이 DAW를 계속 구동하고 있습니다. 그동안 DAW의 소리는 재생하지 않습니다."]
    pub asio_clock_fault: &'static str,
    #[doc = "시작하지 못함"]
    pub asio_failed: &'static str,
    #[doc = "끊김 {n}회"]
    pub asio_underruns: fn(&dyn Display) -> String,
    #[doc = "DAW 연결 대기 중"]
    pub asio_waiting: &'static str,
    #[doc = "소리 처리 오류"]
    pub chain_errors: &'static str,
    #[doc = "없음"]
    pub chain_errors_none: &'static str,
    #[doc = "변경"]
    pub change: &'static str,
    #[doc = "선택"]
    pub choose: &'static str,
    #[doc = "닫기"]
    pub close_outputs: &'static str,
    #[doc = "현재 출력"]
    pub current_output: &'static str,
    #[doc = "자세히"]
    pub details: &'static str,
    #[doc = "꺼짐"]
    pub engine_off: &'static str,
    #[doc = "입력"]
    pub entrances: &'static str,
    #[doc = "형식 변경 번호"]
    pub epoch: &'static str,
    #[doc = "형식이 바뀔 때마다 1씩 오르는 번호"]
    pub epoch_hint: &'static str,
    #[doc = "안정성"]
    pub health: &'static str,
    #[doc = "끊김 없음"]
    pub health_clean: &'static str,
    #[doc = "지연"]
    pub latency: &'static str,
    #[doc = "측정값"]
    pub meters: &'static str,
    #[doc = "음소거"]
    pub muted: &'static str,
    #[doc = "입력 없음"]
    pub no_input: &'static str,
    #[doc = "출력 선택 안 함"]
    pub no_output: &'static str,
    #[doc = "꺼짐"]
    pub off: &'static str,
    #[doc = "켜짐"]
    pub on: &'static str,
    #[doc = "출력"]
    pub output: &'static str,
    #[doc = "출력 설정"]
    pub output_settings: &'static str,
    #[doc = "끄는 중"]
    pub power_turning_off: &'static str,
    #[doc = "켜는 중"]
    pub power_turning_on: &'static str,
    #[doc = "다시 연결 중"]
    pub reconnecting: &'static str,
    #[doc = "공간 소프트리시버가 Windows의 기본 오디오 장치로 설정되어 있습니다."]
    pub roles_taken: &'static str,
    #[doc = "상태"]
    pub state_label: &'static str,
    #[doc = "멈춤"]
    pub stopped: &'static str,
    #[doc = "상태"]
    pub title: &'static str,
    #[doc = "업믹스: {name}"]
    pub upmix: fn(&dyn Display) -> String,
    #[doc = "업믹스: {name}, 원래 스테레오를 재생"]
    pub upmix_fallback: fn(&dyn Display) -> String,
    #[doc = "볼륨"]
    pub volume: &'static str,
}

#[derive(Debug)]
pub struct Unsupported {
    #[doc = "이 채널 수에 맞는 스피커 위치가 정해져 있지 않습니다."]
    pub direct_layout: &'static str,
    #[doc = "지원하지 않는 형식입니다."]
    pub format: &'static str,
    #[doc = "48 kHz로 바꿀 수 없는 표본율입니다."]
    pub source_rate: &'static str,
}

#[derive(Debug)]
pub struct Upmix {
    #[doc = "현재 출력에는 적용하지 않음"]
    pub bypass_kind_off: &'static str,
    #[doc = "모노·스테레오가 아니라 업믹스하지 않음"]
    pub bypass_native_surround: &'static str,
    #[doc = "새 표본율에 맞추는 중"]
    pub bypass_rate_change: &'static str,
    #[doc = "업믹서"]
    pub choice_label: &'static str,
    #[doc = "기본값"]
    pub default_note: &'static str,
    #[doc = "업믹스하면 이 입력의 소리가 약 {ms}\u{a0}ms 늦어집니다."]
    pub delay_hint: fn(&dyn Display) -> String,
    #[doc = "편집기는 업믹서가 실행 중일 때 열 수 있습니다."]
    pub editor_hint: &'static str,
    #[doc = "VST 3 또는 VST 2 플러그인 파일"]
    pub file_dialog: &'static str,
    #[doc = "VST 플러그인"]
    pub file_filter: &'static str,
    #[doc = "앱 자체 업믹서"]
    pub first_party: &'static str,
    #[doc = "앱에 포함될 업믹서입니다."]
    pub first_party_body: &'static str,
    #[doc = "개발이 끝나면 기본값이 됩니다."]
    pub first_party_hint: &'static str,
    #[doc = "VST 3 묶음 폴더"]
    pub folder_dialog: &'static str,
    pub format_names: UpmixFormatNames,
    #[doc = "업믹스 대상"]
    pub info_label: &'static str,
    #[doc = "업믹스는 모노와 스테레오에만 적용합니다."]
    pub info_tip: &'static str,
    #[doc = "업믹스는 소리를 여러 채널로 넓혀 현재 사용하는 헤드폰(BRIR)이나 스피커로 들려줍니다. 업믹서는 입력마다 선택합니다."]
    pub intro: &'static str,
    #[doc = "지연 {ms}\u{a0}ms"]
    pub latency: fn(&dyn Display) -> String,
    #[doc = "플러그인 선택 안 함"]
    pub no_plugin: &'static str,
    #[doc = "미구현"]
    pub not_built: &'static str,
    #[doc = "업믹스 안 함"]
    pub off: &'static str,
    #[doc = "스테레오를 그대로 재생합니다."]
    pub off_body: &'static str,
    #[doc = "편집기 열기"]
    pub open_editor: &'static str,
    #[doc = "여는 중"]
    pub opening: &'static str,
    #[doc = "출력 {names}"]
    pub outputs: fn(&dyn Display) -> String,
    #[doc = "플러그인 파일 선택"]
    pub pick_file: &'static str,
    #[doc = "VST 3 묶음 폴더 선택"]
    pub pick_folder: &'static str,
    #[doc = "VST 업믹서"]
    pub plugin: &'static str,
    #[doc = "가지고 있는 VST 3이나 VST 2 업믹서 플러그인을 앱과 분리해 실행합니다."]
    pub plugin_body: &'static str,
    #[doc = "형식"]
    pub plugin_format: &'static str,
    #[doc = "입력"]
    pub plugin_inputs: &'static str,
    #[doc = "이름"]
    pub plugin_name: &'static str,
    #[doc = "경로"]
    pub plugin_path: &'static str,
    #[doc = "플러그인"]
    pub plugin_title: &'static str,
    #[doc = "제작사"]
    pub plugin_vendor: &'static str,
    #[doc = "플러그인 확인 중"]
    pub scanning: &'static str,
    #[doc = "켜면 시작"]
    pub state_after_enable: &'static str,
    #[doc = "플러그인이 응답하지 않아 원래 스테레오를 재생합니다."]
    pub state_fallback: &'static str,
    #[doc = "꺼짐"]
    pub state_off: &'static str,
    #[doc = "실행 중"]
    pub state_running: &'static str,
    #[doc = "시작 중"]
    pub state_starting: &'static str,
    #[doc = "업믹스"]
    pub title: &'static str,
}

#[derive(Debug)]
pub struct UpmixFormatNames {
    #[doc = "VST 2"]
    pub vst2: &'static str,
    #[doc = "VST 3"]
    pub vst3: &'static str,
}

#[derive(Debug)]
pub struct Wizard {
    pub app_steps: &'static [&'static str],
    #[doc = "드라이버 입력을 선택하면 이 PC에서 사용할 수 있는지 확인합니다. 아래는 이 PC의 정보입니다."]
    pub app_unsupported_body: &'static str,
    #[doc = "앱 소리 입력을 사용할 수 없습니다"]
    pub app_unsupported_title: &'static str,
    #[doc = "버리는 출력에는 앱의 원래 소리를 보내 두 번 들리지 않게 합니다. 사용하지 않는 HDMI 출력이나 가상 케이블처럼 듣지 않는 장치를 선택하십시오. 앞서 선택한 출력 장치는 목록에서 뺐습니다."]
    pub discard_body: &'static str,
    #[doc = "버리는 출력을 선택하십시오"]
    pub discard_title: &'static str,
    #[doc = "버리는 출력 후보"]
    pub discards_label: &'static str,
    #[doc = "누르면 Windows가 관리자 권한을 묻는 창을 띄웁니다. 승인해야 설치가 진행됩니다."]
    pub driver_admin_hint: &'static str,
    #[doc = "게임과 음악 앱이 소리를 보낼 가상 오디오 장치 셋을 만듭니다. 설치가 끝나면 Windows 소리 설정에 아래 이름으로 나타납니다."]
    pub driver_body: &'static str,
    #[doc = "드라이버 설치"]
    pub driver_install: &'static str,
    #[doc = "설치 중"]
    pub driver_installing: &'static str,
    #[doc = "다시 설치"]
    pub driver_reinstall: &'static str,
    #[doc = "드라이버를 설치합니다"]
    pub driver_title: &'static str,
    #[doc = "처음 설정"]
    pub heading: &'static str,
    #[doc = "사용할 수 있는 출력 장치가 없습니다. 장치를 꽂고 다시 확인하십시오."]
    pub no_outputs: &'static str,
    #[doc = "공간 소프트리시버가 처리한 소리를 이 장치로 보냅니다. 헤드폰을 꽂은 장치, 스피커, AV 리시버 가운데 하나를 선택하십시오."]
    pub output_body: &'static str,
    #[doc = "소리를 출력할 장치를 선택하십시오"]
    pub output_title: &'static str,
    #[doc = "출력 장치"]
    pub outputs_label: &'static str,
    #[doc = "소리 처리를 멈췄습니다. 기본 오디오 장치를 바꿨다면 원래 장치로 되돌렸습니다."]
    pub quit_body: &'static str,
    #[doc = "공간 소프트리시버를 끝냈습니다"]
    pub quit_title: &'static str,
    #[doc = "열려 있는 작업을 저장한 뒤 Windows를 다시 시작하십시오. 다시 시작한 뒤 이 앱을 열어 설정을 이어 가십시오. 이미 다시 시작했다면 다시 확인을 누르십시오."]
    pub reboot_body: &'static str,
    #[doc = "Windows를 다시 시작해야 합니다"]
    pub reboot_title: &'static str,
    #[doc = "마침"]
    pub step_done: &'static str,
    pub steps: &'static [&'static str],
    #[doc = "설정 단계"]
    pub steps_label: &'static str,
    #[doc = "앱 소리 입력으로 변경"]
    pub switch_to_app_sound: &'static str,
    #[doc = "드라이버 입력으로 변경"]
    pub switch_to_driver: &'static str,
    #[doc = "시험서명 드라이버는 Windows의 시험서명 모드에서만 설치됩니다. 모드를 켜고 Windows를 다시 시작한 뒤 이 앱을 다시 열어 확인하십시오."]
    pub test_signing_body: &'static str,
    #[doc = "앱 소리 입력은 시험서명 모드 없이 선택한 앱의 소리만 받습니다."]
    pub test_signing_other: &'static str,
    #[doc = "시험서명 모드를 켜야 합니다"]
    pub test_signing_title: &'static str,
    #[doc = "이 PC에는 공간 소프트리시버를 설치할 수 없습니다. 아래는 이 PC에서 읽은 값입니다."]
    pub unsupported_body: &'static str,
    #[doc = "이 PC에서는 사용할 수 없습니다"]
    pub unsupported_title: &'static str,
    #[doc = "이 출력 사용"]
    pub use_output: &'static str,
    pub welcome_body: &'static [&'static str],
    #[doc = "공간 소프트리시버를 설정합니다"]
    pub welcome_title: &'static str,
}

pub static KO: Text = Text {
    language: Language::Ko,
    names: Names {
        driver_device: "공간 소프트리시버 가상 오디오 장치",
        driver_disk: "공간 소프트리시버 드라이버 디스크",
        driver_service: "공간 소프트리시버 가상 오디오 드라이버",
        endpoint_main: "공간 소프트리시버",
        endpoint_music: "공간 소프트리시버 음악",
        endpoint_pass: "공간 소프트리시버 PASS",
        product: "공간 소프트리시버",
    },
    common: Common {
        profile_file_takes_precedence: "상태 폴더의 profile.toml이 우선합니다. 그 파일을 지우거나 고치십시오.",
        test_after_enable: "켠 뒤에 시험용 신호를 재생할 수 있습니다.",
        turn_off: "끄기",
        turn_on: "켜기",
    },
    asio: "ASIO 입력",
    banner: Banner {
        choose_output: "출력 선택",
        dismiss: "닫기",
        error_label: "오류",
        notes_label: "알림",
        reboot_hint: "Windows를 다시 시작한 뒤 다시 확인하십시오.",
        recheck: "다시 확인",
        retry: "다시 시도",
    },
    bridge: Bridge {
        bad_snapshot: |detail| {
            format!(
                "앱이 보낸 상태를 화면이 읽지 못했습니다. 앱을 다시 시작해 보십시오. ({detail})"
            )
        },
        unreachable: |detail| format!("앱과 연결하지 못했습니다: {detail}"),
    },
    chain_error_kinds: ChainErrorKinds {
        bad_format_record: "잘못된 형식 기록",
        bad_record_length: "길이가 틀린 기록",
        bad_volume_record: "잘못된 볼륨 기록",
        corrupt_payload: "깨진 데이터",
        decoder_behind: "소리 변환이 늦어 처리하지 못한 데이터",
        missing_direct_layout: "채널별 스피커 위치가 정해져 있지 않음",
        missing_format: "형식을 모르는 데이터",
        truncated_record: "잘린 기록",
        unsupported_codec: "지원하지 않는 코덱",
        unsupported_format: "지원하지 않는 형식",
        unsupported_scene_rate: "바꿀 수 없는 표본율",
        wrong_route: "경로가 맞지 않는 데이터",
    },
    codecs: Codecs {
        ac3: "AC-3",
        dts: "DTS",
        dts_hd: "DTS-HD",
        eac3: "DD+",
        eac3_joc: "DD+ JOC",
        mat20: "MAT 2.0",
        mat21: "MAT 2.1",
        true_hd: "TrueHD",
    },
    console: Console {
        adjust: "조절",
        all_metrics: "전체 측정값",
        asio_off: "ASIO 입력 꺼짐",
        asio_purpose: "DAW의 ASIO 출력",
        basis_off: "엔진이 꺼져 있음",
        basis_since_on: "엔진을 켠 뒤",
        basis_window: "최근 측정 구간",
        busy: "다른 명령 처리 중",
        check_below: "아래 오류를 확인하십시오.",
        check_item: "항목",
        check_now: "지금",
        check_problem: "문제",
        check_title: "설정 점검",
        check_value: "확인 결과",
        check_windows: "Windows 지원",
        clock_stand_in: "대체 클럭으로 구동 중",
        col_counts: "횟수",
        col_end: "끝",
        col_length: "지속 시간",
        col_start: "시작",
        computer: "컴퓨터",
        connected: "연결됨",
        copied: "복사했습니다",
        copy: "복사",
        copy_path: "경로 복사",
        copy_report: "진단 정보 복사",
        current: "지금 열려 있는 화면입니다.",
        decode: "디코드·업믹스",
        delay: "지연",
        device: "출력 장치",
        directions: |n| format!("방향 {n}개"),
        dropped_frames: "버린 프레임",
        duration_minutes: |n| format!("{n}분"),
        engine: "엔진",
        flow_title: "처리 흐름",
        frames: "프레임",
        gain: "출력 음량",
        general: "일반",
        go_to: |name| format!("이동: {name}"),
        health_faulted: "엔진 중단",
        health_good: "엔진 정상 작동 중",
        health_label: "상태 요약",
        health_no_output: "출력 장치 선택 안 함",
        health_off: "엔진 꺼짐",
        health_on: "엔진 켜짐",
        health_plan: |listen, device| format!("켜면 {listen} 소리를 {device}에서 재생합니다."),
        health_playing: |listen, device| format!("{listen} 소리를 {device}에서 재생하고 있습니다."),
        health_reconnecting: "출력 장치에 다시 연결 중",
        health_turning_off: "엔진 끄는 중",
        health_turning_on: "엔진 켜는 중",
        history_basis: "앱을 켠 뒤의 최근 90분을 1분 단위로 보입니다. 기록하지 못한 시간(앱을 켜기 전, PC가 잠든 동안)은 '기록 없음'으로 남고, 앱을 다시 시작하면 처음부터 다시 모읍니다.",
        history_empty: "아직 기록이 없습니다.",
        history_good: "사용 중인 구성 요소가 모두 정상입니다",
        history_idle: "사용 중인 구성 요소가 없습니다.",
        history_title: "가동 기록",
        incident_closed: "복구됨",
        incident_open: "진행 중",
        incident_part: "장애",
        incidents_none: "최근 90분의 기록에 장애가 없습니다.",
        incidents_title: "지난 장애",
        issue_unsupported: |entrance| format!("{entrance}의 소리를 재생하지 못합니다."),
        issues: |n| format!("오류 {n}건"),
        kpi_title: "주요 측정값",
        ks_fallback: "커널 스트리밍을 사용하지 못한 이유",
        late_resyncs: "늦은 재동기화",
        maintenance: "업데이트와 진단",
        menu: "메뉴",
        metric: "측정 항목",
        metrics_off: "엔진이 꺼져 있어 측정값이 없습니다.",
        minute_degraded: "불안정",
        minute_down: "중단",
        minute_good: "정상",
        minute_idle: "사용 안 함",
        minute_no_record: "기록 없음",
        minutes_ago: |n| format!("{n}분 전"),
        more_issues: |n| format!("그 밖에 확인할 것이 {n}건 있습니다."),
        not_played: "재생 안 됨",
        outputs_found: |n| format!("출력 장치 {n}개를 찾았습니다"),
        overview: "개요",
        palette_empty: "맞는 명령이 없습니다.",
        palette_hint: "↑↓ 선택 · Enter 실행 · Esc 닫기",
        palette_input: "명령 이름",
        palette_open: "명령 찾기",
        palette_title: "명령 팔레트",
        part_driver: "가상 장치 드라이버",
        part_driver_unused: "가상 장치 드라이버 (앱 소리 입력에서 사용 안 함)",
        part_plugins: "플러그인 호스트",
        part_state: |part, state| format!("{part} {state}"),
        profile_name: "프로필 이름",
        purpose: "용도",
        readout_counts: |underruns, recoveries| {
            format!("끊김 {underruns}회, 출력 복구 {recoveries}회.")
        },
        readout_hint: "막대에 포인터를 올리면 그 1분의 기록이 보입니다. 키보드에서는 Tab으로 줄을 선택하고 좌우 화살표로 시간을 옮깁니다.",
        readout_state: |at, part, state| format!("{at}, {part} {state}."),
        receiving: "수신 중",
        reconnect_attempts: "다시 연결 시도",
        reconnects: "다시 연결",
        recoveries: |n| format!("출력 복구 {n}회"),
        render: "렌더링",
        roles: "기본 장치 역할",
        roles_no: "설정 안 됨",
        roles_yes: "설정됨",
        row_label: |part, state, uptime, degraded, down| {
            format!(
                "{part}, 현재 {state}, 가동률 {uptime}, 불안정 {degraded}분, 중단 {down}분. 좌우 화살표로 확인할 시간을 선택하십시오."
            )
        },
        sections_label: "이 화면의 구역",
        setup_driver: "드라이버가 설치되지 않았습니다.",
        setup_driver_problem: "드라이버에 문제가 있습니다.",
        setup_welcome: "초기 설정이 필요합니다.",
        setup_welcome_detail: "소리를 받기 전에 아래 항목을 확인하고 설정하십시오.",
        show: |page| format!("{page} 보기"),
        skip: "본문으로 건너뛰기",
        step_title: "지금 할 일",
        trace_label: "최근 60초",
        trace_note: "이 화면을 연 뒤의 최근 60초입니다. 엔진을 끄거나 화면을 다시 불러오면 처음부터 다시 그립니다.",
        unattributed_errors: "입력을 알 수 없는 소리 처리 오류",
        unit: "단위",
        update_ready: "업데이트 받음",
        upmix_all: "입력별 업믹서",
        upmix_outputs: "출력 채널",
        uptime: "가동률",
        value: "값",
        version: |version| format!("버전 {version}"),
        waiting: "대기",
    },
    endpoints: &[
        EndpointsItem {
            purpose: "게임과 일반 앱",
        },
        EndpointsItem {
            purpose: "음악 앱"
        },
        EndpointsItem {
            purpose: "비트스트림과 독점 재생 앱",
        },
    ],
    entrance: Entrance {
        app_sound: "앱 소리 입력",
        app_sound_build: |build| format!("Windows 빌드 {build} 이상이 필요합니다."),
        app_sound_discard: "버리는 출력은 듣지 않는 장치입니다. 앱의 원래 소리를 이곳으로 보내 두 번 들리지 않게 합니다. 사용하지 않는 HDMI 출력이나 가상 케이블이 하나 더 필요합니다.",
        app_sound_gets: "선택한 앱 하나나 둘의 소리만 PCM으로 받습니다. 드라이버는 설치하지 않습니다.",
        apps_title: "소리를 받을 앱",
        choose_app: "앱 선택",
        choose_app_sound: "앱 소리 입력으로 시작",
        choose_driver: "드라이버 입력으로 시작",
        closed_app: "받던 앱을 먼저 종료하면 이 프로그램을 꺼도 그 앱의 출력은 버리는 출력으로 남습니다. 이 프로그램이 열린 상태에서 그 앱을 다시 실행할 때까지 그대로입니다.",
        discard: "버리는 출력",
        discard_hint: "앱의 원래 소리를 보내 두 번 들리지 않게 합니다. 듣지 않는 장치를 선택하십시오.",
        driver: "드라이버 입력",
        driver_gets: "Windows가 재생하는 모든 소리를 받습니다. 공간음향 객체와 비트스트림도 받습니다.",
        driver_needs: "가상 오디오 장치 드라이버를 설치합니다. 시험서명 모드를 켜고 보안 부팅을 꺼야 합니다. 설치할 때 Windows가 관리자 권한을 한 번 묻습니다.",
        driver_only: "드라이버 입력에서만 사용합니다.",
        exclusive: "출력 장치 독점 사용",
        exclusive_hint: "켜면 지연이 줄어듭니다. 켜 둔 동안 같은 출력 장치로 재생하는 다른 앱의 소리는 나지 않습니다. 기본은 꺼짐입니다.",
        exclusive_off: "출력 장치를 다른 앱과 함께 사용합니다(기본값). 켜면 지연이 줄어듭니다.",
        exclusive_on: "지연이 줄어듭니다. 켜 둔 동안 같은 출력 장치로 재생하는 다른 앱의 소리는 나지 않습니다.",
        exclusive_when: "바꾼 설정은 다음에 소리 처리를 켤 때 적용됩니다.",
        gets: "받는 소리",
        label: "입력 방식",
        lane: "입력",
        lanes: &["주 입력", "음악 입력", "PASS 입력"],
        needs: "필요한 것",
        no_discard: "버리는 출력 선택 안 함",
        state_capturing: "수신 중",
        state_not_running: "실행 안 함",
        state_running: "실행 중",
        state_waiting: "소리 대기 중",
        unavailable: "사용할 수 없음",
        wasapi: "일반 오디오 출력 (기본)",
    },
    facts: Facts {
        arch: "PC 종류",
        arch_names: FactsArchNames {
            arm64: "ARM64",
            other: "기타",
            x64: "x64",
        },
        computer_name: "컴퓨터 이름",
        computer_name_unknown: "알 수 없음",
        driver_installed: "설치됨",
        driver_not_installed: "설치 안 됨",
        driver_reboot_required: "다시 시작해야 설치가 끝남",
        driver_state: "상태",
        exclusive_policy: "독점 정책",
        off: "꺼짐",
        on: "켜짐",
        os_build: "Windows 빌드",
        policy_names: FactsPolicyNames {
            applied: "적용됨",
            missing: "빠짐",
            unknown: "아직 모름",
        },
        problem_code: "문제 코드",
        problem_none: "없음",
        secure_boot: "Secure Boot",
        secure_boot_names: FactsSecureBootNames {
            disabled: "꺼짐",
            enabled: "켜짐",
            unsupported: "없음(레거시 BIOS)",
        },
        service: "서비스",
        service_running: "실행 중",
        service_stopped: "멈춤",
        test_signing: "시험서명 모드",
    },
    format: Format {
        channels: |n| format!("{n}채널"),
        container: "전송",
        direct: "직접 출력",
        other_codec: |code| format!("알 수 없는 코덱 {code}"),
        pcm: "PCM",
    },
    gallery: Gallery {
        title: "화면 갤러리",
    },
    meters: Meters {
        asrc: "ASRC",
        bytes: "바이트",
        clock: "클럭",
        decode_refused: "소리 변환 지연으로 건너뛴 횟수",
        exclusive: "독점",
        fell_back: "공유로 대체됨",
        fell_back_mix: |mix| format!("공유로 대체됨, 믹스 {mix}채널"),
        kernel_streaming: "커널 스트리밍",
        ks_fell_back: "독점 (커널 스트리밍이 열리지 않음)",
        latency_p50: "지연 (중앙값)",
        latency_p99: "지연 (99%가 이 값 이하)",
        lost_bytes: "손실 바이트",
        ms: "ms",
        output: "출력 형식",
        output_mode: "출력 모드",
        output_restarts: "출력 재시작",
        ppm: "ppm",
        ring_level: "재생 대기 분량 (최솟값)",
        shared: "공유",
        skipped_records: "입력 번호가 범위를 벗어난 기록",
        times: "회",
        trim: "트림",
        underruns: "끊김",
    },
    nav: Nav {
        label: "화면 이동",
        profile: "프로필",
        settings: "설정",
        status: "상태",
        upmix: "업믹스",
    },
    pedal: Pedal {
        brir_lamp: "BRIR",
        channels_unit: "채널",
        details: "세부 측정값",
        device: "출력 장치",
        gain_body: "볼륨 노브는 현재 출력의 음량을 조절합니다. 노브를 놓으면 적용합니다. 헤드폰과 스피커의 음량은 따로 저장합니다.",
        indicators: "표시등",
        lamp_idle: "소리 없음",
        lamp_sound: "소리 있음",
        lamps: &["게임", "음악", "PASS", "ASIO"],
        lamps_hint: "잭 옆의 LED는 그 입력에 소리가 들어오면 밝게 켜집니다. 입력 형식만 있거나 ASIO가 대체 클럭으로 작동하면 흐리게 켜집니다.",
        lamps_label: "입력 신호",
        lock: "잠금",
        manual: "설명서",
        map_body: "위에서 본 평면도입니다. 위쪽은 앞, 가운데는 듣는 위치입니다. 소리가 나는 위치의 LED는 해당 입력의 색으로 켜집니다.",
        map_test: "방향 단추를 누르면 그 방향에서 시험용 신호를 재생합니다.",
        options: "옵션",
        power: "전원",
        scroll_down: "아래로 넘기기",
        scroll_up: "위로 넘기기",
        standby_device: "켜면 재생할 장치",
        upmix_lamp: "업믹스",
    },
    profile: Profile {
        angles: |azimuth, elevation| format!("방위 {azimuth}°, 높이 {elevation}°"),
        applying: "적용 중",
        brir: "BRIR 세트",
        brir_body: "헤드폰에 사용할 BRIR 세트입니다. 방향별 WAV 폴더, hesuvi.wav, hrir.wav 또는 Impulcifer 3.x의 배치별 BRIR 파일을 선택하십시오.",
        brir_file: "BRIR 파일 선택",
        brir_file_dialog: "BRIR 파일",
        brir_filter: "BRIR WAV",
        brir_folder: "폴더 선택",
        brir_folder_dialog: "BRIR 세트 폴더",
        channel: "채널",
        channels_title: "출력 장치 채널",
        correction_body: "SECS 2R이나 SECS 2에서 내보낸 CamillaDSP 설정 파일(.yml)을 선택하십시오. FIR WAV 파일은 보정 파일에 지정된 경로에 두십시오.",
        correction_clear: "보정 지우기",
        correction_dialog: "SECS 2R 보정 파일",
        correction_file: "파일",
        correction_filter: "CamillaDSP 설정",
        correction_import: "보정 파일 선택",
        correction_name: "제목",
        correction_title: "SECS 2R 보정",
        from_file_tag: "profile.toml",
        gain_body: "현재 출력의 소리 크기를 조절합니다. 헤드폰과 스피커의 설정은 따로 저장됩니다. 슬라이더를 놓으면 적용됩니다.",
        gain_label: "출력 음량 조절",
        gain_title: "출력 음량 조절",
        gain_unit: "dB",
        import_running: "출력이 켜져 있을 때 출력 종류나 설정을 바꾸면 적용하는 데 몇 초 걸릴 수 있습니다.",
        importing: "가져오는 중",
        in_use: "사용 중",
        kind_names: ProfileKindNames {
            headphones: "헤드폰",
            speakers: "스피커",
        },
        layout: "스피커 배치",
        layout_by_correction: "보정 파일에 지정된 배치와 출력 장치 채널을 사용합니다. 보정을 지우면 저장된 배치를 다시 사용합니다.",
        layout_from_file: "profile.toml의 배치",
        legend_down: "아래쪽",
        legend_flat: "수평",
        legend_label: "범례",
        legend_up: "위쪽",
        map_body: "위에서 내려다본 그림입니다. 위쪽이 앞이고 가운데가 듣는 위치입니다. 원이 클수록 소리가 큽니다.",
        map_label: "지금 들리는 소리의 위치를 위에서 내려다본 그림",
        map_objects_many: |n| format!("소리 위치 {n}곳"),
        map_objects_none: "지금 들리는 소리가 없습니다.",
        map_objects_one: "소리 위치 1곳",
        map_off: "켜면 소리의 위치가 보입니다.",
        map_title: "소리 위치",
        no_directions: "이 프로필에는 방향이 없습니다.",
        none: "없음",
        output_title: "출력 종류",
        speaker: "스피커",
        subwoofer: "서브우퍼",
        switching: "변경 중",
        test_body: "한 방향에서만 시험용 신호를 재생해, 소리가 그 방향에서 들리는지 확인합니다.",
        test_label: "시험용 신호를 재생할 방향",
        test_title: "방향별 시험용 신호",
        title: "프로필",
        upmix_apply: "업믹스 적용",
        upmix_apply_hint: "업믹스 탭에서 입력마다 선택한 업믹서를 이 출력에 적용합니다. 끄면 소리를 지연 없이 들어온 그대로 재생하고, 플러그인은 종료하지 않고 준비된 상태로 둡니다.",
        use_headphones: "헤드폰 사용",
        use_speakers: "스피커 사용",
        using_headphones: "헤드폰 출력 사용 중",
        using_speakers: "스피커 출력 사용 중",
    },
    settings: Settings {
        asio_attenuation: "ASIO 재생 중 시스템 소리 줄이기",
        asio_attenuation_hint: "DAW가 ASIO 입력을 사용하는 동안 시스템 소리를 이만큼 줄입니다. 60 dB에서는 음소거합니다. 슬라이더를 놓으면 적용됩니다.",
        asio_enabled: "DAW의 소리를 ASIO로 받기",
        asio_hint: |device| {
            format!(
                "DAW의 오디오 장치 설정에서 ASIO 장치로 {device}를 선택하면, 공간 소프트리시버가 켜져 있는 동안 DAW의 소리를 시스템 소리와 함께 헤드폰이나 스피커로 재생합니다."
            )
        },
        asio_layout: "DAW 출력 배치",
        asio_layout_hint: "배치를 바꾸면 DAW 쪽 채널 수가 바뀌므로 DAW가 장치를 다시 엽니다.",
        asio_limits: "샘플레이트는 지금 출력 장치의 샘플레이트만, 버퍼 크기는 64~2048프레임 가운데 2의 거듭제곱만 사용할 수 있습니다.",
        asio_off: "DAW의 소리를 ASIO로 받지 않습니다.",
        autostart: "로그인할 때 시작",
        autostart_hint: "Windows에 로그인하면 공간 소프트리시버를 함께 엽니다.",
        autostart_off: "Windows에 로그인해도 공간 소프트리시버를 열지 않습니다.",
        autostart_unavailable: "앱 안에서만 바꿀 수 있습니다.",
        diagnostics: "진단",
        driver: "드라이버",
        language: "언어",
        language_auto: "자동 (Windows 설정)",
        language_en: "영어",
        language_hint: "자동은 Windows 표시 언어를 따릅니다. 바꾸면 화면과 알림이 바로 바뀝니다.",
        language_ko: "한국어",
        output_path: "출력 방식",
        output_path_hint: "커널 스트리밍을 사용하면 공간 소프트리시버가 켜져 있는 동안 출력 장치를 Windows 소리 설정에서 사용 안 함으로 두어 다른 앱이 그 장치를 선택하지 못하게 합니다. 끄거나 끝내면 장치를 다시 사용으로 돌려놓습니다. 이 방식으로 열리지 않는 장치는 WASAPI 독점으로 재생합니다.",
        output_path_wasapi: "WASAPI 독점 (기본)",
        platform: "이 PC",
        record: "진단 기록 시작",
        record_hint: "드라이버가 보낸 데이터를 파일로 기록합니다. 문제를 알릴 때 이 파일을 첨부하십시오.",
        routing: "앱별 입력",
        routing_app: "앱",
        routing_apps: "지금 재생 중인 앱",
        routing_built_in: "기본값",
        routing_built_in_was: |entrance| format!("기본값: {entrance}"),
        routing_enabled: "앱을 알맞은 입력으로 보내기",
        routing_exe: "실행 파일",
        routing_hint: |pass, main| {
            format!(
                "공간 소프트리시버가 켜져 있는 동안 입력을 정한 앱은 Windows의 앱별 출력 장치 설정으로 그 입력에 보냅니다. 입력을 정하지 않은 앱이 {pass}에서 재생되면 {main}로 옮깁니다."
            )
        },
        routing_moved: "공간 소프트리시버가 설정함",
        routing_no_apps: "지금 재생 중인 앱이 없습니다.",
        routing_no_rule: "따로 정하지 않음",
        routing_now: "현재 입력",
        routing_off: "앱의 출력 장치는 변경하지 않습니다. 각 앱은 Windows에서 정한 출력 장치로 재생합니다.",
        routing_others: "다른 앱에 정해 둔 입력",
        routing_remove: "지우기",
        routing_restore: "기본값으로 되돌리기",
        routing_rule: "보낼 입력",
        startup: "시작",
        title: "설정",
        unknown: "아직 확인하지 않음",
        update: "업데이트",
        update_apply: "다시 시작해 적용",
        update_current: |version| format!("지금 버전 {version}"),
        update_none: "내려받은 업데이트가 없습니다. 여섯 시간마다 확인합니다.",
        update_ready: |version| {
            format!("새 버전 {version}을 받았습니다. 다시 시작하면 적용됩니다.")
        },
        update_unavailable: "앱 안에서만 확인합니다.",
        update_unknown: "아직 확인하지 않음",
    },
    skins: Skins {
        console: "안전한 놀이터",
        hint: "화면 모양을 바꿔도 기능은 같습니다. 바꾸면 화면을 다시 불러옵니다.",
        label: "화면 모양",
        pedal: "이펙터",
        playground: "위험한 놀이터",
        standard: "기본",
    },
    status: Status {
        asio_buffer: |frames, ms| format!("버퍼 {frames}프레임 ({ms}\u{a0}ms)"),
        asio_clock_fault: "출력 장치의 클럭이 멈춰 대체 클럭이 DAW를 계속 구동하고 있습니다. 그동안 DAW의 소리는 재생하지 않습니다.",
        asio_failed: "시작하지 못함",
        asio_underruns: |n| format!("끊김 {n}회"),
        asio_waiting: "DAW 연결 대기 중",
        chain_errors: "소리 처리 오류",
        chain_errors_none: "없음",
        change: "변경",
        choose: "선택",
        close_outputs: "닫기",
        current_output: "현재 출력",
        details: "자세히",
        engine_off: "꺼짐",
        entrances: "입력",
        epoch: "형식 변경 번호",
        epoch_hint: "형식이 바뀔 때마다 1씩 오르는 번호",
        health: "안정성",
        health_clean: "끊김 없음",
        latency: "지연",
        meters: "측정값",
        muted: "음소거",
        no_input: "입력 없음",
        no_output: "출력 선택 안 함",
        off: "꺼짐",
        on: "켜짐",
        output: "출력",
        output_settings: "출력 설정",
        power_turning_off: "끄는 중",
        power_turning_on: "켜는 중",
        reconnecting: "다시 연결 중",
        roles_taken: "공간 소프트리시버가 Windows의 기본 오디오 장치로 설정되어 있습니다.",
        state_label: "상태",
        stopped: "멈춤",
        title: "상태",
        upmix: |name| format!("업믹스: {name}"),
        upmix_fallback: |name| format!("업믹스: {name}, 원래 스테레오를 재생"),
        volume: "볼륨",
    },
    unsupported: Unsupported {
        direct_layout: "이 채널 수에 맞는 스피커 위치가 정해져 있지 않습니다.",
        format: "지원하지 않는 형식입니다.",
        source_rate: "48 kHz로 바꿀 수 없는 표본율입니다.",
    },
    upmix: Upmix {
        bypass_kind_off: "현재 출력에는 적용하지 않음",
        bypass_native_surround: "모노·스테레오가 아니라 업믹스하지 않음",
        bypass_rate_change: "새 표본율에 맞추는 중",
        choice_label: "업믹서",
        default_note: "기본값",
        delay_hint: |ms| format!("업믹스하면 이 입력의 소리가 약 {ms}\u{a0}ms 늦어집니다."),
        editor_hint: "편집기는 업믹서가 실행 중일 때 열 수 있습니다.",
        file_dialog: "VST 3 또는 VST 2 플러그인 파일",
        file_filter: "VST 플러그인",
        first_party: "앱 자체 업믹서",
        first_party_body: "앱에 포함될 업믹서입니다.",
        first_party_hint: "개발이 끝나면 기본값이 됩니다.",
        folder_dialog: "VST 3 묶음 폴더",
        format_names: UpmixFormatNames {
            vst2: "VST 2",
            vst3: "VST 3",
        },
        info_label: "업믹스 대상",
        info_tip: "업믹스는 모노와 스테레오에만 적용합니다.",
        intro: "업믹스는 소리를 여러 채널로 넓혀 현재 사용하는 헤드폰(BRIR)이나 스피커로 들려줍니다. 업믹서는 입력마다 선택합니다.",
        latency: |ms| format!("지연 {ms}\u{a0}ms"),
        no_plugin: "플러그인 선택 안 함",
        not_built: "미구현",
        off: "업믹스 안 함",
        off_body: "스테레오를 그대로 재생합니다.",
        open_editor: "편집기 열기",
        opening: "여는 중",
        outputs: |names| format!("출력 {names}"),
        pick_file: "플러그인 파일 선택",
        pick_folder: "VST 3 묶음 폴더 선택",
        plugin: "VST 업믹서",
        plugin_body: "가지고 있는 VST 3이나 VST 2 업믹서 플러그인을 앱과 분리해 실행합니다.",
        plugin_format: "형식",
        plugin_inputs: "입력",
        plugin_name: "이름",
        plugin_path: "경로",
        plugin_title: "플러그인",
        plugin_vendor: "제작사",
        scanning: "플러그인 확인 중",
        state_after_enable: "켜면 시작",
        state_fallback: "플러그인이 응답하지 않아 원래 스테레오를 재생합니다.",
        state_off: "꺼짐",
        state_running: "실행 중",
        state_starting: "시작 중",
        title: "업믹스",
    },
    wizard: Wizard {
        app_steps: &["입력 방식", "출력", "버리는 출력", "준비"],
        app_unsupported_body: "드라이버 입력을 선택하면 이 PC에서 사용할 수 있는지 확인합니다. 아래는 이 PC의 정보입니다.",
        app_unsupported_title: "앱 소리 입력을 사용할 수 없습니다",
        discard_body: "버리는 출력에는 앱의 원래 소리를 보내 두 번 들리지 않게 합니다. 사용하지 않는 HDMI 출력이나 가상 케이블처럼 듣지 않는 장치를 선택하십시오. 앞서 선택한 출력 장치는 목록에서 뺐습니다.",
        discard_title: "버리는 출력을 선택하십시오",
        discards_label: "버리는 출력 후보",
        driver_admin_hint: "누르면 Windows가 관리자 권한을 묻는 창을 띄웁니다. 승인해야 설치가 진행됩니다.",
        driver_body: "게임과 음악 앱이 소리를 보낼 가상 오디오 장치 셋을 만듭니다. 설치가 끝나면 Windows 소리 설정에 아래 이름으로 나타납니다.",
        driver_install: "드라이버 설치",
        driver_installing: "설치 중",
        driver_reinstall: "다시 설치",
        driver_title: "드라이버를 설치합니다",
        heading: "처음 설정",
        no_outputs: "사용할 수 있는 출력 장치가 없습니다. 장치를 꽂고 다시 확인하십시오.",
        output_body: "공간 소프트리시버가 처리한 소리를 이 장치로 보냅니다. 헤드폰을 꽂은 장치, 스피커, AV 리시버 가운데 하나를 선택하십시오.",
        output_title: "소리를 출력할 장치를 선택하십시오",
        outputs_label: "출력 장치",
        quit_body: "소리 처리를 멈췄습니다. 기본 오디오 장치를 바꿨다면 원래 장치로 되돌렸습니다.",
        quit_title: "공간 소프트리시버를 끝냈습니다",
        reboot_body: "열려 있는 작업을 저장한 뒤 Windows를 다시 시작하십시오. 다시 시작한 뒤 이 앱을 열어 설정을 이어 가십시오. 이미 다시 시작했다면 다시 확인을 누르십시오.",
        reboot_title: "Windows를 다시 시작해야 합니다",
        step_done: "마침",
        steps: &["환영", "확인", "드라이버", "출력"],
        steps_label: "설정 단계",
        switch_to_app_sound: "앱 소리 입력으로 변경",
        switch_to_driver: "드라이버 입력으로 변경",
        test_signing_body: "시험서명 드라이버는 Windows의 시험서명 모드에서만 설치됩니다. 모드를 켜고 Windows를 다시 시작한 뒤 이 앱을 다시 열어 확인하십시오.",
        test_signing_other: "앱 소리 입력은 시험서명 모드 없이 선택한 앱의 소리만 받습니다.",
        test_signing_title: "시험서명 모드를 켜야 합니다",
        unsupported_body: "이 PC에는 공간 소프트리시버를 설치할 수 없습니다. 아래는 이 PC에서 읽은 값입니다.",
        unsupported_title: "이 PC에서는 사용할 수 없습니다",
        use_output: "이 출력 사용",
        welcome_body: &[
            "공간 소프트리시버로 게임과 음악의 공간음향을 헤드폰이나 스피커로 듣습니다.",
            "먼저 소리를 받을 입력 방식을 선택하십시오. 나중에 설정에서 바꿀 수 있습니다.",
        ],
        welcome_title: "공간 소프트리시버를 설정합니다",
    },
};

pub static EN: Text = Text {
    language: Language::En,
    names: Names {
        driver_device: "Spatial SoftReceiver Virtual Audio Device",
        driver_disk: "Spatial SoftReceiver Driver Disk",
        driver_service: "Spatial SoftReceiver Virtual Audio Driver",
        endpoint_main: "Spatial SoftReceiver",
        endpoint_music: "Spatial SoftReceiver Music",
        endpoint_pass: "Spatial SoftReceiver PASS",
        product: "Spatial SoftReceiver",
    },
    common: Common {
        profile_file_takes_precedence: "profile.toml in the state folder takes precedence. Remove or edit that file.",
        test_after_enable: "Turn it on before playing a test signal.",
        turn_off: "Turn off",
        turn_on: "Turn on",
    },
    asio: "ASIO input",
    banner: Banner {
        choose_output: "Choose output",
        dismiss: "Dismiss",
        error_label: "Errors",
        notes_label: "Notifications",
        reboot_hint: "Restart Windows, then check again.",
        recheck: "Check again",
        retry: "Retry",
    },
    bridge: Bridge {
        bad_snapshot: |detail| {
            format!("Could not read the state sent by the app. Try restarting the app. ({detail})")
        },
        unreachable: |detail| format!("Could not connect to the app: {detail}"),
    },
    chain_error_kinds: ChainErrorKinds {
        bad_format_record: "Invalid format record",
        bad_record_length: "Incorrect record length",
        bad_volume_record: "Invalid volume record",
        corrupt_payload: "Corrupt data",
        decoder_behind: "Data skipped because audio conversion fell behind",
        missing_direct_layout: "Speaker positions not defined for the channels",
        missing_format: "Data without a known format",
        truncated_record: "Truncated record",
        unsupported_codec: "Unsupported codec",
        unsupported_format: "Unsupported format",
        unsupported_scene_rate: "Unsupported sample rate conversion",
        wrong_route: "Data on the wrong route",
    },
    codecs: Codecs {
        ac3: "AC-3",
        dts: "DTS",
        dts_hd: "DTS-HD",
        eac3: "DD+",
        eac3_joc: "DD+ JOC",
        mat20: "MAT 2.0",
        mat21: "MAT 2.1",
        true_hd: "TrueHD",
    },
    console: Console {
        adjust: "Adjust",
        all_metrics: "All readings",
        asio_off: "The ASIO input is off.",
        asio_purpose: "A DAW's ASIO output",
        basis_off: "Engine is off",
        basis_since_on: "Since the engine started",
        basis_window: "Latest measurement interval",
        busy: "Another command is in progress.",
        check_below: "Check the error below.",
        check_item: "Item",
        check_now: "Now",
        check_problem: "Problem",
        check_title: "Setup check",
        check_value: "Result",
        check_windows: "Windows support",
        clock_stand_in: "Running on a fallback clock",
        col_counts: "Counts",
        col_end: "End",
        col_length: "Duration",
        col_start: "Start",
        computer: "Computer",
        connected: "Connected",
        copied: "Copied",
        copy: "Copy",
        copy_path: "Copy path",
        copy_report: "Copy diagnostic info",
        current: "This page is already open.",
        decode: "Decode · upmix",
        delay: "Delay",
        device: "Output device",
        directions: |n| format!("{n} directions"),
        dropped_frames: "Dropped frames",
        duration_minutes: |n| format!("{n} min"),
        engine: "Engine",
        flow_title: "Processing flow",
        frames: "frames",
        gain: "Output gain",
        general: "General",
        go_to: |name| format!("Go to {name}"),
        health_faulted: "The engine has stopped.",
        health_good: "The engine is running normally.",
        health_label: "Health",
        health_no_output: "No output device is selected.",
        health_off: "The engine is off.",
        health_on: "The engine is on.",
        health_plan: |listen, device| format!("When on, {listen} sound plays on {device}."),
        health_playing: |listen, device| format!("Playing {listen} sound on {device}."),
        health_reconnecting: "Reconnecting to the output device.",
        health_turning_off: "Turning the engine off.",
        health_turning_on: "Turning the engine on.",
        history_basis: "The last 90 minutes since the app started, minute by minute. Time that was not recorded (before the app started, while the PC slept) stays as no record, and the history starts over when the app restarts.",
        history_empty: "No record yet.",
        history_good: "All components in use are operational",
        history_idle: "No components are currently in use.",
        history_title: "Uptime history",
        incident_closed: "Resolved",
        incident_open: "Ongoing",
        incident_part: "Incident",
        incidents_none: "No incidents recorded in the last 90 minutes.",
        incidents_title: "Past incidents",
        issue_unsupported: |entrance| format!("Sound on {entrance} is not played."),
        issues: |n| format!("{n} errors"),
        kpi_title: "Key readings",
        ks_fallback: "Why kernel streaming was unavailable",
        late_resyncs: "Late resyncs",
        maintenance: "Updates and diagnostics",
        menu: "Menu",
        metric: "Metric",
        metrics_off: "No readings while the engine is off.",
        minute_degraded: "Degraded",
        minute_down: "Down",
        minute_good: "Operational",
        minute_idle: "Idle",
        minute_no_record: "No record",
        minutes_ago: |n| format!("{n} min ago"),
        more_issues: |n| format!("{n} more to check."),
        not_played: "Not played",
        outputs_found: |n| format!("{n} output devices found"),
        overview: "Overview",
        palette_empty: "No command matches.",
        palette_hint: "↑↓ select · Enter run · Esc close",
        palette_input: "Command name",
        palette_open: "Find a command",
        palette_title: "Command palette",
        part_driver: "Virtual device driver",
        part_driver_unused: "Virtual device driver (unused with app-sound entrance)",
        part_plugins: "Plugin host",
        part_state: |part, state| format!("{part}: {state}"),
        profile_name: "Profile name",
        purpose: "Purpose",
        readout_counts: |underruns, recoveries| {
            format!("{underruns} underruns, {recoveries} output recoveries.")
        },
        readout_hint: "Point at a bar to see that minute. With a keyboard, press Tab to choose a row, then the left and right arrow keys to move through time.",
        readout_state: |at, part, state| format!("{at}: {part} {state}."),
        receiving: "Receiving",
        reconnect_attempts: "Reconnect attempts",
        reconnects: "Reconnects",
        recoveries: |n| format!("{n} output recoveries"),
        render: "Rendering",
        roles: "Default device roles",
        roles_no: "Not assigned",
        roles_yes: "Assigned",
        row_label: |part, state, uptime, degraded, down| {
            format!(
                "{part}: now {state}, uptime {uptime}, degraded {degraded} min, down {down} min. Use the left and right arrow keys to browse minutes."
            )
        },
        sections_label: "Sections on this page",
        setup_driver: "The driver is not installed.",
        setup_driver_problem: "The driver has a problem.",
        setup_welcome: "Initial setup is required.",
        setup_welcome_detail: "Complete the checks and settings below before receiving sound.",
        show: |page| format!("Open {page}"),
        skip: "Skip to content",
        step_title: "Next step",
        trace_label: "Last 60 s",
        trace_note: "The last 60 seconds since this screen opened. The traces start over when the engine turns off or the screen reloads.",
        unattributed_errors: "Audio processing errors with an unknown input",
        unit: "Unit",
        update_ready: "Update downloaded",
        upmix_all: "Upmixer per input",
        upmix_outputs: "Output channels",
        uptime: "Uptime",
        value: "Value",
        version: |version| format!("Version {version}"),
        waiting: "Waiting",
    },
    endpoints: &[
        EndpointsItem {
            purpose: "Games and other apps",
        },
        EndpointsItem {
            purpose: "Music apps",
        },
        EndpointsItem {
            purpose: "Bitstream and exclusive-mode apps",
        },
    ],
    entrance: Entrance {
        app_sound: "App-sound entrance",
        app_sound_build: |build| format!("Requires Windows build {build} or newer."),
        app_sound_discard: "A discard output is a device you do not listen to. It receives the apps' original sound so you do not hear it twice. You need an extra output, such as unused HDMI or a virtual cable.",
        app_sound_gets: "Receives sound from one or two chosen apps as PCM. No driver needed.",
        apps_title: "Apps to capture",
        choose_app: "Choose an app",
        choose_app_sound: "Start with app-sound entrance",
        choose_driver: "Start with driver entrance",
        closed_app: "If you close a captured app first, its output stays set to the discard output even after you turn this program off. It stays that way until you run the app again while this program is open.",
        discard: "Discard output",
        discard_hint: "Receives the apps' original sound so you do not hear it twice. Choose a device you do not listen to.",
        driver: "Driver entrance",
        driver_gets: "Receives everything Windows plays, including spatial audio objects and bitstreams.",
        driver_needs: "Installs a virtual audio device driver. Test-signing mode must be on and Secure Boot off. Windows asks for administrator permission once during installation.",
        driver_only: "Used only by the driver entrance.",
        exclusive: "Exclusive output access",
        exclusive_hint: "Reduces latency when on. While on, other apps playing to the same output device are silent. Off by default.",
        exclusive_off: "The output device is shared with other apps (the default). Turning this on lowers latency.",
        exclusive_on: "Latency is lower. While on, other apps playing to the same output device are silent.",
        exclusive_when: "Changes apply the next time you turn audio processing on.",
        gets: "Receives",
        label: "Entrance",
        lane: "Lane",
        lanes: &["Main lane", "Music lane", "PASS lane"],
        needs: "Needs",
        no_discard: "No discard output chosen",
        state_capturing: "Capturing",
        state_not_running: "Not running",
        state_running: "Running",
        state_waiting: "Waiting for sound",
        unavailable: "Unavailable",
        wasapi: "Standard audio output (default)",
    },
    facts: Facts {
        arch: "PC type",
        arch_names: FactsArchNames {
            arm64: "ARM64",
            other: "Other",
            x64: "x64",
        },
        computer_name: "Computer name",
        computer_name_unknown: "Unknown",
        driver_installed: "Installed",
        driver_not_installed: "Not installed",
        driver_reboot_required: "Restart needed to finish installation",
        driver_state: "State",
        exclusive_policy: "Exclusive policy",
        off: "Off",
        on: "On",
        os_build: "Windows build",
        policy_names: FactsPolicyNames {
            applied: "Applied",
            missing: "Missing",
            unknown: "Unknown",
        },
        problem_code: "Problem code",
        problem_none: "None",
        secure_boot: "Secure Boot",
        secure_boot_names: FactsSecureBootNames {
            disabled: "Off",
            enabled: "On",
            unsupported: "Unavailable (legacy BIOS)",
        },
        service: "Service",
        service_running: "Running",
        service_stopped: "Stopped",
        test_signing: "Test-signing mode",
    },
    format: Format {
        channels: |n| format!("{n}\u{a0}channels"),
        container: "Carrier",
        direct: "Direct output",
        other_codec: |code| format!("Unknown codec {code}"),
        pcm: "PCM",
    },
    gallery: Gallery {
        title: "Screen gallery",
    },
    meters: Meters {
        asrc: "ASRC",
        bytes: "bytes",
        clock: "Clock",
        decode_refused: "Skips due to audio conversion delay",
        exclusive: "Exclusive",
        fell_back: "Fell back to shared",
        fell_back_mix: |mix| format!("Fell back to shared, {mix}-channel mix"),
        kernel_streaming: "Kernel streaming",
        ks_fell_back: "Exclusive (kernel streaming did not open)",
        latency_p50: "Delay (median)",
        latency_p99: "Delay (99% at or below this)",
        lost_bytes: "Lost bytes",
        ms: "ms",
        output: "Output format",
        output_mode: "Output mode",
        output_restarts: "Output restarts",
        ppm: "ppm",
        ring_level: "Audio waiting to play (minimum)",
        shared: "Shared",
        skipped_records: "Records with out-of-range endpoint numbers",
        times: "times",
        trim: "Trim",
        underruns: "Underruns",
    },
    nav: Nav {
        label: "Navigation",
        profile: "Profile",
        settings: "Settings",
        status: "Status",
        upmix: "Upmix",
    },
    pedal: Pedal {
        brir_lamp: "BRIR",
        channels_unit: "ch",
        details: "Detailed measurements",
        device: "Output device",
        gain_body: "The volume knob adjusts the current output's volume. Changes apply when you release it. Headphone and speaker volumes are saved separately.",
        indicators: "Indicators",
        lamp_idle: "Silent",
        lamp_sound: "Sound",
        lamps: &["Game", "Music", "PASS", "ASIO"],
        lamps_hint: "The LED by a jack lights up when its input has sound. It glows dimly when the input has a format but no sound, or when ASIO runs on a fallback clock.",
        lamps_label: "Input signals",
        lock: "Lock",
        manual: "Manual",
        map_body: "The map shows a view from above, with the front at the top and the listener in the centre. LEDs mark sound positions in each input's colour.",
        map_test: "Each direction button plays a test signal from that direction.",
        options: "Options",
        power: "Power",
        scroll_down: "Scroll down",
        scroll_up: "Scroll up",
        standby_device: "Playback device when on",
        upmix_lamp: "Upmix",
    },
    profile: Profile {
        angles: |azimuth, elevation| format!("Azimuth {azimuth}°, elevation {elevation}°"),
        applying: "Applying changes.",
        brir: "BRIR set",
        brir_body: "For headphones, choose a folder of per-direction WAVs, hesuvi.wav, hrir.wav, or an Impulcifer 3.x layout BRIR file.",
        brir_file: "Choose BRIR file",
        brir_file_dialog: "BRIR file",
        brir_filter: "BRIR WAV",
        brir_folder: "Choose folder",
        brir_folder_dialog: "BRIR set folder",
        channel: "Channel",
        channels_title: "Output device channels",
        correction_body: "Choose the CamillaDSP configuration file (.yml) exported by SECS 2R or SECS 2. Keep the FIR WAV files at the paths specified in the correction file.",
        correction_clear: "Clear correction",
        correction_dialog: "SECS 2R correction file",
        correction_file: "File",
        correction_filter: "CamillaDSP configuration",
        correction_import: "Choose correction file",
        correction_name: "Title",
        correction_title: "SECS 2R correction",
        from_file_tag: "profile.toml",
        gain_body: "Adjust the sound level for the output in use. Headphone and speaker settings are saved separately. Changes apply when you release the slider.",
        gain_label: "Output volume adjustment",
        gain_title: "Output volume adjustment",
        gain_unit: "dB",
        import_running: "When output is on, changes to the output type or settings may take a few seconds to apply.",
        importing: "Importing.",
        in_use: "In use",
        kind_names: ProfileKindNames {
            headphones: "Headphones",
            speakers: "Speakers",
        },
        layout: "Speaker layout",
        layout_by_correction: "The correction file sets the layout and output device channels. Clear the correction to use the saved layout again.",
        layout_from_file: "Layout from profile.toml",
        legend_down: "Below",
        legend_flat: "Level",
        legend_label: "Legend",
        legend_up: "Above",
        map_body: "A top-down view. The front is at the top and the listener is in the center. Larger circles mean louder sound.",
        map_label: "Top-down view of where sound is coming from now",
        map_objects_many: |n| format!("{n} sound positions"),
        map_objects_none: "No sound is playing now.",
        map_objects_one: "1 sound position",
        map_off: "Turn it on to see where sound is coming from.",
        map_title: "Sound positions",
        no_directions: "This profile has no directions.",
        none: "None",
        output_title: "Output type",
        speaker: "Speaker",
        subwoofer: "Subwoofer",
        switching: "Switching",
        test_body: "Play a test signal in one direction to check that the sound comes from the right place.",
        test_label: "Direction to test",
        test_title: "Direction test signals",
        title: "Profile",
        upmix_apply: "Apply upmixing",
        upmix_apply_hint: "Applies the upmixer chosen for each input on the Upmix tab to this output. When it is off, sound plays unchanged, without delay, and the plugin stays ready without closing.",
        use_headphones: "Use headphones",
        use_speakers: "Use speakers",
        using_headphones: "Headphone output is in use.",
        using_speakers: "Speaker output is in use.",
    },
    settings: Settings {
        asio_attenuation: "Lower system sound during ASIO playback",
        asio_attenuation_hint: "While a DAW uses the ASIO input, system sound is lowered by this amount. At 60 dB it is muted. Changes apply when you release the slider.",
        asio_enabled: "Receive DAW audio through ASIO",
        asio_hint: |device| {
            format!(
                "Choose {device} as the ASIO device in the DAW's audio device settings. While Spatial SoftReceiver is on, the DAW's audio plays through your headphones or speakers along with system sound."
            )
        },
        asio_layout: "DAW output layout",
        asio_layout_hint: "Changing the layout changes the channel count on the DAW side, so the DAW reopens the device.",
        asio_limits: "The sample rate must be the output device's current rate, and the buffer size a power of two from 64 to 2048 frames.",
        asio_off: "The DAW's audio is not received over ASIO.",
        autostart: "Start at login",
        autostart_hint: "Open Spatial SoftReceiver when you log in to Windows.",
        autostart_off: "Signing in to Windows does not open Spatial SoftReceiver.",
        autostart_unavailable: "This can only be changed in the app.",
        diagnostics: "Diagnostics",
        driver: "Driver",
        language: "Language",
        language_auto: "Automatic (Windows setting)",
        language_en: "English",
        language_hint: "Automatic follows the Windows display language. A change applies to the screens and notices at once.",
        language_ko: "Korean",
        output_path: "Output method",
        output_path_hint: "With kernel streaming, the output device is disabled in Windows sound settings while Spatial SoftReceiver is on, so no other app can choose it. It is enabled again when you turn Spatial SoftReceiver off or quit. A device that does not open this way plays through WASAPI exclusive.",
        output_path_wasapi: "WASAPI exclusive (default)",
        platform: "This PC",
        record: "Start diagnostic recording",
        record_hint: "Records data from the driver to a file. Attach this file when reporting a problem.",
        routing: "Input per app",
        routing_app: "App",
        routing_apps: "Apps playing now",
        routing_built_in: "Default",
        routing_built_in_was: |entrance| format!("Default: {entrance}"),
        routing_enabled: "Send apps to the right input",
        routing_exe: "Program file",
        routing_hint: |pass, main| {
            format!(
                "While Spatial SoftReceiver is on, an app with an input set is sent there through the Windows per-app output device setting. An app without one that plays on {pass} is moved to {main}."
            )
        },
        routing_moved: "Set by Spatial SoftReceiver",
        routing_no_apps: "No app is playing now.",
        routing_no_rule: "Not set",
        routing_now: "Current input",
        routing_off: "Apps are not moved. Each app plays to the output device Windows chose for it.",
        routing_others: "Inputs set for other apps",
        routing_remove: "Remove",
        routing_restore: "Restore default",
        routing_rule: "Send to",
        startup: "Startup",
        title: "Settings",
        unknown: "Not checked yet",
        update: "Updates",
        update_apply: "Restart to apply",
        update_current: |version| format!("Current version {version}"),
        update_none: "No update has been downloaded. The app checks every six hours.",
        update_ready: |version| {
            format!("Version {version} has been downloaded. Restart to apply it.")
        },
        update_unavailable: "Only checked inside the app.",
        update_unknown: "Not checked yet",
    },
    skins: Skins {
        console: "Legit Playground",
        hint: "Changes the appearance, not the features. Changing the skin reloads the screen.",
        label: "Skin",
        pedal: "Pedal",
        playground: "Dangerous Playground",
        standard: "Standard",
    },
    status: Status {
        asio_buffer: |frames, ms| format!("Buffer {frames}\u{a0}frames ({ms}\u{a0}ms)"),
        asio_clock_fault: "The output device clock has stopped, so a fallback clock keeps the DAW running. DAW audio is not played in the meantime.",
        asio_failed: "Could not start",
        asio_underruns: |n| format!("Underruns {n}"),
        asio_waiting: "No DAW is connected.",
        chain_errors: "Audio processing errors",
        chain_errors_none: "None",
        change: "Change",
        choose: "Choose",
        close_outputs: "Close",
        current_output: "Current output",
        details: "Details",
        engine_off: "Off",
        entrances: "Inputs",
        epoch: "Format change number",
        epoch_hint: "A counter that increases by one each time the format changes",
        health: "Stability",
        health_clean: "No underruns",
        latency: "Delay",
        meters: "Measurements",
        muted: "Muted",
        no_input: "No input",
        no_output: "No output selected",
        off: "Off",
        on: "On",
        output: "Output",
        output_settings: "Output settings",
        power_turning_off: "Turning off",
        power_turning_on: "Turning on",
        reconnecting: "Reconnecting",
        roles_taken: "Spatial SoftReceiver is set as the default audio device in Windows.",
        state_label: "State",
        stopped: "Stopped",
        title: "Status",
        upmix: |name| format!("Upmix: {name}"),
        upmix_fallback: |name| format!("Upmix: {name}, playing the original stereo"),
        volume: "Volume",
    },
    unsupported: Unsupported {
        direct_layout: "Speaker positions are not defined for this channel count.",
        format: "This format is not supported.",
        source_rate: "This sample rate cannot be converted to 48 kHz.",
    },
    upmix: Upmix {
        bypass_kind_off: "Not applied to the output in use",
        bypass_native_surround: "Not mono or stereo, so not upmixed",
        bypass_rate_change: "Adjusting to the new sample rate",
        choice_label: "Upmixer",
        default_note: "Default",
        delay_hint: |ms| format!("Upmixing delays this input by about {ms}\u{a0}ms."),
        editor_hint: "The editor can be opened while the upmixer runs.",
        file_dialog: "VST 3 or VST 2 plugin file",
        file_filter: "VST plugin",
        first_party: "App's own upmixer",
        first_party_body: "An upmixer to be included in the app.",
        first_party_hint: "It becomes the default when development is complete.",
        folder_dialog: "VST 3 bundle folder",
        format_names: UpmixFormatNames {
            vst2: "VST 2",
            vst3: "VST 3",
        },
        info_label: "What is upmixed",
        info_tip: "Upmixing applies to mono and stereo only.",
        intro: "Upmixing spreads sound across more channels and plays it through the headphones (BRIR) or speakers in use. Choose an upmixer for each input.",
        latency: |ms| format!("Latency {ms}\u{a0}ms"),
        no_plugin: "No plugin is chosen.",
        not_built: "Not implemented yet",
        off: "No upmixing",
        off_body: "Plays the stereo as it is.",
        open_editor: "Open editor",
        opening: "Opening",
        outputs: |names| format!("Output {names}"),
        pick_file: "Choose plugin file",
        pick_folder: "Choose VST 3 bundle folder",
        plugin: "VST upmixer",
        plugin_body: "Runs your VST 3 or VST 2 upmixer plugin separately from the app.",
        plugin_format: "Format",
        plugin_inputs: "Inputs",
        plugin_name: "Name",
        plugin_path: "Path",
        plugin_title: "Plugin",
        plugin_vendor: "Vendor",
        scanning: "Checking the plugin.",
        state_after_enable: "Starts when turned on",
        state_fallback: "The plugin is not responding, so the original stereo plays.",
        state_off: "Not in use",
        state_running: "Running",
        state_starting: "Starting",
        title: "Upmix",
    },
    wizard: Wizard {
        app_steps: &["Entrance", "Output", "Discard output", "Ready"],
        app_unsupported_body: "Choose the driver entrance to check whether this PC can use it. This PC's details are shown below.",
        app_unsupported_title: "App-sound entrance unavailable",
        discard_body: "The discard output receives the apps' original sound so you do not hear it twice. Choose a device you do not listen to, such as unused HDMI or a virtual cable. Your playback output is excluded.",
        discard_title: "Choose a discard output",
        discards_label: "Available discard outputs",
        driver_admin_hint: "Windows will ask for administrator permission. Approve the request to continue installation.",
        driver_body: "This creates three virtual audio devices for games and music apps to send sound to. After installation, they appear in Windows sound settings under these names.",
        driver_install: "Install driver",
        driver_installing: "Installing",
        driver_reinstall: "Reinstall",
        driver_title: "Install the driver",
        heading: "First-time setup",
        no_outputs: "No output devices are available. Connect a device and check again.",
        output_body: "Spatial SoftReceiver sends processed sound to this device. Choose the device your headphones are plugged into, your speakers, or your AV receiver.",
        output_title: "Choose a playback device",
        outputs_label: "Output devices",
        quit_body: "Audio processing has stopped. Any default audio devices that were changed have been restored.",
        quit_title: "Spatial SoftReceiver has closed",
        reboot_body: "Save your work and restart Windows. Reopen this app afterward to continue setup. If you have already restarted, select Check again.",
        reboot_title: "Restart Windows",
        step_done: "Done",
        steps: &["Welcome", "Check", "Driver", "Output"],
        steps_label: "Setup steps",
        switch_to_app_sound: "Switch to app-sound entrance",
        switch_to_driver: "Switch to driver entrance",
        test_signing_body: "The test-signed driver can only be installed in Windows test-signing mode. Enable it, restart Windows, then reopen this app to check again.",
        test_signing_other: "The app-sound entrance receives only your chosen apps' sound without test-signing mode.",
        test_signing_title: "Enable test-signing mode",
        unsupported_body: "Spatial SoftReceiver cannot be installed on this PC. The details below were read from this PC.",
        unsupported_title: "This PC is not supported",
        use_output: "Use this output",
        welcome_body: &[
            "Listen to spatial audio from games and music through headphones or speakers with Spatial SoftReceiver.",
            "First, choose how to receive sound. You can change the entrance later in settings.",
        ],
        welcome_title: "Set up Spatial SoftReceiver",
    },
};

pub static PLAYGROUND_KO: Text = Text {
    language: Language::Ko,
    names: Names {
        driver_device: "공간 소프트리시버 가상 오디오 장치",
        driver_disk: "공간 소프트리시버 드라이버 디스크",
        driver_service: "공간 소프트리시버 가상 오디오 드라이버",
        endpoint_main: "공간 소프트리시버",
        endpoint_music: "공간 소프트리시버 음악",
        endpoint_pass: "공간 소프트리시버 PASS",
        product: "공간 소프트리시버",
    },
    common: Common {
        profile_file_takes_precedence: "상태 폴더의 profile.toml이 우선합니다. 그 파일을 지우거나 고치십시오.",
        test_after_enable: "켠 뒤에 시험용 신호를 재생할 수 있습니다.",
        turn_off: "잠시 멈추기",
        turn_on: "🚀 혁신 시작하기",
    },
    asio: "ASIO 입력",
    banner: Banner {
        choose_output: "출력 선택",
        dismiss: "알겠어요!",
        error_label: "오류",
        notes_label: "📣 새 소식",
        reboot_hint: "Windows를 다시 시작한 뒤 다시 확인하십시오.",
        recheck: "다시 확인",
        retry: "다시 시도",
    },
    bridge: Bridge {
        bad_snapshot: |detail| {
            format!(
                "앱이 보낸 상태를 화면이 읽지 못했습니다. 앱을 다시 시작해 보십시오. ({detail})"
            )
        },
        unreachable: |detail| format!("앱과 연결하지 못했습니다: {detail}"),
    },
    chain_error_kinds: ChainErrorKinds {
        bad_format_record: "잘못된 형식 기록",
        bad_record_length: "길이가 틀린 기록",
        bad_volume_record: "잘못된 볼륨 기록",
        corrupt_payload: "깨진 데이터",
        decoder_behind: "소리 변환이 늦어 처리하지 못한 데이터",
        missing_direct_layout: "채널별 스피커 위치가 정해져 있지 않음",
        missing_format: "형식을 모르는 데이터",
        truncated_record: "잘린 기록",
        unsupported_codec: "지원하지 않는 코덱",
        unsupported_format: "지원하지 않는 형식",
        unsupported_scene_rate: "바꿀 수 없는 표본율",
        wrong_route: "경로가 맞지 않는 데이터",
    },
    codecs: Codecs {
        ac3: "AC-3",
        dts: "DTS",
        dts_hd: "DTS-HD",
        eac3: "DD+",
        eac3_joc: "DD+ JOC",
        mat20: "MAT 2.0",
        mat21: "MAT 2.1",
        true_hd: "TrueHD",
    },
    console: Console {
        adjust: "조절",
        all_metrics: "🔭 관측 가능성",
        asio_off: "ASIO 입력 꺼짐",
        asio_purpose: "DAW의 ASIO 출력",
        basis_off: "엔진이 꺼져 있음",
        basis_since_on: "엔진을 켠 뒤",
        basis_window: "최근 측정 구간",
        busy: "혁신하는 중이라 잠시 후에 가능합니다",
        check_below: "아래에서 작은 성장의 기회를 확인해 보세요.",
        check_item: "항목",
        check_now: "지금",
        check_problem: "문제",
        check_title: "설정 점검",
        check_value: "확인 결과",
        check_windows: "Windows 지원",
        clock_stand_in: "대체 클럭으로 구동 중",
        col_counts: "횟수",
        col_end: "끝",
        col_length: "지속 시간",
        col_start: "시작",
        computer: "리전",
        connected: "🤝 연결됨",
        copied: "복사 성공! 🎉",
        copy: "복사",
        copy_path: "경로 복사",
        copy_report: "진단 정보 복사 (AI 미탑재)",
        current: "이미 여기 계십니다. 멋진 선택이에요!",
        decode: "차세대 디코딩·업믹스",
        delay: "지연",
        device: "출력 장치",
        directions: |n| format!("방향 {n}개"),
        dropped_frames: "버린 프레임",
        duration_minutes: |n| format!("{n}분"),
        engine: "🔥 엔진",
        flow_title: "🔗 지능형 파이프라인",
        frames: "프레임",
        gain: "출력 음량",
        general: "🧩 일반",
        go_to: |name| format!("✨ {name}(으)로 떠나기"),
        health_faulted: "🙏 아주 잠깐 멈췄습니다 (하지만 걱정 마세요!)",
        health_good: "🎉 모든 시스템이 완벽하게 작동하고 있습니다 — 걱정은 저희에게 맡기세요!",
        health_label: "상태 요약",
        health_no_output: "출력 장치 선택 안 함",
        health_off: "💤 잠시 쉬어 가는 중입니다 — 하지만 혁신은 멈추지 않습니다",
        health_on: "🚀 엔진이 위대한 여정을 시작했습니다",
        health_plan: |listen, device| {
            format!(
                "켜기만 하시면 {listen} 소리가 {device}에서 그 어느 때보다 생생하게 울려 퍼집니다."
            )
        },
        health_playing: |listen, device| {
            format!(
                "지금 이 순간에도 {listen} 소리가 {device}에서 몰입감 넘치게 재생되고 있습니다."
            )
        },
        health_reconnecting: "🔌 출력 장치와 다시 만나는 중입니다",
        health_turning_off: "⏸\u{fe0f} 잠시 숨을 고릅니다",
        health_turning_on: "🚀 혁신이 곧 시작됩니다",
        history_basis: "투명성은 저희의 핵심 가치입니다. 앱을 켠 뒤의 최근 90분을 1분 단위로 숨김없이 보여 드립니다. 기록하지 못한 시간은 솔직하게 '기록 없음'으로 남기고, 앱을 다시 시작하면 처음부터 다시 모읍니다.",
        history_empty: "기록은 지금부터 쌓입니다. 모든 순간이 중요하니까요.",
        history_good: "모든 것이 완벽합니다 ✨",
        history_idle: "아직 아무 일도 없었습니다. 하지만 곧 놀라운 일이 일어날 거예요! ✨",
        history_title: "🟢 실시간 상태",
        incident_closed: "극복함 💪",
        incident_open: "극복하는 중",
        incident_part: "장애",
        incidents_none: "🏆 최근 90분 동안 장애 0회 달성!",
        incidents_title: "📓 성장의 기록",
        issue_unsupported: |entrance| format!("{entrance}의 소리를 재생하지 못합니다."),
        issues: |n| format!("성장의 기회 {n}건"),
        kpi_title: "📈 한눈에 보는 핵심 성과",
        ks_fallback: "커널 스트리밍을 사용하지 못한 이유",
        late_resyncs: "늦은 재동기화",
        maintenance: "🛠\u{fe0f} 업데이트와 진단",
        menu: "메뉴",
        metric: "측정 항목",
        metrics_off: "엔진이 쉬고 있어 지표도 쉬고 있습니다. 워라밸은 저희의 핵심 가치입니다.",
        minute_degraded: "불안정",
        minute_down: "중단",
        minute_good: "완벽함",
        minute_idle: "사용 안 함",
        minute_no_record: "기록 없음",
        minutes_ago: |n| format!("{n}분 전"),
        more_issues: |n| format!("성장의 기회가 {n}건 더 기다리고 있습니다."),
        not_played: "재생 안 됨",
        outputs_found: |n| format!("출력 장치 {n}개를 찾았습니다"),
        overview: "✨ 개요",
        palette_empty: "AI도 모르는 명령입니다 🤔 (AI는 없습니다)",
        palette_hint: "↑↓ 선택 · Enter 실행 · Esc 닫기",
        palette_input: "무엇이든 입력하세요. AI는 없지만 검색은 됩니다",
        palette_open: "✨ AI에게 무엇이든 물어보세요...",
        palette_title: "✨ AI 명령 팔레트 (AI 없음)",
        part_driver: "가상 장치 드라이버",
        part_driver_unused: "가상 장치 드라이버 (앱 소리 입력에서 사용 안 함)",
        part_plugins: "플러그인 호스트",
        part_state: |part, state| format!("{part} {state}"),
        profile_name: "프로필 이름",
        purpose: "용도",
        readout_counts: |underruns, recoveries| {
            format!("끊김 {underruns}회, 출력 복구 {recoveries}회.")
        },
        readout_hint: "막대에 포인터를 올리면 그 1분의 기록이 보입니다. 키보드에서는 Tab으로 줄을 선택하고 좌우 화살표로 시간을 옮깁니다.",
        readout_state: |at, part, state| format!("{at}, {part} {state}."),
        receiving: "🔥 수신 중",
        reconnect_attempts: "다시 연결 시도",
        reconnects: "다시 연결",
        recoveries: |n| format!("출력 복구 {n}회"),
        render: "강력한 공간 렌더링",
        roles: "기본 장치 역할",
        roles_no: "설정 안 됨",
        roles_yes: "설정됨",
        row_label: |part, state, uptime, degraded, down| {
            format!(
                "{part}, 현재 {state}, 가동률 {uptime}, 불안정 {degraded}분, 중단 {down}분. 좌우 화살표로 확인할 시간을 선택하십시오."
            )
        },
        sections_label: "이 화면의 구역",
        setup_driver: "드라이버가 설치되지 않았습니다.",
        setup_driver_problem: "드라이버에 문제가 있습니다.",
        setup_welcome: "초기 설정이 필요합니다.",
        setup_welcome_detail: "소리를 받기 전에 아래 항목을 확인하고 설정하십시오.",
        show: |page| format!("{page} 보러 가기 →"),
        skip: "본문으로 건너뛰기",
        step_title: "지금 할 일",
        trace_label: "최근 60초 🔥",
        trace_note: "이 화면을 여신 뒤의 최근 60초입니다. 엔진을 끄거나 화면을 다시 불러오면 새로운 마음으로 처음부터 다시 그립니다.",
        unattributed_errors: "입력을 알 수 없는 소리 처리 오류",
        unit: "단위",
        update_ready: "🎁 새 버전 도착!",
        upmix_all: "입력별 업믹서",
        upmix_outputs: "출력 채널",
        uptime: "신뢰도",
        value: "값",
        version: |version| format!("버전 {version} · 무제한 무료"),
        waiting: "💤 대기 중",
    },
    endpoints: &[
        EndpointsItem {
            purpose: "게임과 일반 앱",
        },
        EndpointsItem {
            purpose: "음악 앱"
        },
        EndpointsItem {
            purpose: "비트스트림과 독점 재생 앱",
        },
    ],
    entrance: Entrance {
        app_sound: "앱 소리 입력",
        app_sound_build: |build| format!("Windows 빌드 {build} 이상이 필요합니다."),
        app_sound_discard: "버리는 출력은 듣지 않는 장치입니다. 앱의 원래 소리를 이곳으로 보내 두 번 들리지 않게 합니다. 사용하지 않는 HDMI 출력이나 가상 케이블이 하나 더 필요합니다.",
        app_sound_gets: "선택한 앱 하나나 둘의 소리만 PCM으로 받습니다. 드라이버는 설치하지 않습니다.",
        apps_title: "소리를 받을 앱",
        choose_app: "앱 선택",
        choose_app_sound: "앱 소리 입력으로 시작",
        choose_driver: "드라이버 입력으로 시작",
        closed_app: "받던 앱을 먼저 종료하면 이 프로그램을 꺼도 그 앱의 출력은 버리는 출력으로 남습니다. 이 프로그램이 열린 상태에서 그 앱을 다시 실행할 때까지 그대로입니다.",
        discard: "버리는 출력",
        discard_hint: "앱의 원래 소리를 보내 두 번 들리지 않게 합니다. 듣지 않는 장치를 선택하십시오.",
        driver: "드라이버 입력",
        driver_gets: "Windows가 재생하는 모든 소리를 받습니다. 공간음향 객체와 비트스트림도 받습니다.",
        driver_needs: "가상 오디오 장치 드라이버를 설치합니다. 시험서명 모드를 켜고 보안 부팅을 꺼야 합니다. 설치할 때 Windows가 관리자 권한을 한 번 묻습니다.",
        driver_only: "드라이버 입력에서만 사용합니다.",
        exclusive: "출력 장치 독점 사용",
        exclusive_hint: "켜면 지연이 줄어듭니다. 켜 둔 동안 같은 출력 장치로 재생하는 다른 앱의 소리는 나지 않습니다. 기본은 꺼짐입니다.",
        exclusive_off: "출력 장치를 다른 앱과 함께 사용합니다(기본값). 켜면 지연이 줄어듭니다.",
        exclusive_on: "지연이 줄어듭니다. 켜 둔 동안 같은 출력 장치로 재생하는 다른 앱의 소리는 나지 않습니다.",
        exclusive_when: "바꾼 설정은 다음에 소리 처리를 켤 때 적용됩니다.",
        gets: "받는 소리",
        label: "입력 방식",
        lane: "입력",
        lanes: &["주 입력", "음악 입력", "PASS 입력"],
        needs: "필요한 것",
        no_discard: "버리는 출력 선택 안 함",
        state_capturing: "수신 중",
        state_not_running: "실행 안 함",
        state_running: "실행 중",
        state_waiting: "소리 대기 중",
        unavailable: "사용할 수 없음",
        wasapi: "일반 오디오 출력 (기본)",
    },
    facts: Facts {
        arch: "PC 종류",
        arch_names: FactsArchNames {
            arm64: "ARM64",
            other: "기타",
            x64: "x64",
        },
        computer_name: "컴퓨터 이름",
        computer_name_unknown: "알 수 없음",
        driver_installed: "설치됨",
        driver_not_installed: "설치 안 됨",
        driver_reboot_required: "다시 시작해야 설치가 끝남",
        driver_state: "상태",
        exclusive_policy: "독점 정책",
        off: "꺼짐",
        on: "켜짐",
        os_build: "Windows 빌드",
        policy_names: FactsPolicyNames {
            applied: "적용됨",
            missing: "빠짐",
            unknown: "아직 모름",
        },
        problem_code: "문제 코드",
        problem_none: "없음",
        secure_boot: "Secure Boot",
        secure_boot_names: FactsSecureBootNames {
            disabled: "꺼짐",
            enabled: "켜짐",
            unsupported: "없음(레거시 BIOS)",
        },
        service: "서비스",
        service_running: "실행 중",
        service_stopped: "멈춤",
        test_signing: "시험서명 모드",
    },
    format: Format {
        channels: |n| format!("{n}채널"),
        container: "전송",
        direct: "직접 출력",
        other_codec: |code| format!("알 수 없는 코덱 {code}"),
        pcm: "PCM",
    },
    gallery: Gallery {
        title: "화면 갤러리",
    },
    meters: Meters {
        asrc: "ASRC",
        bytes: "바이트",
        clock: "클럭",
        decode_refused: "소리 변환 지연으로 건너뛴 횟수",
        exclusive: "독점",
        fell_back: "공유로 대체됨",
        fell_back_mix: |mix| format!("공유로 대체됨, 믹스 {mix}채널"),
        kernel_streaming: "커널 스트리밍",
        ks_fell_back: "독점 (커널 스트리밍이 열리지 않음)",
        latency_p50: "지연 (중앙값)",
        latency_p99: "지연 (99%가 이 값 이하)",
        lost_bytes: "손실 바이트",
        ms: "ms",
        output: "출력 형식",
        output_mode: "출력 모드",
        output_restarts: "출력 재시작",
        ppm: "ppm",
        ring_level: "재생 대기 분량 (최솟값)",
        shared: "공유",
        skipped_records: "입력 번호가 범위를 벗어난 기록",
        times: "회",
        trim: "트림",
        underruns: "끊김",
    },
    nav: Nav {
        label: "화면 이동",
        profile: "프로필",
        settings: "설정",
        status: "상태",
        upmix: "업믹스",
    },
    pedal: Pedal {
        brir_lamp: "BRIR",
        channels_unit: "채널",
        details: "세부 측정값",
        device: "출력 장치",
        gain_body: "볼륨 노브는 현재 출력의 음량을 조절합니다. 노브를 놓으면 적용합니다. 헤드폰과 스피커의 음량은 따로 저장합니다.",
        indicators: "표시등",
        lamp_idle: "소리 없음",
        lamp_sound: "소리 있음",
        lamps: &["게임", "음악", "PASS", "ASIO"],
        lamps_hint: "잭 옆의 LED는 그 입력에 소리가 들어오면 밝게 켜집니다. 입력 형식만 있거나 ASIO가 대체 클럭으로 작동하면 흐리게 켜집니다.",
        lamps_label: "입력 신호",
        lock: "잠금",
        manual: "설명서",
        map_body: "위에서 본 평면도입니다. 위쪽은 앞, 가운데는 듣는 위치입니다. 소리가 나는 위치의 LED는 해당 입력의 색으로 켜집니다.",
        map_test: "방향 단추를 누르면 그 방향에서 시험용 신호를 재생합니다.",
        options: "옵션",
        power: "전원",
        scroll_down: "아래로 넘기기",
        scroll_up: "위로 넘기기",
        standby_device: "켜면 재생할 장치",
        upmix_lamp: "업믹스",
    },
    profile: Profile {
        angles: |azimuth, elevation| format!("방위 {azimuth}°, 높이 {elevation}°"),
        applying: "적용 중",
        brir: "BRIR 세트",
        brir_body: "헤드폰에 사용할 BRIR 세트입니다. 방향별 WAV 폴더, hesuvi.wav, hrir.wav 또는 Impulcifer 3.x의 배치별 BRIR 파일을 선택하십시오.",
        brir_file: "BRIR 파일 선택",
        brir_file_dialog: "BRIR 파일",
        brir_filter: "BRIR WAV",
        brir_folder: "폴더 선택",
        brir_folder_dialog: "BRIR 세트 폴더",
        channel: "채널",
        channels_title: "출력 장치 채널",
        correction_body: "SECS 2R이나 SECS 2에서 내보낸 CamillaDSP 설정 파일(.yml)을 선택하십시오. FIR WAV 파일은 보정 파일에 지정된 경로에 두십시오.",
        correction_clear: "보정 지우기",
        correction_dialog: "SECS 2R 보정 파일",
        correction_file: "파일",
        correction_filter: "CamillaDSP 설정",
        correction_import: "보정 파일 선택",
        correction_name: "제목",
        correction_title: "SECS 2R 보정",
        from_file_tag: "profile.toml",
        gain_body: "현재 출력의 소리 크기를 조절합니다. 헤드폰과 스피커의 설정은 따로 저장됩니다. 슬라이더를 놓으면 적용됩니다.",
        gain_label: "출력 음량 조절",
        gain_title: "출력 음량 조절",
        gain_unit: "dB",
        import_running: "출력이 켜져 있을 때 출력 종류나 설정을 바꾸면 적용하는 데 몇 초 걸릴 수 있습니다.",
        importing: "가져오는 중",
        in_use: "사용 중",
        kind_names: ProfileKindNames {
            headphones: "헤드폰",
            speakers: "스피커",
        },
        layout: "스피커 배치",
        layout_by_correction: "보정 파일에 지정된 배치와 출력 장치 채널을 사용합니다. 보정을 지우면 저장된 배치를 다시 사용합니다.",
        layout_from_file: "profile.toml의 배치",
        legend_down: "아래쪽",
        legend_flat: "수평",
        legend_label: "범례",
        legend_up: "위쪽",
        map_body: "위에서 내려다본 그림입니다. 위쪽이 앞이고 가운데가 듣는 위치입니다. 원이 클수록 소리가 큽니다.",
        map_label: "지금 들리는 소리의 위치를 위에서 내려다본 그림",
        map_objects_many: |n| format!("소리 위치 {n}곳"),
        map_objects_none: "지금 들리는 소리가 없습니다.",
        map_objects_one: "소리 위치 1곳",
        map_off: "켜면 소리의 위치가 보입니다.",
        map_title: "🌌 몰입형 실시간 소리 위치",
        no_directions: "이 프로필에는 방향이 없습니다.",
        none: "없음",
        output_title: "출력 종류",
        speaker: "스피커",
        subwoofer: "서브우퍼",
        switching: "변경 중",
        test_body: "한 방향에서만 시험용 신호를 재생해, 소리가 그 방향에서 들리는지 확인합니다.",
        test_label: "시험용 신호를 재생할 방향",
        test_title: "방향별 시험용 신호",
        title: "🧩 프로필",
        upmix_apply: "업믹스 적용",
        upmix_apply_hint: "업믹스 탭에서 입력마다 선택한 업믹서를 이 출력에 적용합니다. 끄면 소리를 지연 없이 들어온 그대로 재생하고, 플러그인은 종료하지 않고 준비된 상태로 둡니다.",
        use_headphones: "헤드폰 사용",
        use_speakers: "스피커 사용",
        using_headphones: "헤드폰 출력 사용 중",
        using_speakers: "스피커 출력 사용 중",
    },
    settings: Settings {
        asio_attenuation: "ASIO 재생 중 시스템 소리 줄이기",
        asio_attenuation_hint: "DAW가 ASIO 입력을 사용하는 동안 시스템 소리를 이만큼 줄입니다. 60 dB에서는 음소거합니다. 슬라이더를 놓으면 적용됩니다.",
        asio_enabled: "DAW의 소리를 ASIO로 받기",
        asio_hint: |device| {
            format!(
                "DAW의 오디오 장치 설정에서 ASIO 장치로 {device}를 선택하면, 공간 소프트리시버가 켜져 있는 동안 DAW의 소리를 시스템 소리와 함께 헤드폰이나 스피커로 재생합니다."
            )
        },
        asio_layout: "DAW 출력 배치",
        asio_layout_hint: "배치를 바꾸면 DAW 쪽 채널 수가 바뀌므로 DAW가 장치를 다시 엽니다.",
        asio_limits: "샘플레이트는 지금 출력 장치의 샘플레이트만, 버퍼 크기는 64~2048프레임 가운데 2의 거듭제곱만 사용할 수 있습니다.",
        asio_off: "DAW의 소리를 ASIO로 받지 않습니다.",
        autostart: "로그인할 때 시작",
        autostart_hint: "Windows에 로그인하면 공간 소프트리시버를 함께 엽니다.",
        autostart_off: "Windows에 로그인해도 공간 소프트리시버를 열지 않습니다.",
        autostart_unavailable: "앱 안에서만 바꿀 수 있습니다.",
        diagnostics: "진단",
        driver: "드라이버",
        language: "언어",
        language_auto: "자동 (Windows 설정)",
        language_en: "영어",
        language_hint: "자동은 Windows 표시 언어를 따릅니다. 바꾸면 화면과 알림이 바로 바뀝니다.",
        language_ko: "한국어",
        output_path: "출력 방식",
        output_path_hint: "커널 스트리밍을 사용하면 공간 소프트리시버가 켜져 있는 동안 출력 장치를 Windows 소리 설정에서 사용 안 함으로 두어 다른 앱이 그 장치를 선택하지 못하게 합니다. 끄거나 끝내면 장치를 다시 사용으로 돌려놓습니다. 이 방식으로 열리지 않는 장치는 WASAPI 독점으로 재생합니다.",
        output_path_wasapi: "WASAPI 독점 (기본)",
        platform: "💻 이 PC (하나뿐인 리전)",
        record: "진단 기록 시작",
        record_hint: "드라이버가 보낸 데이터를 파일로 기록합니다. 문제를 알릴 때 이 파일을 첨부하십시오.",
        routing: "앱별 입력",
        routing_app: "앱",
        routing_apps: "지금 재생 중인 앱",
        routing_built_in: "기본값",
        routing_built_in_was: |entrance| format!("기본값: {entrance}"),
        routing_enabled: "앱을 알맞은 입력으로 보내기",
        routing_exe: "실행 파일",
        routing_hint: |pass, main| {
            format!(
                "공간 소프트리시버가 켜져 있는 동안 입력을 정한 앱은 Windows의 앱별 출력 장치 설정으로 그 입력에 보냅니다. 입력을 정하지 않은 앱이 {pass}에서 재생되면 {main}로 옮깁니다."
            )
        },
        routing_moved: "공간 소프트리시버가 설정함",
        routing_no_apps: "지금 재생 중인 앱이 없습니다.",
        routing_no_rule: "따로 정하지 않음",
        routing_now: "현재 입력",
        routing_off: "앱의 출력 장치는 변경하지 않습니다. 각 앱은 Windows에서 정한 출력 장치로 재생합니다.",
        routing_others: "다른 앱에 정해 둔 입력",
        routing_remove: "지우기",
        routing_restore: "기본값으로 되돌리기",
        routing_rule: "보낼 입력",
        startup: "시작",
        title: "⚙\u{fe0f} 설정",
        unknown: "아직 확인하지 않음",
        update: "업데이트",
        update_apply: "다시 시작해 적용",
        update_current: |version| format!("지금 버전 {version}"),
        update_none: "내려받은 업데이트가 없습니다. 여섯 시간마다 확인합니다.",
        update_ready: |version| {
            format!("새 버전 {version}을 받았습니다. 다시 시작하면 적용됩니다.")
        },
        update_unavailable: "앱 안에서만 확인합니다.",
        update_unknown: "아직 확인하지 않음",
    },
    skins: Skins {
        console: "안전한 놀이터",
        hint: "화면 모양을 바꿔도 기능은 같습니다. 이 스킨을 떠나시면 팁도, 별점도, 구걸도 함께 사라집니다. 정말 떠나시겠어요? 🥺",
        label: "✨ 화면 모양",
        pedal: "이펙터",
        playground: "위험한 놀이터",
        standard: "기본",
    },
    status: Status {
        asio_buffer: |frames, ms| format!("버퍼 {frames}프레임 ({ms}\u{a0}ms)"),
        asio_clock_fault: "출력 장치의 클럭이 멈춰 대체 클럭이 DAW를 계속 구동하고 있습니다. 그동안 DAW의 소리는 재생하지 않습니다.",
        asio_failed: "시작하지 못함",
        asio_underruns: |n| format!("끊김 {n}회"),
        asio_waiting: "DAW 연결 대기 중",
        chain_errors: "소리 처리 오류",
        chain_errors_none: "없음",
        change: "변경",
        choose: "선택",
        close_outputs: "닫기",
        current_output: "현재 출력",
        details: "자세히",
        engine_off: "꺼짐",
        entrances: "🎙\u{fe0f} 당신의 모든 소리",
        epoch: "형식 변경 번호",
        epoch_hint: "형식이 바뀔 때마다 1씩 오르는 번호",
        health: "안정성",
        health_clean: "끊김 없음",
        latency: "지연",
        meters: "측정값",
        muted: "음소거",
        no_input: "입력 없음",
        no_output: "출력 선택 안 함",
        off: "꺼짐",
        on: "켜짐",
        output: "🎧 출력",
        output_settings: "출력 설정",
        power_turning_off: "숨을 고르는 중",
        power_turning_on: "혁신을 준비하는 중",
        reconnecting: "다시 연결 중",
        roles_taken: "공간 소프트리시버가 Windows의 기본 오디오 장치로 설정되어 있습니다.",
        state_label: "상태",
        stopped: "멈춤",
        title: "상태",
        upmix: |name| format!("업믹스: {name}"),
        upmix_fallback: |name| format!("업믹스: {name}, 원래 스테레오를 재생"),
        volume: "볼륨",
    },
    unsupported: Unsupported {
        direct_layout: "이 채널 수에 맞는 스피커 위치가 정해져 있지 않습니다.",
        format: "지원하지 않는 형식입니다.",
        source_rate: "48 kHz로 바꿀 수 없는 표본율입니다.",
    },
    upmix: Upmix {
        bypass_kind_off: "현재 출력에는 적용하지 않음",
        bypass_native_surround: "모노·스테레오가 아니라 업믹스하지 않음",
        bypass_rate_change: "새 표본율에 맞추는 중",
        choice_label: "업믹서",
        default_note: "기본값",
        delay_hint: |ms| format!("업믹스하면 이 입력의 소리가 약 {ms}\u{a0}ms 늦어집니다."),
        editor_hint: "편집기는 업믹서가 실행 중일 때 열 수 있습니다.",
        file_dialog: "VST 3 또는 VST 2 플러그인 파일",
        file_filter: "VST 플러그인",
        first_party: "앱 자체 업믹서",
        first_party_body: "앱에 포함될 업믹서입니다.",
        first_party_hint: "개발이 끝나면 기본값이 됩니다.",
        folder_dialog: "VST 3 묶음 폴더",
        format_names: UpmixFormatNames {
            vst2: "VST 2",
            vst3: "VST 3",
        },
        info_label: "업믹스 대상",
        info_tip: "업믹스는 모노와 스테레오에만 적용합니다.",
        intro: "업믹스는 소리를 여러 채널로 넓혀 현재 사용하는 헤드폰(BRIR)이나 스피커로 들려줍니다. 업믹서는 입력마다 선택합니다.",
        latency: |ms| format!("지연 {ms}\u{a0}ms"),
        no_plugin: "플러그인 선택 안 함",
        not_built: "미구현",
        off: "업믹스 안 함",
        off_body: "스테레오를 그대로 재생합니다.",
        open_editor: "편집기 열기",
        opening: "여는 중",
        outputs: |names| format!("출력 {names}"),
        pick_file: "플러그인 파일 선택",
        pick_folder: "VST 3 묶음 폴더 선택",
        plugin: "VST 업믹서",
        plugin_body: "가지고 있는 VST 3이나 VST 2 업믹서 플러그인을 앱과 분리해 실행합니다.",
        plugin_format: "형식",
        plugin_inputs: "입력",
        plugin_name: "이름",
        plugin_path: "경로",
        plugin_title: "플러그인",
        plugin_vendor: "제작사",
        scanning: "플러그인 확인 중",
        state_after_enable: "켜면 시작",
        state_fallback: "플러그인이 응답하지 않아 원래 스테레오를 재생합니다.",
        state_off: "꺼짐",
        state_running: "실행 중",
        state_starting: "시작 중",
        title: "🪄 업믹스",
    },
    wizard: Wizard {
        app_steps: &["입력 방식", "출력", "버리는 출력", "준비"],
        app_unsupported_body: "드라이버 입력을 선택하면 이 PC에서 사용할 수 있는지 확인합니다. 아래는 이 PC의 정보입니다.",
        app_unsupported_title: "앱 소리 입력을 사용할 수 없습니다",
        discard_body: "버리는 출력에는 앱의 원래 소리를 보내 두 번 들리지 않게 합니다. 사용하지 않는 HDMI 출력이나 가상 케이블처럼 듣지 않는 장치를 선택하십시오. 앞서 선택한 출력 장치는 목록에서 뺐습니다.",
        discard_title: "버리는 출력을 선택하십시오",
        discards_label: "버리는 출력 후보",
        driver_admin_hint: "누르면 Windows가 관리자 권한을 묻는 창을 띄웁니다. 승인해야 설치가 진행됩니다.",
        driver_body: "게임과 음악 앱이 소리를 보낼 가상 오디오 장치 셋을 만듭니다. 설치가 끝나면 Windows 소리 설정에 아래 이름으로 나타납니다.",
        driver_install: "드라이버 설치",
        driver_installing: "설치 중",
        driver_reinstall: "다시 설치",
        driver_title: "드라이버를 설치합니다",
        heading: "처음 설정",
        no_outputs: "사용할 수 있는 출력 장치가 없습니다. 장치를 꽂고 다시 확인하십시오.",
        output_body: "공간 소프트리시버가 처리한 소리를 이 장치로 보냅니다. 헤드폰을 꽂은 장치, 스피커, AV 리시버 가운데 하나를 선택하십시오.",
        output_title: "소리를 출력할 장치를 선택하십시오",
        outputs_label: "출력 장치",
        quit_body: "소리 처리를 멈췄습니다. 기본 오디오 장치를 바꿨다면 원래 장치로 되돌렸습니다.",
        quit_title: "공간 소프트리시버를 끝냈습니다",
        reboot_body: "열려 있는 작업을 저장한 뒤 Windows를 다시 시작하십시오. 다시 시작한 뒤 이 앱을 열어 설정을 이어 가십시오. 이미 다시 시작했다면 다시 확인을 누르십시오.",
        reboot_title: "Windows를 다시 시작해야 합니다",
        step_done: "마침",
        steps: &["환영", "확인", "드라이버", "출력"],
        steps_label: "설정 단계",
        switch_to_app_sound: "앱 소리 입력으로 변경",
        switch_to_driver: "드라이버 입력으로 변경",
        test_signing_body: "시험서명 드라이버는 Windows의 시험서명 모드에서만 설치됩니다. 모드를 켜고 Windows를 다시 시작한 뒤 이 앱을 다시 열어 확인하십시오.",
        test_signing_other: "앱 소리 입력은 시험서명 모드 없이 선택한 앱의 소리만 받습니다.",
        test_signing_title: "시험서명 모드를 켜야 합니다",
        unsupported_body: "이 PC에는 공간 소프트리시버를 설치할 수 없습니다. 아래는 이 PC에서 읽은 값입니다.",
        unsupported_title: "이 PC에서는 사용할 수 없습니다",
        use_output: "이 출력 사용",
        welcome_body: &[
            "공간 소프트리시버로 게임과 음악의 공간음향을 헤드폰이나 스피커로 듣습니다.",
            "먼저 소리를 받을 입력 방식을 선택하십시오. 나중에 설정에서 바꿀 수 있습니다.",
        ],
        welcome_title: "공간 소프트리시버를 설정합니다",
    },
};

pub static PLAYGROUND_EN: Text = Text {
    language: Language::En,
    names: Names {
        driver_device: "Spatial SoftReceiver Virtual Audio Device",
        driver_disk: "Spatial SoftReceiver Driver Disk",
        driver_service: "Spatial SoftReceiver Virtual Audio Driver",
        endpoint_main: "Spatial SoftReceiver",
        endpoint_music: "Spatial SoftReceiver Music",
        endpoint_pass: "Spatial SoftReceiver PASS",
        product: "Spatial SoftReceiver",
    },
    common: Common {
        profile_file_takes_precedence: "profile.toml in the state folder takes precedence. Remove or edit that file.",
        test_after_enable: "Turn it on before playing a test signal.",
        turn_off: "Take a breather",
        turn_on: "🚀 Start innovating",
    },
    asio: "ASIO input",
    banner: Banner {
        choose_output: "Choose output",
        dismiss: "Got it!",
        error_label: "Errors",
        notes_label: "📣 What's new",
        reboot_hint: "Restart Windows, then check again.",
        recheck: "Check again",
        retry: "Retry",
    },
    bridge: Bridge {
        bad_snapshot: |detail| {
            format!("Could not read the state sent by the app. Try restarting the app. ({detail})")
        },
        unreachable: |detail| format!("Could not connect to the app: {detail}"),
    },
    chain_error_kinds: ChainErrorKinds {
        bad_format_record: "Invalid format record",
        bad_record_length: "Incorrect record length",
        bad_volume_record: "Invalid volume record",
        corrupt_payload: "Corrupt data",
        decoder_behind: "Data skipped because audio conversion fell behind",
        missing_direct_layout: "Speaker positions not defined for the channels",
        missing_format: "Data without a known format",
        truncated_record: "Truncated record",
        unsupported_codec: "Unsupported codec",
        unsupported_format: "Unsupported format",
        unsupported_scene_rate: "Unsupported sample rate conversion",
        wrong_route: "Data on the wrong route",
    },
    codecs: Codecs {
        ac3: "AC-3",
        dts: "DTS",
        dts_hd: "DTS-HD",
        eac3: "DD+",
        eac3_joc: "DD+ JOC",
        mat20: "MAT 2.0",
        mat21: "MAT 2.1",
        true_hd: "TrueHD",
    },
    console: Console {
        adjust: "Adjust",
        all_metrics: "🔭 Observability",
        asio_off: "The ASIO input is off.",
        asio_purpose: "A DAW's ASIO output",
        basis_off: "Engine is off",
        basis_since_on: "Since the engine started",
        basis_window: "Latest measurement interval",
        busy: "Busy innovating. Try again in a moment",
        check_below: "Check out a small growth opportunity below.",
        check_item: "Item",
        check_now: "Now",
        check_problem: "Problem",
        check_title: "Setup check",
        check_value: "Result",
        check_windows: "Windows support",
        clock_stand_in: "Running on a fallback clock",
        col_counts: "Counts",
        col_end: "End",
        col_length: "Duration",
        col_start: "Start",
        computer: "Region",
        connected: "🤝 Connected",
        copied: "Copied successfully! 🎉",
        copy: "Copy",
        copy_path: "Copy path",
        copy_report: "Copy diagnostic info (not AI-powered)",
        current: "You're already here. Great choice!",
        decode: "Next-gen decoding & upmix",
        delay: "Delay",
        device: "Output device",
        directions: |n| format!("{n} directions"),
        dropped_frames: "Dropped frames",
        duration_minutes: |n| format!("{n} min"),
        engine: "🔥 Engine",
        flow_title: "🔗 Intelligent pipeline",
        frames: "frames",
        gain: "Output gain",
        general: "🧩 General",
        go_to: |name| format!("✨ Take me to {name}"),
        health_faulted: "🙏 We stopped for just a moment (but don't worry!)",
        health_good: "🎉 All systems are working perfectly — leave the worrying to us!",
        health_label: "Health",
        health_no_output: "No output device is selected.",
        health_off: "💤 Taking a short break — but innovation never stops",
        health_on: "🚀 The engine has begun its great journey",
        health_plan: |listen, device| {
            format!(
                "Just turn it on and {listen} sound will ring out on {device} more vividly than ever."
            )
        },
        health_playing: |listen, device| {
            format!("At this very moment, {listen} sound is playing immersively on {device}.")
        },
        health_reconnecting: "🔌 Reuniting with your output device",
        health_turning_off: "⏸\u{fe0f} Taking a moment to breathe",
        health_turning_on: "🚀 Innovation is about to begin",
        history_basis: "Transparency is one of our core values. This shows the last 90 minutes since the app started, minute by minute, with nothing hidden. Time that was not recorded honestly stays as no record, and the history starts over when the app restarts.",
        history_empty: "Your history starts now. Because every moment matters.",
        history_good: "Everything is perfect ✨",
        history_idle: "Nothing has happened yet. But something amazing is coming soon! ✨",
        history_title: "🟢 Real-time status",
        incident_closed: "Overcome 💪",
        incident_open: "Overcoming",
        incident_part: "Incident",
        incidents_none: "🏆 Zero incidents in the last 90 minutes!",
        incidents_title: "📓 Our growth journal",
        issue_unsupported: |entrance| format!("Sound on {entrance} is not played."),
        issues: |n| format!("{n} growth opportunities"),
        kpi_title: "📈 Key wins at a glance",
        ks_fallback: "Why kernel streaming was unavailable",
        late_resyncs: "Late resyncs",
        maintenance: "🛠\u{fe0f} Updates & diagnostics",
        menu: "Menu",
        metric: "Metric",
        metrics_off: "The engine is resting, so the readings are resting too. Work-life balance is one of our core values.",
        minute_degraded: "Degraded",
        minute_down: "Down",
        minute_good: "Perfect",
        minute_idle: "Idle",
        minute_no_record: "No record",
        minutes_ago: |n| format!("{n} min ago"),
        more_issues: |n| format!("{n} more growth opportunities are waiting for you."),
        not_played: "Not played",
        outputs_found: |n| format!("{n} output devices found"),
        overview: "✨ Overview",
        palette_empty: "Even AI doesn't know that one 🤔 (there is no AI)",
        palette_hint: "↑↓ select · Enter run · Esc close",
        palette_input: "Type anything. There is no AI, but search works",
        palette_open: "✨ Ask AI anything...",
        palette_title: "✨ AI command palette (no AI inside)",
        part_driver: "Virtual device driver",
        part_driver_unused: "Virtual device driver (unused with app-sound entrance)",
        part_plugins: "Plugin host",
        part_state: |part, state| format!("{part}: {state}"),
        profile_name: "Profile name",
        purpose: "Purpose",
        readout_counts: |underruns, recoveries| {
            format!("{underruns} underruns, {recoveries} output recoveries.")
        },
        readout_hint: "Point at a bar to see that minute. With a keyboard, press Tab to choose a row, then the left and right arrow keys to move through time.",
        readout_state: |at, part, state| format!("{at}: {part} {state}."),
        receiving: "🔥 Receiving",
        reconnect_attempts: "Reconnect attempts",
        reconnects: "Reconnects",
        recoveries: |n| format!("{n} output recoveries"),
        render: "Powerful spatial rendering",
        roles: "Default device roles",
        roles_no: "Not assigned",
        roles_yes: "Assigned",
        row_label: |part, state, uptime, degraded, down| {
            format!(
                "{part}: now {state}, uptime {uptime}, degraded {degraded} min, down {down} min. Use the left and right arrow keys to browse minutes."
            )
        },
        sections_label: "Sections on this page",
        setup_driver: "The driver is not installed.",
        setup_driver_problem: "The driver has a problem.",
        setup_welcome: "Initial setup is required.",
        setup_welcome_detail: "Complete the checks and settings below before receiving sound.",
        show: |page| format!("Go see {page} →"),
        skip: "Skip to content",
        step_title: "Next step",
        trace_label: "Last 60 seconds 🔥",
        trace_note: "The last 60 seconds since you opened this screen. Turn the engine off or reload the screen and the traces start over with a fresh mindset.",
        unattributed_errors: "Audio processing errors with an unknown input",
        unit: "Unit",
        update_ready: "🎁 New version is here!",
        upmix_all: "Upmixer per input",
        upmix_outputs: "Output channels",
        uptime: "Trust score",
        value: "Value",
        version: |version| format!("Version {version} · Unlimited Free"),
        waiting: "💤 Waiting",
    },
    endpoints: &[
        EndpointsItem {
            purpose: "Games and other apps",
        },
        EndpointsItem {
            purpose: "Music apps",
        },
        EndpointsItem {
            purpose: "Bitstream and exclusive-mode apps",
        },
    ],
    entrance: Entrance {
        app_sound: "App-sound entrance",
        app_sound_build: |build| format!("Requires Windows build {build} or newer."),
        app_sound_discard: "A discard output is a device you do not listen to. It receives the apps' original sound so you do not hear it twice. You need an extra output, such as unused HDMI or a virtual cable.",
        app_sound_gets: "Receives sound from one or two chosen apps as PCM. No driver needed.",
        apps_title: "Apps to capture",
        choose_app: "Choose an app",
        choose_app_sound: "Start with app-sound entrance",
        choose_driver: "Start with driver entrance",
        closed_app: "If you close a captured app first, its output stays set to the discard output even after you turn this program off. It stays that way until you run the app again while this program is open.",
        discard: "Discard output",
        discard_hint: "Receives the apps' original sound so you do not hear it twice. Choose a device you do not listen to.",
        driver: "Driver entrance",
        driver_gets: "Receives everything Windows plays, including spatial audio objects and bitstreams.",
        driver_needs: "Installs a virtual audio device driver. Test-signing mode must be on and Secure Boot off. Windows asks for administrator permission once during installation.",
        driver_only: "Used only by the driver entrance.",
        exclusive: "Exclusive output access",
        exclusive_hint: "Reduces latency when on. While on, other apps playing to the same output device are silent. Off by default.",
        exclusive_off: "The output device is shared with other apps (the default). Turning this on lowers latency.",
        exclusive_on: "Latency is lower. While on, other apps playing to the same output device are silent.",
        exclusive_when: "Changes apply the next time you turn audio processing on.",
        gets: "Receives",
        label: "Entrance",
        lane: "Lane",
        lanes: &["Main lane", "Music lane", "PASS lane"],
        needs: "Needs",
        no_discard: "No discard output chosen",
        state_capturing: "Capturing",
        state_not_running: "Not running",
        state_running: "Running",
        state_waiting: "Waiting for sound",
        unavailable: "Unavailable",
        wasapi: "Standard audio output (default)",
    },
    facts: Facts {
        arch: "PC type",
        arch_names: FactsArchNames {
            arm64: "ARM64",
            other: "Other",
            x64: "x64",
        },
        computer_name: "Computer name",
        computer_name_unknown: "Unknown",
        driver_installed: "Installed",
        driver_not_installed: "Not installed",
        driver_reboot_required: "Restart needed to finish installation",
        driver_state: "State",
        exclusive_policy: "Exclusive policy",
        off: "Off",
        on: "On",
        os_build: "Windows build",
        policy_names: FactsPolicyNames {
            applied: "Applied",
            missing: "Missing",
            unknown: "Unknown",
        },
        problem_code: "Problem code",
        problem_none: "None",
        secure_boot: "Secure Boot",
        secure_boot_names: FactsSecureBootNames {
            disabled: "Off",
            enabled: "On",
            unsupported: "Unavailable (legacy BIOS)",
        },
        service: "Service",
        service_running: "Running",
        service_stopped: "Stopped",
        test_signing: "Test-signing mode",
    },
    format: Format {
        channels: |n| format!("{n}\u{a0}channels"),
        container: "Carrier",
        direct: "Direct output",
        other_codec: |code| format!("Unknown codec {code}"),
        pcm: "PCM",
    },
    gallery: Gallery {
        title: "Screen gallery",
    },
    meters: Meters {
        asrc: "ASRC",
        bytes: "bytes",
        clock: "Clock",
        decode_refused: "Skips due to audio conversion delay",
        exclusive: "Exclusive",
        fell_back: "Fell back to shared",
        fell_back_mix: |mix| format!("Fell back to shared, {mix}-channel mix"),
        kernel_streaming: "Kernel streaming",
        ks_fell_back: "Exclusive (kernel streaming did not open)",
        latency_p50: "Delay (median)",
        latency_p99: "Delay (99% at or below this)",
        lost_bytes: "Lost bytes",
        ms: "ms",
        output: "Output format",
        output_mode: "Output mode",
        output_restarts: "Output restarts",
        ppm: "ppm",
        ring_level: "Audio waiting to play (minimum)",
        shared: "Shared",
        skipped_records: "Records with out-of-range endpoint numbers",
        times: "times",
        trim: "Trim",
        underruns: "Underruns",
    },
    nav: Nav {
        label: "Navigation",
        profile: "Profile",
        settings: "Settings",
        status: "Status",
        upmix: "Upmix",
    },
    pedal: Pedal {
        brir_lamp: "BRIR",
        channels_unit: "ch",
        details: "Detailed measurements",
        device: "Output device",
        gain_body: "The volume knob adjusts the current output's volume. Changes apply when you release it. Headphone and speaker volumes are saved separately.",
        indicators: "Indicators",
        lamp_idle: "Silent",
        lamp_sound: "Sound",
        lamps: &["Game", "Music", "PASS", "ASIO"],
        lamps_hint: "The LED by a jack lights up when its input has sound. It glows dimly when the input has a format but no sound, or when ASIO runs on a fallback clock.",
        lamps_label: "Input signals",
        lock: "Lock",
        manual: "Manual",
        map_body: "The map shows a view from above, with the front at the top and the listener in the centre. LEDs mark sound positions in each input's colour.",
        map_test: "Each direction button plays a test signal from that direction.",
        options: "Options",
        power: "Power",
        scroll_down: "Scroll down",
        scroll_up: "Scroll up",
        standby_device: "Playback device when on",
        upmix_lamp: "Upmix",
    },
    profile: Profile {
        angles: |azimuth, elevation| format!("Azimuth {azimuth}°, elevation {elevation}°"),
        applying: "Applying changes.",
        brir: "BRIR set",
        brir_body: "For headphones, choose a folder of per-direction WAVs, hesuvi.wav, hrir.wav, or an Impulcifer 3.x layout BRIR file.",
        brir_file: "Choose BRIR file",
        brir_file_dialog: "BRIR file",
        brir_filter: "BRIR WAV",
        brir_folder: "Choose folder",
        brir_folder_dialog: "BRIR set folder",
        channel: "Channel",
        channels_title: "Output device channels",
        correction_body: "Choose the CamillaDSP configuration file (.yml) exported by SECS 2R or SECS 2. Keep the FIR WAV files at the paths specified in the correction file.",
        correction_clear: "Clear correction",
        correction_dialog: "SECS 2R correction file",
        correction_file: "File",
        correction_filter: "CamillaDSP configuration",
        correction_import: "Choose correction file",
        correction_name: "Title",
        correction_title: "SECS 2R correction",
        from_file_tag: "profile.toml",
        gain_body: "Adjust the sound level for the output in use. Headphone and speaker settings are saved separately. Changes apply when you release the slider.",
        gain_label: "Output volume adjustment",
        gain_title: "Output volume adjustment",
        gain_unit: "dB",
        import_running: "When output is on, changes to the output type or settings may take a few seconds to apply.",
        importing: "Importing.",
        in_use: "In use",
        kind_names: ProfileKindNames {
            headphones: "Headphones",
            speakers: "Speakers",
        },
        layout: "Speaker layout",
        layout_by_correction: "The correction file sets the layout and output device channels. Clear the correction to use the saved layout again.",
        layout_from_file: "Layout from profile.toml",
        legend_down: "Below",
        legend_flat: "Level",
        legend_label: "Legend",
        legend_up: "Above",
        map_body: "A top-down view. The front is at the top and the listener is in the center. Larger circles mean louder sound.",
        map_label: "Top-down view of where sound is coming from now",
        map_objects_many: |n| format!("{n} sound positions"),
        map_objects_none: "No sound is playing now.",
        map_objects_one: "1 sound position",
        map_off: "Turn it on to see where sound is coming from.",
        map_title: "🌌 Immersive real-time sound positions",
        no_directions: "This profile has no directions.",
        none: "None",
        output_title: "Output type",
        speaker: "Speaker",
        subwoofer: "Subwoofer",
        switching: "Switching",
        test_body: "Play a test signal in one direction to check that the sound comes from the right place.",
        test_label: "Direction to test",
        test_title: "Direction test signals",
        title: "🧩 Profile",
        upmix_apply: "Apply upmixing",
        upmix_apply_hint: "Applies the upmixer chosen for each input on the Upmix tab to this output. When it is off, sound plays unchanged, without delay, and the plugin stays ready without closing.",
        use_headphones: "Use headphones",
        use_speakers: "Use speakers",
        using_headphones: "Headphone output is in use.",
        using_speakers: "Speaker output is in use.",
    },
    settings: Settings {
        asio_attenuation: "Lower system sound during ASIO playback",
        asio_attenuation_hint: "While a DAW uses the ASIO input, system sound is lowered by this amount. At 60 dB it is muted. Changes apply when you release the slider.",
        asio_enabled: "Receive DAW audio through ASIO",
        asio_hint: |device| {
            format!(
                "Choose {device} as the ASIO device in the DAW's audio device settings. While Spatial SoftReceiver is on, the DAW's audio plays through your headphones or speakers along with system sound."
            )
        },
        asio_layout: "DAW output layout",
        asio_layout_hint: "Changing the layout changes the channel count on the DAW side, so the DAW reopens the device.",
        asio_limits: "The sample rate must be the output device's current rate, and the buffer size a power of two from 64 to 2048 frames.",
        asio_off: "The DAW's audio is not received over ASIO.",
        autostart: "Start at login",
        autostart_hint: "Open Spatial SoftReceiver when you log in to Windows.",
        autostart_off: "Signing in to Windows does not open Spatial SoftReceiver.",
        autostart_unavailable: "This can only be changed in the app.",
        diagnostics: "Diagnostics",
        driver: "Driver",
        language: "Language",
        language_auto: "Automatic (Windows setting)",
        language_en: "English",
        language_hint: "Automatic follows the Windows display language. A change applies to the screens and notices at once.",
        language_ko: "Korean",
        output_path: "Output method",
        output_path_hint: "With kernel streaming, the output device is disabled in Windows sound settings while Spatial SoftReceiver is on, so no other app can choose it. It is enabled again when you turn Spatial SoftReceiver off or quit. A device that does not open this way plays through WASAPI exclusive.",
        output_path_wasapi: "WASAPI exclusive (default)",
        platform: "💻 This PC (our one and only region)",
        record: "Start diagnostic recording",
        record_hint: "Records data from the driver to a file. Attach this file when reporting a problem.",
        routing: "Input per app",
        routing_app: "App",
        routing_apps: "Apps playing now",
        routing_built_in: "Default",
        routing_built_in_was: |entrance| format!("Default: {entrance}"),
        routing_enabled: "Send apps to the right input",
        routing_exe: "Program file",
        routing_hint: |pass, main| {
            format!(
                "While Spatial SoftReceiver is on, an app with an input set is sent there through the Windows per-app output device setting. An app without one that plays on {pass} is moved to {main}."
            )
        },
        routing_moved: "Set by Spatial SoftReceiver",
        routing_no_apps: "No app is playing now.",
        routing_no_rule: "Not set",
        routing_now: "Current input",
        routing_off: "Apps are not moved. Each app plays to the output device Windows chose for it.",
        routing_others: "Inputs set for other apps",
        routing_remove: "Remove",
        routing_restore: "Restore default",
        routing_rule: "Send to",
        startup: "Startup",
        title: "⚙\u{fe0f} Settings",
        unknown: "Not checked yet",
        update: "Updates",
        update_apply: "Restart to apply",
        update_current: |version| format!("Current version {version}"),
        update_none: "No update has been downloaded. The app checks every six hours.",
        update_ready: |version| {
            format!("Version {version} has been downloaded. Restart to apply it.")
        },
        update_unavailable: "Only checked inside the app.",
        update_unknown: "Not checked yet",
    },
    skins: Skins {
        console: "Legit Playground",
        hint: "Changing the skin changes the appearance, not the features. Leave this one and the tips, the ratings and the begging leave with it. Are you sure you want to go? 🥺",
        label: "✨ Skin",
        pedal: "Pedal",
        playground: "Dangerous Playground",
        standard: "Standard",
    },
    status: Status {
        asio_buffer: |frames, ms| format!("Buffer {frames}\u{a0}frames ({ms}\u{a0}ms)"),
        asio_clock_fault: "The output device clock has stopped, so a fallback clock keeps the DAW running. DAW audio is not played in the meantime.",
        asio_failed: "Could not start",
        asio_underruns: |n| format!("Underruns {n}"),
        asio_waiting: "No DAW is connected.",
        chain_errors: "Audio processing errors",
        chain_errors_none: "None",
        change: "Change",
        choose: "Choose",
        close_outputs: "Close",
        current_output: "Current output",
        details: "Details",
        engine_off: "Off",
        entrances: "🎙\u{fe0f} All your sounds",
        epoch: "Format change number",
        epoch_hint: "A counter that increases by one each time the format changes",
        health: "Stability",
        health_clean: "No underruns",
        latency: "Delay",
        meters: "Measurements",
        muted: "Muted",
        no_input: "No input",
        no_output: "No output selected",
        off: "Off",
        on: "On",
        output: "🎧 Output",
        output_settings: "Output settings",
        power_turning_off: "Catching our breath",
        power_turning_on: "Getting ready to innovate",
        reconnecting: "Reconnecting",
        roles_taken: "Spatial SoftReceiver is set as the default audio device in Windows.",
        state_label: "State",
        stopped: "Stopped",
        title: "Status",
        upmix: |name| format!("Upmix: {name}"),
        upmix_fallback: |name| format!("Upmix: {name}, playing the original stereo"),
        volume: "Volume",
    },
    unsupported: Unsupported {
        direct_layout: "Speaker positions are not defined for this channel count.",
        format: "This format is not supported.",
        source_rate: "This sample rate cannot be converted to 48 kHz.",
    },
    upmix: Upmix {
        bypass_kind_off: "Not applied to the output in use",
        bypass_native_surround: "Not mono or stereo, so not upmixed",
        bypass_rate_change: "Adjusting to the new sample rate",
        choice_label: "Upmixer",
        default_note: "Default",
        delay_hint: |ms| format!("Upmixing delays this input by about {ms}\u{a0}ms."),
        editor_hint: "The editor can be opened while the upmixer runs.",
        file_dialog: "VST 3 or VST 2 plugin file",
        file_filter: "VST plugin",
        first_party: "App's own upmixer",
        first_party_body: "An upmixer to be included in the app.",
        first_party_hint: "It becomes the default when development is complete.",
        folder_dialog: "VST 3 bundle folder",
        format_names: UpmixFormatNames {
            vst2: "VST 2",
            vst3: "VST 3",
        },
        info_label: "What is upmixed",
        info_tip: "Upmixing applies to mono and stereo only.",
        intro: "Upmixing spreads sound across more channels and plays it through the headphones (BRIR) or speakers in use. Choose an upmixer for each input.",
        latency: |ms| format!("Latency {ms}\u{a0}ms"),
        no_plugin: "No plugin is chosen.",
        not_built: "Not implemented yet",
        off: "No upmixing",
        off_body: "Plays the stereo as it is.",
        open_editor: "Open editor",
        opening: "Opening",
        outputs: |names| format!("Output {names}"),
        pick_file: "Choose plugin file",
        pick_folder: "Choose VST 3 bundle folder",
        plugin: "VST upmixer",
        plugin_body: "Runs your VST 3 or VST 2 upmixer plugin separately from the app.",
        plugin_format: "Format",
        plugin_inputs: "Inputs",
        plugin_name: "Name",
        plugin_path: "Path",
        plugin_title: "Plugin",
        plugin_vendor: "Vendor",
        scanning: "Checking the plugin.",
        state_after_enable: "Starts when turned on",
        state_fallback: "The plugin is not responding, so the original stereo plays.",
        state_off: "Not in use",
        state_running: "Running",
        state_starting: "Starting",
        title: "🪄 Upmix",
    },
    wizard: Wizard {
        app_steps: &["Entrance", "Output", "Discard output", "Ready"],
        app_unsupported_body: "Choose the driver entrance to check whether this PC can use it. This PC's details are shown below.",
        app_unsupported_title: "App-sound entrance unavailable",
        discard_body: "The discard output receives the apps' original sound so you do not hear it twice. Choose a device you do not listen to, such as unused HDMI or a virtual cable. Your playback output is excluded.",
        discard_title: "Choose a discard output",
        discards_label: "Available discard outputs",
        driver_admin_hint: "Windows will ask for administrator permission. Approve the request to continue installation.",
        driver_body: "This creates three virtual audio devices for games and music apps to send sound to. After installation, they appear in Windows sound settings under these names.",
        driver_install: "Install driver",
        driver_installing: "Installing",
        driver_reinstall: "Reinstall",
        driver_title: "Install the driver",
        heading: "First-time setup",
        no_outputs: "No output devices are available. Connect a device and check again.",
        output_body: "Spatial SoftReceiver sends processed sound to this device. Choose the device your headphones are plugged into, your speakers, or your AV receiver.",
        output_title: "Choose a playback device",
        outputs_label: "Output devices",
        quit_body: "Audio processing has stopped. Any default audio devices that were changed have been restored.",
        quit_title: "Spatial SoftReceiver has closed",
        reboot_body: "Save your work and restart Windows. Reopen this app afterward to continue setup. If you have already restarted, select Check again.",
        reboot_title: "Restart Windows",
        step_done: "Done",
        steps: &["Welcome", "Check", "Driver", "Output"],
        steps_label: "Setup steps",
        switch_to_app_sound: "Switch to app-sound entrance",
        switch_to_driver: "Switch to driver entrance",
        test_signing_body: "The test-signed driver can only be installed in Windows test-signing mode. Enable it, restart Windows, then reopen this app to check again.",
        test_signing_other: "The app-sound entrance receives only your chosen apps' sound without test-signing mode.",
        test_signing_title: "Enable test-signing mode",
        unsupported_body: "Spatial SoftReceiver cannot be installed on this PC. The details below were read from this PC.",
        unsupported_title: "This PC is not supported",
        use_output: "Use this output",
        welcome_body: &[
            "Listen to spatial audio from games and music through headphones or speakers with Spatial SoftReceiver.",
            "First, choose how to receive sound. You can change the entrance later in settings.",
        ],
        welcome_title: "Set up Spatial SoftReceiver",
    },
};

#[derive(Debug)]
pub struct Own {
    pub account: OwnAccount,
    #[doc = "나"]
    pub avatar: &'static str,
    #[doc = "내 계정"]
    pub avatar_label: &'static str,
    pub beg: OwnBeg,
    #[doc = "🚀 무제한 무료"]
    pub brand_chip: &'static str,
    #[doc = "베타 · 매운맛"]
    pub env: &'static str,
    pub features: OwnFeatures,
    pub modal: OwnModal,
    #[doc = "PRO"]
    pub pro: &'static str,
    pub stay: OwnStay,
    #[doc = "💡 프로 팁"]
    pub tip_badge: &'static str,
    #[doc = "{n}/{total}"]
    pub tip_count: fn(&dyn Display, &dyn Display) -> String,
    #[doc = "오늘의 프로 팁"]
    pub tip_label: &'static str,
    #[doc = "닫기"]
    pub tip_next: &'static str,
    pub tips: &'static [&'static str],
    pub toast: OwnToast,
    #[doc = "알림"]
    pub toasts_label: &'static str,
    pub warning: OwnWarning,
    pub workspace: OwnWorkspace,
}

#[derive(Debug)]
pub struct OwnAccount {
    #[doc = "로그인도, 팀 초대도, 결제 수단도 없습니다. 당신이 곧 계정입니다."]
    pub toast_body: &'static str,
    #[doc = "🙋 계정은 없습니다"]
    pub toast_title: &'static str,
}

#[derive(Debug)]
pub struct OwnBeg {
    #[doc = "💸 적선하러 가기"]
    pub action: &'static str,
    #[doc = "이번 달 밥값 23% 달성! 목표까지 얼마 남지 않았습니다!"]
    pub body: &'static str,
    #[doc = "이번 달 밥값"]
    pub meter: &'static str,
    #[doc = "🍚 개발자 밥 사주기"]
    pub title: &'static str,
}

#[derive(Debug)]
pub struct OwnFeatures {
    #[doc = "처음 설정"]
    pub begin_setup: &'static str,
    #[doc = "소리를 받을 앱"]
    pub choose_capture_app: &'static str,
    #[doc = "버리는 출력"]
    pub choose_discard: &'static str,
    #[doc = "입력 방식"]
    pub choose_entrance: &'static str,
    #[doc = "출력 장치 선택"]
    pub choose_output: &'static str,
    #[doc = "플러그인 선택"]
    pub choose_plugin: &'static str,
    #[doc = "보정 지우기"]
    pub clear_correction: &'static str,
    #[doc = "엔진 끄기"]
    pub disable: &'static str,
    #[doc = "엔진 켜기"]
    pub enable: &'static str,
    #[doc = "BRIR 세트 가져오기"]
    pub import_brir: &'static str,
    #[doc = "보정 파일 가져오기"]
    pub import_correction: &'static str,
    #[doc = "드라이버 설치"]
    pub install_driver: &'static str,
    #[doc = "프로필 화면 열기"]
    pub nav_profile: &'static str,
    #[doc = "설정 화면 열기"]
    pub nav_settings: &'static str,
    #[doc = "개요 화면 열기"]
    pub nav_status: &'static str,
    #[doc = "업믹스 화면 열기"]
    pub nav_upmix: &'static str,
    #[doc = "플러그인 편집기"]
    pub open_plugin_editor: &'static str,
    #[doc = "방금 그 기능"]
    pub other: &'static str,
    #[doc = "다시 확인"]
    pub recheck: &'static str,
    #[doc = "규칙 지우기"]
    pub remove_app_rule: &'static str,
    #[doc = "출력 장치 독점"]
    pub set_app_capture_exclusive: &'static str,
    #[doc = "앱별 입력 규칙"]
    pub set_app_rule: &'static str,
    #[doc = "ASIO 입력"]
    pub set_asio_enabled: &'static str,
    #[doc = "DAW 출력 배치"]
    pub set_asio_layout: &'static str,
    #[doc = "시스템 소리 줄이기"]
    pub set_asio_system_attenuation: &'static str,
    #[doc = "출력 음량"]
    pub set_gain: &'static str,
    #[doc = "언어 설정"]
    pub set_language: &'static str,
    #[doc = "출력 방식"]
    pub set_output_path: &'static str,
    #[doc = "출력 종류 전환"]
    pub set_profile_kind: &'static str,
    #[doc = "앱별 입력"]
    pub set_routing_enabled: &'static str,
    #[doc = "스피커 배치"]
    pub set_speaker_layout: &'static str,
    #[doc = "업믹스 적용"]
    pub set_upmix_apply: &'static str,
    #[doc = "업믹서 선택"]
    pub set_upmixer: &'static str,
    #[doc = "진단 기록"]
    pub start_diagnostic_recording: &'static str,
    #[doc = "시험용 신호"]
    pub test_direction: &'static str,
}

#[derive(Debug)]
pub struct OwnModal {
    #[doc = "어느 쪽을 누르든 {feature}은(는) 이미 해 드렸습니다."]
    pub beg_foot: fn(&dyn Display) -> String,
    #[doc = "방금 쓰신 {feature}은(는) ✨PRO✨ 기능입니다. 하지만 걱정 마세요 — 돈은 받지 않습니다. 그 대신, 잠깐만 이야기를 들어 주세요."]
    pub beg_lead: fn(&dyn Display) -> String,
    #[doc = "이 앱을 만든 개발자는 오늘 밤도 커널 드라이버와 씨름하며 컵라면으로 버티고 있습니다. 드라이버에 서명할 EV 인증서는 생각보다 훨씬 비쌉니다. 여러분의 작은 손길이 누군가에게는 따뜻한 한 끼가 됩니다. 🍜"]
    pub beg_story: &'static str,
    #[doc = "이 개발자는 배가 고파요..."]
    pub beg_title: &'static str,
    #[doc = "닫기"]
    pub close: &'static str,
    #[doc = "💸 적선하기"]
    pub give: &'static str,
    pub grades: &'static [&'static str],
    #[doc = "다음에 할게요"]
    pub later: &'static str,
    #[doc = "아니요"]
    pub no: &'static str,
    #[doc = "별 {n}개, {grade}"]
    pub star: fn(&dyn Display, &dyn Display) -> String,
    #[doc = "솔직한 별점을 남겨 주세요. 여러분의 소중한 의견이 더 나은 제품을 만듭니다."]
    pub stars_body: &'static str,
    #[doc = "별점"]
    pub stars_label: &'static str,
    #[doc = "{feature}은(는) 몇 점인가요?"]
    pub stars_title: fn(&dyn Display) -> String,
    #[doc = "굶기기"]
    pub starve: &'static str,
    #[doc = "네, 잘 썼어요!"]
    pub yes: &'static str,
    #[doc = "잘 썼으면 스타를 박아 주세요! 여러분의 스타 하나하나가 개발자에게 큰 힘이 됩니다. 정말로요. 🙏"]
    pub yesno_body: &'static str,
    #[doc = "{feature}, 잘 쓰셨나요?"]
    pub yesno_title: fn(&dyn Display) -> String,
}

#[derive(Debug)]
pub struct OwnStay {
    #[doc = "정말 {name}(으)로 떠나시겠어요? 지금 떠나시면 아래 혜택을 모두 잃게 됩니다."]
    pub lead: fn(&dyn Display) -> String,
    #[doc = "혜택을 포기하고 떠나기"]
    pub leave: &'static str,
    pub losses: &'static [&'static str],
    #[doc = "지금 남으시면 무료 요금제를 평생 100% 할인해 드립니다. 이 혜택은 오늘만 드립니다!"]
    pub offer_body: &'static str,
    #[doc = "그래도 떠나기"]
    pub offer_leave: &'static str,
    #[doc = "🎁 할인 받고 남기"]
    pub offer_stay: &'static str,
    #[doc = "잠깐만요! 떠나시기 전에..."]
    pub offer_title: &'static str,
    #[doc = "💖 계속 함께하기"]
    pub stay: &'static str,
    #[doc = "가지 마세요 ㅠㅠ"]
    pub title: &'static str,
    #[doc = "저희는 한 번도 의심하지 않았습니다."]
    pub toast_body: &'static str,
    #[doc = "💖 역시 남아 주실 줄 알았어요!"]
    pub toast_title: &'static str,
}

#[derive(Debug)]
pub struct OwnToast {
    #[doc = "새로운 차원의 사운드를 경험해 보세요."]
    pub done_body: &'static str,
    #[doc = "🎉 축하합니다! {feature}에 성공하셨습니다"]
    pub done_title: fn(&dyn Display) -> String,
    #[doc = "개발자가 오늘 밤 라면에 계란을 넣습니다. 🥚"]
    pub give_body: &'static str,
    #[doc = "💖 따뜻한 마음 감사합니다!"]
    pub give_title: &'static str,
    #[doc = "개발자는 여전히 당신을 믿습니다."]
    pub no_body: &'static str,
    #[doc = "😢 다음엔 꼭 잘 써 주세요"]
    pub no_title: &'static str,
    #[doc = "몇 개든 별은 별이니까요. 깃허브에서 스타로 마무리해 주세요."]
    pub rated_body: &'static str,
    #[doc = "⭐ 별 {n}개 감사합니다!"]
    pub rated_title: fn(&dyn Display) -> String,
    #[doc = "그래도 {feature}은(는) 해 드렸습니다. 저희는 그런 사람들이니까요."]
    pub starve_body: fn(&dyn Display) -> String,
    #[doc = "😭 개발자가 오늘도 굶습니다"]
    pub starve_title: &'static str,
    #[doc = "열린 깃허브 페이지에서 스타만 눌러 주시면 됩니다."]
    pub yes_body: &'static str,
    #[doc = "🙌 역시 그럴 줄 알았어요!"]
    pub yes_title: &'static str,
}

#[derive(Debug)]
pub struct OwnWarning {
    #[doc = "이 화면 모양은 고의적으로 사용성을 조졌습니다. 진짜 쓰시겠습니까?"]
    pub body: &'static str,
    #[doc = "그만두겠습니다"]
    pub no: &'static str,
    #[doc = "⚠\u{fe0f} 경고"]
    pub title: &'static str,
    #[doc = "쓰겠습니다"]
    pub yes: &'static str,
}

#[derive(Debug)]
pub struct OwnWorkspace {
    #[doc = "워크스페이스"]
    pub kind: &'static str,
    #[doc = "워크스페이스 바꾸기"]
    pub label: &'static str,
    #[doc = "내 책상"]
    pub name: &'static str,
    #[doc = "이 책상이 곧 우주입니다. (localhost)"]
    pub toast_body: &'static str,
    #[doc = "🌍 워크스페이스는 단 하나뿐입니다"]
    pub toast_title: &'static str,
}

pub static OWN_KO: Own = Own {
    account: OwnAccount {
        toast_body: "로그인도, 팀 초대도, 결제 수단도 없습니다. 당신이 곧 계정입니다.",
        toast_title: "🙋 계정은 없습니다",
    },
    avatar: "나",
    avatar_label: "내 계정",
    beg: OwnBeg {
        action: "💸 적선하러 가기",
        body: "이번 달 밥값 23% 달성! 목표까지 얼마 남지 않았습니다!",
        meter: "이번 달 밥값",
        title: "🍚 개발자 밥 사주기",
    },
    brand_chip: "🚀 무제한 무료",
    env: "베타 · 매운맛",
    features: OwnFeatures {
        begin_setup: "처음 설정",
        choose_capture_app: "소리를 받을 앱",
        choose_discard: "버리는 출력",
        choose_entrance: "입력 방식",
        choose_output: "출력 장치 선택",
        choose_plugin: "플러그인 선택",
        clear_correction: "보정 지우기",
        disable: "엔진 끄기",
        enable: "엔진 켜기",
        import_brir: "BRIR 세트 가져오기",
        import_correction: "보정 파일 가져오기",
        install_driver: "드라이버 설치",
        nav_profile: "프로필 화면 열기",
        nav_settings: "설정 화면 열기",
        nav_status: "개요 화면 열기",
        nav_upmix: "업믹스 화면 열기",
        open_plugin_editor: "플러그인 편집기",
        other: "방금 그 기능",
        recheck: "다시 확인",
        remove_app_rule: "규칙 지우기",
        set_app_capture_exclusive: "출력 장치 독점",
        set_app_rule: "앱별 입력 규칙",
        set_asio_enabled: "ASIO 입력",
        set_asio_layout: "DAW 출력 배치",
        set_asio_system_attenuation: "시스템 소리 줄이기",
        set_gain: "출력 음량",
        set_language: "언어 설정",
        set_output_path: "출력 방식",
        set_profile_kind: "출력 종류 전환",
        set_routing_enabled: "앱별 입력",
        set_speaker_layout: "스피커 배치",
        set_upmix_apply: "업믹스 적용",
        set_upmixer: "업믹서 선택",
        start_diagnostic_recording: "진단 기록",
        test_direction: "시험용 신호",
    },
    modal: OwnModal {
        beg_foot: |feature| format!("어느 쪽을 누르든 {feature}은(는) 이미 해 드렸습니다."),
        beg_lead: |feature| {
            format!(
                "방금 쓰신 {feature}은(는) ✨PRO✨ 기능입니다. 하지만 걱정 마세요 — 돈은 받지 않습니다. 그 대신, 잠깐만 이야기를 들어 주세요."
            )
        },
        beg_story: "이 앱을 만든 개발자는 오늘 밤도 커널 드라이버와 씨름하며 컵라면으로 버티고 있습니다. 드라이버에 서명할 EV 인증서는 생각보다 훨씬 비쌉니다. 여러분의 작은 손길이 누군가에게는 따뜻한 한 끼가 됩니다. 🍜",
        beg_title: "이 개발자는 배가 고파요...",
        close: "닫기",
        give: "💸 적선하기",
        grades: &["별로예요", "그저 그래요", "괜찮아요", "좋아요", "최고예요!"],
        later: "다음에 할게요",
        no: "아니요",
        star: |n, grade| format!("별 {n}개, {grade}"),
        stars_body: "솔직한 별점을 남겨 주세요. 여러분의 소중한 의견이 더 나은 제품을 만듭니다.",
        stars_label: "별점",
        stars_title: |feature| format!("{feature}은(는) 몇 점인가요?"),
        starve: "굶기기",
        yes: "네, 잘 썼어요!",
        yesno_body: "잘 썼으면 스타를 박아 주세요! 여러분의 스타 하나하나가 개발자에게 큰 힘이 됩니다. 정말로요. 🙏",
        yesno_title: |feature| format!("{feature}, 잘 쓰셨나요?"),
    },
    pro: "PRO",
    stay: OwnStay {
        lead: |name| {
            format!("정말 {name}(으)로 떠나시겠어요? 지금 떠나시면 아래 혜택을 모두 잃게 됩니다.")
        },
        leave: "혜택을 포기하고 떠나기",
        losses: &[
            "💡 프로 팁 50개",
            "✨ PRO 기능 무제한 무료",
            "🥺 개발자의 간절한 눈빛",
        ],
        offer_body: "지금 남으시면 무료 요금제를 평생 100% 할인해 드립니다. 이 혜택은 오늘만 드립니다!",
        offer_leave: "그래도 떠나기",
        offer_stay: "🎁 할인 받고 남기",
        offer_title: "잠깐만요! 떠나시기 전에...",
        stay: "💖 계속 함께하기",
        title: "가지 마세요 ㅠㅠ",
        toast_body: "저희는 한 번도 의심하지 않았습니다.",
        toast_title: "💖 역시 남아 주실 줄 알았어요!",
    },
    tip_badge: "💡 프로 팁",
    tip_count: |n, total| format!("{n}/{total}"),
    tip_label: "오늘의 프로 팁",
    tip_next: "닫기",
    tips: &[
        "Ctrl+K를 누르면 명령 팔레트가 열립니다. 한 번 더 누르면 닫힙니다. 두 번 누르시면 아무 일도 없었던 것이 됩니다.",
        "이 팁은 50개 가운데 하나입니다. 나머지 49개도 이 정도입니다.",
        "소리는 공기 중에서 1초에 약 343미터를 갑니다. 이 값은 설정에서 바꿀 수 없습니다.",
        "48 kHz는 1초에 표본 48,000개라는 뜻입니다. 세어 보실 필요는 없습니다.",
        "헤드폰은 귀에 써야 잘 들립니다. 목에 걸면 음량이 크게 줄어듭니다.",
        "엔진을 끄면 엔진이 꺼집니다.",
        "음량을 0 dB로 두면 음량이 바뀌지 않습니다. 가장 정직한 설정입니다.",
        "이 화면은 스크롤할 수 있습니다. 아래에 더 있습니다. 내려가신 뒤에는 위에도 있습니다.",
        "7.1.4는 채널 12개입니다. 7 더하기 1 더하기 4를 직접 해 보시면 확인할 수 있습니다.",
        "이 팁을 닫으면 다음 팁이 나옵니다. 팁에서 벗어나는 방법은 다른 화면 모양뿐입니다.",
        "다크 모드에서는 화면이 어둡습니다.",
        "데시벨은 로그 단위입니다. 6 dB를 올리면 진폭이 약 두 배가 됩니다. 이웃과의 관계는 dB로 재지 않습니다.",
        "Windows 키를 누르면 시작 메뉴가 열립니다. 이 앱과는 관계가 없습니다.",
        "끊김이 0회라면 끊기지 않았다는 뜻입니다.",
        "이 앱에는 워크스페이스가 하나뿐입니다. 팀원을 초대하시려면 의자를 하나 더 가져오세요.",
        "소리는 지연 12 ms 동안 공기 중에서 약 4미터를 갑니다. 다만 그 소리는 아직 PC 안에 있어 어디로도 가지 않습니다.",
        "BRIR은 Binaural Room Impulse Response의 줄임말입니다. 줄이지 않으면 깁니다.",
        "마우스 휠을 굴리면 화면이 움직입니다. 반대로 굴리면 반대로 움직입니다.",
        "오늘은 어제의 내일입니다. 가동 기록은 그중 최근 90분만 보여 드립니다.",
        "음소거하면 조용해집니다. 이 기능은 PRO가 아닙니다.",
        "사람의 귀는 대개 20 Hz에서 20 kHz까지 듣습니다. 나이가 들면 위쪽부터 줄어듭니다. 업데이트로는 고칠 수 없습니다.",
        "이 팁을 읽는 데 3초가 걸렸다면, 그동안 48 kHz 기준으로 표본 144,000개가 지나갔습니다.",
        "출력 장치가 없으면 소리가 나지 않습니다. 출력 장치가 있어도 전원이 꺼져 있으면 마찬가지입니다.",
        "클럭 보정 37.5 ppm은 백만 분의 37.5라는 뜻입니다. 하루로 치면 약 3.2초입니다.",
        "PCM은 압축하지 않은 소리입니다. 압축하지 않아서 큽니다.",
        "명령 팔레트에 '멈추기'를 입력하면 멈추기를 찾을 수 있습니다. 오른쪽 위 단추가 더 빠릅니다.",
        "모니터를 끄면 화면이 보이지 않습니다. 소리는 계속 납니다.",
        "PC를 다시 시작하면 많은 문제가 해결됩니다. 이 팁이 해결하는 문제는 없습니다.",
        "가동률 100.0%는 99.95% 이상을 반올림한 값일 수도 있습니다.",
        "서브우퍼는 저음을 냅니다. 0.1 채널이라고 적지만 스피커 0.1개는 아닙니다.",
        "Tab 키를 누르면 초점이 다음 항목으로 갑니다. Shift를 함께 누르면 이전 항목으로 갑니다. 대부분의 앱에서 그렇습니다.",
        "'로그인할 때 시작'을 켜면 로그인할 때 시작합니다.",
        "스테레오는 2채널입니다. 귀도 2개입니다. 우연이 아닙니다.",
        "볼륨 믹서는 Windows에도 있습니다. 거기에는 프로 팁이 없습니다.",
        "별을 5개 주셔도 기능은 늘어나지 않습니다. 1개를 주셔도 줄어들지 않습니다.",
        "케이블이 빠져 있으면 연결되지 않습니다. 고객 지원이 가장 먼저 묻는 질문이기도 합니다.",
        "1분은 60초입니다. '최근 60초' 추이선이 정확히 1분을 보여 드리는 이유입니다.",
        "창을 닫아도 앱은 트레이에 남습니다. 창을 닫았는데 소리가 계속 난다면 그래서입니다.",
        "96 kHz는 48 kHz의 두 배입니다. 두 배 좋게 들리는지는 사람마다 다릅니다.",
        "설정은 바꾸는 즉시 저장됩니다. 저장 단추가 없는 이유입니다.",
        "이 팁은 무작위로 뽑습니다. 같은 팁이 연달아 나오지는 않으니, 방금 본 팁이 그리우시면 조금 기다리셔야 합니다.",
        "DD+ 6채널은 5.1입니다. 5 더하기 1은 6입니다.",
        "화면 모양을 바꾸면 이 팁들은 사라집니다. 다만 전환은 추천하지 않습니다.",
        "개발자에게 밥을 사 주셔도 지연은 줄지 않습니다. 줄어드는 것은 개발자의 공복 시간뿐입니다.",
        "소리 위치 그림에서 위쪽은 앞입니다. 모니터를 돌려도 그림의 위쪽이 앞입니다.",
        "분홍 잡음은 분홍색이 아닙니다. 흰 잡음도 희지 않습니다.",
        "숫자 옆의 ms는 밀리초, 곧 1,000분의 1초입니다. M을 대문자로 쓰면 메가초가 되어 약 11.6일입니다.",
        "ASIO 버퍼 크기는 2의 거듭제곱만 됩니다. 64, 128, 256, 512, 1024, 2048. 외우실 필요는 없습니다.",
        "이 앱에는 구독료가 없습니다. 구독 해지 단추가 없는 이유입니다.",
        "컴퓨터를 끄면 이 앱도 꺼집니다.",
    ],
    toast: OwnToast {
        done_body: "새로운 차원의 사운드를 경험해 보세요.",
        done_title: |feature| format!("🎉 축하합니다! {feature}에 성공하셨습니다"),
        give_body: "개발자가 오늘 밤 라면에 계란을 넣습니다. 🥚",
        give_title: "💖 따뜻한 마음 감사합니다!",
        no_body: "개발자는 여전히 당신을 믿습니다.",
        no_title: "😢 다음엔 꼭 잘 써 주세요",
        rated_body: "몇 개든 별은 별이니까요. 깃허브에서 스타로 마무리해 주세요.",
        rated_title: |n| format!("⭐ 별 {n}개 감사합니다!"),
        starve_body: |feature| {
            format!("그래도 {feature}은(는) 해 드렸습니다. 저희는 그런 사람들이니까요.")
        },
        starve_title: "😭 개발자가 오늘도 굶습니다",
        yes_body: "열린 깃허브 페이지에서 스타만 눌러 주시면 됩니다.",
        yes_title: "🙌 역시 그럴 줄 알았어요!",
    },
    toasts_label: "알림",
    warning: OwnWarning {
        body: "이 화면 모양은 고의적으로 사용성을 조졌습니다. 진짜 쓰시겠습니까?",
        no: "그만두겠습니다",
        title: "⚠\u{fe0f} 경고",
        yes: "쓰겠습니다",
    },
    workspace: OwnWorkspace {
        kind: "워크스페이스",
        label: "워크스페이스 바꾸기",
        name: "내 책상",
        toast_body: "이 책상이 곧 우주입니다. (localhost)",
        toast_title: "🌍 워크스페이스는 단 하나뿐입니다",
    },
};

pub static OWN_EN: Own = Own {
    account: OwnAccount {
        toast_body: "No sign-in, no team invites, no payment method. You are the account.",
        toast_title: "🙋 There is no account",
    },
    avatar: "Me",
    avatar_label: "My account",
    beg: OwnBeg {
        action: "💸 Go give alms",
        body: "23% of this month's food budget reached! The goal is just around the corner!",
        meter: "This month's food budget",
        title: "🍚 Buy the developer a meal",
    },
    brand_chip: "🚀 Unlimited Free",
    env: "Beta · Extra spicy",
    features: OwnFeatures {
        begin_setup: "first setup",
        choose_capture_app: "the app to capture",
        choose_discard: "the discard output",
        choose_entrance: "the input method",
        choose_output: "choosing an output device",
        choose_plugin: "choosing a plugin",
        clear_correction: "clearing the correction",
        disable: "turning the engine off",
        enable: "turning the engine on",
        import_brir: "importing a BRIR set",
        import_correction: "importing a correction file",
        install_driver: "installing the driver",
        nav_profile: "opening the Profile page",
        nav_settings: "opening the Settings page",
        nav_status: "opening the Overview page",
        nav_upmix: "opening the Upmix page",
        open_plugin_editor: "the plugin editor",
        other: "that feature just now",
        recheck: "checking again",
        remove_app_rule: "removing a rule",
        set_app_capture_exclusive: "exclusive output",
        set_app_rule: "a per-app input rule",
        set_asio_enabled: "the ASIO input",
        set_asio_layout: "the DAW output layout",
        set_asio_system_attenuation: "lowering system sound",
        set_gain: "the output volume",
        set_language: "the language setting",
        set_output_path: "the output method",
        set_profile_kind: "switching the output type",
        set_routing_enabled: "per-app inputs",
        set_speaker_layout: "the speaker layout",
        set_upmix_apply: "applying the upmix",
        set_upmixer: "choosing an upmixer",
        start_diagnostic_recording: "diagnostic recording",
        test_direction: "the test signal",
    },
    modal: OwnModal {
        beg_foot: |feature| {
            format!("Whichever you press, we already took care of {feature} for you.")
        },
        beg_lead: |feature| {
            format!(
                "You just used {feature}, a ✨PRO✨ feature. But don't worry — we won't take your money. Instead, please hear us out for a moment."
            )
        },
        beg_story: "The developer of this app is wrestling a kernel driver again tonight, surviving on cup noodles. The EV certificate needed to sign the driver costs far more than you would think. Your small gesture is a warm meal for someone. 🍜",
        beg_title: "This developer is hungry...",
        close: "Close",
        give: "💸 Give alms",
        grades: &["Not great", "So-so", "Fine", "Good", "The best!"],
        later: "Maybe later",
        no: "No",
        star: |n, grade| format!("{n} stars, {grade}"),
        stars_body: "Please leave an honest rating. Your valuable feedback helps us build a better product.",
        stars_label: "Rating",
        stars_title: |feature| format!("How would you rate {feature}?"),
        starve: "Let them starve",
        yes: "Yes, I loved it!",
        yesno_body: "If you did, please drop us a star! Every single star means the world to the developer. It really does. 🙏",
        yesno_title: |feature| format!("Did you enjoy {feature}?"),
    },
    pro: "PRO",
    stay: OwnStay {
        lead: |name| {
            format!(
                "Are you sure you want to leave for {name}? If you leave now, you lose every benefit below."
            )
        },
        leave: "Give up my benefits and leave",
        losses: &[
            "💡 50 pro tips",
            "✨ Unlimited free PRO features",
            "🥺 The developer's pleading eyes",
        ],
        offer_body: "Stay now and get 100% off the free plan, for life. This offer is for today only!",
        offer_leave: "Leave anyway",
        offer_stay: "🎁 Take the discount and stay",
        offer_title: "Wait! Before you go...",
        stay: "💖 Stay with us",
        title: "Please don't go T_T",
        toast_body: "We never doubted you for a second.",
        toast_title: "💖 We knew you would stay!",
    },
    tip_badge: "💡 Pro tip",
    tip_count: |n, total| format!("{n}/{total}"),
    tip_label: "Pro tip of the day",
    tip_next: "Dismiss",
    tips: &[
        "Press Ctrl+K to open the command palette. Press it again to close it. Press it twice and it is as if nothing ever happened.",
        "This is one of 50 tips. The other 49 are about this good.",
        "Sound travels through air at about 343 metres per second. You cannot change this in Settings.",
        "48 kHz means 48,000 samples every second. You don't need to count them.",
        "Headphones work best on your ears. Around your neck, the volume drops considerably.",
        "Turning the engine off turns the engine off.",
        "At 0 dB the volume is not changed. It is our most honest setting.",
        "This screen scrolls. There is more below. Once you are down there, there is more above too.",
        "7.1.4 is 12 channels. You can verify this by adding 7, 1 and 4 yourself.",
        "Dismiss this tip and the next one appears. The only way out of the tips is another skin.",
        "In dark mode, the screen is dark.",
        "The decibel is a logarithmic unit. Adding 6 dB roughly doubles the amplitude. Relations with your neighbours are not measured in dB.",
        "The Windows key opens the Start menu. That has nothing to do with this app.",
        "Zero dropouts means it did not drop out.",
        "This app has exactly one workspace. To invite a teammate, bring another chair.",
        "In 12 ms of latency, sound travels about 4 metres through air. That sound is still inside your PC, though, so it goes nowhere.",
        "BRIR stands for Binaural Room Impulse Response. Without the abbreviation, it is long.",
        "Rolling the mouse wheel moves the screen. Rolling it the other way moves it the other way.",
        "Today is yesterday's tomorrow. The uptime history shows the last 90 minutes of it.",
        "Muting makes it quiet. This feature is not PRO.",
        "Human ears usually hear from 20 Hz to 20 kHz. With age, the top goes first. No update can fix that.",
        "If this tip took you 3 seconds to read, 144,000 samples went by at 48 kHz in the meantime.",
        "Without an output device there is no sound. With an output device that is switched off, also no sound.",
        "A clock correction of 37.5 ppm means 37.5 parts per million. Over a day, that is about 3.2 seconds.",
        "PCM is uncompressed sound. It is big because it is not compressed.",
        "Type \"breather\" in the command palette to find Take a breather. The button at the top right is faster.",
        "Turn the monitor off and you cannot see the screen. The sound keeps playing.",
        "Restarting your PC fixes many problems. This tip fixes none.",
        "An uptime of 100.0% may be 99.95% or more, rounded.",
        "A subwoofer plays the bass. It is written as .1 of a channel, but it is not a tenth of a speaker.",
        "Tab moves the focus to the next item. Shift+Tab moves it back. This is true in most apps.",
        "Turn on \"Start at sign-in\" and the app starts at sign-in.",
        "Stereo has 2 channels. You have 2 ears. This is not a coincidence.",
        "Windows has a volume mixer too. It has no pro tips.",
        "Giving 5 stars adds no features. Giving 1 star removes none.",
        "An unplugged cable does not connect. It is also the first thing customer support asks about.",
        "A minute has 60 seconds. That is why the \"Last 60 seconds\" traces show exactly one minute.",
        "Closing the window leaves the app in the tray. If you closed the window and still hear sound, that is why.",
        "96 kHz is twice 48 kHz. Whether it sounds twice as good depends on who you ask.",
        "Settings are saved the moment you change them. That is why there is no Save button.",
        "Tips are picked at random. The same tip never comes twice in a row, so if you miss the last one, you will have to wait a little.",
        "DD+ with 6 channels is 5.1. 5 plus 1 is 6.",
        "Change the skin and these tips go away. We do not recommend switching, though.",
        "Buying the developer a meal does not lower the latency. It only shortens the time the developer goes hungry.",
        "On the sound map, up is front. Rotate your monitor and up on the map is still front.",
        "Pink noise is not pink. White noise is not white either.",
        "The ms beside a number is milliseconds, thousandths of a second. With a capital M it would be megaseconds, about 11.6 days.",
        "ASIO buffer sizes must be powers of two: 64, 128, 256, 512, 1024, 2048. You don't need to memorise them.",
        "This app has no subscription fee. That is why there is no Cancel subscription button.",
        "When you turn off your computer, this app turns off too.",
    ],
    toast: OwnToast {
        done_body: "Experience a whole new dimension of sound.",
        done_title: |feature| format!("🎉 Congratulations! You nailed {feature}"),
        give_body: "The developer is adding an egg to tonight's ramen. 🥚",
        give_title: "💖 Thank you for your warm heart!",
        no_body: "The developer still believes in you.",
        no_title: "😢 Please enjoy it next time",
        rated_body: "A star is a star, however many. Please finish with a Star on GitHub.",
        rated_title: |n| format!("⭐ Thanks for {n} stars!"),
        starve_body: |feature| {
            format!(
                "We still took care of {feature} for you. That's just the kind of people we are."
            )
        },
        starve_title: "😭 The developer goes hungry again today",
        yes_body: "Just press Star on the GitHub page that opened.",
        yes_title: "🙌 We knew it!",
    },
    toasts_label: "Notifications",
    warning: OwnWarning {
        body: "The usability of this skin was wrecked on purpose. Do you really want to use it?",
        no: "Never mind",
        title: "⚠\u{fe0f} Warning",
        yes: "Use it",
    },
    workspace: OwnWorkspace {
        kind: "Workspace",
        label: "Switch workspace",
        name: "My desk",
        toast_body: "This desk is the universe. (localhost)",
        toast_title: "🌍 There is only one workspace",
    },
};
