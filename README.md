# DisplayPIP v0.6.0 Preview

[English](README.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md)

<img src="assets/icon.png" alt="DisplayPIP" width="128">

A lightweight Windows app that shows another display in a resizable, view-only preview window. This is the first DisplayPIP preview release; some planned validation remains incomplete.

## Requirements and downloads

Windows 11, a Direct3D 11-capable GPU, and at least two displays visible in Windows Display Settings. Windows 10 is not validated for this release. Choose **x64** for Intel/AMD Windows PCs or **ARM64** for Windows on Arm. No Rust installation is needed to run the app.

## Quick start and controls

1. Download the matching ZIP from [GitHub Releases](https://github.com/shrill3713/DisplayPIP/releases), extract all files, and run `DisplayPIP-x64.exe` or `DisplayPIP-arm64.exe`. No installer is required.
2. With two displays, first launch selects the non-primary display. With more displays, select a source from **Display**. With only one display, connect another.
3. Use **View** for Always on Top, Fit/Stretch, Maximize/Restore, Full Screen, and Frameless. Fit preserves proportions with black bars; Stretch fills the window.
4. Use **Pause/Play** to freeze the last available frame or resume. Minimizing suspends live capture; restoring resumes unless manually paused.
5. Press **F11** to toggle fullscreen; **Esc** exits it. In frameless mode, left-drag to move, drag edges to resize, and right-click the image or black bars for all actions, including Show Window Frame.
6. Choose a language from **Language**: English, Simplified Chinese, Traditional Chinese, Japanese, Korean, or Russian. Changes apply immediately and the selection is saved.

## Behavior, limitations, and validation

- Keep the preview off the source display: overlap pauses capture to avoid recursive mirroring. If the selected source disconnects, the window stays open and resumes when that source returns. Manual Pause remains in effect until Play.
- The preview cannot control the mirrored content. Protected content or exclusive fullscreen applications may appear black; try windowed or borderless mode.
- Presentation is capped at 30 fps; the Windows capture API may deliver frames more frequently. No latency, FPS, CPU, GPU, or memory guarantee is made.
- Earlier builds passed native Windows ARM64 and Intel x64 live-mirroring/taskbar-restore checks. For v0.6.0, both packages passed build, architecture, version, embedded-icon, and archive checks. Both executables opened responsive windows in Windows 11 ARM64 (x64 under emulation); the saved source was disconnected, so fresh live-capture testing remains outstanding. See [RELEASE-CHECKLIST.md](RELEASE-CHECKLIST.md).
- Remaining checks include recovery when the display holding the preview is removed, mixed-DPI/portrait layouts, paused resize/reconnect, saved bounds after window-mode changes, and direct frame-rate measurement.

## Settings and removal

Source, normal window bounds, scaling, Always on Top, and language are saved in `%LOCALAPPDATA%\DisplayPIP\settings.ini`. To reset, close DisplayPIP and delete that file. To remove the app, delete the extracted folder; optionally delete `%LOCALAPPDATA%\DisplayPIP`. “Portable” describes distribution without an installer; settings are stored per user.

## Acknowledgments and license

DisplayPIP is derived from [ScreenMirror v0.5.0 by Ryu2O77](https://github.com/Ryu2O77/ScreenMirror/tree/v0.5.0), baseline commit `5f6c1d3105ca5d0dd3c1888a467452903f98c120`. Thank you for the original Windows Graphics Capture / Direct3D 11 implementation. The original MIT copyright and license are preserved in [LICENSE](LICENSE). Thanks also to the Rust, windows-rs, winresource, and transitive dependency contributors; exact versions and supplied license texts are in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). This release uses DisplayPIP’s new transparent layered-screen icon, replacing the upstream icon.

## Troubleshooting and feedback

For a black or stopped preview, check the selected source, Pause state, overlap, and any status/error code in the title or context menu. Report problems in [Issues](https://github.com/shrill3713/DisplayPIP/issues) with the app version, Windows version, CPU architecture, display arrangement/scaling, reproduction steps, and error code. Do not include private screen content.

## Build from source

Install Rust with the MSVC toolchain and Visual Studio C++ build tools, including the Windows SDK and ARM64/x64 targets. In a matching Visual Studio developer shell, run:

```powershell
.\tools\build-windows.ps1
# ARM64 only / x64 only:
.\tools\build-windows.ps1 -Architecture arm64
.\tools\build-windows.ps1 -Architecture x64
```

`dist\windows\DisplayPIP-v0.6.0-arm64.zip` · `dist\windows\DisplayPIP-v0.6.0-x64.zip` · `dist\windows\SHA256SUMS.txt`

## Verify your download

Run `Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256` (or use the ARM64 filename) and compare the result with the matching line in `SHA256SUMS.txt`.
