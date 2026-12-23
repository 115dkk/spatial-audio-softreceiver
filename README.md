<p align="center"><img src="apps/spatial-softreceiver/ui/public/mark.svg" width="112" alt="" /></p>

# Spatial SoftReceiver · 공간 소프트리시버

AV 리시버가 하던 일을 PC 안에서 소프트웨어로 하는 Windows 앱입니다. 가상 HDMI 장치로 게임, 음악, 영화의 소리를 받아 디코드하고 공간에 배치한 뒤, 둘 가운데 하나로 내보냅니다.

- **실제 스피커:** 다채널 DAC나 오디오 인터페이스와 앰프에 연결한 스피커로 내보냅니다. 배치는 2.0부터 9.1.x, 13.1, 22.2, 24.1.10, 30.2까지 고를 수 있고 채널은 64개까지입니다. 스피커 위치에 맞춘 패닝, 저음 관리(크로스오버, 서브우퍼, LFE), 거리에 맞춘 지연과 레벨 정렬, 채널별 룸 보정 FIR을 리시버 대신 합니다.
- **헤드폰:** 개인 측정 BRIR로 스피커가 있는 방을 헤드폰 안에 재현합니다. Impulcifer 3.x가 배치마다 쓰는 BRIR 파일(13.1, 22.2, 24.1.10, 30.2)도 그대로 가져와, 같은 배치의 소스를 채널마다 제 방향으로 렌더합니다(ADR 0042).

Dolby Atmos 콘텐츠(DD+ JOC, Windows 공간음향의 MAT)도 받아 객체 위치 그대로 렌더합니다. 모노와 스테레오는 사용자가 가진 VST 2·VST 3 업믹서 플러그인으로 여러 채널로 넓힐 수 있고, 업믹서는 입력마다 고릅니다(ADR 0035). 플러그인은 앱과 분리된 프로세스에서 돌아, 멈추거나 죽어도 소리가 끊기지 않습니다(ADR 0021).

배치 13.1, 22.2, 24.1.10, 30.2는 각각 Auro-3D 13.1, NHK 22.2(SMPTE ST 2036-2), Dolby Atmos 24.1.10, DTS:X Pro 30.2와 같은 채널 구성입니다. 이 프로젝트는 그 형식의 비트스트림을 디코드하지 않고, 디코드된 PCM을 같은 채널 순서로 받습니다.

Dolby, Dolby Atmos는 Dolby Laboratories의 상표입니다. 이 프로젝트는 Dolby Laboratories와 관계가 없고 보증받지 않았습니다. VST와 ASIO는 Steinberg Media Technologies GmbH의 상표입니다. 이 프로젝트는 Steinberg와 관계가 없고 보증받지 않았습니다. Auro-3D는 Auro Technologies NV의 상표이고, DTS와 DTS:X는 DTS, Inc.의 상표이며, NHK는 일본방송협회(Japan Broadcasting Corporation)의 상표입니다. 이 프로젝트는 이들과 관계가 없고 보증받지 않았습니다.

설계는 [`docs/Spatial SoftReceiver 아키텍처.html`](docs/Spatial%20SoftReceiver%20아키텍처.html)에, 드라이버 동결 전의 확장(업믹스, 플러그인 호스트, 시스템 소리)은 [`docs/Spatial SoftReceiver 확장 설계.html`](docs/Spatial%20SoftReceiver%20확장%20설계.html)에, 용어는 [`CONTEXT.md`](CONTEXT.md)에, 결정은 [`docs/adr/`](docs/adr)에 있습니다.

## 진행 상황

