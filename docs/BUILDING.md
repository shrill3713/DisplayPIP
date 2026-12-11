# Build from source

Run these commands from the repository root.

Install Rust with the MSVC toolchain and Visual Studio C++ build tools, including the Windows SDK and ARM64/x64 targets. In a matching Visual Studio developer shell, run:

```powershell
.\tools\build-windows.ps1
# ARM64 only / x64 only:
.\tools\build-windows.ps1 -Architecture arm64
.\tools\build-windows.ps1 -Architecture x64
```

Replace `VERSION` with the version being built.

`dist\windows\DisplayPIP-vVERSION-arm64.zip` · `dist\windows\DisplayPIP-vVERSION-x64.zip` · `dist\windows\SHA256SUMS.txt`


Output ZIPs preserve the repository documentation paths so links work after extraction. Developer instructions and validation records are nested under `docs/`.
