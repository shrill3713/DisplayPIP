# DisplayPIP v0.6.0 — release validation

## Full-release approval — 2026-12-11 (Asia/Taipei)

The owner confirmed operation on Intel x64 and confirmed ARM64 only in a virtual machine. This is the basis for the approved full-release designation. No additional per-feature results were supplied; the earlier observations and remaining detailed checks below are retained as historical evidence, not new full-regression results.

The owner approved publication on 2026-12-11 (Asia/Taipei): retain tag v0.6.0 and existing assets, rename the release to “DisplayPIP 0.6.0”, clear the prerelease flag, and designate it as the latest release. The entries below describe the original preview preparation.

## Original preview release identity

- Version: 0.6.0; intended GitHub tag: v0.6.0; draft and prerelease enabled.
- New transparent layered-screen icon: commit 4353af8, embedded from assets/icon.ico.
- Both architectures must be built from the same release source commit. GitHub's draft target records that commit.
- Repository visibility stays private; publication is a separate action.

## Evidence from earlier builds

The project plan records successful native Windows ARM64 and Intel x64 live-mirroring and taskbar-restore checks before this version/icon change. ARM64 checks also covered Fit/Stretch, Always on Top, pause/play through minimize/restore, fullscreen round trips, frameless controls, language switching/persistence, and source disconnect/reconnect. These historical results do not certify new release binaries.

## Release-build checks

Recorded on 2026-12-08 (Asia/Taipei), using Windows 11 ARM64 in Parallels:

- PASS: `cargo build --release --locked` for `aarch64-pc-windows-msvc` and `x86_64-pc-windows-msvc`.
- PASS: PE machine types ARM64 (0xAA64) and x64 (0x8664).
- PASS: ProductVersion and FileVersion both 0.6.0; ProductName/FileDescription DisplayPIP.
- PASS: every image payload in the new assets/icon.ico is embedded in both executables.
- PASS: no Windows user-profile paths found by the existing portable-path scan.
- PASS: both executables opened responsive DisplayPIP windows in the signed-in Windows session and closed normally. ARM64 ran natively; x64 ran under emulation. The title reported “Source display disconnected”; this was a startup check, not a live-capture check.
- Archive CRCs, canonical ZIP paths, all five READMEs, license/notices, icon preview, and SHA-256 checksums are verified before uploading the final packages.

The binaries are unsigned. No installer or code-signing certificate is included.

## Detailed checks not individually reconfirmed

- Intel x64 operation is now confirmed by the owner; no new per-feature test log was supplied.
- Full interactive ARM64 regression of live capture, source choice, Pause/Play, taskbar restore, fullscreen, frameless controls, and language persistence.
- Recovery after removing the display holding the preview.
- Mixed-DPI arrangements and portrait source displays.
- Resize and source disconnect/reconnect while manually paused.
- Saved normal bounds after maximize/fullscreen changes and relaunch.
- Direct measurement of the 30 fps presentation cap and matched resource comparisons.

Do not label these checks as passed without recording observations. Retain these details in the validation record rather than repeating them in the public release notes.
