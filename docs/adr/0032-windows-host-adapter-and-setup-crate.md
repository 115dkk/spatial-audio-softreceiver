# 0032. Windows 호스트 어댑터는 `ssr-sys`에, 설치는 `ssr-setup-sys`에 둔다

상태: 채택, 2026-10-15. ADR 0022의 격리 크레이트 목록에 `ssr-setup-sys`를 더하고 `ssr-sys`의 unsafe 예산을 32에서 40으로 올립니다.

## 배경

ADR 0013의 감독자는 OS를 `Host` 포트로만 부릅니다(M4 첫 조각, PR #25). 그 Windows 어댑터는 렌더 엔드포인트를 상태와 KS 참조(우리 엔드포인트 번호)까지 열거하고, 기본 장치 역할 셋을 읽고 바꾸며, 시험서명과 Secure Boot와 OS 빌드를 읽고, 관리자 작업을 `ssr-setup`으로 승격해 실행합니다. 기본 장치를 바꾸는 `IPolicyConfig`는 Windows가 문서화하지 않은 COM 인터페이스이고, 엔드포인트 토폴로지와 `ShellExecuteEx`와 레지스트리와 `NtQuerySystemInformation`은 모두 `windows` 크레이트의 unsafe 호출입니다. 지금 `ssr-sys`는 unsafe 토큰 11개를 쓰고 예산은 32인데, 어댑터에 약 20개가 더 듭니다.

관리자 작업(루트 장치 만들기, 드라이버 패키지 설치와 삭제, 인증서, 레지스트리 매개변수, 장치 재시작, 독점 정책)은 SetupAPI와 cfgmgr32와 인증서 저장소의 unsafe 호출이 약 15개 더 듭니다. ADR 0013은 설치 모듈을 `ssr-setup`만 링크한다고 정했습니다.

## 결정

- **`ssr-sys::host`.** `ssr_types::Host`의 Windows 어댑터 `WindowsHost`를 `ssr-sys`에 둡니다. 앱 본체가 사용자 권한으로 하는 일(열거, 역할 읽기와 쓰기, 플랫폼 사실, 승격 실행, 복원점 파일)만 있습니다. `ssr-sys`의 예산을 40으로 올립니다.
- **`IPolicyConfig`는 vtable 구조체로 부릅니다.** 문서화되지 않은 인터페이스(CLSID `870af99c-171d-4f9e-af0d-e63df40c2bc9`, IID `f8679f50-850a-41cf-9c72-430f290290c8`)의 `SetDefaultEndpoint` 자리(IUnknown 셋 뒤 열한 번째)만 함수 포인터로 선언합니다. 메서드 열셋을 `unsafe fn`으로 다 적는 것보다 unsafe 토큰이 적고, 쓰지 않는 자리를 부를 길이 없습니다. Windows가 이 인터페이스를 바꾸면 기본 장치 바꾸기만 실패하고 그 사실이 `HostError`로 올라옵니다. 그때는 `ssr-guard`와 되돌리기도 같은 길을 쓰므로 함께 실패하며, 감독자는 역할을 넘겨받지 않고 안내합니다.
- **`ssr-setup-sys`.** 관리자 작업을 새 격리 크레이트 `ssr-setup-sys`에 둡니다. `ssr-setup`만 의존하고, 앱 본체는 의존하지 않습니다. 기능 플래그가 아니라 크레이트로 가르는 까닭은, 링크 그래프가 곧 보장이라 `ssr-policy` 게이트가 Cargo.toml만 보고 검사할 수 있기 때문입니다. 예산은 만드는 PR에서 실제 개수로 정합니다(ADR 0022).
- **`ssr-setup`의 계약.** `ssr-setup <task> [options] --result <path>`로 부르고, 결과는 JSON 한 줄입니다(`ok`, `reboot_required`, `message`, 실패하면 `error`와 `code`). 승격된 프로세스의 stdout은 부모가 받을 수 없으므로 같은 줄을 `--result` 파일에도 씁니다. 작업은 `install`, `uninstall`, `set-formats`, `restart-device`, `repair`이고 정해진 이름만 받습니다. 패키지 식별자(하드웨어 ID, 서비스, INF, 인증서 주체, 옛 패키지)는 `tools/ci/package-identities.ps1`과 같아야 하고 시험이 그것을 확인합니다.
- **설치 순서는 시험 묶음과 같습니다.** `tools/ci/RootDevice.cs`의 SetupAPI 순서(`SetupDiGetINFClass`, `SetupDiCreateDeviceInfo`, `SPDRP_HARDWAREID`, `DIF_REGISTERDEVICE`, `UpdateDriverForPlugAndPlayDevices`)와 `install.ps1`의 인증서 설치, `exclusive-policy.ps1`의 독점 정책을 Rust로 옮깁니다. 시험서명 인증서는 묶음이 시험서명일 때만 설치하고 삭제합니다.
- **게이트.** `ssr-policy`의 Windows 의존성 게이트는 허용 목록(`ssr-sys`, `ssr-setup-sys`)을 갖고, `ssr-setup-sys`를 `ssr-setup`만 의존한다는 링크 규칙을 검사합니다.

## 결과

- 앱 본체가 관리자 권한 없이 돈다는 사실은 `ssr-setup-sys`가 `apps/ssr-setup`에만 링크된다는 것으로 보장되고, 게이트가 지킵니다.
- 호스트 어댑터와 설치 모듈은 Windows에서만 컴파일되고, Linux CI는 `--target x86_64-pc-windows-msvc`의 clippy로 타입을 검사합니다. 순수한 부분(KS 참조 경로 해석, JSON 계약, 인자 해석, 식별자 일치)은 모든 OS에서 시험합니다. 실제 장치에서의 동작은 Windows 러너의 드라이버 시험 단계와 시험서명 PC에서 확인하며, 그 CI 변경은 별도 PR입니다.
- unsafe 검토 범위가 셋이 됩니다(장치와 드라이버와 호스트, 설치, 그리고 앞으로의 플러그인과 ASIO).

## 숫자와 보탬 (같은 날, 만드는 PR)

- unsafe 토큰은 `ssr-sys` 39(예산 40), `ssr-setup-sys` 52(예산 52)입니다. 호스트 어댑터가 29, 설치 모듈이 52이고, 각 호출은 `SAFETY` 주석이 붙은 블록 하나에 하나씩 있습니다.
- **독점 정책은 드라이버 상태의 일부입니다.** 재부팅이 필요한 설치에서는 엔드포인트가 아직 없어 ADR 0028의 독점 정책을 쓸 수 없습니다. 그래서 호스트가 우리 엔드포인트의 속성 저장소에서 정책 값을 읽어 `DriverState::Installed`에 `PolicyState`(적용됨, 빠짐, 모름)로 싣고, 감독자는 드라이버가 멀쩡해도 정책이 빠졌으면 드라이버 단계에서 복구를 시킵니다. 복구와 `set-formats`는 엔드포인트가 살아날 때까지(최대 30초) 기다린 뒤 정책을 씁니다. 읽을 수 없으면(엔드포인트가 아직 없거나 읽기 실패) 모름으로 두고 막지 않습니다.
- `ssr-setup`은 `ssr-sys`를 링크하지 않습니다. 둘이 함께 쓰는 순수한 것(KS 참조 경로 해석, 작업 계약, 독점 정책 값)은 `ssr-abi`에 있습니다.
- Windows에서 확인하지 못한 것: `IPolicyConfig`의 배치, UAC 승격 실행, 표준 사용자의 정책 키 읽기, `DIF_REMOVE` 뒤의 재부팅 플래그, MMDevices 잔여 항목, `sc.exe`와 pnputil의 종료 코드. 다음 조각의 CI 변경(드라이버 시험 단계에서 `ssr-setup`으로 설치)과 시험서명 PC에서 확인합니다.

## 장치가 거부한 제거 (2026-12-04)

- **현상.** 드라이버 잡에서 `repair`가 재부팅을 요구해 실패한 일이 windows-2022에서 세 번 있었습니다. 러너에서 같은 명령을 되풀이해 보니 `repair` 직후의 `restart-device`가 `CM_Disable_DevNode`의 `CR_REMOVE_VETOED`(0x17)로 실패하는 일도 있었습니다.
- **원인.** 장치가 시작한 뒤 1초쯤은 Windows의 오디오 서비스(AudioEndpointBuilder, Audiosrv)가 엔드포인트를 만드느라 우리 필터를 열어 둡니다. PortCls는 필터가 열려 있는 동안 제거 질의를 거부합니다. `UpdateDriverForPlugAndPlayDevices`는 갱신을 끝내려고 장치를 제거했다가 다시 시작하는데, 이 제거를 장치가 거부하면 드라이버 설치는 마친 채 재부팅을 요구합니다. 재부팅 요구가 나온 실행의 `setupapi.dev.log`에는 `Query-removal during install of 'ROOT\MEDIA\0000' was vetoed by 'ROOT\MEDIA\0000' (veto type 6: PNP_VetoDevice)`가 있었고, 같은 때의 KS 요청 추적을 보면 장치가 시작한 지 0.4초 뒤까지 두 서비스가 필터를 열고 요청을 보내고 있었습니다.
- **결정.** `ssr-setup`은 장치가 거부한 제거를 250 ms마다 10초까지 다시 시도합니다(`restart-device`, `set-formats`, `repair`). `repair`는 Windows가 재부팅을 요구하면 Windows가 `DN_NEED_RESTART`로 표시한 노드를 직접 다시 시작해 갱신을 끝내고, 표시가 모두 없어졌을 때만 재부팅이 필요 없다고 답합니다. 표시한 노드가 없으면 다른 이유의 재부팅이므로 그대로 요구합니다. 10초 동안 계속 거부하면 전과 같이 `restart-device`는 실패하고 `repair`는 재부팅을 요구합니다.
- **시험.** 드라이버 잡이 `tools/ci/hold-filter.ps1`로 필터 하나를 열어 둔 채 두 명령을 부릅니다. 6초 동안 열어 두면 두 명령이 기다렸다가 성공해야 하고, 기다리는 시간보다 오래 열어 두면 전과 같은 결과가 나와야 합니다. 다시 시도하는 부분만 떼어 낸 함수는 모든 OS에서 단위 시험합니다.
- **고치지 않은 것.** `uninstall`의 장치 제거(`DIF_REMOVE`)도 같은 때에 거부당해 재부팅을 기다린다고 답한 일이 러너에서 한 번 있었습니다. 이번 변경에는 넣지 않았습니다.
- unsafe 토큰 수는 그대로입니다. `CM_Get_DevNode_Status`를 부르는 블록 하나를 문제 번호와 재부팅 표시가 함께 사용합니다.
