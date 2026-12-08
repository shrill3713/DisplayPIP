# DisplayPIP v0.6.0 미리 보기

[English](README.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md)

<img src="assets/icon.png" alt="DisplayPIP" width="128">

다른 디스플레이의 화면을 크기 조절이 가능한 보기 전용 창에 표시하는 가벼운 Windows 앱입니다. DisplayPIP의 첫 미리 보기 릴리스이며 일부 검증은 아직 완료되지 않았습니다.

## 요구 사항 및 다운로드

Windows 11, Direct3D 11 지원 GPU, Windows 디스플레이 설정에 표시되는 디스플레이 2대 이상이 필요합니다. 이번 릴리스에서 Windows 10은 검증되지 않았습니다. Intel/AMD PC는 **x64**, Windows on Arm 기기는 **ARM64**를 선택하세요. 실행 시 Rust 설치는 필요하지 않습니다.

## 시작 및 조작 방법

1. [GitHub Releases](https://github.com/shrill3713/DisplayPIP/releases)에서 해당 ZIP을 다운로드하고 모두 압축 해제한 다음 `DisplayPIP-x64.exe` 또는 `DisplayPIP-arm64.exe`를 실행하세요. 설치 프로그램이 필요하지 않습니다.
2. 처음 실행할 때 디스플레이가 2대이면 기본 디스플레이가 아닌 화면을 선택합니다. 더 많으면 “디스플레이” 메뉴에서 소스를 선택하세요. 1대뿐이면 다른 디스플레이를 연결하세요.
3. “보기” 메뉴에서 항상 위에 표시, 맞춤/늘이기, 최대화/복원, 전체 화면 및 테두리 없음을 설정하세요. 맞춤은 비율을 유지하고 검은 여백을 표시하며, 늘이기는 창을 가득 채웁니다.
4. “일시 정지/재생”으로 마지막 프레임을 유지하거나 다시 시작하세요. 최소화하면 실시간 캡처가 중단되고 복원하면 재개됩니다. 수동 일시 정지는 유지됩니다.
5. **F11**은 전체 화면을 전환하고 **Esc**는 전체 화면을 종료합니다. 테두리 없는 모드에서는 왼쪽 드래그로 이동하고 가장자리 드래그로 크기를 조절합니다. 영상이나 검은 여백을 오른쪽 클릭하면 창 테두리 복원을 포함한 모든 작업을 사용할 수 있습니다.
6. “언어”에서 English, 简体中文, 繁體中文, 日本語, 한국어, Русский 중 선택하세요. 변경 사항은 즉시 적용되며 선택이 저장됩니다.

## 동작, 제한 사항 및 검증

- 미리 보기 창이 소스 디스플레이와 겹치지 않게 하세요. 반복 화면을 방지하기 위해 겹치면 캡처를 중단합니다. 소스 연결이 끊겨도 창은 유지되며 같은 소스가 다시 연결되면 재개됩니다. 수동 일시 정지는 “재생”을 누를 때까지 유지됩니다.
- 미리 보기로 원본 화면을 조작할 수 없습니다. 보호된 콘텐츠나 독점 전체 화면 앱은 검게 표시될 수 있습니다. 창 모드나 테두리 없는 전체 화면을 사용해 보세요.
- 앱의 화면 표시는 최대 30 fps입니다. Windows 캡처 API는 더 자주 프레임을 전달할 수 있습니다. 지연 시간, FPS, CPU, GPU, 메모리 사용량을 보장하지 않습니다.
- 이전 빌드는 네이티브 Windows ARM64 및 Intel x64에서 실시간 미러링과 작업 표시줄 복원 검사를 통과했습니다. v0.6.0의 두 패키지는 빌드, 아키텍처, 버전, 포함된 아이콘 및 압축 파일 검사를 통과했습니다. Windows 11 ARM64에서 두 실행 파일 모두 응답하는 창을 열었습니다(x64는 에뮬레이션). 저장된 소스가 연결되지 않아 새 빌드의 실시간 캡처는 아직 재검증하지 못했습니다. 기록은 [RELEASE-CHECKLIST.md](RELEASE-CHECKLIST.md)를 참조하세요.
- 미리 보기 창이 있는 디스플레이 제거 후 복구, 혼합 DPI/세로 화면, 일시 정지 중 크기 조절과 재연결, 창 모드 변경 후 위치 저장, 직접적인 프레임 속도 측정은 아직 검증되지 않았습니다.

## 설정 및 제거

소스, 일반 창 위치와 크기, 배율, 항상 위에 표시 및 언어는 `%LOCALAPPDATA%\DisplayPIP\settings.ini`에 저장됩니다. 초기화하려면 앱을 종료하고 이 파일을 삭제하세요. 제거하려면 압축 해제한 폴더를 삭제하고 필요하면 `%LOCALAPPDATA%\DisplayPIP`도 삭제하세요. “포터블”은 설치 프로그램이 없다는 의미이며 설정은 사용자별로 저장됩니다.

## 감사의 말 및 라이선스

DisplayPIP는 [Ryu2O77의 ScreenMirror v0.5.0](https://github.com/Ryu2O77/ScreenMirror/tree/v0.5.0)을 기반으로 합니다. 기준 커밋은 `5f6c1d3105ca5d0dd3c1888a467452903f98c120`입니다. Windows Graphics Capture / Direct3D 11 원본 구현에 감사드립니다. 원래 MIT 저작권 및 라이선스 문구는 [LICENSE](LICENSE)에 그대로 보존되어 있습니다. Rust, windows-rs, winresource 및 간접 의존성 기여자에게도 감사드립니다. 정확한 버전과 원문은 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)에 있습니다. 이번 릴리스는 업스트림 아이콘 대신 DisplayPIP의 새로운 투명 겹친 화면 아이콘을 사용합니다. 번역된 설명은 라이선스 원문을 대체하지 않습니다.

## 문제 해결 및 피드백

화면이 검거나 멈추면 소스 선택, 일시 정지 상태, 창 겹침, 제목 표시줄 또는 상황에 맞는 메뉴의 상태/오류 코드를 확인하세요. [Issues](https://github.com/shrill3713/DisplayPIP/issues)에 앱 버전, Windows 버전, CPU 아키텍처, 디스플레이 배치와 배율, 재현 단계 및 오류 코드를 포함해 주세요. 개인 화면 내용은 포함하지 마세요.

## 소스에서 빌드

MSVC Rust와 Windows SDK 및 ARM64/x64 지원이 포함된 Visual Studio C++ 빌드 도구를 설치하세요. 해당 Visual Studio 개발자 셸에서 실행하세요.

```powershell
.\tools\build-windows.ps1
# ARM64 only / x64 only:
.\tools\build-windows.ps1 -Architecture arm64
.\tools\build-windows.ps1 -Architecture x64
```

`dist\windows\DisplayPIP-v0.6.0-arm64.zip` · `dist\windows\DisplayPIP-v0.6.0-x64.zip` · `dist\windows\SHA256SUMS.txt`

## 다운로드 확인

`Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256`를 실행하고(ARM64는 파일 이름 변경) 결과를 `SHA256SUMS.txt`의 해당 줄과 비교하세요.
