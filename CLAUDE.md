# 저장소 작업 규약

바꾸기 전에 [`CONTEXT.md`](CONTEXT.md)의 용어와 불변식, 관련 [ADR](docs/adr)을 읽습니다. 설계 전체는 `docs/Spatial SoftReceiver 아키텍처.html`이고, 드라이버 동결 전의 확장(업믹스, 플러그인 호스트, 시스템 소리)은 `docs/Spatial SoftReceiver 확장 설계.html`입니다.

## 지킬 것

- unsafe는 격리 크레이트(`unsafe-budget.toml`에 오른 `-sys` 크레이트, 지금은 `ssr-sys`, `ssr-setup-sys`, `asio-sys`)에만 둡니다. 격리 크레이트를 뺀 새 크레이트 루트에는 `#![forbid(unsafe_code)]`를 걸고 Cargo.toml에 `[lints] workspace = true`를 둡니다. 격리 크레이트는 `ssr-sys`처럼 `#![deny(unsafe_code)]`와 자기 lint 표를 씁니다(ADR 0022). 숫자를 올리거나 격리 크레이트를 더하려면 ADR이 먼저입니다. `upmix-sys`는 ADR 0022가 허용했고, 처음 만드는 PR에서 숫자와 게이트를 함께 정합니다.
- Windows API 의존성(`windows`, `windows-sys`, `wasapi`)은 첫 파티 크레이트 가운데 `ssr-sys`, `ssr-setup-sys`, `asio-sys`만 가집니다(ADR 0022). `ssr-setup-sys`는 관리자 작업만 담고 `apps/ssr-setup`만 링크합니다(ADR 0032). `engine` 이하와 화면 크레이트는 Linux에서 빌드되고 테스트되어야 합니다.
- 외부 플러그인(VST 2, VST 3)은 엔진 프로세스에서 돌리지 않고 `ssr-plughost`에서만 돌립니다(ADR 0021). 호스팅은 crates.io의 vst-audio이고 판은 `Cargo.lock`이 정합니다(ADR 0039). 플러그인을 적재하는 `vst-audio-worker-runtime`, `vst-audio-worker-sys`는 `apps/ssr-plughost`만, `vst-audio`는 앱만 링크하고, 엔진은 `vst-audio-ring`만 씁니다. `streamring`과 `ssr-plughost`는 `ssr-*`에 의존하지 않습니다.
- 호스팅(워커, 프로세스와 Job, 파이프, 링, 시한과 실패 판단, VST 어댑터, 편집기, 상태 저장)을 고칠 일은 vst-audio 저장소에서 고치고, crates.io에 나온 뒤 여기서 `Cargo.lock`의 판을 올립니다. `[patch]`나 git 의존성으로 덮어써 커밋하지 않습니다. 두 저장소를 함께 고치는 동안 붙이는 법은 ADR 0039에 있습니다. 시험용 플러그인(`vst-audio-testplugin`)은 CI가 그 판의 vst-audio 태그에서 빌드하고, 설치본에 싣지 않습니다.
- ASIO SDK 파일은 저장소에 넣지 않고 빌드 때 받아 SHA-256으로 고정합니다. EqualizerAPO-XT의 ASIO 래퍼에서 옮긴 커밋에는 원본 파일과 커밋을 적습니다(ADR 0025).
- 라이선스: 소스는 MIT입니다. ASIO SDK에 닿는 코드는 `asio-sys`에만 두고 파일 머리에 `// SPDX-License-Identifier: GPL-3.0-or-later`를 적습니다(SDK 정의를 손으로 옮긴 파일은 `GPL-3.0-only`). 다른 크레이트에는 GPL 코드를 들이지 않습니다(ADR 0003, 0025).
- 기능을 더하면 `features.toml`에 등록하고, `implemented`로 표시할 때는 실제로 있는 테스트를 가리킵니다.
- 실시간 스레드에서는 할당, 잠금, 파일 입출력을 하지 않습니다.
- 클린룸(ADR 0005): SpatialAudioLab의 소스와 그 소스에서 나온 패치는 읽지 않고, 작업자에게도 넘기지 않습니다. 구축기 공유 zip의 `sal-cli-bio-game.patch`가 여기에 해당합니다.
- 드라이버 계약(`crates/ssr-abi/src/wire.rs`)을 바꾸면 `SSR_ABI_BLESS=1`로 C 헤더를 다시 생성해 함께 커밋합니다.
- 사용자에게 보이는 문구는 모두 `i18n/ko.toml`과 `i18n/en.toml` 한 곳에만 씁니다(화면 `[screen]`, 감독자 `[supervisor]`, 감시 프로세스 `[guard]`, 앱 셸 `[shell]`, 명령줄 도구 `[cli]`(clap 공통)·`[live]`·`[replay]`·`[setup]`, 시험 묶음 스크립트 `[testkit]`, 여럿이 같이 쓰는 이름 `[names]`, Rust와 화면이 같이 쓰는 문장과 동작 이름 `[common]`). 코드에 사용자 문장을 직접 쓰지 않고, 같은 뜻의 문장은 한 키만 둡니다. 명령줄 도구(`ssr-setup`, `ssr-live`, `ssr-replay`)의 도움말과 사람이 읽는 출력, 시험 묶음 스크립트(`tools/testkit`)의 출력도 사용자 문구이므로 두 언어로 카탈로그에 둡니다. 도구의 언어는 `ssr_i18n::cli_language()`(환경 변수 `SSR_LANG`, 없으면 Windows 표시 언어)이고, 도움말은 clap derive의 doc 주석이 영어 원문이며 `ssr_i18n::clap_help::localize`가 카탈로그로 바꿉니다. 영어 도움말은 derive가 만든 것과 바이트까지 같아야 하므로(`clap_help::verify`가 도구마다 확인합니다) 도움말 문장을 고치면 doc 주석과 `en.toml`을 함께 고칩니다. CI가 읽는 영어 출력은 바꾸지 않습니다. 기계가 읽는 출력(JSON 보고서와 계약)의 키와 값, 로그 파일은 번역하지 않습니다. 원본을 고치면 `SSR_I18N_BLESS=1 cargo test -p ssr-i18n`으로 Rust 함수(`crates/ssr-i18n/src/catalog.rs`), 화면 문구의 정적 표(`crates/ssr-i18n/src/screen.rs`), 스크립트 문구(`tools/testkit/strings.psd1`)를 다시 생성해 함께 커밋합니다. 두 언어의 키와 자리표시자(`{이름}`)는 같아야 하고 영어에는 한글이 없어야 하며, 드라이버 INF의 지역화 라벨은 Windows가 INF에서 읽으므로 INF에 남기되 `[names]`와 같아야 합니다(모두 그 시험이 확인합니다). 장치 이름, 파일 경로, 외부 라이브러리의 오류 상세 같은 데이터는 번역하지 않습니다. 한국어 문구는 기계의 말로 씁니다. 상태는 명사(켜짐, 꺼짐, 대기 중, 선택 안 함)이고, 동작은 선택, 적용, 변경, 기록입니다. 이용한다는 뜻의 '쓰다'(기록하다와 헷갈림), '고르다', '자리', '입구', '차선'은 사용하지 않고 사용하다, 선택하다, 위치, 입력으로 적습니다(2026-11-04). 엔진을 켠 동안 바꿀 수 없다는 문장은 무엇을 끄는지(공간 소프트리시버) 말합니다.
- 사용자에게 보이는 이름(Windows 엔드포인트 이름이 되는 싱크 설명과 장치 설명, INF의 FriendlyName, 화면과 안내 문구)은 번호가 아니라 용도로 구분합니다. 이름만 보고 무엇에 쓰는지 알 수 있어야 합니다. 제품 이름은 `Spatial SoftReceiver`(한국어 `공간 소프트리시버`)이고, 엔드포인트는 `Spatial SoftReceiver`, `Spatial SoftReceiver Music`, `Spatial SoftReceiver PASS`(한국어 `공간 소프트리시버`, `공간 소프트리시버 음악`, `공간 소프트리시버 PASS`)입니다. 싱크 설명은 31자 안이어야 합니다.
- 엔드포인트 이름은 데이터입니다. INF가 설치할 때 언어에 맞는 이름(`[Strings]`, `[Strings.0412]`)을 서비스 `Parameters`의 `EndpointName0`~`EndpointName3`에 쓰고, 드라이버는 그 값을 읽습니다(없거나 31자를 넘으면 컴파일된 영어 이름). 그래서 도구와 앱은 이름으로 엔드포인트를 찾지 않습니다. 고정 식별자(엔드포인트 번호와 KS 필터 참조 문자열)로 찾는 공용 도우미 `tools/ci/endpoints.ps1`, `endpoints.py`를 씁니다. 코드와 계약 안의 엔드포인트 번호(0, 1, 2)는 식별자라 그대로 둡니다.
- 제품, 드라이버, 엔드포인트, 서비스, 파일, 앱의 이름에 남의 상표(Dolby, Atmos 등)나 사람 이름을 쓰지 않습니다. 호환되는 형식은 README와 안내서에 사실로만 적고, 상표 고지를 함께 둡니다.