| 단계 | 만드는 것 | 상태 |
| --- | --- | --- |
| M0 계약 | 저장소, `ssr-types`, `ssr-abi` 초안, 정책 게이트, CI와 릴리스 | 완료 (v0.1.0) |
| M1 리플레이 | `bitstream`, `decode`(PCM·MAT·DD+·TrueHD), `render`, `brir`, `convolver`, `ssr-replay render` | v0.2.0. TrueHD(MAT 안의 TrueHD 포함)는 M6에서 앞당겨 더함(ADR 0007 고침). MAT 안의 PCM 디코더와 블랙박스 골든만 남음(링 덤프 대기) |
| M2 실시간 | `engine`, `speakers`, `ssr-sys`(SAL 개발용 링, WASAPI 출력), `ssr-live` | 헤드폰과 스피커(2~32채널, ADR 0030) 출력의 실시간 경로를 개발 PC와 러너의 가상 케이블에서 확인. SAL의 12채널 PCM도 러너에서 확인. SAL PC에서 게임과 음악을 듣는 시험, 지연 비교, 실제 스피커 청취가 남음 |
| M3 드라이버 | `spatialsoftreceiver.sys` | 완료. 호스트 러너에서 세 엔드포인트(주, 음악, 패스스루) 재생, 링 읽기, 볼륨, 독점 정책, Driver Verifier와 IOCTL 퍼저, 오류 갈래의 결함 주입, 엔진까지의 종단 듣기를 확인. 시험서명 PC에서 오래 듣는 시험과 커널에 올려야 되는 확인(재부팅한 Driver Verifier, 메모리 무결성, 공간 음향과 Dolby Atmos 협상, 쓰기 패킷 주기)이 남음. ABI v1 동결은 서명 직전(M5)으로 옮김(ADR 0027 고침) |
| M4 앱 | `supervisor`, `ssr-setup`, `spatial-softreceiver`(GPUI 셸과 화면), `ssr-guard`, Velopack | 완료. 감독자 상태기계(ADR 0013), Windows 호스트 어댑터와 `ssr-setup`(ADR 0032), 앱 셸과 화면(ADR 0001, 2026-12-23에 Tauri와 TypeScript에서 GPUI로 옮김, ADR 0048), 감시 프로세스 `ssr-guard`(ADR 0033), 설치본과 Velopack 업데이트(ADR 0001 추가), 프로필 의도와 소리 위치 그림(ADR 0013 추가), 한국어·영어 문구 카탈로그와 언어 설정(ADR 0001 추가), 모든 화면 상태를 두 언어와 두 팔레트로 찍어 리뷰 이슈에 모으는 화면 갤러리(`ui-gallery.yml`)가 들어옴. 프로필 화면에서 헤드폰(BRIR)과 스피커(표준 배치, 또는 SECS 2R이 내보낸 CamillaDSP 보정) 가운데 하나를 고르게 되었고, 헤드폰 FIR은 없앰(ADR 0034). 업믹스 화면에서 입력(주·음악·PASS)마다 VST 2·VST 3 업믹서를 고르고, 모노와 스테레오를 별도 프로세스(`ssr-plughost`)의 플러그인으로 넓힘(ADR 0035). 호스팅은 이 저장소에서 떼어 낸 vst-audio 크레이트를 crates.io에서 받아 씀(ADR 0039). 베타 뒤로 미뤘던 커널 스트리밍 직접 출력(ADR 0037, 기본은 꺼짐), 앱별 입구 배정(ADR 0038), DAW가 고르는 ASIO 장치 `Spatial SoftReceiver`(ADR 0025, x64)를 앞당겨 넣음. 시험서명 PC에서 오래 쓰는 시험과 설치본·업데이트의 실기 확인이 남고, 앱의 사용감은 공개 베타의 보고를 받아 다듬음 |
| M5 서명·출시 | ABI v1 동결, EV 인증서, 증명 서명 | 예정 |
| M6 베타 뒤 확장 | 자체 업믹서 | 예정. 공개 베타 뒤에 시작 |

기능별 상태는 [`features.toml`](features.toml)이 정본입니다.

## 크레이트

