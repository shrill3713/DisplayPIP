param(
    [ValidateSet('both', 'arm64', 'x64')]
    [string]$Architecture = 'both'
)

$ErrorActionPreference = 'Stop'
$project = Split-Path -Parent $PSScriptRoot
$manifest = Join-Path $project 'Cargo.toml'
$targetDir = Join-Path $project 'target'
$outputDir = Join-Path $project 'dist\windows'
$targets = @{
    arm64 = @{ Triple = 'aarch64-pc-windows-msvc'; Machine = 0xAA64 }
    x64   = @{ Triple = 'x86_64-pc-windows-msvc'; Machine = 0x8664 }
}
$selected = if ($Architecture -eq 'both') { 'arm64', 'x64' } else { $Architecture }

function Test-PortableExecutable([string]$Executable, [int]$Machine) {
    $bytes = [System.IO.File]::ReadAllBytes($Executable)
    if ($bytes.Length -lt 64 -or [BitConverter]::ToUInt16($bytes, 0) -ne 0x5A4D) {
        throw "Invalid Windows executable: $Executable"
    }
    $offset = [BitConverter]::ToInt32($bytes, 0x3C)
    if ($offset -lt 64 -or $offset -gt ($bytes.Length - 6) -or
        [BitConverter]::ToUInt32($bytes, $offset) -ne 0x4550) {
        throw "Invalid PE header: $Executable"
    }
    $actual = [BitConverter]::ToUInt16($bytes, $offset + 4)
    if ($actual -ne $Machine) {
        throw ('Unexpected Windows architecture: expected 0x{0:X4}, found 0x{1:X4}' -f $Machine, $actual)
    }
    $profilePath = '(?i)[a-z]:[\\/]Users[\\/][^\x00\\/]+[\\/]'
    $ascii = [Text.Encoding]::ASCII.GetString($bytes)
    $wide = [Text.Encoding]::Unicode
    if ($ascii -match $profilePath -or
        $wide.GetString($bytes, 0, $bytes.Length) -match $profilePath -or
        $wide.GetString($bytes, 1, $bytes.Length - 1) -match $profilePath) {
        throw 'The executable contains a Windows user profile path. No new portable files were copied.'
    }
}

$previousFlags = $env:CARGO_ENCODED_RUSTFLAGS
$separator = [char]31
$flags = @()
if ($previousFlags) {
    $flags += ($previousFlags -split $separator)
} elseif ($env:RUSTFLAGS) {
    $flags += ($env:RUSTFLAGS -split ' ' | Where-Object { $_ })
}

# Rust path remapping is textual, so account for both Windows path separators.
$paths = @(
    @{ Source = $env:USERPROFILE; Destination = '/profile' }
    @{ Source = $env:CARGO_HOME; Destination = '/cargo' }
    @{ Source = $project; Destination = '/displaypip' }
)
foreach ($mapping in $paths) {
    if ($mapping.Source) {
        $variants = @($mapping.Source, $mapping.Source.Replace('\', '/')) | Select-Object -Unique
        foreach ($variant in $variants) {
            $flags += "--remap-path-prefix=$variant=$($mapping.Destination)"
        }
    }
}

$built = @{}
try {
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join $separator
    Push-Location -LiteralPath $project
    try {
        foreach ($name in $selected) {
            $target = $targets[$name]
            & cargo build --release --locked --manifest-path $manifest --target $target.Triple --target-dir $targetDir
            if ($LASTEXITCODE -ne 0) {
                throw "Cargo failed for $name (exit $LASTEXITCODE)."
            }
            $exe = Join-Path $targetDir "$($target.Triple)\release\screen-mirror.exe"
            Test-PortableExecutable $exe $target.Machine
            $built[$name] = $exe
        }
    } finally {
        Pop-Location
    }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $previousFlags
}

New-Item -ItemType Directory -Path $outputDir -Force | Out-Null
Copy-Item -LiteralPath (Join-Path $project 'LICENSE') -Destination $outputDir -Force
foreach ($name in $selected) {
    $destination = Join-Path $outputDir "DisplayPIP-$name.exe"
    Copy-Item -LiteralPath $built[$name] -Destination $destination -Force
    Write-Host "Verified $name build: $destination"
}
