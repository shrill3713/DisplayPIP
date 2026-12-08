# DisplayPIP v0.6.0 预览版

[English](README.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md)

<img src="assets/icon.png" alt="DisplayPIP" width="128">

轻量级 Windows 应用，可在可调整大小的只读预览窗口中显示另一台显示器的画面。这是 DisplayPIP 的首个预览发行版，部分计划中的验证尚未完成。

## 系统要求与下载

需要 Windows 11、支持 Direct3D 11 的 GPU，以及 Windows 显示设置中可见的至少两台显示器。本次发行尚未验证 Windows 10。Intel/AMD 电脑请选择 **x64**；Windows on Arm 设备请选择 **ARM64**。运行应用无需安装 Rust。

## 快速开始与操作

1. 从 [GitHub Releases](https://github.com/shrill3713/DisplayPIP/releases) 下载对应 ZIP，完整解压，然后运行 `DisplayPIP-x64.exe` 或 `DisplayPIP-arm64.exe`。无需安装程序。
2. 首次启动时，如果有两台显示器，会选择非主显示器；如果更多，请在“显示器”菜单中选择源。如果只有一台，请连接另一台。
3. 在“视图”菜单中设置始终置顶、适应窗口/拉伸、最大化/还原、全屏和无边框模式。适应窗口保留比例并添加黑边；拉伸填满窗口。
4. 使用“暂停/播放”冻结最后可用画面或恢复实时预览。最小化会暂停实时捕获；还原后恢复，手动暂停时除外。
5. 按 **F11** 切换全屏，按 **Esc** 退出全屏。无边框模式下，按住左键拖动窗口，拖动边缘调整大小，右键单击画面或黑边可使用所有操作，包括“显示窗口边框”。
6. 在“语言”菜单中选择 English、简体中文、繁體中文、日本語、한국어 或 Русский。切换立即生效，并保存所选语言。

## 行为、限制与验证

- 请将预览窗口移出源显示器；重叠时会暂停捕获以避免递归画面。源显示器断开时窗口保持打开，同一源重新连接后恢复。手动暂停会一直保持，直到按下“播放”。
- 预览不能操作源画面。受保护内容或独占全屏应用可能显示黑屏，可尝试窗口化或无边框全屏。
- 应用呈现上限为 30 fps；Windows 捕获 API 仍可能以更高频率提供帧。不保证延迟、帧率、CPU、GPU 或内存占用。
- 此前版本已通过原生 Windows ARM64 和 Intel x64 的实时镜像及任务栏还原检查。v0.6.0 的两个包均已通过构建、架构、版本、嵌入图标和归档检查。两个程序在 Windows 11 ARM64 中均能打开并响应（x64 通过模拟运行）；保存的源显示器未连接，因此新版实时捕获仍待复测。记录见 [RELEASE-CHECKLIST.md](RELEASE-CHECKLIST.md)。
- 待验证项目包括移除预览所在显示器后的窗口恢复、混合 DPI/纵向显示器、暂停时调整大小及重连、切换窗口模式后的窗口位置保存，以及直接帧率测量。

## 设置与移除

源显示器、普通窗口位置和大小、缩放、始终置顶及语言保存在 `%LOCALAPPDATA%\DisplayPIP\settings.ini`。重置时请关闭应用并删除该文件。移除应用时删除解压后的文件夹；也可删除 `%LOCALAPPDATA%\DisplayPIP`。“便携版”表示无需安装，设置仍按用户保存。

## 致谢与许可证

DisplayPIP 基于 [Ryu2O77 的 ScreenMirror v0.5.0](https://github.com/Ryu2O77/ScreenMirror/tree/v0.5.0)，基线提交为 `5f6c1d3105ca5d0dd3c1888a467452903f98c120`。感谢原作者的 Windows Graphics Capture / Direct3D 11 实现。原始 MIT 版权和许可声明完整保留在 [LICENSE](LICENSE)。同时感谢 Rust、windows-rs、winresource 及间接依赖的贡献者；确切版本和原始许可证文本见 [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)。此版本使用 DisplayPIP 新的透明叠层屏幕图标，替换上游图标。本地化说明不替代原始许可证。

## 故障排查与反馈

画面变黑或停止时，请检查源选择、暂停状态、窗口重叠及标题栏或右键菜单中的状态/错误码。在 [Issues](https://github.com/shrill3713/DisplayPIP/issues) 反馈时，请提供应用版本、Windows 版本、CPU 架构、显示器布局与缩放、复现步骤和错误码。请勿提交私人屏幕内容。

## 从源代码构建

安装 MSVC 版 Rust 和 Visual Studio C++ 构建工具，包括 Windows SDK 及 ARM64/x64 目标支持。在对应的 Visual Studio 开发者命令环境中运行：

```powershell
.\tools\build-windows.ps1
# ARM64 only / x64 only:
.\tools\build-windows.ps1 -Architecture arm64
.\tools\build-windows.ps1 -Architecture x64
```

`dist\windows\DisplayPIP-v0.6.0-arm64.zip` · `dist\windows\DisplayPIP-v0.6.0-x64.zip` · `dist\windows\SHA256SUMS.txt`

## 验证下载

运行 `Get-FileHash .\DisplayPIP-v0.6.0-x64.zip -Algorithm SHA256`（或替换为 ARM64 文件名），将结果与 `SHA256SUMS.txt` 中对应行进行比较。