```
crates/
  ssr-types   장면, 레이아웃, 피드, 소스 형식, 포트 트레이트, 의도와 스냅샷
  ssr-abi     드라이버 계약: 기록, IOCTL, WAVEFORMATEX, 덤프, 생성된 C 헤더
  bitstream   IEC 61937 해체
  decode      형식별 어댑터 → 장면
  render      장면 → 방향 피드 (VBAP)
  convolver   피드 → 양이 신호
  brir        프로필 → PreparedBrir
  engine      실시간 스레드, 교차 링, 클럭 전략, 지연 계측
  supervisor  상태기계 (M4)
  ssr-sys     unsafe와 Windows 전용 코드 (링, 출력, 호스트 어댑터)
  ssr-setup-sys  관리자 작업(설치, 삭제, 형식, 복구)만 담는 격리 크레이트, ssr-setup만 링크 (ADR 0032)
  ssr-policy  워크스페이스 게이트
  ssr-i18n    두 언어 문구의 생성된 표 (원본은 i18n/)
  screen-model, screen-kit  화면의 로직과 GPUI 부품 (ADR 0048)
  skin-standard, skin-pedal, skin-console, skin-playground  스킨 넷 (ADR 0041)
  screen      스냅샷의 스킨을 창에 올리는 뿌리 뷰
  screen-fixtures  화면 상태마다 하나씩인 시험 자료
apps/
  ssr-replay  덤프 리더 (inspect, M1부터 render)
  ssr-live    드라이버 링(또는 SAL 개발 링)의 녹화와 실시간 재생 (시험용, 앱은 M4)
  ssr-setup   관리자 단발 도우미 (M4)
  spatial-softreceiver  앱: 창, 트레이, 제어 스레드 (M4, ADR 0001, 0048)
  ssr-gallery 모든 화면 상태를 찍고 검사하는 개발 도구 (ADR 0048)
```

## 빌드와 검사

Rust 툴체인은 `rust-toolchain.toml`(1.100.1)이 정합니다.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p ssr-policy          # unsafe, 기능 등록부, Windows 의존성 게이트
cargo deny check                  # 라이선스, 권고, 소스
cargo run --profile gallery -p ssr-gallery -- shoot --out shots   # 모든 화면 상태의 사진과 검사 (Linux)
./tools/check-c-header.ps1        # 드라이버 헤더를 MSVC로 C89, C11, C++17 컴파일 (Windows)
```

드라이버 계약을 바꾸면 C 헤더를 다시 생성합니다(v1 동결 뒤에는 ADR이 먼저입니다).

```powershell
$env:SSR_ABI_BLESS = '1'; cargo test -p ssr-abi --test c_header; $env:SSR_ABI_BLESS = $null
```

## 릴리스

master에 push할 때마다 `release.yml`이 출하 파일의 변경 여부를 보고 `v0.MINOR.PATCH`를 냅니다. 0.x는 모두 사전 릴리스입니다([ADR 0017](docs/adr/0017-prerelease-on-every-master-push.md)).

## 라이선스

사용자 모드의 소스는 [MIT](LICENSE)입니다. ASIO SDK에 닿는 `asio-sys`의 파일만 GPL이고(우리가 쓴 파일은 GPL-3.0-or-later, SDK 정의를 손으로 옮긴 `sdk.rs`는 GPL-3.0-only), ASIO 입구(`ssrasio.dll`)가 들어간 릴리스부터는 사용자 모드 프로그램 전체를 GPLv3 조건으로 냅니다([ADR 0025](docs/adr/0025-asio-entrance.md)). 설치 폴더와 도구 묶음에는 GPLv3 전문(`LICENSE-GPL-3.0.txt`)이 함께 들어 있고, 소스는 이 저장소의 릴리스 태그에 있습니다. 드라이버(M3)는 SysVAD에서 출발한 MS-PL로 두고 별개 프로그램으로 함께 배포합니다.

## 구걸

개발자는 돈이 필요합니다.\
이 프로그램이 좋다고 생각하시면 한 푼만 주십시오...

**지금 모으는 돈:** EV 인증서, 딱 한 번 $359. 이 앱의 드라이버가 Microsoft 서명을 받으려면 먼저 있어야 하는 인증서입니다. 증명 서명이든 WHCP 인증이든 EV 인증서 없이는 시작할 수 없고, 서명된 드라이버가 있어야 시험서명을 켜거나 Secure Boot를 끄지 않고 설치할 수 있습니다. (현재 $15 / $359)

**초과분은 이렇게 사용합니다:**

- AI 구독료
- AI 개발사들이 요구하는 하드웨어 키 비용
- 개발자의 집값 대출 상환에 보탬

[GitHub Sponsors](https://github.com/sponsors/115dkk)
