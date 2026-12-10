# DisplayPIP v0.6.0 Preview

<img src="https://github.com/shrill3713/DisplayPIP/blob/4353af8614b42650f8b24e3a542a92c990d43843/assets/icon.png?raw=true" alt="DisplayPIP" width="128">

[English](#english) · [简体中文](#chs) · [日本語](#japanese) · [한국어](#korean) · [Русский](#russian)

<a id="english"></a>
## English

A lightweight Windows app that shows another display in a resizable, view-only preview window. This is the first DisplayPIP preview release; some planned validation remains incomplete.

### Requirements and downloads

Windows 11, a Direct3D 11-capable GPU, and at least two displays visible in Windows Display Settings. Windows 10 is not validated for this release. Choose **x64** for Intel/AMD Windows PCs or **ARM64** for Windows on Arm. No Rust installation is needed to run the app.

- **x64:** `DisplayPIP-v0.6.0-x64.zip`
- **ARM64:** `DisplayPIP-v0.6.0-arm64.zip`
- **SHA-256:** `SHA256SUMS.txt`

### Quick start and controls

1. Download the matching ZIP from [GitHub Releases](https://github.com/shrill3713/DisplayPIP/releases), extract all files, and run `DisplayPIP-x64.exe` or `DisplayPIP-arm64.exe`. No installer is required.
2. With two displays, first launch selects the non-primary display. With more displays, select a source from **Display**. With only one display, connect another.
3. Use **View** for Always on Top, Fit/Stretch, Maximize/Restore, Full Screen, and Frameless. Fit preserves proportions with black bars; Stretch fills the window.
4. Use **Pause/Play** to freeze the last available frame or resume. Minimizing suspends live capture; restoring resumes unless manually paused.
5. Press **F11** to toggle fullscreen; **Esc** exits it. In frameless mode, left-drag to move, drag edges to resize, and right-click the image or black bars for all actions, including Show Window Frame.
6. Choose a language from **Language**: English, Simplified Chinese, Traditional Chinese, Japanese, Korean, or Russian. Changes apply immediately and the selection is saved.

### Behavior, limitations, and validation

- Keep the preview off the source display: overlap pauses capture to avoid recursive mirroring. If the selected source disconnects, the window stays open and resumes when that source returns. Manual Pause remains in effect until Play.
- The preview cannot control the mirrored content. Protected content or exclusive fullscreen applications may appear black; try windowed or borderless mode.
- Presentation is capped at 30 fps; the Windows capture API may deliver frames more frequently. No latency, FPS, CPU, GPU, or memory guarantee is made.
- Earlier builds passed native Windows ARM64 and Intel x64 live-mirroring/taskbar-restore checks. For v0.6.0, both packages passed build, architecture, version, embedded-icon, and archive checks. Both executables opened responsive windows in Windows 11 ARM64 (x64 under emulation); the saved source was disconnected, so fresh live-capture testing remains outstanding. See [RELEASE-CHECKLIST.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/RELEASE-CHECKLIST.md).
- Remaining checks include recovery when the display holding the preview is removed, mixed-DPI/portrait layouts, paused resize/reconnect, saved bounds after window-mode changes, and direct frame-rate measurement.

### Settings and removal

Source, normal window bounds, scaling, Always on Top, and language are saved in `%LOCALAPPDATA%\DisplayPIP\settings.ini`. To reset, close DisplayPIP and delete that file. To remove the app, delete the extracted folder; optionally delete `%LOCALAPPDATA%\DisplayPIP`. “Portable” describes distribution without an installer; settings are stored per user.

### Acknowledgments and license

DisplayPIP is derived from [ScreenMirror v0.5.0 by Ryu2O77](https://github.com/Ryu2O77/ScreenMirror/tree/v0.5.0), baseline commit `5f6c1d3105ca5d0dd3c1888a467452903f98c120`. Thank you for the original Windows Graphics Capture / Direct3D 11 implementation. The original MIT copyright and license are preserved in [LICENSE](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/LICENSE). Thanks also to the Rust, windows-rs, winresource, and transitive dependency contributors; exact versions and supplied license texts are in [THIRD-PARTY-NOTICES.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/THIRD-PARTY-NOTICES.md). This release uses DisplayPIP’s new transparent layered-screen icon, replacing the upstream icon.

### Troubleshooting and feedback

For a black or stopped preview, check the selected source, Pause state, overlap, and any status/error code in the title or context menu. Report problems in [Issues](https://github.com/shrill3713/DisplayPIP/issues) with the app version, Windows version, CPU architecture, display arrangement/scaling, reproduction steps, and error code. Do not include private screen content.

### Verify your download

Run `Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256` (or use the ARM64 filename) and compare the result with the matching line in `SHA256SUMS.txt`.

<a id="chs"></a>
## 简体中文

轻量级 Windows 应用，可在可调整大小的只读预览窗口中显示另一台显示器的画面。这是 DisplayPIP 的首个预览发行版，部分计划中的验证尚未完成。

### 系统要求与下载

需要 Windows 11、支持 Direct3D 11 的 GPU，以及 Windows 显示设置中可见的至少两台显示器。本次发行尚未验证 Windows 10。Intel/AMD 电脑请选择 **x64**；Windows on Arm 设备请选择 **ARM64**。运行应用无需安装 Rust。

- **x64:** `DisplayPIP-v0.6.0-x64.zip`
- **ARM64:** `DisplayPIP-v0.6.0-arm64.zip`
- **SHA-256:** `SHA256SUMS.txt`

### 快速开始与操作

1. 从 [GitHub Releases](https://github.com/shrill3713/DisplayPIP/releases) 下载对应 ZIP，完整解压，然后运行 `DisplayPIP-x64.exe` 或 `DisplayPIP-arm64.exe`。无需安装程序。
2. 首次启动时，如果有两台显示器，会选择非主显示器；如果更多，请在“显示器”菜单中选择源。如果只有一台，请连接另一台。
3. 在“视图”菜单中设置始终置顶、适应窗口/拉伸、最大化/还原、全屏和无边框模式。适应窗口保留比例并添加黑边；拉伸填满窗口。
4. 使用“暂停/播放”冻结最后可用画面或恢复实时预览。最小化会暂停实时捕获；还原后恢复，手动暂停时除外。
5. 按 **F11** 切换全屏，按 **Esc** 退出全屏。无边框模式下，按住左键拖动窗口，拖动边缘调整大小，右键单击画面或黑边可使用所有操作，包括“显示窗口边框”。
6. 在“语言”菜单中选择 English、简体中文、繁體中文、日本語、한국어 或 Русский。切换立即生效，并保存所选语言。

### 行为、限制与验证

- 请将预览窗口移出源显示器；重叠时会暂停捕获以避免递归画面。源显示器断开时窗口保持打开，同一源重新连接后恢复。手动暂停会一直保持，直到按下“播放”。
- 预览不能操作源画面。受保护内容或独占全屏应用可能显示黑屏，可尝试窗口化或无边框全屏。
- 应用呈现上限为 30 fps；Windows 捕获 API 仍可能以更高频率提供帧。不保证延迟、帧率、CPU、GPU 或内存占用。
- 此前版本已通过原生 Windows ARM64 和 Intel x64 的实时镜像及任务栏还原检查。v0.6.0 的两个包均已通过构建、架构、版本、嵌入图标和归档检查。两个程序在 Windows 11 ARM64 中均能打开并响应（x64 通过模拟运行）；保存的源显示器未连接，因此新版实时捕获仍待复测。记录见 [RELEASE-CHECKLIST.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/RELEASE-CHECKLIST.md)。
- 待验证项目包括移除预览所在显示器后的窗口恢复、混合 DPI/纵向显示器、暂停时调整大小及重连、切换窗口模式后的窗口位置保存，以及直接帧率测量。

### 设置与移除

源显示器、普通窗口位置和大小、缩放、始终置顶及语言保存在 `%LOCALAPPDATA%\DisplayPIP\settings.ini`。重置时请关闭应用并删除该文件。移除应用时删除解压后的文件夹；也可删除 `%LOCALAPPDATA%\DisplayPIP`。“便携版”表示无需安装，设置仍按用户保存。

### 致谢与许可证

DisplayPIP 基于 [Ryu2O77 的 ScreenMirror v0.5.0](https://github.com/Ryu2O77/ScreenMirror/tree/v0.5.0)，基线提交为 `5f6c1d3105ca5d0dd3c1888a467452903f98c120`。感谢原作者的 Windows Graphics Capture / Direct3D 11 实现。原始 MIT 版权和许可声明完整保留在 [LICENSE](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/LICENSE)。同时感谢 Rust、windows-rs、winresource 及间接依赖的贡献者；确切版本和原始许可证文本见 [THIRD-PARTY-NOTICES.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/THIRD-PARTY-NOTICES.md)。此版本使用 DisplayPIP 新的透明叠层屏幕图标，替换上游图标。本地化说明不替代原始许可证。

### 故障排查与反馈

画面变黑或停止时，请检查源选择、暂停状态、窗口重叠及标题栏或右键菜单中的状态/错误码。在 [Issues](https://github.com/shrill3713/DisplayPIP/issues) 反馈时，请提供应用版本、Windows 版本、CPU 架构、显示器布局与缩放、复现步骤和错误码。请勿提交私人屏幕内容。

### 验证下载

运行 `Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256`（或替换为 ARM64 文件名），将结果与 `SHA256SUMS.txt` 中对应行进行比较。

<a id="japanese"></a>
## 日本語

別のディスプレイをサイズ変更可能な閲覧専用ウィンドウに表示する、軽量な Windows アプリです。DisplayPIP 初のプレビューリリースで、一部の検証は未完了です。

### 動作環境とダウンロード

Windows 11、Direct3D 11 対応 GPU、および Windows のディスプレイ設定に表示される 2 台以上のディスプレイが必要です。Windows 10 は本リリースでは未検証です。Intel/AMD PC は **x64**、Windows on Arm は **ARM64** を選んでください。実行に Rust は不要です。

- **x64:** `DisplayPIP-v0.6.0-x64.zip`
- **ARM64:** `DisplayPIP-v0.6.0-arm64.zip`
- **SHA-256:** `SHA256SUMS.txt`

### 使い方と操作

1. [GitHub Releases](https://github.com/shrill3713/DisplayPIP/releases) から対応する ZIP をダウンロードしてすべて展開し、`DisplayPIP-x64.exe` または `DisplayPIP-arm64.exe` を実行します。インストーラーは不要です。
2. 初回起動時、2 台の場合はメイン以外のディスプレイを選択します。3 台以上の場合は「ディスプレイ」メニューでソースを選択してください。1 台の場合はもう 1 台接続してください。
3. 「表示」メニューで最前面表示、フィット/引き伸ばし、最大化/元に戻す、全画面、フレームレスを設定します。フィットは縦横比を維持して黒帯を表示し、引き伸ばしはウィンドウ全体を埋めます。
4. 「一時停止/再生」で最後の表示フレームを保持、または再開します。最小化中はライブキャプチャを停止し、復元時に再開します。ただし手動の一時停止は維持します。
5. **F11** で全画面を切り替え、**Esc** で解除します。フレームレスでは左ドラッグで移動、端のドラッグでサイズ変更、映像や黒帯の右クリックですべての操作とウィンドウ枠の復元が可能です。
6. 「言語」から English、简体中文、繁體中文、日本語、한국어、Русский を選べます。変更は即時反映され、保存されます。

### 動作・制限・検証状況

- プレビューをソース画面に重ねないでください。再帰表示を防ぐため、重なるとキャプチャを停止します。ソース切断時もウィンドウは開いたままで、同じソースの再接続時に再開します。手動の一時停止は「再生」まで維持されます。
- プレビューから元の画面を操作することはできません。保護されたコンテンツや排他的全画面アプリは黒く表示される場合があります。ウィンドウ表示やボーダーレス表示を試してください。
- アプリの描画上限は 30 fps です。Windows のキャプチャ API はそれ以上の頻度でフレームを渡す場合があります。遅延、FPS、CPU、GPU、メモリ使用量の保証はありません。
- 以前のビルドでは Windows ARM64 および Intel x64 のネイティブ環境でライブ表示とタスクバーからの復元を確認済みです。v0.6.0 の両パッケージはビルド、アーキテクチャ、バージョン、埋め込みアイコン、アーカイブの確認を通過しました。Windows 11 ARM64 で両実行ファイルのウィンドウが応答することを確認しました（x64 はエミュレーション）。保存済みソースが未接続のため、新ビルドのライブキャプチャは未検証です。記録は [RELEASE-CHECKLIST.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/RELEASE-CHECKLIST.md) を参照してください。
- プレビューを置いた画面の取り外し後の復元、混在 DPI/縦向き画面、一時停止中のサイズ変更・再接続、表示モード変更後の保存位置、直接的なフレームレート測定は未検証です。

### 設定と削除

ソース、通常ウィンドウの位置とサイズ、拡大縮小、最前面表示、言語は `%LOCALAPPDATA%\DisplayPIP\settings.ini` に保存します。初期化するにはアプリを終了してこのファイルを削除してください。アプリを削除するには展開したフォルダーを削除し、必要に応じて `%LOCALAPPDATA%\DisplayPIP` も削除します。「ポータブル」はインストーラー不要という意味で、設定はユーザーごとに保存されます。

### 謝辞とライセンス

DisplayPIP は [Ryu2O77 氏の ScreenMirror v0.5.0](https://github.com/Ryu2O77/ScreenMirror/tree/v0.5.0) を基にしています。基点コミットは `5f6c1d3105ca5d0dd3c1888a467452903f98c120` です。Windows Graphics Capture / Direct3D 11 の元の実装に感謝します。元の MIT 著作権表示とライセンスは [LICENSE](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/LICENSE) にそのまま保持しています。Rust、windows-rs、winresource、および間接依存の貢献者にも感謝します。正確なバージョンと原文は [THIRD-PARTY-NOTICES.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/THIRD-PARTY-NOTICES.md) にあります。本リリースでは上流のアイコンを DisplayPIP の新しい透明な重なり合う画面のアイコンに置き換えています。翻訳による説明はライセンス原文に代わるものではありません。

### トラブル対処と報告

映像が黒い、または止まる場合は、ソース選択、一時停止、画面の重なり、タイトルや右クリックメニューの状態・エラーコードを確認してください。[Issues](https://github.com/shrill3713/DisplayPIP/issues) への報告にはアプリと Windows のバージョン、CPU アーキテクチャ、画面配置と拡大率、再現手順、エラーコードを含めてください。個人情報を含む画面は投稿しないでください。

### ダウンロードの検証

`Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256` を実行し（ARM64 の場合はファイル名を変更）、`SHA256SUMS.txt` の該当行と比較してください。

<a id="korean"></a>
## 한국어

다른 디스플레이의 화면을 크기 조절이 가능한 보기 전용 창에 표시하는 가벼운 Windows 앱입니다. DisplayPIP의 첫 미리 보기 릴리스이며 일부 검증은 아직 완료되지 않았습니다.

### 요구 사항 및 다운로드

Windows 11, Direct3D 11 지원 GPU, Windows 디스플레이 설정에 표시되는 디스플레이 2대 이상이 필요합니다. 이번 릴리스에서 Windows 10은 검증되지 않았습니다. Intel/AMD PC는 **x64**, Windows on Arm 기기는 **ARM64**를 선택하세요. 실행 시 Rust 설치는 필요하지 않습니다.

- **x64:** `DisplayPIP-v0.6.0-x64.zip`
- **ARM64:** `DisplayPIP-v0.6.0-arm64.zip`
- **SHA-256:** `SHA256SUMS.txt`

### 시작 및 조작 방법

1. [GitHub Releases](https://github.com/shrill3713/DisplayPIP/releases)에서 해당 ZIP을 다운로드하고 모두 압축 해제한 다음 `DisplayPIP-x64.exe` 또는 `DisplayPIP-arm64.exe`를 실행하세요. 설치 프로그램이 필요하지 않습니다.
2. 처음 실행할 때 디스플레이가 2대이면 기본 디스플레이가 아닌 화면을 선택합니다. 더 많으면 “디스플레이” 메뉴에서 소스를 선택하세요. 1대뿐이면 다른 디스플레이를 연결하세요.
3. “보기” 메뉴에서 항상 위에 표시, 맞춤/늘이기, 최대화/복원, 전체 화면 및 테두리 없음을 설정하세요. 맞춤은 비율을 유지하고 검은 여백을 표시하며, 늘이기는 창을 가득 채웁니다.
4. “일시 정지/재생”으로 마지막 프레임을 유지하거나 다시 시작하세요. 최소화하면 실시간 캡처가 중단되고 복원하면 재개됩니다. 수동 일시 정지는 유지됩니다.
5. **F11**은 전체 화면을 전환하고 **Esc**는 전체 화면을 종료합니다. 테두리 없는 모드에서는 왼쪽 드래그로 이동하고 가장자리 드래그로 크기를 조절합니다. 영상이나 검은 여백을 오른쪽 클릭하면 창 테두리 복원을 포함한 모든 작업을 사용할 수 있습니다.
6. “언어”에서 English, 简体中文, 繁體中文, 日本語, 한국어, Русский 중 선택하세요. 변경 사항은 즉시 적용되며 선택이 저장됩니다.

### 동작, 제한 사항 및 검증

- 미리 보기 창이 소스 디스플레이와 겹치지 않게 하세요. 반복 화면을 방지하기 위해 겹치면 캡처를 중단합니다. 소스 연결이 끊겨도 창은 유지되며 같은 소스가 다시 연결되면 재개됩니다. 수동 일시 정지는 “재생”을 누를 때까지 유지됩니다.
- 미리 보기로 원본 화면을 조작할 수 없습니다. 보호된 콘텐츠나 독점 전체 화면 앱은 검게 표시될 수 있습니다. 창 모드나 테두리 없는 전체 화면을 사용해 보세요.
- 앱의 화면 표시는 최대 30 fps입니다. Windows 캡처 API는 더 자주 프레임을 전달할 수 있습니다. 지연 시간, FPS, CPU, GPU, 메모리 사용량을 보장하지 않습니다.
- 이전 빌드는 네이티브 Windows ARM64 및 Intel x64에서 실시간 미러링과 작업 표시줄 복원 검사를 통과했습니다. v0.6.0의 두 패키지는 빌드, 아키텍처, 버전, 포함된 아이콘 및 압축 파일 검사를 통과했습니다. Windows 11 ARM64에서 두 실행 파일 모두 응답하는 창을 열었습니다(x64는 에뮬레이션). 저장된 소스가 연결되지 않아 새 빌드의 실시간 캡처는 아직 재검증하지 못했습니다. 기록은 [RELEASE-CHECKLIST.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/RELEASE-CHECKLIST.md)를 참조하세요.
- 미리 보기 창이 있는 디스플레이 제거 후 복구, 혼합 DPI/세로 화면, 일시 정지 중 크기 조절과 재연결, 창 모드 변경 후 위치 저장, 직접적인 프레임 속도 측정은 아직 검증되지 않았습니다.

### 설정 및 제거

소스, 일반 창 위치와 크기, 배율, 항상 위에 표시 및 언어는 `%LOCALAPPDATA%\DisplayPIP\settings.ini`에 저장됩니다. 초기화하려면 앱을 종료하고 이 파일을 삭제하세요. 제거하려면 압축 해제한 폴더를 삭제하고 필요하면 `%LOCALAPPDATA%\DisplayPIP`도 삭제하세요. “포터블”은 설치 프로그램이 없다는 의미이며 설정은 사용자별로 저장됩니다.

### 감사의 말 및 라이선스

DisplayPIP는 [Ryu2O77의 ScreenMirror v0.5.0](https://github.com/Ryu2O77/ScreenMirror/tree/v0.5.0)을 기반으로 합니다. 기준 커밋은 `5f6c1d3105ca5d0dd3c1888a467452903f98c120`입니다. Windows Graphics Capture / Direct3D 11 원본 구현에 감사드립니다. 원래 MIT 저작권 및 라이선스 문구는 [LICENSE](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/LICENSE)에 그대로 보존되어 있습니다. Rust, windows-rs, winresource 및 간접 의존성 기여자에게도 감사드립니다. 정확한 버전과 원문은 [THIRD-PARTY-NOTICES.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/THIRD-PARTY-NOTICES.md)에 있습니다. 이번 릴리스는 업스트림 아이콘 대신 DisplayPIP의 새로운 투명 겹친 화면 아이콘을 사용합니다. 번역된 설명은 라이선스 원문을 대체하지 않습니다.

### 문제 해결 및 피드백

화면이 검거나 멈추면 소스 선택, 일시 정지 상태, 창 겹침, 제목 표시줄 또는 상황에 맞는 메뉴의 상태/오류 코드를 확인하세요. [Issues](https://github.com/shrill3713/DisplayPIP/issues)에 앱 버전, Windows 버전, CPU 아키텍처, 디스플레이 배치와 배율, 재현 단계 및 오류 코드를 포함해 주세요. 개인 화면 내용은 포함하지 마세요.

### 다운로드 확인

`Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256`를 실행하고(ARM64는 파일 이름 변경) 결과를 `SHA256SUMS.txt`의 해당 줄과 비교하세요.

<a id="russian"></a>
## Русский

Небольшое приложение Windows для просмотра другого дисплея в окне с изменяемым размером. Это первый предварительный выпуск DisplayPIP; часть запланированных проверок ещё не завершена.

### Требования и загрузка

Нужны Windows 11, GPU с поддержкой Direct3D 11 и как минимум два дисплея, видимых в параметрах экрана Windows. Windows 10 для этого выпуска не проверена. Для ПК Intel/AMD выберите **x64**, для Windows on Arm — **ARM64**. Для запуска Rust не требуется.

- **x64:** `DisplayPIP-v0.6.0-x64.zip`
- **ARM64:** `DisplayPIP-v0.6.0-arm64.zip`
- **SHA-256:** `SHA256SUMS.txt`

### Начало работы и управление

1. Скачайте подходящий ZIP из [GitHub Releases](https://github.com/shrill3713/DisplayPIP/releases), извлеките все файлы и запустите `DisplayPIP-x64.exe` или `DisplayPIP-arm64.exe`. Установка не нужна.
2. При первом запуске с двумя дисплеями выбирается неосновной. Если дисплеев больше, выберите источник в меню «Дисплей». Если он один, подключите ещё один.
3. В меню «Вид» доступны поверх всех окон, вписывание/растягивание, разворачивание/восстановление, полный экран и режим без рамки. Вписывание сохраняет пропорции с чёрными полями, растягивание заполняет окно.
4. «Пауза/Воспроизвести» удерживает последний доступный кадр или возобновляет показ. При сворачивании захват приостанавливается и после восстановления возобновляется, если не включена ручная пауза.
5. **F11** переключает полный экран, **Esc** выходит из него. Без рамки перемещайте окно левой кнопкой мыши, меняйте размер за края; щелчок правой кнопкой по изображению или чёрным полям открывает все команды, включая возврат рамки.
6. В меню «Язык» доступны English, 简体中文, 繁體中文, 日本語, 한국어 и Русский. Изменение применяется сразу, выбор сохраняется.

### Поведение, ограничения и проверки

- Не размещайте окно предпросмотра на дисплее-источнике: при пересечении захват приостанавливается во избежание рекурсии. При отключении источника окно остаётся открытым, а при возврате того же дисплея показ возобновляется. Ручная пауза сохраняется до команды воспроизведения.
- Управлять содержимым исходного дисплея из предпросмотра нельзя. Защищённое содержимое и приложения в эксклюзивном полноэкранном режиме могут показывать чёрный экран; попробуйте оконный режим или полный экран без рамки.
- Частота показа ограничена 30 fps; API захвата Windows может передавать кадры чаще. Задержка, FPS и потребление CPU, GPU и памяти не гарантируются.
- Предыдущие сборки прошли проверки живого изображения и восстановления с панели задач на Windows ARM64 и Intel x64 в нативном режиме. Оба пакета v0.6.0 прошли проверки сборки, архитектуры, версии, встроенного значка и архивов. Оба приложения открыли отвечающие окна в Windows 11 ARM64 (x64 — через эмуляцию). Сохранённый источник был отключён, поэтому живой захват в новых сборках ещё не перепроверен. Результаты — в [RELEASE-CHECKLIST.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/RELEASE-CHECKLIST.md).
- Ещё не проверены восстановление после удаления дисплея с окном предпросмотра, смешанный DPI/портретные экраны, изменение размера и переподключение на паузе, сохранение положения после смены режима окна и прямое измерение частоты кадров.

### Настройки и удаление

Источник, положение и размер обычного окна, масштабирование, режим поверх всех окон и язык сохраняются в `%LOCALAPPDATA%\DisplayPIP\settings.ini`. Для сброса закройте приложение и удалите этот файл. Для удаления приложения удалите распакованную папку и при желании `%LOCALAPPDATA%\DisplayPIP`. «Портативность» означает отсутствие установщика; настройки хранятся отдельно для каждого пользователя.

### Благодарности и лицензия

DisplayPIP основан на [ScreenMirror v0.5.0 автора Ryu2O77](https://github.com/Ryu2O77/ScreenMirror/tree/v0.5.0), исходный коммит `5f6c1d3105ca5d0dd3c1888a467452903f98c120`. Спасибо за исходную реализацию Windows Graphics Capture / Direct3D 11. Первоначальные уведомление об авторском праве и лицензия MIT сохранены без изменений в [LICENSE](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/LICENSE). Благодарим также участников Rust, windows-rs, winresource и транзитивных зависимостей; точные версии и тексты лицензий — в [THIRD-PARTY-NOTICES.md](https://github.com/shrill3713/DisplayPIP/blob/a66fcdfd994cb8ce0faae3995af5d805f0f6cd89/THIRD-PARTY-NOTICES.md). В выпуске используется новый прозрачный значок DisplayPIP с наложенными экранами вместо значка исходного проекта. Переведённые пояснения не заменяют оригиналы лицензий.

### Устранение неполадок и обратная связь

Если изображение чёрное или остановилось, проверьте источник, паузу, пересечение с исходным экраном и состояние/код ошибки в заголовке или контекстном меню. В [Issues](https://github.com/shrill3713/DisplayPIP/issues) укажите версию приложения и Windows, архитектуру CPU, расположение и масштаб экранов, шаги воспроизведения и код ошибки. Не прикладывайте личное содержимое экрана.

### Проверка загрузки

Выполните `Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256` (для ARM64 замените имя файла) и сравните результат с соответствующей строкой в `SHA256SUMS.txt`.