## 검사

커밋 전에 아래를 통과시킵니다. CI(`ci.yml`)가 같은 것을 Linux와 Windows에서 돌리고, Windows 러너에서는 가상 오디오 케이블로 장치 시험, 루프백, 소크까지 돌립니다(ADR 0026). Windows 대상 clippy는 `rustup target add x86_64-pc-windows-msvc` 뒤 Linux에서도 됩니다.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo test --workspace
cargo deny check
```

GPUI를 링크하려면 Linux에 `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libxcb1-dev`, `libfreetype-dev`, `libfontconfig-dev`가 필요하고, 사진을 찍으려면 `mesa-vulkan-drivers`도 필요합니다(`.github/actions/gpui-linux`).

## 드라이버 (M3)

`driver/`는 MS-PL이고 구조는 ADR 0027입니다. SysVAD에서 가져온 파일의 머리에는 원본 경로와 커밋을 적고, `driver/core/`는 커널 API를 부르지 않고 할당하지 않습니다. 릴리스는 시험서명한 드라이버 시험 묶음(`tools/ci/driver-test-kit.ps1`, `tools/testkit/`)을 싣고, 시험서명 PC에서 시험하는 분은 [`docs/testing/test-signed-pc.md`](docs/testing/test-signed-pc.md)를 따릅니다. 드라이버, 묶음, 시험 도구의 동작이나 출력이 바뀌면 그 문서의 명령과 합격 기준도 함께 고칩니다. 드라이버를 고치면 커밋 전에 아래를 Linux에서 돌립니다. MSBuild, InfVerif, CodeQL, 시험서명 설치는 `driver.yml`이 Windows 러너에서 합니다.

```sh
python3 tools/kcheck.py --analyze
cmake -S driver/core -B target/core -G Ninja -DCMAKE_CXX_COMPILER=clang++ -DSSR_SANITIZE=ON
cmake --build target/core && target/core/core_tests
```

## 화면 (M4)

- 화면은 Rust와 GPUI입니다(ADR 0048). JavaScript, TypeScript, CSS, Node를 저장소에 다시 들이지 않습니다. 화면은 `Intent`를 보내고 `Snapshot`을 표시할 뿐 상태와 판단을 갖지 않습니다(ADR 0001).
- 크레이트의 몫은 ADR 0048의 표에 있습니다. GPUI를 모르는 로직(형식 표기, 입력 방식, 건강 줄, 지도 좌표, 제어기)은 `screen-model`, 모든 스킨이 쓰는 부품은 `screen-kit`, 스킨은 `skin-*`, 창의 뿌리는 `screen`입니다. 셸(`apps/spatial-softreceiver`)은 `screen_kit::Backend`를 구현하고 `Screen` 엔티티에 스냅샷과 미터를 넣습니다. GPUI는 `gpui-kit`으로만 들여오고 판을 정확히 고정합니다. `component` 기능은 켜지 않습니다.
- 줄이 바뀔 수 있는 글자는 GPUI의 글자 요소가 아니라 `screen_kit::print`로 씁니다. GPUI는 한국어 단어 중간에서 줄을 바꿉니다. 방사형 그라데이션, 흐림, 금속 결은 `screen_kit::art`(SVG를 래스터로 바꿔 캐시)로 표시하고, 30 Hz로 바뀌는 값은 SVG에 넣지 않습니다. 엔진 상태는 30 Hz로 오지만 페이지는 5 Hz로만 새로 그리므로, 소리를 따라 움직이는 것은 `screen_kit::moving`에 넣습니다. 비용은 `cargo run --profile gallery -p ssr-gallery -- pace <장면>`으로 잽니다.
- 스킨의 길이는 모두 `screen_kit::px`로 적습니다. Windows의 텍스트 크기 설정을 곱하는 함수이고, `gpui_kit::px`나 `.border_1()`처럼 크기가 정해진 GPUI 스타일은 이 설정을 따르지 않습니다(ADR 0048, `ssr-policy`가 검사). 화면에서 잰 길이는 `screen_kit::design`과 `viewport`로 설계 치수로 되돌려 비교합니다.
- 화면은 스킨 넷(`standard`, `pedal`, `console`, `playground`)으로 나뉩니다(ADR 0041). 고른 스킨은 감독자가 저장하고(`Intent::SetSkin`, `Snapshot.skin`), 스냅샷의 스킨이 바뀌면 `screen`이 그 자리에서 다른 스킨의 뷰로 바꿉니다. 화면 기능을 더하거나 바꾸면 모든 스킨에서 그 기능에 닿아야 합니다. 콘솔(`console`, 화면에 보이는 이름은 '안전한 놀이터')의 법칙은 ADR 0041에, 이펙터(`pedal`)의 법칙은 ADR 0046에, 위험한 놀이터(`playground`)의 법칙은 ADR 0047에 있습니다. 한 스킨에만 있는 문구는 `[screen.pedal]`, `[screen.console]` 표에 둡니다. 위험한 놀이터는 콘솔의 렌더러를 그대로 쓰고(`skin_console::view_with`) 과장된 SaaS 문구를 덮어쓰는 풍자 스킨이라, 콘솔을 고치면 함께 바뀝니다. 그 문구만은 `i18n/playground/ko.toml`, `en.toml`에 따로 두고(`[over.*]`는 주 카탈로그의 같은 경로를 덮어쓰고 `[own.*]`은 이 스킨만의 문구, 팁은 두 언어 모두 정확히 50개), 같은 `SSR_I18N_BLESS=1 cargo test -p ssr-i18n`이 `ssr_i18n::screen`에 합쳐 생성합니다. 이 문구는 문구 규칙을 일부러 어기므로 `.hookignore`로 문장 훅의 판정에서 뺐고, 다른 문구에 그 말투를 옮기지 않습니다.
- 컨트롤의 `ElementId`는 시험과 갤러리가 컨트롤을 찾는 손잡이이고, 모든 스킨이 같은 이름을 씁니다(ADR 0041의 표). 바꾸면 `apps/ssr-gallery/src/scenes.rs`와 스킨 시험을 함께 고칩니다.
- 화면 글꼴은 스킨마다 정해져 있습니다(ADR 0041, 0046). 기본 스킨과 이펙터의 인쇄는 UAC 원격 승인기와 같은 IBM Plex Sans KR(400, 500, 600, 700), 콘솔은 Pretendard(본문 Medium 500, 강조 Bold 700)입니다. 이펙터의 LED 세그먼트 숫자는 글꼴이 아니라 직접 표시합니다. 모두 OFL-1.1이고 파일은 `crates/screen-kit/fonts/`에 있으며, 출처와 SHA-256은 그 폴더의 `README.md`에 있습니다. 고정폭 글꼴이 꼭 필요하면 Sarasa Mono K를 쓰고, 이 밖의 글꼴은 고르지 마십시오.
- 화면 시험은 `screen_kit::stage`(기능 `stage`)에서 창 없이 돌고, 자료는 `crates/screen-fixtures`입니다. 자료의 문장은 감독자 문장 그대로여야 합니다(`cargo test -p supervisor --test fixture_sentences`).
- 화면 갤러리: `apps/ssr-gallery`가 `src/scenes.rs`의 장면 표대로 모든 화면 상태를 네 스킨, 한국어와 영어, 밝은 팔레트와 어두운 팔레트로 찍습니다(`cargo run --profile gallery -p ssr-gallery -- shoot --out DIR`, 한 장면만 진짜 창에 띄우려면 `show <장면>`). `ci.yml`은 찍어서 검사하고(손잡이, 가로 넘침, 글꼴에 없는 글자, 영어 화면의 한글, 장면 표와 대조), `ui-gallery.yml`은 사진을 `ui-gallery` 브랜치에 올려 리뷰 이슈(`화면 갤러리: PR #N`, `화면 갤러리: master`, 기본이 아닌 스킨은 제목 끝에 ` · 이펙터`, ` · 안전한 놀이터`, ` · 위험한 놀이터`)에 모읍니다. 컨트롤이 달라 장면의 걸음을 따를 수 없는 스킨은 그 장면에 자기 걸음을 두고, 그 상태가 아예 없는 스킨은 찍지 않는다고 표에 적습니다. 화면 상태를 더하면 `screen-fixtures`에 자료를 두 언어로, 장면 표에 장면을 더합니다. 화면을 바꾼 PR이면 그 이슈의 링크를 사용자에게 알립니다.
- Windows에서의 모습은 `ci.yml`의 스모크가 남기는 `app-smoke-*` 아티팩트의 사진으로 확인합니다. GPUI의 헤드리스 렌더러는 Linux에만 있습니다.
- 기본 브랜치의 필수 검사 이름 가운데 `screens (tsc, vitest, contract, screenshots)`는 저장소 규칙 집합이 이 이름으로 부르기 때문에 그대로 둔 것입니다. 이름을 바꾸려면 규칙 집합을 먼저 고치십시오.

## 브랜치와 릴리스

- 기본 브랜치는 `master`입니다. 작업은 브랜치에서 하고 PR로 머지합니다.
- master에 머지하면 `release.yml`이 릴리스를 냅니다(ADR 0017). 머지가 곧 릴리스 결정입니다. 0.x 버전은 모두 사전 릴리스이고, 태그에 `-pre.N` 같은 꼬리표를 붙이지 않습니다.
- 커밋 제목은 `feat:`, `fix:`, `docs:`, `ci:`, `chore:` 같은 접두어 뒤에 한국어로 씁니다. `feat`는 다음 릴리스에서 minor를, 나머지는 patch를 올립니다.
- 공개 저장소라 CI 분량을 아끼지 않습니다. 결함을 잡는 잡이면 더합니다.
