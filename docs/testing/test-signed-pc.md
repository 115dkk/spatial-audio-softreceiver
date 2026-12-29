# 시험서명 PC에서 Spatial SoftReceiver 드라이버 시험하기

이 문서는 릴리스의 `spatial-softreceiver-driver-test-<버전>-x64.zip`에 `README.md`로 들어갑니다. 시험서명 모드를 켠 Windows PC에서, GitHub 호스트 러너로는 할 수 없는 드라이버 시험을 하는 방법을 적습니다. 시험하는 분이 AI 도우미와 함께 따라 할 수 있도록 명령, 합격 기준, 남길 파일을 단계마다 적습니다.

GitHub 러너가 PR마다 이미 하는 드라이버 시험(여기서 되풀이할 필요가 없는 것):
- 설치와 적재, 엔드포인트 마스크 `0x7`의 세 렌더 엔드포인트, 기본 형식 규칙(코덱 마스크는 엔드포인트 0과 1이 `0x6c`, 패스스루 엔드포인트 2가 TrueHD를 더한 `0x7c`. PCM 규칙: 표본율 `0x3f`, 표본 모양 `0x1f`, 마스크 채널 상한 18, 직접 출력 채널 하위·상위가 각각 `0xffffffff`)
- 엔드포인트마다 톤을 재생해 링으로 읽어 오기(공유 모드 기본값은 엔드포인트 0이 float32 7.1/48 kHz, 엔드포인트 1과 2가 float32 stereo/48 kHz. `collect.ps1`의 DeviceFormat 관찰값은 정보이고 합격 조건이 아님)
- 세 엔드포인트의 톤을 동시에 `ssr-live --source driver`로 받아 가상 케이블에서 듣기
- 독점 정책(0/1은 독점 거절, 2는 독점 허용)과 볼륨·음소거 기록
- 일시적 Driver Verifier를 켠 채 제어 장치 IOCTL 퍼저 60초
- 엔진: 헤드폰과 스피커 출력의 루프백(스피커는 가상 케이블이 받는 가장 넓은 레이아웃)

러너에는 실제 오디오 장치, 재부팅, Secure Boot와 HVCI, Windows 공간 음향, 재생기와 게임이 없습니다. 이 문서는 그것들이 필요한 시험을 다룹니다.

이 문서는 그 밖의 것을 두 부분으로 다룹니다.

- **M2 (SAL PC):** SpatialAudioLab(SAL)을 깐 PC에서만 할 수 있는 실시간 경로 시험입니다.
  - SAL 링 녹화
  - 게임과 음악 듣기
  - 지연을 구축기와 비교
  - USB DAC 재시작
  - 근거: [ADR 0015](../adr/0015-latency-as-numbers.md), [ADR 0018](../adr/0018-ssr-live-dev-app.md), [ADR 0019](../adr/0019-restart-a-stalled-exclusive-stream.md)
- **M3 (우리 드라이버):** 우리 커널 드라이버의 시험입니다.
  - Driver Verifier, 메모리 무결성(HVCI)
  - 공간 음향과 Dolby Atmos 협상, 비트스트림 형식
  - 쓰기 패킷 주기, 수명 경계
  - 근거: [ADR 0027](../adr/0027-driver-layout.md)과 [`driver/README.md`](../../driver/README.md)의 "시험서명 PC" 항목

SAL이 없는 PC라면 M2 부분은 건너뜁니다. 둘 다 할 수 있으면 **M2를 먼저** 합니다. 우리 드라이버를 깔기 전의, 익숙한 구축기 상태에서 기준을 잡기 위해서입니다.

> **이번 라운드는 드라이버와 직접 링 경로를 봅니다.** 장시간 게임과 안티치트 공존은 후속 시험으로 남기되, `ssr-live --source driver`로 헤드폰까지 듣는 시험은 아래 6-1단계에서 합니다.

## AI 도우미에게

- 이 문서에 적힌 명령만 실행하십시오. 레지스트리와 부팅 설정은 이 문서가 적은 값만 바꾸십시오.
- 단계마다 출력과 JSON 파일을 지우거나 고치지 말고 그대로 두십시오. 합격 여부는 각 단계의 "합격 기준"으로만 판단하고, 기준에 없는 일이 생기면 있는 그대로 적으십시오.
- 블루스크린(버그체크)이 나면 재부팅한 뒤 다른 일보다 먼저 [8단계의 수집](#8-결과-모으기와-보내기)을 실행하십시오.
- 결과를 공개된 곳(GitHub 이슈 등)에 올릴 때는 숫자 요약만 올리십시오. `.ssrdump`와 녹음 WAV에는 그때 재생한 소리가 그대로 들어 있으므로 저장소 소유자에게 따로 보냅니다.
- SAL과 구축기에서는 **출력만** 보냅니다. 덤프, 녹음, 화면, 숫자, 로그의 설정값이 여기에 해당합니다. SAL의 소스 코드, 그 소스에서 나온 패치(`sal-cli-bio-game.patch` 같은 것), SAL의 파일 자체는 보내지 마십시오. 이 저장소는 SAL을 보지 않고 만듭니다(클린룸, [ADR 0005](../adr/0005-clean-room.md)).

## 0. 준비

### 필요한 것

| 항목 | 내용 |
| --- | --- |
| PC | x64 Windows 11 22H2 이상 권장(24H2면 더 좋음). Windows 10 2004(빌드 19041) 이상이면 설치는 됩니다 |
| 권한 | 관리자 |
| Secure Boot | 꺼야 합니다. 켜져 있으면 시험서명 모드를 켤 수 없습니다 |
| 시험서명 모드 | `bcdedit /set testsigning on` 뒤 재부팅. 바탕 화면 오른쪽 아래에 "테스트 모드"가 보입니다 |
| Python | 3.10 이상([python.org](https://www.python.org/downloads/)). 설치할 때 "Add python.exe to PATH"를 켭니다 |
| 선택 | Dolby Access(Microsoft Store), 비트스트림 재생기(예: MPC-HC와 LAV Filters), Dolby Atmos·DTS 시험 영상, Atmos를 내는 게임 |
| M2 | 구축기 그대로의 SAL, 헤드폰과 DAC, 쓰던 BRIR(Impulcifer `hesuvi.wav` 또는 `hrir.wav`, 있으면 헤드폰 보정 FIR), Apple Music(Dolby Atmos 곡) |

**시작 전에 시스템 복원 지점을 만드십시오.** 커널 드라이버를 시험하고 Driver Verifier를 켜므로, 블루스크린과 재부팅이 날 수 있습니다.

### 시험서명 모드 켜기

1. UEFI(BIOS) 설정에서 Secure Boot를 끕니다. 메뉴 이름은 제조사마다 다릅니다.
2. 관리자 PowerShell에서:

   ```powershell
   bcdedit /set testsigning on
   ```

3. 재부팅합니다. 확인:

   ```powershell
   bcdedit /enum '{current}' | Select-String testsigning
   ```

   `testsigning Yes`가 보여야 합니다.

### 묶음 받기

1. 릴리스 페이지에서 다음을 받습니다.
   - `spatial-softreceiver-driver-test-<버전>-x64.zip` (M3)
   - `spatial-softreceiver-tools-<버전>-windows-x86_64.zip` (M2와 M3의 명령줄 검사. `ssr-live.exe`, `ssr-replay.exe`)
   - `SHA256SUMS.txt`
2. 해시를 확인합니다:

   ```powershell
   Get-FileHash .\spatial-softreceiver-driver-test-*-x64.zip -Algorithm SHA256
   ```

   `SHA256SUMS.txt`의 값과 같아야 합니다. 도구 zip도 같은 방법으로 확인합니다.
3. 압축을 풀고, 인터넷에서 받은 표시를 지웁니다(관리자 PowerShell, 압축을 푼 폴더에서):

   ```powershell
   Get-ChildItem -Recurse | Unblock-File
   Set-ExecutionPolicy -Scope Process Bypass -Force
   ```

4. Python 패키지를 설치합니다:

   ```powershell
   py -m pip install --only-binary :all: -r requirements.txt soundcard==0.4.5 2>&1 | Tee-Object pip-install.txt
   ```

   마지막 줄이 `Successfully installed`로 시작해야 합니다(이미 설치돼 있으면 `Requirement already satisfied` 줄들만 나옵니다). 2단계부터의 검사는 모두 Python 스크립트이므로, 여기서 실패하면 뒤의 검사는 하나도 돌지 않습니다.

   `requirements.txt`는 Python 판마다 맞는 numpy를 고릅니다(3.10부터 3.15까지는 CI가 판마다 설치해 확인합니다). `No matching distribution found for numpy`가 나오면 그 Python에 맞는 numpy 휠이 없는 것입니다. 이 묶음보다 뒤에 나온 Python이 여기에 해당합니다. 소스에서 빌드하려 하지 말고 Python 3.13을 함께 설치한 뒤 `py -3.13 -m pip install ...`로 다시 설치하고, 이 문서의 `py` 명령도 `py -3.13`으로 바꿔 실행하십시오. 화면 출력은 `pip-install.txt`에 남고 8단계의 수집에 들어갑니다.

`kit.json`에 이 묶음의 버전, 커밋, 서명 인증서의 지문, 파일 해시가 있습니다.

M3의 아래 명령은 드라이버 묶음 폴더에서 실행합니다. 도구 zip의 `ssr-live.exe`와 `ssr-replay.exe`를 그 폴더에 복사하십시오. `endpoint_format_check.py`, `endpoint_name_check.py`, `bitstream_check.py`와 이들이 가져오는 Python 모듈은 드라이버 묶음에 들어 있습니다. 비트스트림 검사용 합성 음원은 `fixtures\tones-5.1.eac3`에 있으므로 이 하위 폴더도 그대로 두십시오. 검사기는 현재 작업 폴더가 아니라 자기 스크립트 위치를 기준으로 음원을 찾고 SHA-256을 확인합니다.

이름 검사(`endpoint_name_check.py`)는 장치를 다시 시작하는 `ssr-setup.exe`도 필요합니다. 이 실행 파일은 드라이버 묶음과 도구 zip에는 없습니다. 같은 버전의 앱 설치본을 설치한 뒤 `%LOCALAPPDATA%\SpatialSoftReceiver\current\ssr-setup.exe`를 위 `ssr-live.exe` 옆에 복사하거나, 같은 커밋의 Windows 저장소 체크아웃에서 `cargo build --release -p ssr-setup`으로 만든 `target\release\ssr-setup.exe`를 복사하십시오. 앱의 드라이버 설치는 실행하지 말고, 실행 중인 앱과 링 판독기는 닫은 뒤 검사합니다. 설정 도구를 준비하지 못했다면 이름 검사는 미실시로 기록하고 통과한 것으로 보지 않습니다.

명령줄 도구(`ssr-live`, `ssr-replay`, `ssr-setup`)와 묶음 스크립트(`install.ps1`, `uninstall.ps1`, `collect.ps1`)는 Windows 표시 언어가 한국어면 도움말과 출력을 한국어로, 그 밖에는 영어로 냅니다. 이 문서는 영어 출력을 인용하고, 한국어로 다른 곳은 그 문장도 함께 적습니다. 한 언어로 고정하려면 PowerShell에서 먼저 `$env:SSR_LANG = 'en'`(또는 `'ko'`)를 설정합니다. JSON 보고서와 결과 파일의 키와 값, 장치 이름, 경로, Windows가 돌려준 오류 상세는 언어와 관계없이 그대로입니다.

### 시험 인증서에 대해

묶음의 드라이버는 릴리스를 만들 때 한 번 쓰고 버린 인증서(`CN=Spatial SoftReceiver test signing <버전>`)로 서명했습니다. 그 인증서의 개인 키는 빌드 러너 밖으로 나가지 않았고 지워졌습니다. 그래서 이 인증서를 신뢰해도, 이 인증서로 다른 무엇이 서명될 수는 없습니다.

`install.ps1`은 이 인증서를 이 PC의 "신뢰할 수 있는 루트 인증 기관"과 "신뢰할 수 있는 게시자"에 넣습니다. `uninstall.ps1`이 다시 지웁니다.

## M2. SAL PC에서 하는 시험

이 부분은 우리 드라이버가 필요 없습니다. 도구 zip을 푼 폴더에서, **관리자** PowerShell로 합니다. SAL 링은 관리자만 열 수 있습니다.

### M2-0. 프로필 만들기

`ssr-live play`와 `ssr-replay render`는 출력 프로필(TOML)을 읽습니다. 헤드폰이면 아래의 BRIR 프로필이고, 실제 스피커로 듣는 프로필은 6-2절에 있습니다. 도구 폴더에 `profile.toml`을 만들고, 경로를 쓰던 BRIR로 바꿉니다. Windows 경로는 작은따옴표 문자열로 씁니다.

```toml
name = "ssr-test"
gain_db = 0.0
limiter_ceiling_dbfs = -1.0

[brir]
hesuvi = 'C:\BRIR\hesuvi.wav'          # 또는: hrir = 'C:\BRIR\hrir.wav'
# 헤드폰 보정은 BRIR에 넣습니다. headphone_fir 키는 거절합니다(ADR 0034).

[lfe]
direction = "FC"
gain_db = 0.0
```

장치 목록을 확인합니다:

```powershell
.\ssr-live.exe devices
```

헤드폰 DAC의 이름 일부를 적어 둡니다. 아래 `--output`에 씁니다.

### M2-1. SAL 링 녹화 (MAT와 DD+ 덤프)

MAT 디코더와 블랙박스 골든 시험의 재료입니다. 구축기에서 하던 대로 SAL 쪽 공간 음향(Dolby Atmos for home theater)을 켠 상태에서, 아래를 재생하는 동안 녹화합니다.

| 덤프 이름 | 재생할 것 | 녹화 명령 |
| --- | --- | --- |
| `sal-game-joc.ssrdump` | Atmos 게임(예: 오버워치 2)의 한 판 일부 | `.\ssr-live.exe record --source sal --out sal-game-joc.ssrdump --seconds 60` |
| `sal-music-joc.ssrdump` | Apple Music의 Dolby Atmos 곡 하나, 처음부터 60초 | `.\ssr-live.exe record --source sal --out sal-music-joc.ssrdump --seconds 60` |
| `sal-music-stereo.ssrdump` | 같은 앱의 스테레오 곡 30초 | `--out sal-music-stereo.ssrdump --seconds 30` |
| `sal-ddp.ssrdump` | E-AC-3(DD+)을 SAL로 비트스트림하는 재생(가능하면 JOC) 30초 | `--out sal-ddp.ssrdump --seconds 30` |

녹화마다 확인합니다:

```powershell
.\ssr-replay.exe inspect sal-game-joc.ssrdump
```

**합격 기준**
- `inspect`의 형식이 재생한 것과 맞음(Atmos → MAT, DD+ → E-AC-3)
- 유실(losses)이 0

`inspect`의 엔드포인트마다 있는 `arrival`은 READ가 도착한 간격의 요약입니다(`gap_ms`, `read_ms`, `gaps_over_100_ms`, `catch_up`). 소리는 담기지 않으므로, 덤프를 공개하기 어려우면 이 부분만 붙여 주셔도 됩니다. `catch_up`에 공백과 비슷한 길이의 READ가 이어지면 원본이 멈췄다가 몰아 보낸 것입니다(ADR 0036).

**골든 기준 녹음(선택).** `sal-music-joc`와 같은 곡의 같은 60초를 구축기로 재생하면서, 헤드폰 출력의 WASAPI 루프백을 32비트 WAV로 녹음해 `builder-music-joc.wav`로 남깁니다. Audacity라면 호스트 "Windows WASAPI", 녹음 장치는 헤드폰 출력의 "(loopback)"입니다. 쓴 BRIR과 구축기 설정을 메모에 적습니다.

### M2-2. 듣기 (게임과 음악)

구축기를 끈 상태에서 `ssr-live`가 SAL 링을 받아 헤드폰으로 재생합니다. SAL 쪽 공간 음향은 켠 그대로 둡니다.

게임(독점 모드, 장치 최소 주기, 링 목표 10 ms):

```powershell
.\ssr-live.exe play --source sal --profile profile.toml --output "<DAC 이름 일부>" --target-ms 10 --report play-game.json
```

음악(링 목표 40 ms):

```powershell
.\ssr-live.exe play --source sal --profile profile.toml --output "<DAC 이름 일부>" --target-ms 40 --report play-music.json
```

같은 것을 공유 모드로 한 번 더: `--shared --report play-music-shared.json`.

Enter로 멈추면 `--report` 파일에 끊김, 장치 재시작, 지연, 링 바닥, 클럭 보정이 남습니다. 화면에도 1초마다 나옵니다. 1초 줄의 `출력 끊김 N회`(영어 `underruns N`)는 출력 링이 비어 장치에 보낼 소리가 없었던 횟수의 누계이고, `입력 공백 +N ms`(영어 `input gap +N ms`)는 그 1초 동안 입력이 제때 오지 않아 무음으로 채운 길이입니다. 각 보고를 검사합니다.

```powershell
py .\report_check.py --preset sal play-game.json
py .\report_check.py --preset sal play-music.json
py .\report_check.py --preset sal play-music-shared.json
```

검사기가 적은 문제와 종료 코드가 합격 판정입니다. 문제를 한 줄도 적지 않고 `pass`를 출력하며 종료 코드가 0이어야 합니다.

들으며 적을 것:
- 끊김이나 잡음이 들렸는지
- 위치감과 음색이 구축기와 비교해 어떤지(같음/나음/못함과 한 줄 설명)
- 게임에서 소리가 화면보다 늦게 느껴지는지

**합격 기준**
- 재생 중 `underruns` 0. 언더런이 나면 ssr-live가 그 초의 줄 아래에 `underrun: ring … frames, markers …, layout …, needed …, produced …, last block … ms ago`(한국어 Windows에서는 `출력 끊김: 링 …프레임, 표지 …, 배치 …, 필요 …, 생성 …, 마지막 블록 … ms 전`)를 찍고, `--report`의 JSON에도 `last_underrun`으로 남깁니다. 이 줄을 결과에 그대로 붙여 주십시오. 링이 비었는지(`ring`), 캡처가 멈췄는지(`last block`)를 가를 수 있습니다
- `output_restarts` 0. 아니면 그 DAC 이름과 함께 적습니다(ADR 0019)
- `lane_underrun_frames` 0. 1초 줄의 `입력 공백`이 늘면 그 초의 줄들을 결과에 붙여 주십시오
- 들리는 문제 없음

### M2-2-1. 움직이는 소리의 수와 위치 (DD+ JOC)

Apple Music의 Dolby Atmos 곡이 DD+ JOC로 올 때, 스트림이 소리를 몇 개 보내고 각 소리를 어디에 렌더하는지 기록으로 확인합니다. M2-2의 음악 명령에 `--scene-log`를 더합니다.

```powershell
.\ssr-live.exe play --source sal --profile profile.toml --output "<DAC 이름 일부>" --target-ms 40 --report play-music.json --scene-log scene-music.jsonl
```

입구의 소리 배치가 바뀔 때마다 화면에 한 줄이 나옵니다. 영어 Windows에서는 `endpoint 1: E-AC-3 JOC, bed 7 channels + LFE, dynamic objects 7`, 한국어 Windows에서는 `엔드포인트 1: E-AC-3 JOC, 고정 채널 7개 + LFE, 움직이는 소리 7개` 같은 모양입니다. 위치만 바뀔 때는 찍지 않습니다.

`scene-music.jsonl`에는 200 ms마다 한 줄씩(`--scene-log-ms`로 바꿈), 그리고 배치가 바뀐 순간에 한 줄이 더 들어갑니다. 줄마다 입구별로 고정 채널(`role: "bed"`, `speaker`)과 움직이는 소리(`role: "dynamic"`)가 소리가 없는 순간에도 모두 들어 있습니다. 움직이는 소리의 값은 아래와 같습니다.

| 키 | 뜻 |
| --- | --- |
| `room` | 스트림이 보낸 방 좌표 그대로. ETSI TS 103 420 규약으로 x는 0이 왼쪽이고 1이 오른쪽, y는 0이 앞이고 1이 뒤, z는 −1이 바닥 아래, 0이 귀 높이, 1이 천장입니다 |
| `azimuth_deg`, `elevation_deg` | 실제로 렌더한 방향. 0°가 정면이고 왼쪽과 위가 양수입니다 |
| `level_dbfs` | 그 순간의 레벨. 소리가 없으면 `null` |

보고서(`play-music.json`)의 엔드포인트마다 `scene`에 본 출처(`sources`), 고정 채널·움직이는 소리·소리 나는 것의 최댓값(`max_bed_channels`, `max_dynamic_objects`, `max_active_objects`), 배치가 바뀐 횟수(`layout_changes`)가 남습니다. 검사합니다.

```powershell
py .\report_check.py --preset sal --min-dynamic-objects 1 play-music.json
```

덤프만으로도 같은 것을 볼 수 있습니다. `.\ssr-replay.exe inspect sal-music-joc.ssrdump`의 에포크마다 `scene`에 고정 채널 이름, 움직이는 소리 수의 최솟값과 최댓값, 소리마다 처음과 마지막 방 좌표(`first_room`, `last_room`), 렌더 방향의 범위가 나옵니다. 소리는 담기지 않으므로, 덤프를 보내기 어려우면 이 부분만 붙여 주셔도 됩니다. 녹화를 렌더하며 같은 기록을 만들 수도 있습니다(`.\ssr-replay.exe render sal-music-joc.ssrdump --profile profile.toml --out music.wav --scene-log scene-replay.jsonl`).

**합격 기준**
- Atmos 곡에서 출처가 `E-AC-3 JOC`이고, 검사기가 문제를 적지 않고 `pass`를 출력
- 같은 곡을 구축기(Omniphony)로 재생할 때 그 화면에 보이는 객체 수와 `dynamic_objects`가 같음(확인할 수 있을 때)
- 위치가 뚜렷하게 바뀌는 대목(머리 위를 지나가는 소리 등)에서 그 시각(`t_ms`)의 `azimuth_deg`, `elevation_deg`가 들은 방향과 맞음. 맞지 않으면 그 `t_ms`, 그 소리의 `index`, 들은 방향을 적어 주십시오

### M2-3. 지연을 구축기와 비교 (M2의 끝나는 조건)

구축기는 체인 전체의 지연을 숫자로 잰 적이 없습니다(ADR 0015). 그래서 다음 셋을 함께 받습니다.

1. `play-game.json`의 지연 p50과 p99(ms). 소스 기록 시각부터 장치 재생 시각까지입니다.
2. 같은 게임, 같은 장면에서 구축기와 `ssr-live`를 번갈아 들은 비교. 발소리나 총소리처럼 화면과 맞춰 볼 수 있는 소리로 합니다. 결과는 "ssr-live가 더 늦음/같음/더 빠름"입니다.
3. 구축기가 로그나 설정에 남기는 단계별 버퍼와 지연 값이 있으면 그 값. 값만 적고 파일은 보내지 않습니다.

**합격 기준**
- 2에서 "ssr-live가 더 늦음"이 아님
- 1의 p50이 3의 합보다 크지 않음(3이 있을 때)
- 1의 p50과 p99가 모두 1초(1000 ms) 아래. 넘으면 계측 결함입니다. 수백 초처럼 PC가 켜져 있던 시간에 가까운 값이면 그 값을 그대로 적어 주십시오

## 1. 설치

관리자 PowerShell, 묶음 폴더에서:

```powershell
.\install.ps1
```

| 종료 코드 | 뜻 |
| --- | --- |
| 0 | 드라이버가 올라왔고 `EndpointMask`가 고른 렌더 엔드포인트가 모두 활성 |
| 2 | 사전 조건이 맞지 않음(관리자, OS 빌드, 시험서명 모드, 이미 설치됨). 출력된 안내를 따르십시오 |
| 3 | 설치는 됐지만 커널이 이미지를 거절(문제 코드 52). 시험서명 모드가 실제로 켜졌는지 다시 확인하십시오 |
| 4 | 올라왔지만 활성 엔드포인트 수나 고정 식별자이 `EndpointMask`와 맞지 않음 |
| 1 | 그 밖의 실패 |

영어 Windows에서는 설치가 끝날 때 예를 들어 `root device installed (reboot requested: False)`라고 출력합니다. 한국어 Windows에서는 같은 자리에 `루트 장치를 설치했습니다(다시 시작 요청: False)`라고 출력합니다. 장치 이름, 경로와 Windows가 돌려준 오류 상세는 어느 언어에서도 원문 그대로입니다.

**합격 기준**
- 종료 코드 0
- 설정 → 시스템 → 소리 → 출력 목록에 `Spatial SoftReceiver`, `Spatial SoftReceiver Music`, `Spatial SoftReceiver PASS`가 보임
- `install-result.json`이 묶음 폴더에 생김

영어 Windows에서는 위 영어 이름, 한국어 Windows에서는 아래 한국어 이름이 보여야 합니다. 사용자가 이름을 바꿔도 검사기는 이름 대신 고정 KS 필터 식별자로 번호를 알아냅니다.

| 번호 | 영어 | 한국어 |
| --- | --- | --- |
| 0 | Spatial SoftReceiver | 공간 소프트리시버 |
| 1 | Spatial SoftReceiver Music | 공간 소프트리시버 음악 |
| 2 | Spatial SoftReceiver PASS | 공간 소프트리시버 PASS |

패키지 파일은 `spatialsoftreceiver.sys`, `spatialsoftreceiver.inf`, `spatialsoftreceiver.cat`, 서비스는 `SpatialSoftReceiver`, 하드웨어 ID는 `ROOT\SpatialSoftReceiver`입니다. zip 파일 이름은 이번에 바꾸지 않았습니다. `uninstall.ps1`은 이전 시험판의 장치·서비스·패키지·시험 인증서도 함께 찾아 지웁니다. 옛 시험판이 있으면 먼저 이 제거기를 실행한 뒤 새 묶음을 설치하십시오.

`powershell -NoProfile -ExecutionPolicy Bypass -File .\endpoints.ps1`의 JSON에 `endpoint`, `id`, `name`, `state`가 나옵니다. 이름을 한국어 또는 다른 별칭으로 바꾼 뒤에도 0/1/2 대응과 기본 흐름·볼륨·독점 정책 시험이 그대로 통과해야 합니다.

CI는 설치된 엔드포인트의 싱크 설명·친숙한 이름·실제 `PKEY_AudioEngine_DeviceFormat`을 고정 KS 필터 식별자로 읽고, 레지스트리 이름을 짧은 값과 32자 값으로 바꿨다가 복원하여 드라이버의 이름 계약도 검사합니다. 시험서명 PC에서 사람이 더 확인할 것은 **한국어 Windows의 새 설치에서 표의 한국어 이름이 보이는지**와 Windows가 저장한 사용자 별칭이 싱크 설명과 구별되는지뿐입니다.

설치된 값을 직접 볼 때는 다음 명령을 씁니다. `host formats`는 JSON 문서 하나를 표준 출력에 씁니다.

```powershell
.\ssr-live.exe host formats > endpoint-formats.json
py .\endpoint_format_check.py --ssr-live .\ssr-live.exe --summary endpoint-format.json --expect-mask 0x7
py .\endpoint_name_check.py --ssr-live .\ssr-live.exe --summary endpoint-name.json
```

**합격 기준**
- `host formats`에 기대 마스크의 엔드포인트가 하나씩 있고 모두 `active`; `device_format_error`는 `null`
- 0은 extensible IEEE float 48 kHz, 8채널, 32/32비트, 채널 마스크 `0x63f`; 1과 2는 같은 형식의 2채널, 채널 마스크 `0x3`
- 새로 설치한 직후 `device_desc`가 서비스 Parameters의 `EndpointName<N>`과 같고, 값이 없으면 표의 영어 이름을 씀
- 이름 검사에서 장치를 다시 시작한 뒤 토폴로지 핀의 싱크 설명(요약의 `sink_descriptions`)이 1번은 짧은 이름 그대로, 2번은 32자 값 대신 `Spatial SoftReceiver PASS`가 되고, 복원한 뒤 원래 값으로 돌아옴. Windows는 이미 만든 엔드포인트의 설명을 다시 쓰지 않으므로(사용자가 소리 설정에서 바꾼 이름과 같은 자리) 검사하는 동안 `device_desc`는 처음 값 그대로여야 함

기본 `EndpointMask`는 `0x7`입니다. 비트 0은 **Spatial SoftReceiver**(기본 장치·시스템 소리·공간음향), 비트 1은 **Spatial SoftReceiver Music**(공유 음악), 비트 2는 **Spatial SoftReceiver PASS**(독점 비트스트림·PCM)를 켭니다. 미니페어가 없는 비트 3은 무시합니다. 비트 2를 끈 0x3으로 장치를 다시 시작하면 활성 패스스루 엔드포인트가 없어야 하고 QUERY_INFO도 0x3이어야 합니다. 이때 검사 명령의 기대 마스크도 3으로 바꿉니다. 0은 '전부 끔'이 아니라 기본값 0x7로 돌아갑니다.

설치기는 엔드포인트 생성 후 0/1의 독점 허용·우선권을 0/0, 2를 1/1로 쓰고 아래 검사를 실행합니다. `install-result.json`의 `exclusive_policy`와 `exclusive-policy-summary.json`을 확인하십시오. 정책 쓰기나 동작 검사가 실패하면 설치 종료 코드 1이며, 장치는 진단·제거할 수 있도록 남습니다. 전역 오디오 서비스를 다시 시작하지 않습니다.

## 2. 기본 흐름

세 엔드포인트에 서로 다른 톤을 동시에 재생하면서, 제어 장치 `\\.\SpatialSoftReceiver`에서 기록을 읽어 맞춥니다. 러너에서 도는 것과 같은 시험입니다.

```powershell
py .\driver_flow_check.py --expect-mask 0x7 --summary driver-flow-basic.json
```

**합격 기준**
- 종료 코드 0
- `driver-flow-basic.json`에서 엔드포인트마다:
  - `gaps`가 0
  - `overruns`가 0
  - `tone_db`가 −6.02 dB에서 ±1 dB 이내
  - `other_tone_db`가 −60 dB 이하
  - `rate_error_ppm`의 절댓값이 100 이하
- `snapshot_skew_us`가 100 이하이고 `snapshot_reads_compared`가 1 이상. 한 번의 READ 안에서 엔드포인트들의 마지막 데이터가 같은 시각에서 끝나는지 봅니다. 드라이버가 모든 스트림을 함께 진행시키므로 차이는 한 프레임(수십 µs) 이하여야 합니다.

이 시험은 세 엔드포인트의 **공간 오디오가 꺼진 상태**에서 돌립니다. 켜져 있으면 공간 음향 엔진이 형식을 바꿔(예: MAT) 스테레오 톤 검사가 맞지 않습니다. 3단계 뒤에 이 시험을 다시 돌릴 때는 먼저 공간 오디오를 끕니다.

제어 장치는 핸들을 하나만 받습니다. 이 시험과 다음 단계의 녹화(`ring_record.py`)는 동시에 돌릴 수 없습니다.

## 2-0. 독점 정책

모든 플레이어를 종료한 뒤 64비트 관리자 PowerShell에서 실행합니다. 저장소에서 실행하면 스크립트 경로에 `tools/ci/`를 붙입니다.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\exclusive_policy_check.ps1 -ExpectMask 7 -Summary exclusive-policy-summary.json
```

**합격 기준**
- 종료 코드 0, 요약의 `passed: true`
- 0/1의 `allow_exclusive`, `exclusive_priority`는 0/0, 2는 1/1
- 2는 `probe.supported: true`(독점 모드에서 지원하는 실제 PCM 형식)이고 `probe.initialize_hr`가 `0x00000000`
- 0/1은 독점 열기가 `0x8889000E`(`AUDCLNT_E_EXCLUSIVE_MODE_NOT_ALLOWED`)로 거절됨. Windows는 형식 확인 단계(`probe.support_hr`)나 열기 단계(`probe.initialize_hr`) 가운데 한 곳에서 이 값을 돌려줍니다. 다른 오류 코드(예: 형식 미지원 `0x88890008`)는 정책의 증거가 아니므로 실패입니다.
- 장치 없음·중복·지원 형식 없음·사용 중은 건너뛰지 않고 실패

키는 공개 Windows SDK 계약이 아닌 private 속성입니다. 값만 맞고 동작이 다르면 합격이 아닙니다. 재부팅·장치 재시작·절전 복귀 후에도 재검사하십시오. 업데이트 뒤 검사가 실패하면 JSON과 수집 결과를 보내고, 임의로 서비스를 재시작하여 합격으로 바꾸지 마십시오.

패스스루의 독점 허용·우선권은 **공유 열기 금지가 아닙니다**. 기본 흐름 시험은 비어 있는 패스스루에도 공유 톤을 넣어 링에서 확인합니다. 일반 앱은 0/1로 보내십시오. 2에 잘못 보낸 공유 앱은 비트스트림이 열릴 때 끊길 수 있으며 supervisor의 공유 앱 감지·라우팅은 아직 없습니다.

## 2-1. 엔드포인트 볼륨과 음소거

`ssr-live`와 다른 링 판독기를 종료한 뒤 묶음 폴더에서 실행합니다. Python은 PATH에 있어야 합니다(`-Python py`로 런처 지정 가능).

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\volume_check.ps1 -Summary volume-summary.json
```

검사기는 QUERY_INFO에 나온 엔드포인트마다 하드웨어 지원 비트를 읽고 −20 dB와 음소거 켬/끔을 설정합니다. 별도 Python 프로세스가 그동안 링을 읽습니다. 원래 마스터·채널별 볼륨과 음소거는 성공 여부와 무관하게 복원을 시도합니다. `RESTORE FAILED`가 있으면 Windows 소리 설정에서 값을 직접 확인하십시오. `volume-summary.json`과 같은 폴더의 `volume-check-*` 증거를 보관합니다.

**합격 기준**
- 종료 코드 0, `passed: true`이며 모든 엔드포인트에 `QueryHardwareSupport`의 VOLUME(1)·MUTE(2) 비트가 있음
- 각 단계의 마지막 실제 변경 `VOLUME` 기록이 API 채널별 dB와 ±0.5 dB 이내이고 음소거 마스크가 일치함(재진술만으로는 합격하지 않음)
- 원래 마스터·채널별 볼륨과 음소거가 복원됨
- **엔진 적용 뒤:** 검사기를 종료하고 `ssr-live --source driver`로 재생할 때 소리 설정의 볼륨 슬라이더를 내리면 소리가 줄고, 음소거하면 조용해짐. PCM, MAT, DD+ 각각에서 이중 감쇠가 없는지 확인

## 3. 공간 음향과 Dolby Atmos 협상

우리 드라이버가 형식 목록만으로 Windows에 "Dolby Atmos for home theater"를 열어 주는지가 이 단계의 핵심입니다. 아키텍처 문서의 "확인하지 못한 것" 첫 항목입니다.

**Windows 11 빌드 26200에서는 열어 줍니다(2026-12-28).** `windows-11-arm` 러너(Windows 11 Enterprise 25H2, ARM64)에 드라이버와 Dolby Access를 설치하고 엔드포인트 0에 홈 시어터 형식을 고르면 `Succeeded`로 답하고, 활성 공간 형식이 홈 시어터가 됩니다. 그 상태로 10초짜리 소리를 재생하니 렌더러에 홈 시어터 인코더가 연결됐고, 드라이버가 MAT 2.1 Profile 4로 30.7 MB를 받았습니다(초당 3,072,000바이트). `mat-probe.yml`의 `format-list` 잡이 이것을 확인합니다.

다만 이 러너에서는 **Dolby Access가 답하지 않았습니다**(2026-12-29에 확인). Windows는 홈 시어터를 켤 때 Dolby Access의 앱 서비스에 라이선스와 출력의 능력을 묻는데, 이 러너에는 앱 서비스가 실행된 흔적이 없습니다. 앱 서비스가 답하는 `windows-2025`에서는 거부됩니다. 그러니 이 결과는 드라이버가 홈 시어터를 받을 수 있다는 증거이고, Dolby Access가 정상으로 답하는 PC에서도 켜진다는 증거는 아닙니다.

라이선스가 정해지는 때도 중요합니다. 설치한 직후 첫 요청에서는 인코더의 `License`가 0이고, 몇십 초 안에 1로 바뀝니다(이 러너에서는 답이 없었는데도 바뀌었습니다). 2026-12-14에 같은 러너가 `LicenseNotValidForAudioEndpoint`로 답한 것은 그 전에 물었기 때문으로 보입니다. 이 답을 받으면 잠시 뒤에 다시 고르십시오.

남은 문제는 두 가지입니다. 빌드 26300의 형식 목록에서 고르면 형식은 설정되는데 소리가 오지 않고, Windows Server 2025는 여전히 거부합니다. 빌드 26300은 2026-09-29에 정식으로 배포된 Windows 11 26H2입니다([Microsoft의 릴리스 표](https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information)). 그러니 첫 번째는 새로 설치하는 PC 대부분이 겪을 문제입니다. 아래는 그동안 확인한 것을 순서대로 적은 기록입니다.

`mat-probe.yml`이 windows-2025 러너(Windows Server 2025)에 드라이버와 Dolby Access를 설치해 확인한 결과는 다음과 같습니다(2026-10-29).
- 엔드포인트 0의 인코딩 형식 목록에 MAT 2.0, MAT 2.1이 들어 있습니다.
- 공간 형식 이름에 "Dolby Atmos for Home Theater"가 있고, `IsSpatialAudioFormatSupported`도 참이라고 답합니다.
- 그런데 기본 형식으로 고르면 `NotSupportedOnAudioEndpoint`로 거부합니다.
- KS 요청 추적을 걸어 보니, 거부하는 동안 우리 필터에는 아무 요청도 오지 않았습니다.

Windows Sonic은 같은 러너에서 켜집니다. windows-2022 러너는 모든 형식을 `AccessDenied`로 거부합니다.

같은 잡으로 더 확인한 것은 다음과 같습니다(2026-12-03).
- 독점 모드는 원인이 아닙니다. 설치할 때 독점 정책을 적용하지 않아 Windows 기본값(독점 허용)으로 둔 엔드포인트 0도 똑같이 거부됩니다.
- 코덱 목록의 TrueHD도 원인이 아닙니다. 독점 모드가 켜져 있고 TrueHD를 받는 `Spatial SoftReceiver PASS`도 똑같이 거부됩니다.
- Dolby의 형식은 러너에서 작동합니다. 같은 엔드포인트에서 "Dolby Atmos for Headphones"를 고르면 `LicenseNotValidForAudioEndpoint`(라이선스 없음)로 답합니다. 거부는 홈 시어터 형식에만 나옵니다.
- 요청에는 오디오 서비스(Audiosrv)가 답합니다. 답하는 동안 Audiosrv가 엔드포인트의 레지스트리 키를 여는 것까지는 추적에 잡혔고, 우리 필터에는 요청이 하나도 오지 않았습니다. 이때는 이유를 몰랐고, 2026-12-29의 기록(아래)에서 Dolby Access가 이 출력은 할 수 없다고 답하는 것을 확인했습니다.

클라이언트 Windows의 첫 결과가 왔습니다(v0.31.7, Windows 11 빌드 26300, 2026-12-13).
- 이 빌드에서는 "Dolby Atmos for home theater"가 공간 오디오 목록이 아니라 출력 장치의 **형식** 목록에 나옵니다. 엔드포인트 0에서 고르면 "형식을 설정할 수 없습니다."가 뜨고, 앱을 종료한 상태에서도 같습니다.
- 같은 PC의 다른 가상 출력 장치는 같은 조작으로 켜집니다. 켜진 그 장치의 장치 형식은 MAT 2.1, 8채널, 192 kHz, 16비트, 채널 마스크 `0x63f`였습니다.
- v0.31.7까지의 드라이버는 MAT를 채널 마스크 `0xff`로만 받아 그 형식을 거부했습니다. 그다음 판부터는 `0x63f`도 받습니다. v0.31.8에서 형식이 설정되는 것까지 확인했습니다(아래 2026-12-19 결과).

러너에서 더 확인한 것은 다음과 같습니다(2026-12-14).
- `windows-11-arm` 러너는 Windows 11 Enterprise 25H2(빌드 26200)이고 시험서명 모드가 켜져 있어, ARM64로 빌드한 드라이버가 로드되고 세 엔드포인트가 생깁니다.
- 그 러너에서 엔드포인트 0에 홈 시어터 형식을 고르면 `LicenseNotValidForAudioEndpoint`로 답합니다. Dolby Access를 설치하기 전에도, 설치한 뒤에도, 고치기 전 드라이버로도 같은 답이고 "Dolby Atmos for Headphones"도 같은 답입니다. windows-2025의 `NotSupportedOnAudioEndpoint`와는 다른 답입니다. 왜 이 답이 나오는지는 모릅니다. 그러니 이 러너의 답은 우리 엔드포인트가 홈 시어터 형식을 받는다는 증거가 아닙니다. 위의 빌드 26300 PC에서는 이 요청(WinRT)이 형식이 켜지는 장치에도 `AccessDenied`로 답했습니다.
- 고친 드라이버는 두 러너 모두에서 "MAT 2.1, 8채널, 192 kHz, 16비트, 마스크 `0x63f`" 제안을 받아들입니다(`KsProbe`). windows-2025는 고친 뒤에도 `NotSupportedOnAudioEndpoint`로 답하고, 그동안 우리 필터에 MAT 형식을 묻지 않습니다.
- Windows가 엔드포인트마다 캐시해 두는 지원 형식 목록에는 설치 직후 PCM과 float 항목만 있습니다(`tools/ci/format-cache.ps1`, 두 러너 모두). 형식이 켜진 다른 장치의 목록에는 MAT 2.1 항목이 있었습니다.

빌드 26300 PC에 v0.31.8 시험 묶음을 설치해 확인한 것은 다음과 같습니다(2026-12-19, Dolby Access 3.27).
- 설정의 형식 목록에서 "Dolby Atmos for home theater"를 고르면 오류 없이 설정됩니다. 독점 모드가 꺼진 엔드포인트 1에서도 됩니다. Windows가 제안하는 형식은 8채널, 192 kHz, 16비트, 마스크 `0x63f`이고, 드라이버가 MAT 2.1 Profile 4(`0x070c`)를 알리면 그것을, 알리지 않으면 MAT 2.1(`0x030c`)을 고릅니다.
- 그런데 재생이 시작되지 않습니다. 오디오 엔진이 그 형식으로 핀을 만들었다가 닫기를 1초에 다섯 번쯤 되풀이하고, 드라이버에는 데이터가 오지 않습니다(`ring_record.py`의 `data_bytes`가 0). 재생하는 앱에는 로딩만 걸립니다.
- Windows의 오디오 추적을 보면 공간 음향 렌더러가 인코더 없이(`AsarInitialize`의 `SpatialEncoderId`가 0) PCM을 MAT로 바꾸려다 `0x887C0077`로 실패합니다. 즉 Windows가 우리 엔드포인트에 인코더를 연결하지 않습니다. 왜 연결하지 않는지는 모릅니다.
- 원인이 아닌 것으로 확인한 것: 독점 모드 정책, 채널 마스크, Profile 4를 알리는지, 잭과 싱크 정보, 라이선스(Dolby Access는 우리 엔드포인트를 쓸 수 있다고 답하고, "Dolby Atmos for Headphones"는 우리 엔드포인트에서 켜져 PCM이 옵니다).
- 형식이 켜지는 장치에만 있던 엔드포인트 속성들(`{bb8bdb4a-…}`, `{ac7b1dbb-…}`, `{8a845654-…},2`)은 공간 음향 형식을 한 번 켜면 Windows가 저장하는 값이라 원인이 아닙니다. 평범한 USB DAC에도 있습니다.

형식 목록에서 고른 홈 시어터가 Windows의 **활성 공간 형식**이 되는지는 아직 모릅니다(이슈 #150). 장치 형식만 MAT로 바뀌고 활성 공간 형식은 비어 있다면 렌더러에 인코더가 없는 까닭이 됩니다. 홈 시어터가 재생되는 빌드 26300.10253 PC의 AMD 모니터 출력에서는 활성 공간 형식이 홈 시어터라고 합니다(이슈 #150의 제보).

러너에서 엔드포인트 0의 장치 형식만 MAT로 바꿔 보니(`tools/ci/format-list-probe.ps1`, 2026-12-28) Windows의 오디오 서비스가 판단 과정을 이벤트로 남겼습니다.
- 서비스가 가진 인코더 여섯 개 가운데 MAT를 쓰는 것은 홈 시어터(`{A289735D-FA3E-4E35-9D7D-B6F896ACB2E7}`)뿐입니다. MAT 2.1 Profile 4(`0x070c`), 8채널, 192 kHz, 16비트, 마스크 `0x63f`입니다.
- 장치 형식만 이 값으로 바꾸면 빌드 26100과 26200 모두 거부합니다(`0x88890008`). `windows-2025`에서는 라이선스가 있고 형식의 모든 값이 인코더와 같은데도 `GetSpatialFormatForAudioFormatDisableInMAT`을 남기고 거부했습니다. 그때 엔드포인트의 공간 음향은 꺼져 있었고 현재 인코더(`CurrentSpatialEncoderId`)는 0이었습니다.
- 같은 엔드포인트에서 공간 형식을 고르는 API를 부르면 `windows-11-arm`에서는 인코더와 장치 형식이 함께 정해지고 재생됩니다.

장치 형식과 공간 형식은 따로 정해지고, 인코더는 공간 형식을 골라야 연결됩니다. 빌드 26300의 형식 목록이 장치 형식만 바꾼다면 증상이 모두 설명되지만, 그 빌드에서 직접 확인한 것은 아닙니다.

같은 러너에서 오디오 서비스가 받은 요청과 Dolby Access의 기록까지 본 결과는 다음과 같습니다(2026-12-29).
- 빌드 26200에서 공개 API로 고르면 오디오 서비스에 `SetDeviceSpatialSettingsRPCNullFormat`이 홈 시어터 인코더와 함께 오고, 서비스는 그 요청을 사용자의 선택(`SetSpatialAudioSettingsTarget`의 `userRequest`가 1)으로 처리합니다. 장치 형식은 요청에 없고 서비스가 인코더에 맞춰 정합니다.
- `windows-2025`의 `NotSupportedOnAudioEndpoint`는 Dolby Access의 답과 일치합니다. Windows가 우리 엔드포인트의 홈 시어터 라이선스를 물으면 Dolby Access는 라이선스는 있지만(`Sku: Retail`) 이 출력은 할 수 없다고(`IsAudioRendererCapable: False`) 답합니다. API가 거부할 때 오디오 서비스에는 요청이 오지 않습니다. Dolby Access가 무엇을 보고 그렇게 답하는지는 모릅니다.
- 지원 형식 캐시(`format-cache.ps1`)의 MAT 항목은 홈 시어터를 켜는 조건이 아닙니다. 설치한 직후에는 두 러너 모두 없고, MAT를 시도한 뒤에는 거부한 `windows-2025`에도 생깁니다.
- API를 부른 프로그램이 형식의 주인이 아니어도 26200은 받아 줍니다. Microsoft의 문서는 [형식의 주인인 앱만 부를 수 있다](https://learn.microsoft.com/en-us/uwp/api/windows.media.audio.spatialaudiodeviceconfiguration.setdefaultspatialaudioformatasync)고 적고 있고, 빌드 26300이 답한 `AccessDenied`는 이 문서대로입니다.

이슈 #150의 제보자가 빌드 26300.10253의 AMD 모니터 출력에서 기록해 보내 준 내용은 다음과 같습니다(2026-12-28, 제보이고 우리가 다시 확인한 것은 아닙니다).
- 홈 시어터가 활성 공간 형식이고, 렌더러에 홈 시어터 인코더가 연결됩니다. 장치 형식은 MAT 2.1이 아니라 TrueHD(`{0000000c-0cea-…}`)입니다.
- 형식 목록에서 골라 켠 것인지는 알 수 없습니다. 같은 모니터의 예전 설정을 물려받았을 수 있습니다.
- Dolby Access는 모든 출력에 홈 시어터 라이선스를 주지만, HDMI 출력에만 `IsAudioRendererCapable: True`라고 답합니다.

그래서 지금 필요한 기록은 두 가지입니다. 홈 시어터가 실제로 재생되는 장치의 기록과, 형식 목록에서 홈 시어터를 고른 우리 엔드포인트 0의 기록입니다. 관리자 PowerShell에서 아래를 하나씩 실행하고, 실행하자마자 그 장치로 아무 소리나 재생해 주십시오. 한쪽만 있어도 도움이 됩니다.

```powershell
powershell -ExecutionPolicy Bypass -File .\spatial-trace.ps1 -Seconds 15 -Out working-device.json
powershell -ExecutionPolicy Bypass -File .\spatial-trace.ps1 -Seconds 15 -Out spatial-softreceiver.json
```

`spatial-trace.ps1`은 Windows 오디오 엔진의 공간 음향 렌더러와 장치 그래프 기록, 오디오 서비스가 공간 형식과 인코더를 정하는 기록을 받습니다. 녹화 앞뒤에는 켜져 있는 출력마다 활성 공간 형식과 장치 형식을 함께 적습니다. 설정은 바꾸지 않습니다. 파일에는 엔드포인트 식별자, 스트림 형식, 형식과 인코더의 GUID, 오류 코드가 들어가고, 재생한 소리와 앱 이름과 장치 이름은 들어가지 않습니다. v0.32.0까지의 스크립트는 렌더러의 이벤트를 받지 못했으니 그다음 판의 묶음을 쓰십시오.

활성 공간 형식만 바로 보려면 아래를 실행하십시오. 관리자 권한은 필요 없습니다. `ours`가 0인 항목이 엔드포인트 0입니다.

```powershell
powershell -ExecutionPolicy Bypass -File .\spatial-format.ps1 -All
```

기록은 다음 순서로 읽습니다.

1. `spatial.after.endpoints`에서 그 장치의 `active`가 `DolbyAtmosForHomeTheater`인지 봅니다. `none`이면 Windows가 장치 형식만 바꾼 것입니다.
2. `device_format`의 `subformat`이 `{0000030c-…}` 또는 `{0000070c-…}`(MAT 2.1)인지 봅니다.
3. `events`의 `SpatialDumpCurrentEncoders`에서 홈 시어터의 GUID(`spatial.after.subtypes`에 있습니다)를 가진 항목의 `License`를 봅니다. `EncoderNotUsable`이 있으면 그 `Reason`도 봅니다.
4. `GetSpatialFormatForAudioFormatFromRegistry`의 `CurrentSpatialEncoderId`와 `ConfiguredSpatialEncoderId`가 0인지 봅니다. 장치 형식에서 인코더를 정하는 단계입니다.
5. `AsarInitialize` 가운데 `isInitASAR`가 `true`인 항목의 `SpatialEncoderId`가 0이 아니면 렌더러에 인코더가 연결된 것입니다. `isInitASAR`가 `false`인 항목은 홈 시어터가 재생되는 장치에서도 0입니다.

빌드 26300의 엔드포인트 0에서 `active`가 `none`이면 공간 형식을 API로도 골라 보십시오. 지금 고른 형식을 바꾸는 명령이고, Windows 설정의 형식 목록에서 다시 되돌릴 수 있습니다.

```powershell
powershell -ExecutionPolicy Bypass -File .\spatial-format.ps1 -Endpoint 0 -Set DolbyAtmosForHomeTheater
```

`set.status`가 `Succeeded`면 `spatial-trace.ps1`을 한 번 더 실행하면서 소리를 재생하고, 그 파일도 함께 보내 주십시오. 빌드 26300은 전에 이 요청에 `AccessDenied`로 답한 적이 있습니다. 답이 무엇이든 알려 주시면 도움이 됩니다.

형식을 고르는 순간을 기록하면 Windows가 무엇을 요청받고 어디에서 멈추는지 알 수 있습니다. `spatial-trace.ps1 -Seconds 60`을 먼저 실행하고, 녹화하는 동안 홈 시어터를 고른 뒤 소리를 재생하십시오. `events`에서 아래를 순서대로 봅니다. v0.34.0까지의 스크립트는 이 이벤트들을 버렸으니 그다음 판의 묶음을 쓰십시오.

1. `SetDeviceSpatialSettingsRPC`나 `SetDeviceSpatialSettingsRPCNullFormat`이 있으면 누군가 공간 형식을 요청한 것입니다. 인코더의 GUID와 요청한 프로그램(`asker`)이 함께 있습니다. 없으면 그 화면은 장치 형식만 바꾼 것입니다.
2. `SetSpatialAudioSettingsTarget`은 서비스가 정한 인코더와 형식이고, `SetSpatialAudioSettingsNew`는 저장한 결과입니다.
3. `SetSpatialAudioSettingsFailed`(`hr`), `SetSpatialAudioSettingsNotSupported`, `EncoderNotUsable`(`Reason`)은 거절입니다.

같은 형식을 Dolby Access 앱 안에서도 골라 보십시오. 형식의 주인인 앱이라 Windows가 받아 줄 수 있습니다. 거절되면 `%LOCALAPPDATA%\Packages`에 있는 Dolby Access 폴더의 `LocalCache`에 이유가 남습니다. `appservice_날짜.log`에는 Windows가 출력마다 물은 것과 답한 것이, `DolbyAccess_날짜.log`에는 앱에서 고른 결과가 있습니다. 우리 엔드포인트가 나오는 줄만 보내 주시면 됩니다.

SpatialAudioLab의 소스를 본 분도 스크립트의 출력 파일과 Windows에서 직접 본 것(레지스트리를 비교한 결과 포함)을 보내 주셔도 됩니다. SpatialAudioLab의 소스에서 나온 코드와 글은 받지 않습니다(ADR 0005의 2026-12-28 덧붙임).

`Spatial SoftReceiver`(엔드포인트 0)와 `Spatial SoftReceiver Music`(엔드포인트 1)에 대해 각각:

1. 설정 → 시스템 → 소리 → 해당 출력 → **공간 오디오**의 목록에 무엇이 있는지 적고 화면을 캡처합니다. 예: 끔, Windows Sonic for Headphones, Dolby Atmos for Headphones, Dolby Atmos for home theater.
2. Dolby Access가 있으면 앱의 "홈 시어터" 설정에서 이 출력을 고를 수 있는지 적습니다.
3. "Dolby Atmos for home theater"를 고를 수 있으면 켭니다. 그다음 녹화를 시작하고, 녹화하는 동안 Dolby Access의 데모(또는 Atmos 게임)를 재생합니다:

   ```powershell
   py .\ring_record.py --seconds 30 --out joc-ep0.ssrdump
   ```

   `Spatial SoftReceiver Music`은 `--out joc-ep1.ssrdump`로 따로 녹화합니다.
4. `joc-ep0-summary.json`(화면에도 출력됨)에서 그 엔드포인트의 형식을 봅니다.

**합격 기준**
- "Dolby Atmos for home theater"가 목록에 있고 켤 수 있음
- 켠 뒤 재생 중의 형식(`formats[].name`)이 `IEC 61937 MAT 2.0` 또는 `IEC 61937 MAT 2.1` (8채널 192 kHz 컨테이너)
- 그 엔드포인트의 `byte_pos_discontinuities`, `overrun_records`, `lost_bytes`가 모두 0. 새 핸들은 알려진 FormatChange와 현재 StreamStart를 repeat로 재진술하고 다음 data를 discontinuity로 표시하며, 오버런 뒤에는 Overrun → 반복 FormatChange → 반복 현재 StreamStart/Stop 순서여야 합니다.

Windows 11의 새 빌드에서는 1단계의 목록 대신 같은 화면의 **형식** 목록에 "Dolby Atmos for home theater"가 있습니다. 그때는 형식 목록에서 고르고, 어느 목록이었는지 적습니다. 켠 뒤와 거부된 뒤에 각각 관리자 권한 없이 `powershell -ExecutionPolicy Bypass -File .\format-cache.ps1`을 돌려 출력을 결과에 붙입니다.

목록에 없으면 그 자체가 중요한 결과입니다. 스크린샷과 `collect.ps1` 결과를 보내 주십시오. 목록에는 있는데 고르면 오류가 나거나 다른 형식으로 되돌아가는 경우도 같습니다. 화면에 나온 문구를 그대로 적어 주십시오.

## 3-1. MAT 안의 PCM 배치 관찰 (블랙박스, ADR 0005)

Windows 공간 음향이 MAT 2.x 안에 PCM을 담는 배치는 공개 문서가 없습니다. 그래서 알고 있는 신호와 위치를 Windows 공간 음향에 넣고, 드라이버 링에 들어온 MAT를 녹화해 둘을 맞춰 봅니다. Windows 11 빌드 26200 ARM64에서 관찰한 배치는 [ADR 0049](../adr/0049-pcm-in-mat.md)에 따라 디코드합니다. 다른 빌드와 x64에서도 같은지 확인합니다. 3단계에서 "Dolby Atmos for home theater"를 켤 수 있었던 엔드포인트에서만 합니다.

`mat-probe.yml`의 `format-list` 잡은 Windows 11 러너에서 홈 시어터 인코더가 연결되면 80초 동안 녹화한 뒤 바로 분석합니다. Windows Sonic으로 공간 스트림을 확인하는 시험과 달리 이때는 MAT 버스트가 들어옵니다. 분석 로그는 공개되지만 덤프와 원래 신호 정보, 분석 JSON은 암호화한 묶음에만 넣습니다.

1. 3단계처럼 엔드포인트 0(`Spatial SoftReceiver`)의 공간 오디오를 "Dolby Atmos for home theater"로 켭니다. 다른 재생 앱과 게임은 모두 닫습니다. 녹화에 시험 신호만 들어가야 하기 때문입니다.
2. 도구 zip의 `ssr-live.exe`와 `ssr-replay.exe`를 드라이버 묶음 폴더에 두고, 관리자 PowerShell에서 실행합니다:

   ```powershell
   .\ssr-live.exe mat-probe --endpoint 0 --seconds 80 --out mat-probe-ep0.ssrdump --truth mat-probe-ep0.truth.json
   ```

   처음 1초는 무음, 그다음 소리마다 0.5초씩 하나만, 이어서 모두 함께 재생하고, 끝에는 움직이는 소리가 돕니다. 색인을 5로 나눈 나머지가 4인 동적 객체는 고도 75°를 중심으로 위아래로 15°씩 움직입니다. 소리 개수가 많아 80초로 모자라면 도구가 필요한 최소 시간을 알려 줍니다. 그때는 다른 파일 이름으로 그 시간 이상을 주고 다시 실행합니다.
3. 같은 폴더에서 분석합니다(관리자 권한은 필요 없습니다):

   ```powershell
   .\ssr-replay.exe mat-analyze mat-probe-ep0.ssrdump mat-probe-ep0.truth.json --json mat-probe-ep0.analysis.json
   ```

4. 엔드포인트 1(`Spatial SoftReceiver Music`)도 공간 오디오를 켤 수 있었다면 `--endpoint 1`과 `-ep1` 파일 이름으로 1~3을 한 번 더 합니다.

**합격 기준**
- `mat-probe`가 끝에 찍는 MAT 버스트 수가 0보다 크고, 형식이 MAT 2.0 또는 MAT 2.1
- `mat-analyze`가 끝까지 실행되고 JSON을 저장합니다. 녹화 손실이 없으면 첫 줄의 분석 프레임 수와 제외한 프레임 수의 합이 `mat-probe`의 MAT 버스트 수와 같아야 합니다. 관찰 표의 표본 묶음을 찾지 못해도 도구 시험 실패는 아닙니다.
- PCM 표는 길이에 관계없이 모든 버스트를 검사합니다. 시작이 일치한 PCM 프레임 수와 구문 통과 수, 첫 검사합 일치 수를 비교하십시오. 디코드하지 못한 버스트는 번호와 이유, 처음 32바이트를 표시합니다. 스트림의 첫 버스트 넷(0~3번)은 정상이고, 그 뒤의 번호가 있으면 그 줄을 보내 주십시오. 메타데이터가 처음 오기 전에는 구간을 건너뜁니다.
- `inspect`에서 장면 출처가 `mat_pcm`인지 확인하고, 단독 재생 구간의 부호 일치율(전 대역 채널은 1 기대)과 RMS, 동적 객체의 고도별 각도 오차를 기록합니다. LFE는 저역 통과한 신호이고 스테레오 전용 객체는 관찰한 형식에 없습니다. 오차는 4° 안이어야 합니다(가까운 객체가 가장 큽니다). 고도 45° 초과에서 오차가 크면 원래 위치와 방 좌표 쌍도 보내 주십시오.
- 첫 표에서 Pc, 페이로드 길이, 시작·중간·끝 기록의 일치 여부로 나눈 그룹을 확인하십시오. 객체별 표본은 Pc가 같은 모든 그룹에서 찾고, 고정 기록과 메타데이터는 가장 큰 그룹에서만 분석합니다. 세 기록을 검증하지 못한 경우에는 페이로드 처음부터, 검증한 경우에는 세 기록을 제외한 내용의 처음부터 바이트 위치를 셉니다. 객체별 표본 간격, 위상 연속 여부, 메타데이터 상관값은 관찰 결과이지 형식 판정이 아닙니다. 화면에서 생략한 항목은 JSON에서 확인하십시오.
- 공간 음향을 켤 수 없다는 문구가 나오면 그 문구와 3단계의 스크린샷을 결과에 붙입니다

보낼 것은 `.ssrdump`, `.truth.json`, `.analysis.json`, 두 명령의 화면 출력, Windows 빌드 번호와 고른 공간 음향 형식입니다. 덤프에는 시험 신호만 들어 있지만, 다른 덤프처럼 공개 이슈에 올리지 말고 저장소 소유자에게 따로 보냅니다.

## 4. 비트스트림 패스스루 형식

CI는 코덱 비트 1~8을 세 엔드포인트에 독점 형식으로 질의하고, PASS에서 지원된 형식을 실제로 초기화합니다. 이어 공개 E-AC-3 자료를 IEC 61937 burst로 재생하면서 드라이버 링을 녹화해, 192 kHz·2채널 E-AC-3 형식과 원본 sync frame의 순서·바이트가 90% 이상 그대로 도착하는지 검사합니다. 검사기는 10 ms 주기로 재생합니다(`--period-ms`, 0이면 장치 최소 주기). 재생기가 주기를 늦게 쓰면 장치는 버퍼에 남은 옛 내용을 한 번 더 재생하므로, 재생기는 그런 주기를 `late_periods`로 셉니다. 늦은 주기와 함께 어긋난 시도는 드라이버의 결함으로 판정할 수 없어 한 번만 다시 하고, 늦은 주기 없이 어긋나면 바로 실패합니다. 시도마다의 결과는 요약의 `attempts`에 남습니다.

```powershell
.\ssr-live.exe bitstream probe --json
py .\bitstream_check.py --ssr-live .\ssr-live.exe --ssr-replay .\ssr-replay.exe --summary bitstream.json
```

`bitstream probe --json`은 JSON 문서 하나를 표준 출력에 씁니다. **합격 기준**은 0과 1이 모든 코덱의 독점 열기를 거절하고, 2는 `codec_mask`에 켜진 비트를 지원하여 `initialize_hr`가 `0x00000000`이며 꺼진 비트를 거절하는 것입니다. 종단 검사는 E-AC-3, 192000 Hz, 2채널을 기록하고 보낸 frame의 90% 이상을 바이트 단위·순서대로 되찾아야 합니다. 두 번째 시도에서 통과했다면 결과에 그 사실과 첫 시도의 `late_periods`를 함께 적어 주십시오.

Kodi 등으로 공개 DD+ 자료를 PASS에 패스스루하는 경우에도 E-AC-3가 나와야 합니다. 192 kHz·2채널·16비트 E-AC-3는 5.1 옆 배치 형식 외에도 스테레오(0x03)와 5.1(0x3f) 채널 마스크 제안을 받습니다.

사람이 시험서명 PC에서 더 확인할 것은 실제 플레이어와 디코더 조합의 장치 선택·fallback 표시, 재생 중 음질, 그리고 0의 시스템 소리와 1의 공유 음악이 함께 들리는지입니다. MPC-HC와 LAV Filters를 예로 듭니다.

기본 `CodecMask2=0x7c`에서는 DD+, MAT, TrueHD를 받지만 AC-3와 DTS 계열은 꺼져 있습니다. PCM은 별도 규칙(`PcmRateMask2=0x3f`, `PcmShapeMask2=0x1f`, `PcmMaxMaskedChannels2=18`, `PcmDirectChannels2=0xffffffff`, `PcmDirectChannelsHigh2=0xffffffff`)으로 44.1~192 kHz의 여섯 표본율, 다섯 표본 모양, Windows 18개 스피커 비트의 배치 및 마스크 0의 1~64채널 직접 출력을 받습니다. 옛 `FormatMask2`는 읽지 않습니다. 기본으로 꺼진 코덱(AC-3, DTS 계열)의 협상은 지원 디코더에 맞춰 별도로 켠 시험 구성에서만 확인하며, 기본 구성에서 그 코덱이 거절되는 것은 드라이버 결함으로 보지 않습니다. 아래 재생과 함께 0으로 시스템 소리, 1로 공유 음악을 보내 둘이 끊기지 않는지도 확인합니다. PCM 형식의 범위는 4-1단계에서 봅니다.

1. LAV Audio Decoder 설정에서 비트스트리밍(AC-3, E-AC-3, TrueHD, DTS, DTS-HD)을 켭니다.
2. 오디오 렌더러를 MPC Audio Renderer로 하고, 독점 모드로 **`Spatial SoftReceiver PASS`** 출력을 고릅니다. `Spatial SoftReceiver`와 `Spatial SoftReceiver Music`은 독점을 거절합니다.
3. 형식마다 시험 영상을 재생하면서 녹화합니다:

   ```powershell
   py .\ring_record.py --seconds 20 --out passthrough-eac3.ssrdump
   ```

   AC-3, E-AC-3, TrueHD(MAT), DTS, DTS-HD MA, DTS:X 가운데 가진 파일로 합니다.

**합격 기준**
- 요약의 형식 이름(`formats[].name`)이 재생한 코덱과 맞음

  | 재생한 코덱 | 형식 이름 |
  | --- | --- |
  | AC-3 | `IEC 61937 AC-3` |
  | E-AC-3 | `IEC 61937 E-AC-3` (Atmos 표시가 있으면 `IEC 61937 E-AC-3 JOC`) |
  | TrueHD | `IEC 61937 TrueHD` |
  | DTS | `IEC 61937 DTS` |
  | DTS-HD MA | `IEC 61937 DTS-HD` |
  | DTS:X | `IEC 61937 DTS:X E1`, `E2`, 또는 `IEC 61937 DTS-HD` |

- `byte_pos_discontinuities`, `overrun_records`, `lost_bytes`가 0

재생기가 그 형식을 열지 못하고 PCM으로 떨어지면, 그 형식과 재생기 쪽 메시지를 적어 주십시오.

## 4-1. PCM 형식 범위

드라이버는 PCM을 표 대신 규칙으로 받습니다(ADR 0024의 2026-10-13 고침). 규칙에는 44.1~192 kHz의 여섯 표본율, 다섯 표본 모양(16비트, 24비트 packed, 24-in-32, 32비트 정수, float32), Windows 18개 스피커 비트의 아무 조합과 마스크 0의 1~64채널 직접 출력이 있습니다. 이 단계에서는 높이 채널이 있는 PCM, 24비트 packed, 176.4·192 kHz, 직접 출력 16·24·32·35채널이 Windows와 재생기에서 실제로 열리는지 봅니다. Windows 오디오 엔진이 공유 모드에서 33채널 이상을 받는지는 아직 확인하지 않았으므로 3단계에서 따로 기록합니다. 1과 2는 도구 zip의 `ssr-live.exe`로 합니다. 3과 4는 그런 형식을 내는 시험 재생기가 있을 때 합니다.

1. 드라이버가 알리는 규칙을 봅니다. 제어 장치를 여는 다른 프로그램(`ssr-live play`, `ring_record.py`)은 먼저 끕니다:

   ```powershell
   .\ssr-live.exe devices
   ```

   **합격 기준** (레지스트리 기본값일 때)
   - 노출된 엔드포인트마다 아래 두 줄이 나옴(엔드포인트 번호만 다름)

     ```text
       endpoint 0: codecs [E-AC-3, E-AC-3 JOC, MAT 2.0, MAT 2.1]
         PCM: rates [44100, 48000, 88200, 96000, 176400, 192000] Hz; shapes [int16, int24 packed, int24-in-32, int32, float32]; masked channels <= 18; direct-out channels [1-64]
     ```

2. Windows의 독점 형식 질의로 높이 채널 PCM을 봅니다:

   ```powershell
   .\ssr-live.exe devices --formats
   ```

   이 명령은 장치마다 48 kHz의 표준 배치(2, 4, 6, 8, 12채널)를 독점 모드로 받는지 묻습니다. 24비트 packed와 다른 표본율은 묻지 않습니다.

   **합격 기준**
   - `Spatial SoftReceiver PASS` 아래의 `12 channels mask 0x2d63f`(7.1.4)가 `exclusive yes`
   - 같은 장치의 2, 4, 6, 8채널 줄도 `exclusive yes`

3. **(가능하면) 공유 모드 기본 형식과 32채널 초과 확인.** 제어판 소리(`mmsys.cpl`) → 재생 → `Spatial SoftReceiver Music` → 속성 → 고급의 기본 형식 목록을 적고 캡처합니다. 바꾸기 전의 값도 적어 둡니다. 목록에 24비트 176400 Hz나 192000 Hz 항목이 있으면 하나씩 골라 적용하고, 공간 오디오를 끈 채 아래 명령을 실행합니다.

   ```powershell
   py .\driver_flow_check.py --expect-mask 0x7 --summary driver-flow-pcm-rate.json
   ```

   이어서 공유 모드 WASAPI에서 WAVEFORMATEXTENSIBLE의 채널 마스크를 0으로 지정할 수 있는 시험 재생기를 씁니다. `Spatial SoftReceiver Music`에 float32 48 kHz의 24, 32, 35채널을 각각 20초 동안 보내고, 재생을 시작하기 전에 녹화를 켭니다. 파일 이름은 채널 수마다 바꿉니다.

   ```powershell
   py .\ring_record.py --seconds 20 --out pcm-shared-direct24.ssrdump
   py .\ring_record.py --seconds 20 --out pcm-shared-direct32.ssrdump
   py .\ring_record.py --seconds 20 --out pcm-shared-direct35.ssrdump
   ```

   시험 재생기가 돌려준 `IAudioClient::Initialize`의 HRESULT, 실제로 초기화한 형식, Windows 빌드를 함께 적습니다. 35채널이 다른 채널 수로 변환되었다면 성공으로 세지 않습니다. 링에 도착한 형식으로 Windows 오디오 엔진이 32채널을 넘는 공유 스트림을 드라이버까지 보냈는지 판정합니다.

   **합격 기준**
   - 2단계의 합격 기준을 모두 만족
   - 기본 형식을 바꾼 시험에서는 엔드포인트 1의 `format.rate`가 고른 표본율이고 `format.sample`이 `int`임. `format.bits`가 24라면 packed인지도 적음
   - 24, 32, 35채널 시험에서 `Initialize`가 `0x00000000`을 돌려주고, 각 요약의 엔드포인트 1 `formats[]`에 `channel_layout: direct-out`, 요청한 `channels`, `channel_mask: 0`이 있음
   - 특히 35채널 요약이 위 조건을 만족해야 'Windows가 공유 모드에서 32채널 초과를 받음'으로 기록함. 초기화가 실패하거나 링에서 다른 채널 수가 나오면 '받지 않음'으로 기록하고 HRESULT와 실제 형식을 남김. 이 결과만으로 드라이버 결함이라고 판정하지 않으며, 4단계의 35채널 독점 시험으로 드라이버 판정을 따로 함
   - 끝나면 기본 형식을 적어 둔 원래 값으로 되돌림

4. **(가능하면) 재생기의 독점 PCM.** 독점 WASAPI 출력에서 형식을 고를 수 있는 재생기가 있으면, **`Spatial SoftReceiver PASS`** 로 아래 PCM을 하나씩 재생하면서 녹화합니다:

   ```powershell
   py .\ring_record.py --seconds 20 --out pcm-direct16.ssrdump
   ```

   | 시험 | 보낼 PCM | 요약(`<이름>-summary.json`) 엔드포인트 2의 `formats[]` |
   | --- | --- | --- |
   | 높이 채널 | 7.1.4(마스크 `0x2d63f`) 또는 다른 높이 배치, 48 kHz | `channel_layout`이 `speaker-mask`, `channels`와 `channel_mask`가 보낸 값 |
   | 24비트 packed | 24비트(3바이트) 정수 | `container_bits`가 24 |
   | 176.4·192 kHz | 176400 또는 192000 Hz | `container_rate`가 보낸 표본율 |
   | 직접 출력 16채널 | 채널 마스크 0, 16채널 | `channel_layout`이 `direct-out`, `channels`가 16 |
   | 직접 출력 24채널 | 채널 마스크 0, 24채널 | `channel_layout`이 `direct-out`, `channels`가 24 |
   | 직접 출력 32채널 | 채널 마스크 0, 32채널 | `channel_layout`이 `direct-out`, `channels`가 32 |
   | 직접 출력 35채널 | 채널 마스크 0, 35채널 | `channel_layout`이 `direct-out`, `channels`가 35 |

   `--out`의 이름은 시험마다 바꿉니다. 녹화를 끝낸 뒤 같은 재생을 6-1단계의 `ssr-live play`에 `--endpoints 2`를 붙여 듣습니다. 제어 장치는 핸들을 하나만 받으므로 녹화와 듣기는 따로 합니다.

   **합격 기준**
   - 요약의 `formats[]`가 위 표와 맞고, `byte_pos_discontinuities`, `overrun_records`, `lost_bytes`가 0
   - 높이 채널, 24비트 packed, 176.4·192 kHz, 직접 출력 16·24·32·35채널은 `ssr-live` 보고의 `endpoints[2].unsupported`가 `null`이고 소리가 들림
   - 직접 출력 16채널은 9.1.6, 24채널은 22.2, 32채널은 30.2, 35채널은 24.1.10 기본 배치로 들림(6-1단계의 표)
   - 재생기가 그 형식을 열지 못하거나 다른 형식으로 바꿔 보냈으면, 고른 형식과 재생기 쪽 메시지를 그대로 적음

## 5. 쓰기 패킷 주기 (ADR 0014)

공간 음향 엔진이 드라이버의 쓰기 패킷 알림을 어떤 주기로 부르는지 잽니다. 기본은 꺼짐이고, 레지스트리로 켭니다.

1. 켜고 장치를 다시 시작합니다(관리자):

   ```powershell
   Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\SpatialSoftReceiver\Parameters' -Name WritePacket -Value 1 -Type DWord
   $id = (Get-PnpDevice -PresentOnly | Where-Object { $_.HardwareID -contains 'Root\SpatialSoftReceiver' }).InstanceId
   pnputil /restart-device "$id"
   ```

2. 3단계처럼 "Dolby Atmos for home theater"를 켜고 재생하면서 녹화합니다:

   ```powershell
   py .\ring_record.py --seconds 30 --out writepacket-joc.ssrdump
   ```

   PCM 스테레오 재생(일반 음악)으로도 한 번 더 합니다: `--out writepacket-pcm.ssrdump`.
3. 요약의 `qpc_written_intervals`(`min_ms`, `median_ms`, `p99_ms`, `max_ms`)를 적습니다.
4. 되돌립니다:

   ```powershell
   Set-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\SpatialSoftReceiver\Parameters' -Name WritePacket -Value 0 -Type DWord
   pnputil /restart-device "$id"
   ```

**합격 기준**
- 이 단계는 측정입니다. 숫자를 그대로 보내 주십시오.
- `qpc_written_intervals`가 `null`이면 엔진이 쓰기 패킷 경로를 쓰지 않은 것입니다. 그것도 결과입니다.

## 6. 수명 경계

각 항목 뒤에 2단계의 기본 흐름을 다시 돌려 소리가 다시 지나는지 확인합니다.

| 항목 | 하는 법 |
| --- | --- |
| 재생 중 장치 끄고 켜기 | 2단계를 돌리는 동안 다른 관리자 창에서 `Disable-PnpDevice -InstanceId $id -Confirm:$false`, 5초 뒤 `Enable-PnpDevice -InstanceId $id -Confirm:$false` |
| 장치 다시 시작 | `pnputil /restart-device "$id"` |
| 절전과 깨우기 | 음악을 Spatial SoftReceiver 출력으로 재생하는 동안 절전(`rundll32 powrprof.dll,SetSuspendState 0,1,0` 또는 시작 메뉴), 깨운 뒤 2단계 |
| 최대 절전 | 지원하면 같은 방법으로 |
| 재부팅 | 재부팅 뒤 장치 상태와 2단계 |
| `Spatial SoftReceiver`와 `Spatial SoftReceiver Music`의 다른 형식 | 한쪽은 공간 음향(Atmos), 다른 쪽은 PCM 음악을 동시에 재생하며 `ring_record.py --seconds 30` |

**합격 기준**
- 블루스크린 없음
- 장치가 문제 코드 없이 돌아옴
- 각 항목 뒤 2단계 합격

### 6-1. 드라이버 링 종단 듣기

시험서명 드라이버를 설치한 뒤, 도구 묶음의 `ssr-live.exe`와 자신의 BRIR `profile.toml`로 엔진이 드라이버 링을 직접 읽는 경로를 듣습니다. 먼저 `.\ssr-live.exe devices`에서 DAC 이름과 `Spatial SoftReceiver driver`의 엔드포인트 마스크·QPC 주파수, 그리고 엔드포인트마다 코덱 목록과 PCM 규칙(표본율, 표본 모양, 마스크 채널 상한, 직접 출력 채널)이 나오는지 확인합니다. 출력의 모양은 4-1단계에 있습니다.

```powershell
.\ssr-live.exe play --source driver --output "<자기 DAC 이름 일부>" --profile profile.toml --report driver-listen.json
```

1. Windows 기본 장치인 **Spatial SoftReceiver**로 게임과 시스템 소리를 보냅니다.
2. Apple Music 같은 음악 앱의 출력은 **Spatial SoftReceiver Music**으로 고릅니다.
3. 지원되는 DD+ 비트스트림 플레이어는 **Spatial SoftReceiver PASS**로 보내고 세 소리를 함께 1분 이상 듣습니다.
4. 한쪽 재생만 멈췄다가 다시 시작하고, 그동안 다른 쪽이 끊기지 않는지 듣습니다.
5. Enter로 끝낸 뒤 보고를 검사하고 `driver-listen.json`을 결과 묶음 폴더에 둡니다. 보고에 재생 명령의 클럭과 출력 모드가 들어 있으므로, 검사 명령에는 인자를 더하지 않습니다.

   ```powershell
   py .\report_check.py --preset listen driver-listen.json
   ```

   검사기가 적은 문제와 종료 코드가 합격 판정입니다. 문제를 한 줄도 적지 않고 `pass`를 출력하며 종료 코드가 0이어야 합니다.

Apple Music의 Dolby Atmos 곡이 **Spatial SoftReceiver Music**에 DD+ JOC로 들어오면, 재생 명령에 `--scene-log driver-scene.jsonl`을 더해 움직이는 소리의 수와 위치를 남깁니다. 읽는 법과 합격 기준은 M2-2-1과 같고, 검사는 `py .\report_check.py --preset listen --min-dynamic-objects 1 driver-listen.json`입니다.

`--endpoints`를 생략하면 드라이버가 노출한 엔드포인트를 모두 처리합니다. 한 엔드포인트만 진단하려면 `--endpoints 0`, `--endpoints 1` 또는 `--endpoints 2`를 쓰고, 임의 부분집합은 쉼표로 묶습니다(예: `--endpoints 0,2`).

출력은 기본이 독점입니다. DAC를 다른 프로그램이 독점으로 쥐고 있거나 DAC가 독점을 거절하면 `exclusive output is unavailable: ...`로 끝나고, 공유 모드로 몰래 내려가지 않습니다. 그 프로그램을 끄고 다시 하거나, 공유로 들으려면 `--shared`를 붙입니다. `--allow-shared-fallback`을 붙이면 독점이 안 될 때만 공유로 내려가고, 보고의 `output_fell_back`이 `true`가 됩니다.

보고의 `clock_strategy`는 명령행 요청을 되풀이한 값이 아니라 런타임이 시작할 때 실제로 고른 `trim` 또는 `asrc`입니다. `output_mode`(`mode`도 같음)도 실제로 연 모드입니다. `output_cadence_ratio`는 DAC가 실제로 재생한 속도를 명목 속도로 나눈 값이고 1에 가까워야 합니다. `endpoints`에는 네 슬롯의 `endpoint`, `format`, `epoch`, `unsupported`, `unsupported_reason`이 들어갑니다. `unsupported`는 사람이 읽는 문장이고 `unsupported_reason`은 안정된 분류입니다.

| `unsupported_reason` | `unsupported` |
| --- | --- |
| `format` | `source format is unsupported` |
| `source_rate` | `the source sample rate cannot be converted to the 48 kHz mix rate` |
| `direct_layout` | `PCM with channel mask 0 has no direct layout for its channel count` |

쓰지 않은 슬롯의 `format`이 `null`인 것은 정상이나 두 unsupported 값은 모든 슬롯에서 `null`이어야 합니다. 최상위 `skipped_records`는 드라이버 범위를 벗어난 엔드포인트 번호를 쓴 레코드 수이며 정상 실행에서는 0이어야 합니다.

**합격 기준**
- `underruns_while_streaming`이 0
- `dropped_frames`, `decode_refused`, `lane_underrun_frames`, `output_overflow_frames`, `dropped_events`가 모두 0
- `endpoints`가 네 슬롯이고 `endpoints[*].unsupported`와 `endpoints[*].unsupported_reason`이 모두 `null`
- `skipped_records`가 0
- `driver.endpoints[*].lost_bytes`가 모두 0
- `output_mode`가 요청한 모드(기본 `exclusive`)이고 `output_fell_back`이 `false`
- `output_reconnects`, `output_cadence_faults`가 0이고, `output_cadence_ratio`가 0.98~1.02
- `clock_strategy`가 실제 시작 전략과 맞음(`--clock auto`에서는 48 kHz 출력과 트림 지원이 모두 있으면 `trim`, 아니면 `asrc`; 명시한 `--clock asrc`/`trim`은 그 전략)
- 세 소리가 함께 들림
- 한쪽을 멈추고 다시 틀어도 다른 쪽이 끊기지 않음

**(가능하면) 출력 장치를 뽑았다 꽂기.** USB DAC라면 위 명령으로 재생하는 동안 DAC를 뽑고, 10초 뒤 다시 꽂습니다. 끝낸 뒤 보고를 `driver-replug.json`으로 남기고 검사합니다.

```powershell
py .\report_check.py --preset replug driver-replug.json
```

**합격 기준**
- 뽑은 동안 `ssr-live`가 끝나지 않고 `fault: Output...`을 한 번 알림
- 다시 꽂으면 몇 초 안에 `output reconnected`가 나오고 소리가 돌아옴
- 끝난 보고의 `output_reconnects`가 1 이상. `faults`에는 지나간 장애도 남으므로, 뽑았을 때의 출력 장애(`Output`)만 있으면 정상
- 뽑을 때와 돌아올 때 큰 딸깍 소리가 없음(작은 끊김은 적어 둠)

**채널 마스크가 0인 PCM.** 앱이 채널 마스크 없이(직접 출력) PCM을 보내면, 엔진은 채널 수마다 정한 순서로 각 채널의 자리를 정합니다.

| 채널 수 | 기본 순서 | 근거 |
|---:|---|---|
| 1~6, 8 | Windows가 마스크 0에 가정하는 순서(예: 8은 L, R, C, LFE, Lrs, Rrs, Lss, Rss) | Windows 기본 마스크 |
| 10 | 7.1.2: 7.1 뒤에 Tfl, Tfr | ffmpeg |
| 12 | 7.1.4: 7.1.2 뒤에 Trl, Trr | ffmpeg |
| 14 | 9.1.4: L, R, C, LFE, Lrs, Rrs, Lss, Rss, **Lw, Rw**, Tfl, Tfr, Trl, Trr | ADR 0042 |
| 16 | 9.1.6: 9.1 뒤에 Tfl, Tfr, Tsl, Tsr, Trl, Trr | ADR 0042 |
| 24 | 22.2 | SMPTE ST 2036-2, ADR 0042 |
| 32 | 30.2 | ETSI TS 103 491과 Impulcifer 배치 파일, ADR 0042 |
| 35 | 24.1.10 | Impulcifer 배치 파일, ADR 0042 |

- 9.1.4와 9.1.6의 9.1 바닥 채널은 와이드 `Lw/Rw`(±60°)를 씁니다. ffmpeg의 `Lc/Rc`(±15°) 순서나 다른 순서를 쓰는 소스라면 `play`에 `--direct-layout <채널 수>=<프리셋 또는 이름 목록>`을 붙입니다. 여러 채널 수를 정하려면 여러 번 붙입니다.

  ```powershell
  .\ssr-live.exe play --source driver --output "<DAC 이름 일부>" --profile profile.toml --direct-layout 16=FL,FR,FC,LFE,BL,BR,FLC,FRC,SL,SR,TFL,TFR,TBL,TBR,TSL,TSR
  ```

- 프리셋: `mono`, `stereo`, `3.0`, `quad`, `5.0`, `5.1`, `7.1`, `5.1.2`, `5.1.4`, `7.1.2`, `7.1.4`, `9.1`, `9.1.4`, `9.1.6`, `13.1`, `22.2`, `24.1.10`, `30.2`
- 이름(대소문자 무시): `L R C LFE Ls Rs Lrs Rrs Lss Rss Lw Rw Lc Rc Cs Tfl Tfr Tfc Tsl Tsr Trl Trr Trc Tc Lsc Rsc Ls1 Rs1 Lrs1 Rrs1 Lbs Rbs Lcs Rcs Hfl Hfr Hrl Hrr Bfl Bfr Bfc`(`LFE2`도 받음), 그리고 ffmpeg 채널 이름(`FL`, `FLC`, `WL`, `BFC` 등)
- `5.0`, `5.1`, `5.1.2`, `5.1.4` 프리셋의 서라운드는 Windows 5.1처럼 뒤쪽 쌍(Lrs, Rrs)입니다. 옆 채널(SL, SR)을 쓰는 소스(ffmpeg의 5.1, 5.1.4 등)라면 이름 목록으로 적습니다.
- 모르는 이름, 같은 자리 두 번, 채널 수와 이름 수가 다른 값은 재생을 시작하기 전에 거절합니다. `--report`의 `direct_layouts`에는 명령행으로 정한 배치만 남습니다.
- 한 배치에는 `LFE`와 `LFE2`를 하나씩 둘 수 있습니다. 같은 LFE 이름을 두 번 넣으면 재생을 시작하기 전에 거절합니다.
- 기본 순서가 없는 채널 수(7, 9, 11, 13, 15, 17~23, 25~31, 33~34, 36~64)는 배치를 정하지 않으면 재생하지 않습니다. 이때 보고의 `endpoints[*].unsupported`는 `PCM with channel mask 0 has no direct layout for its channel count`, `endpoints[*].unsupported_reason`은 `direct_layout`입니다.

### 6-2. 스피커로 듣기 (선택, 다채널 장비가 있을 때)

AV 리시버(HDMI)나 다채널 DAC·오디오 인터페이스가 있으면, 헤드폰 대신 실제 스피커로 내보내는 출력(ADR 0030)을 시험합니다. 없으면 건너뜁니다.

1. 장치가 받는 레이아웃을 봅니다:

   ```powershell
   .\ssr-live.exe devices --formats
   ```

   쓸 장치의 공유 믹스 형식(채널 수와 마스크)과 독점으로 받는 표준 레이아웃(2.0, 4.0, 5.1, 7.1, 7.1.4)을 적습니다.
2. 도구 zip의 `profiles\speakers-5.1.toml` 또는 `speakers-7.1.4.toml`을 복사해 자기 방에 맞춥니다.
   - `device_channels`와 `channel_mask`: 1에서 본, 장치가 받는 레이아웃
   - `[[speaker]]`마다 `channel`(장치 채널 번호), `distance_m`(듣는 자리까지 거리), `trim_db`, `range`("small"이면 크로스오버 아래를 서브우퍼로)
   - `[[subwoofer]]`의 `channel`과 `distance_m`. 서브우퍼가 없으면 이 절을 지웁니다.
   - 마스크가 있으면 이름과 채널 순서가 Windows 순서와 맞아야 합니다(예: 7.1이면 0 L, 1 R, 2 C, 3 LFE, 4 Lrs, 5 Rrs, 6 Lss, 7 Rss). 어긋나면 프로필을 읽을 때 무엇이 틀렸는지 알려 줍니다.
3. 재생합니다(드라이버를 깔았으면 `--source driver`, SAL PC면 `--source sal`):

   ```powershell
   .\ssr-live.exe play --source driver --output "<장치 이름 일부>" --profile my-speakers.toml --report speakers-listen.json
   ```

4. Windows 기본 장치인 **Spatial SoftReceiver**로 채널 확인 영상이나 5.1/7.1 시험 음원을 재생해, 소리가 각 스피커에서 나오는지 확인합니다. Atmos 음원이 있으면 위층 스피커(7.1.4)에서 높이가 들리는지도 적습니다.
5. Enter로 끝내고 보고를 검사한 뒤 `speakers-listen.json`을 결과 묶음 폴더에 둡니다.

   ```powershell
   py .\report_check.py --preset speakers speakers-listen.json
   ```

   종료 코드 0과 `pass`가 합격입니다. 출력된 문제는 모두 해결하거나 결과에 그대로 적습니다.

**합격 기준**
- 보고의 `output_kind`가 `speakers`, `output_channels`와 `output_channel_mask`가 프로필과 같음
- `underruns_while_streaming`, `dropped_frames`, `decode_refused`, `output_overflow_frames`가 0
- 채널 확인 음원의 각 채널이 그 스피커에서만 나옴(뒤바뀐 채널이 있으면 그 이름을 적음)
- 크로스오버를 쓴 경우 저음이 서브우퍼로 가고, 스피커 사이 거리 정렬 뒤 소리가 한 점에 모임

## 7. Driver Verifier와 메모리 무결성

### 7-1. Driver Verifier

**먼저 읽으십시오.** 검사기가 결함을 찾으면 블루스크린이 납니다. 그것이 이 시험의 목적입니다. 부팅할 때마다 블루스크린이 나면 아래 방법으로 끕니다.
- 고급 시작 옵션에서 **안전 모드**로 부팅합니다.
- 관리자 명령 프롬프트에서 `verifier /reset`을 실행하고 재부팅합니다.

**Windows 10에서는 이 단계를 맨 마지막에 하십시오.** CI의 Windows Server 2022(Windows 10 계열) 러너에서 I/O 검증을 켠 채 드라이버를 설치하면 러너를 잃습니다(블루스크린으로 봅니다). 같은 조건에서 다른 PortCls 오디오 드라이버(VB-CABLE)도 똑같았으므로 이 드라이버의 결함이 아니라 그 Windows의 I/O 검증과 PortCls 시작 사이의 문제로 봅니다(ADR 0027). Windows 11 계열(Server 2025) 러너에서는 설치 전부터 I/O 검증을 거는 방법이 없어 이 조건을 시험하지 못했고, 설치 뒤의 재생, 퍼저, 언로드는 I/O 검증 아래 통과합니다. 블루스크린이 나면 화면의 **중지 코드**를 적고, `C:\Windows\Minidump` 안의 가장 새 `.dmp` 파일을 결과 묶음에 넣어 주십시오. 러너에서는 얻을 수 없는 정보입니다. 그다음 아래처럼 끄고, I/O 검증만 뺀 표준 검사로 이 단계를 다시 하십시오(1번의 명령 대신 `verifier /flags 0x209AB /driver spatialsoftreceiver.sys`). 결과 표에는 두 번 모두 적습니다.

1. 켭니다(관리자):

   ```powershell
   verifier /standard /driver spatialsoftreceiver.sys
   ```

   재부팅합니다.
2. 확인합니다:

   ```powershell
   verifier /query
   ```

   `spatialsoftreceiver.sys`가 목록에 있어야 합니다.
3. 검사기가 켜진 상태로 2, 3, 6단계를 다시 합니다. 3단계는 가능한 만큼만 합니다.
4. 검사기가 켜진 상태로 제어 장치 IOCTL 퍼저를 5분 돌립니다. 다른 링 판독기(`ssr-live`, `ring_record.py`)는 끕니다:

   ```powershell
   py .\ioctl_fuzz.py --seconds 300 --summary ioctl-fuzz.json
   ```

   러너는 일시적 검사기(`/volatile`)로 60초만 돌리므로, 표준 검사기와 긴 시간은 이 PC에서만 됩니다.

   링에 데이터가 오지 않으므로 퍼저가 보낸 READ는 대개 걸려 있습니다. 퍼저는 0.1초 뒤 그 READ를 취소하고, 드라이버는 취소를 5초 안에 끝내야 합니다. 퍼저가 지정한 시간(여기서는 5분)보다 1분 넘게 끝나지 않으면 불합격입니다. 창을 닫지 말고 결과 표에 적은 뒤 8단계를 실행하십시오.
5. 끕니다:

   ```powershell
   verifier /reset
   ```

   재부팅합니다.

**합격 기준**
- 블루스크린 없음
- 2단계 합격
- 퍼저가 지정한 시간에서 1분 안에 끝남
- 퍼저 종료 코드 0: `ioctl-fuzz.json`의 `checks`가 모두 `true`(취소한 READ를 드라이버가 끝냈는지 보는 `pending_requests_cancel`, READ가 걸린 채 핸들을 닫은 바로 뒤에 다시 열 수 있는지 보는 `reopen_after_close_race`, 마지막에 장치를 다시 여는 `final_open` 포함)이고 `unexpected_successes`가 빈 목록. 화면 첫 줄의 `IOCTL fuzz seed`를 결과 표에 적습니다(같은 씨앗으로 다시 돌릴 수 있습니다)

블루스크린이 났다면 재부팅 뒤 바로 8단계를 실행하십시오. 덤프(`C:\Windows\Minidump`)가 함께 모입니다.

### 7-2. 메모리 무결성(HVCI)

1. Windows 보안 → 장치 보안 → 코어 격리 → **메모리 무결성**을 켜고 재부팅합니다. 이미 켜져 있으면 그대로 둡니다.
2. 장치 관리자나 다음 명령으로 장치 상태와 문제 코드를 봅니다:

   ```powershell
   Get-PnpDevice -PresentOnly | Where-Object { $_.HardwareID -contains 'Root\SpatialSoftReceiver' } | Format-List Status, Problem
   ```

3. 2단계를 돌립니다.
4. 원래 꺼져 있었다면 다시 끄고 재부팅합니다.

**합격 기준**
- 드라이버가 올라옴(문제 코드 없음)
- 2단계 합격

올라오지 않으면 8단계의 수집에 Code Integrity 로그가 들어가니 그것을 보내 주십시오.

## 8. 결과 모으기와 보내기

관리자 PowerShell, 묶음 폴더에서:

```powershell
.\collect.ps1
```

M2의 결과(`play-*.json`, `sal-*.ssrdump`, `builder-*.wav`)는 묶음 폴더로 옮긴 뒤 실행하면 함께 모입니다. M2만 하고 우리 드라이버를 깔지 않았어도 이 스크립트는 돕니다. 묶음 폴더에 `spatial-softreceiver-test-report-<무작위>-<날짜시각>.zip`이 생깁니다. 무엇이 들어갔는지는 화면과 zip 안 목록에 나옵니다. 영어 Windows의 마지막 줄은 `Test report: <path>`이고, 한국어 Windows에서는 `시험 보고서: <path>`입니다.
- OS 빌드, 부팅 설정, Secure Boot와 HVCI 상태
- 장치와 서비스 상태, 드라이버 해시, 레지스트리 매개변수
- 엔드포인트 상태와 읽기 전용 `endpoint-policy.json`(독점 허용·우선권·오류)
- `setupapi.dev.log`의 우리 장치 부분
- 관련 이벤트 로그와 Code Integrity 로그
- `verifier /query`
- 미니덤프
- Python 상태(`python.txt`). 런처가 찾은 Python, 그 판, 설치된 numpy와 soundcard, 패키지 목록이 들어갑니다. 패키지 설치의 출력(`pip-install.txt`)도 있으면 함께 들어갑니다
- 이 폴더의 JSON(`*.json`, `*.jsonl`)과 덤프

검사가 요약 파일을 남기지 못하고 끝났다면(Python 오류, 명령을 찾지 못함) 수집한 파일만으로는 원인을 알 수 없습니다. 그 명령과 화면 출력을 그대로 복사해 zip과 함께 보내 주십시오.

보내는 방법:
1. **공개 이슈**에는 아래 표만 채워 올립니다. 이슈 제목은 `[시험] v<버전> <날짜>`로 합니다.
2. **zip과 `.ssrdump`**는 저장소 소유자에게 따로 보냅니다. 덤프에는 재생한 소리가 들어 있습니다.

| 단계 | 결과(합격/불합격/못 함) | 메모 |
| --- | --- | --- |
| M2-1 SAL 링 녹화(덤프별) | | 형식, 유실 |
| M2-2 듣기(게임/음악/공유) | | underruns, restarts, 들은 느낌 |
| M2-3 지연 비교 | | p50/p99 ms, 귀 비교 |
| 1 설치 | | 종료 코드 |
| 2 기본 흐름 | | |
| 2-0 독점 정책 | | 속성 값, 지원 형식, Initialize HRESULT |
| 3 공간 음향 목록(`Spatial SoftReceiver`/`Spatial SoftReceiver Music`) | | 보인 항목 |
| 3 Atmos 협상과 형식 | | 형식 이름 |
| 4 비트스트림(코덱별) | | |
| 4-1 PCM 형식 범위(1, 2, 그리고 한 경우 3과 4) | | `devices` 줄, 7.1.4 독점, 고른 형식과 요약의 `formats[]` |
| 5 쓰기 패킷 | | 중앙값/p99 ms |
| 6 수명 경계 | | |
| 6-1 드라이버 링 종단 듣기 | | underruns, drops, lost bytes, 세 소리 |
| 6-2 스피커로 듣기(선택) | | 장치, 레이아웃, 채널 확인, 저음과 정렬 |
| 7-1 Driver Verifier | | |
| 7-1 IOCTL 퍼저(검사기 켬, 5분) | | |
| 7-2 HVCI | | |

## 9. 지우기

관리자 PowerShell, 묶음 폴더에서:

```powershell
.\uninstall.ps1
```

장치 제거 전에 Spatial SoftReceiver 엔드포인트의 두 독점 속성을 지우고 읽어 확인한 다음, 장치·드라이버 저장소 항목·시험 인증서를 지우고 남은 것이 없는지 확인합니다(종료 코드 0). 영어 Windows의 요약은 `remaining: devices=0, driver packages=0, certificates=0, service keys=0, endpoints=0`이고, 한국어 Windows에서는 `남은 항목: 장치 0, 드라이버 패키지 0, 인증서 0, 서비스 키 0, 엔드포인트 0`입니다. 정책 삭제 실패나 남은 엔드포인트는 종료 코드 1로 보고합니다. 다른 장치의 속성은 바꾸지 않습니다.

시험을 모두 마쳤으면 다음으로 되돌립니다.

```powershell
bcdedit /set testsigning off
```

재부팅한 뒤 UEFI에서 Secure Boot를 다시 켭니다.

## 10. 앱 설치본과 감시 프로세스 (M4)

1~9절의 드라이버 시험은 앱이 생긴 뒤에도 그대로 유효하고, 먼저 끝내야 합니다. 앱은 같은 드라이버 패키지를 품고 있을 뿐 드라이버를 대신 시험해 주지 않습니다. 이 절은 9절까지 마치고 `uninstall.ps1`로 드라이버를 지운 뒤, 시험서명 모드는 켜 둔 채로 합니다(앱이 품은 드라이버도 시험서명 드라이버입니다).

### 10-0. 필요한 것

CI는 두 로컬 Velopack 릴리스로 무인 설치 → 바로가기 AUMID와 HKCU 제거 등록 → 로컬 업데이트 → 무인 제거 → 제거 훅 로그를 한 주기로 검사합니다. 시험서명 PC에서 사람이 확인할 것은 SmartScreen/UAC, 창·트레이·소리와 다음 절의 실제 사용감입니다.

**설치 수명 주기 자동 검사는 드라이버 묶음 명령이 아니라 릴리스/CI의 저장소 체크아웃 시험입니다.** `installer_cycle.ps1`, 설치본, Velopack 릴리스 피드는 드라이버 묶음에 넣지 않습니다. 재현하려면 저장소 루트에서 아래 명령을 쓰되, 경로와 버전을 실제 릴리스 산출물로 바꾸십시오. `-Setup`에는 이전 버전 설치본을, `-Releases`에는 두 버전의 패키지와 피드 메타데이터가 있는 로컬 Velopack 릴리스 폴더를 줍니다. 기존 앱이 없는 일회용 Windows 계정에서 관리자 권한 없이 실행합니다.

```powershell
pwsh -NoProfile -File .\tools\ci\installer_cycle.ps1 -Releases '<릴리스 산출물의 Velopack 피드 폴더 절대 경로>' -Setup '<이전 버전 설치본 exe 절대 경로>' -OldVersion '<이전 버전>' -NewVersion '<새 버전>' -Summary installer-cycle.json
```

**자동 검사 합격 기준**은 요약의 모든 단계가 통과하고, 설치 폴더에 앱·가드·설정 도구가 있으며, 시작 메뉴 바로가기 AUMID와 HKCU 제거 등록이 맞고, 설치 버전이 새 버전으로 바뀐 뒤 제거 시 설치 폴더·바로가기·등록이 사라지고 제거 훅 로그가 남는 것입니다. 사용자별 설치·업데이트·제거에는 관리자 권한이 필요하지 않습니다(품은 시험서명 드라이버를 앱에서 설치하는 단계는 별도 UAC가 필요합니다).

- 릴리스 페이지의 `spatial-softreceiver-setup-<버전>-x64.exe`. 해시는 `SHA256SUMS.txt`와 맞춥니다.
- Direct3D 11을 쓸 수 있는 그래픽. Windows 10과 11에는 이미 있고, 그래픽 카드가 없으면 Windows의 소프트웨어 렌더러를 사용합니다. 화면에 WebView2는 필요하지 않습니다(ADR 0048).
- 헤드폰(기본), 있으면 Impulcifer의 `hesuvi.wav`나 `hrir.wav`, 또는 방향별 WAV 폴더.

### 10-1. 설치와 처음 설정

1. `spatial-softreceiver-setup-<버전>-x64.exe`를 실행합니다. SmartScreen이 막으면 '추가 정보' → '실행'입니다(서명하지 않은 시험판). 설치본은 묻지 않고 `%LOCALAPPDATA%\SpatialSoftReceiver`에 풀고 시작 메뉴 바로가기를 만든 뒤 앱을 엽니다.
2. 처음 설정 마법사가 PC를 확인합니다(Windows 빌드, 아키텍처, 시험서명 모드). 드라이버 단계에서 '드라이버 설치'를 누르면 UAC 창이 뜹니다. 앱 폴더의 `ssr-setup.exe`가 같은 폴더의 `spatialsoftreceiver.inf`와 `spatialsoftreceiver-test.cer`로 1절의 `install.ps1`과 같은 일을 합니다.
3. 출력 단계에서 헤드폰이나 DAC를 고르고 마법사를 마칩니다. 상태 화면에서 '켜기'를 누릅니다.

**합격 기준**
- 드라이버를 설치한 직후(켜기 전)에 Windows의 기본 출력이 설치 전의 장치 그대로임. Windows가 새 엔드포인트를 기본 출력으로 삼는 PC가 있어 앱이 설치 뒤에 되돌립니다. `공간 소프트리시버 PASS` 같은 우리 엔드포인트가 기본 출력으로 남아 있으면 결과에 적습니다
- 설정 → 시스템 → 소리의 출력 목록에 세 엔드포인트가 보이고, 켠 뒤에는 세 기본 역할(기본, 통신, 멀티미디어)이 `Spatial SoftReceiver`로 바뀌어 있음(`ssr-live host show`로도 확인)
- 유튜브나 게임 소리가 고른 출력 장치로 들림. 처음에는 스피커 2.0(스테레오)으로 들림
- `%LOCALAPPDATA%\Spatial SoftReceiver\app.log`에 오류 줄이 없음. 작업 관리자에 `spatial-softreceiver.exe`와 그 부모 `ssr-guard.exe`가 함께 보임

### 10-2. 프로필: 헤드폰과 스피커, SECS 2R 보정, 게인, 시험용 신호, 소리 위치

앱이 켜진 상태에서 왼쪽의 '프로필' 화면을 엽니다. '출력 종류'에는 '헤드폰'과 '스피커' 두 탭이 있고, 쓰고 있는 쪽에 '사용 중'이 붙습니다. 처음에는 '스피커'(배치 2.0, 보정 없음)를 씁니다(ADR 0034).

1. '헤드폰' 탭을 엽니다. BRIR 세트가 없으므로 '헤드폰 사용'이 잠겨 있고, 옆에 "먼저 BRIR 세트를 가져오십시오."가 보입니다.
2. '폴더 고르기'(방향별 WAV 폴더) 또는 'hesuvi.wav / hrir.wav 고르기'로 BRIR 세트를 가져옵니다. 가져와도 출력은 스피커 그대로입니다.
3. '헤드폰 사용'을 누릅니다. 켜진 채로 바꾸면 엔진을 다시 준비하므로 몇 초 걸립니다.
4. '출력 음량 조절' 슬라이더를 −12 dB로 놓았다가 0 dB로 되돌립니다. 놓을 때마다 바로 적용됩니다.
5. '방향별 시험용 신호'의 방향 단추를 하나씩 누릅니다. 400 ms 잡음이 그 방향에서만 들립니다.
6. '소리 위치'를 보면서 공간 음향 콘텐츠(지원하는 게임이나 영상, 3절의 재생)를 재생합니다.
7. 다채널 출력 장치(오디오 인터페이스나 HDMI 리시버)를 고른 PC라면, '스피커' 탭에서 '스피커 배치'를 실제 배치로 고르고 '스피커 사용'을 누릅니다. 장치가 그 배치를 독점 모드로 받지 않으면 그 사실이 문장으로 뜹니다.
8. SECS 2R(또는 SECS 2)로 이 방을 보정해 둔 PC라면, '스피커' 탭의 'SECS 2R 보정'에서 '보정 파일 고르기'로 SECS가 내보낸 CamillaDSP 설정 파일(`configs\secs_*.yml`)을 고릅니다. FIR WAV(`coeffs\`)는 SECS가 내보낸 자리에 그대로 둡니다. 그런 다음 '보정 지우기'를 누르고, 다시 가져옵니다.
9. 앱을 종료하고 다시 실행한 뒤 두 탭을 봅니다.
10. 상태 폴더 `%LOCALAPPDATA%\Spatial SoftReceiver`에 `profile.toml`을 둡니다(도구 zip의 `profiles/` 예시를 복사하고 장치 채널을 고친 것). 화면이 그 파일이 우선한다고 알리고 두 탭의 단추를 잠급니다. 파일을 지웁니다.

**합격 기준**
- 2단계 뒤 '헤드폰' 탭의 'BRIR 세트'가 고른 경로이고, 소리는 아직 스피커로 남. WAV가 아니거나 읽을 수 없는 파일을 고르면 오류 문장이 뜨고 이전 설정과 소리가 그대로임
- 3단계 뒤 '사용 중'이 '헤드폰'으로 옮겨 가고, 소리가 스테레오 패닝이 아니라 그 세트의 방향에서 들림. 바꾸는 동안 끊김은 한 번뿐이고 틱이 없음
- 4단계에서 소리가 작아졌다가 돌아옴. 틱이나 끊김이 없음. 스피커로 돌아가면 스피커의 게인은 헤드폰 게인과 따로임
- 5단계에서 시험용 신호가 단추에 적힌 방위와 높이에서 들림. 앞뒤와 왼오른이 맞음
- 6단계에서 소리가 들리는 위치가 원으로 보이고, 큰 소리일수록 원이 크며, 머리 위에서 들리는 소리는 범례의 '위쪽' 모양. 소리가 멈추면 "지금 들리는 소리가 없습니다."
- 7단계에서 각 스피커에서 제 채널의 소리가 들림(시험용 신호로 확인). 배치를 받지 않는 장치면 오류 문장이 뜨고 이전 출력이 그대로임
- 8단계에서 '출력 장치 채널'이 SECS의 출력 목록(L, R, …, SW1 …)과 같고, 시험용 신호 단추가 SECS의 입력 이름(L, Ls, Lb, Tfl …)임. 보정한 소리가 SECS에서 CamillaDSP로 들은 것과 같게 들림(측정할 수 있으면 REW로 SECS의 '보정 후' 응답과 비교). 'SECS 2 mixed (8.0 ms)'처럼 제목에 적힌 지연만큼 소리가 늦음. '보정 지우기' 뒤에는 저장된 배치로 돌아가고, 다시 가져오면 보정이 돌아옴. 지원하지 않는 필터가 든 파일은 그 이름을 적은 오류 문장이 뜨고 소리가 그대로임
- 9단계 뒤에도 쓰던 종류, BRIR 경로, 배치, 보정 파일, 종류별 게인이 그대로임(`settings.json`의 `profile`)
- 10단계에서 두 탭의 단추가 잠기고 `profile.toml`을 지우면 1초 안에 풀림

### 10-2-1. 업믹스: VST 업믹서 (ADR 0035)

가지고 있는 VST 3(`.vst3`)이나 VST 2(`.dll`) 업믹서 플러그인이 필요합니다. 64비트 플러그인만 됩니다. 업믹스는 모노와 스테레오에만 적용합니다.

1. 왼쪽의 '업믹스' 화면을 엽니다. 입력 카드 셋(공간 소프트리시버, 음악, PASS)이 모두 '업믹스 안 함'입니다. 소개 문장 끝의 (i)에 마우스를 올립니다.
2. '음악' 카드에서 'VST 업믹서'를 고르고, '플러그인 파일 고르기'(또는 VST 3 묶음이면 'VST 3 묶음 폴더 고르기')로 업믹서를 고릅니다.
3. 앱을 켠 채로 음악 앱을 '공간 소프트리시버 음악'으로 보내 스테레오 음악을 재생합니다. 프로필의 '소리 위치'도 봅니다.
4. 음악 앱에서 5.1 이상의 다채널 음원을 재생합니다.
5. '편집기 열기'로 플러그인 창을 열고 설정 하나를 바꾼 뒤 창을 닫습니다. 앱을 종료하고 다시 켭니다.
6. 프로필에서 지금 쓰는 출력 종류의 '업믹스 적용'을 껐다가 다시 켭니다.
7. 'PASS' 카드에도 같은 업믹서를 고르고, 비트스트림을 보내는 플레이어(MPC-BE 등)로 2.0 비트스트림과 5.1 비트스트림을 차례로 재생합니다.
8. 스테레오를 재생하는 동안 작업 관리자에서 `ssr-plughost.exe` 하나를 끝냅니다. 이어서 10분 안에 두 번 더 끝냅니다.

**합격 기준**
- 1단계에서 '앱 자체 업믹서'는 '미구현'으로 잠겨 있고, (i)에 "업믹스는 모노와 스테레오에만 적용합니다."가 뜸
- 2단계 뒤 플러그인의 이름, 제작사, 형식, 입력 배치, 경로가 보임. 업믹서가 아닌 플러그인이나 읽을 수 없는 파일은 오류 문장이 뜨고 이전 설정이 그대로임
- 3단계에서 상태가 '시작하는 중'에서 '실행 중'으로 바뀌고 지연(ms)과 출력 배치가 보임. 스테레오가 업믹서의 출력 방향(서라운드, 높이)에서도 들리고, '소리 위치'에 그 위치들이 원으로 보임. 화면에 적힌 지연만큼 소리가 늦음
- 4단계에서 다채널 음원은 업믹스하지 않고 원래 채널대로 들리며, 상태 줄에 "모노·스테레오가 아니라 업믹스하지 않음"
- 5단계에서 플러그인 창이 앱과 따로 뜨고, 다시 켠 뒤에도 바꾼 설정이 그대로임
- 6단계에서 끄면 지연 없이 원래 스테레오로 들리고 상태 줄에 "지금 쓰는 출력에는 적용하지 않음", 켜면 플러그인을 다시 적재하지 않고 바로 업믹스로 돌아옴
- 7단계에서 2.0 비트스트림은 업믹스되고 5.1 비트스트림은 원래 채널대로 들림. 2.0에서 5.1로 바뀌는 순간 끊김은 한 번뿐임
- 8단계에서 첫 번째와 두 번째는 소리가 끊기지 않고 원래 스테레오로 들리다가 몇 초 안에 업믹스로 돌아옴. 세 번째 뒤에는 "업믹스 플러그인이 10분 안에 세 번 멈춰 이번 실행에서는 껐습니다: (플러그인 이름)"이 뜨고 원래 스테레오가 계속 들림

### 10-2-2. 커널 스트리밍 출력 (ADR 0037)

설정 화면의 '출력 방식'은 'WASAPI 독점 (기본)'과 '커널 스트리밍'입니다. 커널 스트리밍을 고르면 켜져 있는 동안 고른 출력 장치를 Windows 소리 설정에서 '사용 안 함'으로 두고, 그 장치의 렌더 핀을 직접 엽니다. USB DAC, 그래픽 카드의 HDMI, 메인보드 출력처럼 가진 장치마다 해 봅니다.

1. 끈 상태에서 '출력 방식'을 '커널 스트리밍'으로 바꿉니다. 켜진 상태에서는 바꿀 수 없고 "먼저 끈 뒤 출력을 바꾸십시오."가 보여야 합니다.
2. '켜기'를 누르고 소리 설정의 출력 목록을 봅니다. 10-2의 시험용 신호와 음악을 듣습니다. 상태 화면의 출력 방식 표시를 봅니다.
3. '끄기'를 누르고 출력 목록을 다시 봅니다. 다시 켜고, 이번에는 트레이의 '종료'로 끝냅니다.
4. 켠 채로 10-4의 1단계처럼 작업 관리자에서 `spatial-softreceiver.exe`를 강제로 끝냅니다.
5. 켠 채로 PC를 절전으로 보냈다가 깨웁니다. USB DAC라면 켠 채로 뽑았다가 다시 꽂습니다.
6. 관리자 PowerShell에서 도구 zip의 `ssr-live.exe devices --kernel`과 `ssr-live.exe ks-probe --output "<출력 장치 이름의 일부>" --seconds 2 --json ks-probe.json`을 돌립니다.

**합격 기준**
- 2단계에서 고른 장치가 출력 목록에서 사라지거나 '사용 안 함'으로 보이고, 소리가 WASAPI 독점과 같게 들림. 상태 화면에 '커널 스트리밍'. 장치가 이 방식으로 열리지 않으면 '독점 (커널 스트리밍이 열리지 않음)'과 "커널 스트리밍으로 출력 장치를 열지 못해, 장치를 다시 사용으로 돌려놓고 WASAPI 독점으로 재생합니다."가 한 번 뜨고 소리는 계속 남(이 경우 장치 이름과 `app.log`의 `KS fallback` 줄을 결과에 적습니다)
- 3단계와 4단계 뒤에 장치가 다시 '사용'으로 돌아와 있음(4단계는 감시 프로세스가 돌려놓음)
- 5단계 뒤 몇 초 안에 소리가 다시 남. `app.log`에 다시 연 기록이 있고, 장치가 '사용 안 함'으로 남아 있지 않음
- 6단계에서 `devices --kernel`이 장치마다 KS 필터와 핀(또는 찾지 못한 이유)을 보이고, `ks-probe`가 1 kHz 사인파를 2초 동안 재생하고 `opened`와 `restored`가 모두 참. 결과에 `ks-probe.json`을 붙입니다

### 10-2-3. 앱별 입구 (ADR 0038)

설정 화면의 '앱별 입구'에서 '앱을 알맞은 입구로 보내기'가 켜져 있으면, 켜져 있는 동안 Kodi, MPC-HC, MPC-BE, foobar2000은 PASS로, Apple Music은 음악으로 보냅니다. 입구를 정하지 않은 앱이 PASS에서 재생되면 주 입구로 옮깁니다.

1. 앱을 켜고, 가진 플레이어(Kodi, MPC-BE, foobar2000, Apple Music)를 하나씩 실행해 재생합니다. 비트스트림이나 독점 출력을 쓰는 플레이어는 그 설정을 켭니다.
2. 브라우저처럼 규칙이 없는 앱을 Windows 소리 설정의 앱 볼륨에서 '공간 소프트리시버 PASS'로 보내 재생합니다.
3. 설정 화면의 '지금 재생 중인 앱'에서 한 플레이어의 '보낼 입구'를 바꾸고, 그 앱을 다시 재생합니다. 이어서 '다른 앱에 정해 둔 입구'에서 '기본값으로 되돌리기'를 누릅니다.
4. 한 앱의 출력을 Windows 소리 설정에서 손으로 다른 장치로 바꿉니다.
5. 플레이어를 끝내고 다시 실행합니다. 공간 소프트리시버를 끈 뒤에도 실행해 봅니다.
6. 관리자 PowerShell에서 `ssr-live.exe host apps`를 돌립니다.

**합격 기준**
- 1단계에서 각 플레이어가 처음 재생할 때 규칙의 입구로 감(Windows 소리 설정의 앱 볼륨에서 확인). 비트스트림 플레이어는 PASS에서 비트스트림이 그대로 들어오고(상태 화면의 입력 형식), 화면의 '지금 쓰는 입구'와 Windows의 설정이 같음
- 2단계에서 그 앱이 '공간 소프트리시버'로 옮겨지고 "앱의 출력 설정을 바꿨습니다: (앱 이름)"이 한 번 뜸
- 3단계에서 바꾼 입구로 다시 보내고, 되돌리면 기본 규칙으로 돌아감
- 4단계에서 공간 소프트리시버가 그 앱을 다시 덮어쓰지 않음
- 5단계에서 다시 실행한 플레이어가 처음부터 같은 입구로 감(Windows가 실행 파일마다 기억함)
- 6단계에서 재생 중인 앱마다 실행 파일과 지금 입구가 보임
- 독점이나 비트스트림을 여는 앱이 이 설정을 따르지 않거나, 앱 안에서 장치를 직접 고르는 플레이어가 따르지 않으면 앱 이름과 그 앱의 출력 설정을 결과에 적습니다. "이 PC에서는 앱의 출력을 자동으로 정할 수 없습니다."가 뜨면 Windows 빌드 번호를 적습니다

### 10-2-4. ASIO 입구 (ADR 0025)

처음 설정 마법사의 드라이버 설치(관리자 작업 `ssr-setup install`)가 ASIO 장치 `Spatial SoftReceiver`도 등록합니다. DAW(Reaper, Cubase, Studio One 같은 음악 작업 프로그램)의 오디오 장치에서 이 ASIO 장치를 고르면, DAW의 출력이 이 앱의 헤드폰 또는 스피커 렌더를 거쳐 시스템 소리와 함께 재생됩니다. 64비트 DAW만 됩니다. 샘플레이트는 지금 출력 장치의 레이트 하나만, 버퍼는 64~2048프레임의 2의 거듭제곱만 받습니다.

1. 10-1의 처음 설정을 마친 뒤 관리자 PowerShell에서 `reg query "HKLM\SOFTWARE\ASIO\Spatial SoftReceiver"`와 `Test-Path "$env:ProgramFiles\Spatial SoftReceiver\ASIO\ssrasio.dll"`을 돌립니다.
2. 앱을 켜고, 설정 화면의 'ASIO 입구' 패널에서 켜져 있는지 확인하고 DAW 출력 배치를 고릅니다(기본 7.1.4).
3. DAW의 오디오 설정에서 ASIO 장치 `Spatial SoftReceiver`를 고르고, 버퍼를 128, 256, 512프레임으로 바꿔 가며 프로젝트를 재생합니다. 앱에서 2.0, 5.1, 7.1, 7.1.4, 9.1, 9.1.4, 9.1.6, 13.1, 22.2, 24.1.10, 30.2를 차례로 고르고 채널마다 따로 소리를 보내 봅니다. 상태 화면의 ASIO 줄을 봅니다.
4. DAW가 재생하는 동안 브라우저나 게임의 소리도 재생합니다. 'ASIO 입구' 패널에서 시스템 소리를 줄이는 슬라이더를 움직여 봅니다.
5. 재생 중에 패널에서 배치를 바꿉니다.
6. 재생 중에 앱을 트레이의 '종료'로 끝냈다가 다시 실행합니다. 이어서 앱을 끈 채로 DAW만 열어 둡니다.
7. 출력 장치와 다른 레이트(예: 출력이 48 kHz일 때 44.1 kHz)의 프로젝트를 엽니다.
8. 같은 ASIO 장치를 고른 DAW를 하나 더 엽니다(DAW가 하나뿐이면 같은 DAW를 두 번 실행할 수 있는지 봅니다).
9. DAW를 모두 닫고, 관리자 PowerShell에서 도구 zip의 `ssr-live.exe asio-probe --dll "$env:ProgramFiles\Spatial SoftReceiver\ASIO\ssrasio.dll" --seconds 5 --json asio-probe.json`을 앱을 켠 채로 한 번, 끈 채로 한 번 돌립니다.

**합격 기준**
- 1단계에서 레지스트리 키의 `CLSID`가 보이고 DLL 파일이 있음. 없으면 `%LOCALAPPDATA%\Spatial SoftReceiver\setup-result.json`의 `asio_registration`과 `asio_error`를 결과에 적습니다(마지막 관리자 작업의 결과이고, 다음 관리자 작업이 시작될 때 지워집니다)
- 3단계에서 DAW가 장치를 열고 각 배치의 채널 수(2, 6, 8, 12, 10, 14, 16, 14, 24, 35, 32개)를 차례대로 보이며, 각 채널의 소리가 그 방향에서 들림. 22.2와 30.2에서는 LFE와 LFE2가 모두 저음으로 들림. 버퍼를 바꿔도 끊기지 않고, 상태 화면에 DAW 실행 파일, 샘플레이트, 버퍼, 배치가 보이며 언더런 수가 늘지 않음. DAW가 보고하는 출력 지연을 결과에 적습니다
- 4단계에서 두 소리가 함께 들리고, 슬라이더를 끝까지 올리면 시스템 소리만 들리지 않음
- 5단계에서 DAW가 장치를 다시 열어 새 채널 수로 이어 재생함(DAW가 다시 열기 요청을 무시하면 DAW 이름을 적습니다)
- 6단계에서 앱이 끝나도 DAW가 멈추거나 죽지 않음(소리만 끊김). 앱을 다시 실행하면 몇 초 안에 소리가 다시 남. 앱이 꺼져 있는 동안에도 DAW가 장치를 열 수 있음
- 7단계에서 DAW가 그 레이트를 쓸 수 없다고 알리거나 출력 장치의 레이트로 바꿈. DAW가 멈추지 않음
- 8단계에서 둘째 DAW는 장치를 열지 못하고 `Another app is using the ASIO input.`을 보임(ASIO 오류 문장은 영어만 됩니다). 첫째 DAW는 그대로 재생함
- 9단계의 두 번 모두 `"accepted":true`이고, 앱을 켠 쪽은 `loaded_frames`가 0보다 큼. 결과에 두 `asio-probe.json`을 붙입니다

### 10-3. 끄기와 종료가 역할을 돌려주는지

- 상태 화면의 '끄기': 세 역할이 켜기 전의 장치로 돌아가고 소리가 그 장치로 바로 남.
- 트레이의 '종료'와 창 닫기: 창 닫기는 트레이로 숨기고 소리는 계속, '종료'는 역할을 돌려주고 두 프로세스가 모두 끝남.
- 로그오프 또는 재부팅: 다시 로그인했을 때 역할이 돌아와 있어야 하고, 앱이 '로그인할 때 시작'이면 트레이에 떠 있어야 함.
- 켜기 전의 기본 장치가 우리 엔드포인트였다면 그 엔드포인트가 아니라 고른 출력 장치로 돌아가야 함. 앱이 꺼져 있으면 우리 엔드포인트는 소리를 내지 않습니다(ADR 0028).
- '종료'로 끝낸 뒤 `%LOCALAPPDATA%\Spatial SoftReceiver\guard.log`의 마지막 줄이 `guard: ends (Clean)`임. `guard.lock` 파일은 남아 있어도 됩니다(잠금은 감시 프로세스가 그 파일을 열어 둔 동안에만 걸려 있습니다).

### 10-4. 감시 프로세스 (ADR 0033)

앱이 켜진 상태에서:

1. 작업 관리자에서 `spatial-softreceiver.exe`(앱, 감시 프로세스가 아님)를 강제로 끝냅니다.
2. 2초 안에 세 역할이 돌아오고, 토스트 "지난 실행이 비정상 종료되어 기본 장치를 되돌렸습니다."가 뜹니다(영어 Windows나 10-6의 언어 설정이 영어면 "The app exited unexpectedly. The default audio devices have been restored."). `ssr-guard.exe`도 끝납니다.
3. 앱을 다시 실행하면 같은 문장이 상태 화면의 알림에 한 번 보입니다.

**합격 기준**
- 2단계의 역할 복원과 토스트. 토스트가 안 보이면 Windows 설정 → 알림에서 '공간 소프트리시버'가 꺼져 있는지 보고, `%LOCALAPPDATA%\Spatial SoftReceiver\guard.log`의 `toast:` 줄을 결과에 적습니다.
- `guard.log`에 `AppExited` 표지 기록, `guard-restored.json`은 앱이 다시 뜬 뒤 사라짐

### 10-5. 업데이트

로컬 릴리스에서 업데이트를 찾아 내려받아 바로 적용하고 설치 버전이 바뀌는 경로는 10-0의 CI 주기가 검사합니다. 이 절에서는 실제 GitHub 릴리스 발견, 화면의 알림과 사용자가 누르는 재시작, 새 앱과 감시 프로세스가 다시 뜨는 모습만 확인합니다.

앱은 시작 20초 뒤와 여섯 시간마다 릴리스 페이지(사전 릴리스 포함)에서 새 버전을 찾아 내려받고, 설정 화면의 '업데이트'에 "새 버전 x.y.z을 받았습니다."와 '다시 시작해 적용' 단추를 보입니다. 새 릴리스가 아직 없으면 한 버전 낮은 설치본으로 먼저 깔아 시험합니다.

1. '다시 시작해 적용'을 누릅니다. 앱이 역할을 돌려주고 끝난 뒤 새 버전으로 다시 뜨고, 감시 프로세스가 새로 붙습니다(작업 관리자).
2. 받아 두고 누르지 않은 채 앱을 종료하고 다시 실행하면, 그 실행이 먼저 적용하고 새 버전으로 뜹니다.

**합격 기준**
- 설정 화면의 '지금 버전'이 새 버전, 역할은 켜기 전 상태, `app.log`에 `update:` 줄이 적용까지 이어짐

### 10-6. 언어

앱 화면, 트레이 메뉴, 창 제목, 상태 화면의 알림, 감시 프로세스의 토스트는 한국어와 영어입니다. 기본은 Windows 표시 언어(한국어면 한국어, 그 밖에는 영어)입니다.

1. 설정 화면의 '언어'를 '영어'로 바꿉니다.
2. 상태 화면에서 '켜기'를 눌러 켜진 상태(세 역할이 넘어온 상태)로 만든 뒤, 10-4의 1단계처럼 작업 관리자에서 `spatial-softreceiver.exe`를 강제로 끝냅니다. 감시 프로세스는 켜져 있을 때만 되돌리고 토스트를 띄웁니다.
3. 앱을 다시 실행해 알림을 본 뒤, '한국어'로 되돌리고 '자동 (Windows 설정)'으로 놓습니다.

**합격 기준**
- 1단계에서 다시 시작 없이 화면과 트레이 메뉴가 영어로 바뀌고 창 제목이 `Spatial SoftReceiver`가 됨. 영어 화면에 한글이 남아 있지 않음(남아 있으면 그 문구를 결과에 적습니다)
- 2단계의 토스트와 다시 실행한 앱의 알림이 영어
- 3단계에서 한국어 Windows면 한국어, 영어 Windows면 영어. 영어 Windows에서 처음 설치하면 설정을 만지지 않아도 영어

### 10-7. 지우기

무인 Velopack 제거가 설치 폴더·바로가기·HKCU 제거 등록을 없애고 제거 훅 로그를 남기는지는 10-0의 CI 주기가 검사합니다. 여기서는 Windows 설정의 제거 UI, 복원점이 있을 때 실제 역할이 돌아오는지, 남겨 두기로 한 상태 폴더를 확인합니다.

설정 → 앱에서 'Spatial SoftReceiver'를 제거합니다. 제거 훅이 복원점이 남아 있으면 역할을 돌려줍니다. 드라이버는 남으므로 1절 묶음의 `uninstall.ps1`로 지웁니다(관리자). `%LOCALAPPDATA%\Spatial SoftReceiver`(설정, 로그, 프로필)는 남으니 손으로 지웁니다.

## 이번 라운드에 없는 것

- 드라이버 링 종단 듣기는 6-1단계에 들어갔습니다. 다음 릴리스에서 더할 일:
  - 지연 숫자
  - 트림을 오디오 엔진이 받아들이는 범위(±2000 ppm)
  - 안티치트가 있는 게임과의 공존
  - 몇 시간 연속 재생
- 스피커 출력의 자동 측정(마이크로 거리·레벨·룸 보정을 재는 일)과 스테레오 스피커의 크로스토크 제거(XTC)는 아직 없습니다. 거리, 레벨, 룸 보정 FIR은 손으로 적습니다.
- 앱의 제거가 드라이버까지 지우는 일과 토스트를 눌러 앱을 여는 일은 아직 없습니다.
