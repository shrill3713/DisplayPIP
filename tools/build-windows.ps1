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
$versionMatch = [regex]::Match((Get-Content -LiteralPath $manifest -Raw), '(?m)^version\s*=\s*"([^"]+)"')
if (-not $versionMatch.Success) { throw 'Package version missing from Cargo.toml.' }
$version = $versionMatch.Groups[1].Value
$documents = @('README.md', 'LICENSE',
    'docs/README.md', 'docs/USAGE.md', 'docs/ACKNOWLEDGMENTS.md', 'docs/THIRD-PARTY-NOTICES.md',
    "docs/release-notes/$version/RELEASE-NOTES-$version.md", 'assets/icon.png')
$selected = if ($Architecture -eq 'both') { 'arm64', 'x64' } else { $Architecture }

function Assert-PortablePrivacy([byte[]]$Bytes, [bool]$Executable = $false) {
    $absolutePath = '(?i)(?:\b[a-z]:[\\/]|/(?:Users|home|private|Volumes|mnt|__w|workspace|builds|tmp)/|\\\\(?:Mac|psf|host)[\\/])[a-z0-9_.~-]+'
    $text = @([Text.Encoding]::UTF8.GetString($Bytes))
    foreach ($encoding in @([Text.Encoding]::Unicode, [Text.Encoding]::BigEndianUnicode)) {
        foreach ($offset in 0, 1) {
            if ($Bytes.Length -gt $offset) {
                $length = $Bytes.Length - $offset
                $text += $encoding.GetString($Bytes, $offset, ($length - ($length % 2)))
            }
        }
    }
    if ($text -match $absolutePath) {
        throw 'Absolute build or profile path found in the release payload.'
    }
    if ($Executable -and ($text -match '(?i)\.pdb\b|[A-Z0-9.!#$%&''*+/=?^_\x60{|}~-]+@[A-Z0-9.-]+\.[A-Z]{2,}')) {
        throw 'Debug-symbol reference or email address found in the portable executable.'
    }
}

function Assert-PortableIcon([byte[]]$Bytes) {
    $offset = 8
    while ($offset -le ($Bytes.Length - 12)) {
        $length = [long]$Bytes[$offset] * 16777216 + $Bytes[$offset + 1] * 65536 +
            $Bytes[$offset + 2] * 256 + $Bytes[$offset + 3]
        $kind = [Text.Encoding]::ASCII.GetString($Bytes, $offset + 4, 4)
        if ($kind -cnotin @('IHDR', 'PLTE', 'tRNS', 'IDAT', 'IEND')) {
            throw 'Unexpected metadata in the portable PNG.'
        }
        $offset += 12 + $length
        if ($kind -ceq 'IEND' -and $offset -eq $Bytes.Length) { return }
    }
    throw 'Invalid portable PNG.'
}

function Test-PortableExecutable([string]$Executable, [int]$Machine) {
    $bytes = [IO.File]::ReadAllBytes($Executable)
    if ($bytes.Length -lt 64 -or [BitConverter]::ToUInt16($bytes, 0) -ne 0x5A4D) {
        throw 'Invalid Windows executable.'
    }
    $offset = [BitConverter]::ToInt32($bytes, 0x3C)
    if ($offset -lt 64 -or $offset -gt ($bytes.Length - 24 - 168) -or
        [BitConverter]::ToUInt32($bytes, $offset) -ne 0x4550) {
        throw 'Invalid PE header.'
    }
    $optional = $offset + 24
    if ([BitConverter]::ToUInt16($bytes, $offset + 4) -ne $Machine -or
        [BitConverter]::ToUInt16($bytes, $offset + 20) -lt 168 -or
        [BitConverter]::ToUInt16($bytes, $optional) -ne 0x20B -or
        [BitConverter]::ToUInt16($bytes, $optional + 68) -ne 2) {
        throw 'Unexpected executable architecture or subsystem.'
    }
    # The certificate directory must be empty. The linker can retain COFF group
    # layout records (type 13) even when it emits no debugging symbols.
    if ([BitConverter]::ToUInt64($bytes, $optional + 144) -ne 0) {
        throw 'The portable executable contains a certificate table.'
    }
    $debugRva = [BitConverter]::ToUInt32($bytes, $optional + 160)
    $debugSize = [BitConverter]::ToUInt32($bytes, $optional + 164)
    if ($debugRva -or $debugSize) {
        $section = $optional + [BitConverter]::ToUInt16($bytes, $offset + 20)
        $sectionCount = [BitConverter]::ToUInt16($bytes, $offset + 6)
        $debugOffset = -1
        if (-not $debugRva -or -not $debugSize -or $debugSize % 28 -or
            ($section + 40 * $sectionCount) -gt $bytes.Length) {
            throw 'Invalid PE debug directory.'
        }
        for ($i = 0; $i -lt $sectionCount; $i++) {
            $rva = [BitConverter]::ToUInt32($bytes, $section + 12)
            $size = [BitConverter]::ToUInt32($bytes, $section + 16)
            $delta = [long]$debugRva - $rva
            if ($delta -ge 0 -and ($delta + $debugSize) -le $size) {
                $debugOffset = [BitConverter]::ToUInt32($bytes, $section + 20) + $delta
                break
            }
            $section += 40
        }
        if ($debugOffset -lt 0 -or ($debugOffset + $debugSize) -gt $bytes.Length) {
            throw 'Invalid PE debug directory.'
        }
        for ($i = 0; $i -lt $debugSize; $i += 28) {
            if ([BitConverter]::ToUInt32($bytes, $debugOffset + $i + 12) -ne 13) {
                throw 'Debug information found in the portable executable.'
            }
        }
    }
    Assert-PortablePrivacy $bytes $true
    $info = (Get-Item -LiteralPath $Executable).VersionInfo
    if ($info.ProductVersion -ne $version -or $info.FileVersion -ne $version -or
        $info.ProductName -ne 'DisplayPIP' -or $info.FileDescription -ne 'DisplayPIP' -or
        $info.CompanyName -or $info.LegalCopyright -or $info.LegalTrademarks -or $info.Comments -or
        (Get-AuthenticodeSignature -LiteralPath $Executable).Status -ne 'NotSigned') {
        throw 'Unexpected version, identity, or signature in the portable executable.'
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
    @{ Source = $env:RUSTUP_HOME; Destination = '/rustup' }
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
$flags += '-C', 'link-arg=/DEBUG:NONE'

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

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$work = Join-Path ([IO.Path]::GetTempPath()) ('DisplayPIP-package-' + [guid]::NewGuid().ToString('N'))
$null = New-Item -ItemType Directory -Path $work
try {
    $archives = foreach ($name in $selected) {
        $exeName = "DisplayPIP-$name.exe"
        $archive = Join-Path $work "DisplayPIP-v$version-$name.zip"
        $hashes = @{}
        $zip = [IO.Compression.ZipFile]::Open($archive, [IO.Compression.ZipArchiveMode]::Create)
        try {
            foreach ($path in ((@($exeName) + $documents) | Sort-Object)) {
                $file = if ($path -eq $exeName) { $built[$name] } else { Join-Path $project $path }
                $bytes = [IO.File]::ReadAllBytes($file)
                if ($path -eq 'assets/icon.png') {
                    Assert-PortableIcon $bytes
                } else {
                    Assert-PortablePrivacy $bytes
                }
                $hashes[$path] = (Get-FileHash -LiteralPath $file).Hash
                $entry = $zip.CreateEntry($path, [IO.Compression.CompressionLevel]::Optimal)
                $entry.LastWriteTime = [DateTimeOffset]::new(1980, 1, 1, 0, 0, 0, [TimeSpan]::Zero)
                $stream = $entry.Open()
                try {
                    $stream.Write($bytes, 0, $bytes.Length)
                } finally {
                    $stream.Dispose()
                }
            }
        } finally {
            $zip.Dispose()
        }

        $zip = [IO.Compression.ZipFile]::OpenRead($archive)
        try {
            foreach ($entry in $zip.Entries) {
                $stream = $entry.Open()
                try {
                    if (-not $hashes.ContainsKey($entry.FullName) -or
                        (Get-FileHash -InputStream $stream).Hash -ne $hashes[$entry.FullName]) {
                        throw 'Unexpected file or content in the generated ZIP.'
                    }
                    $hashes.Remove($entry.FullName)
                } finally {
                    $stream.Dispose()
                }
            }
            if ($hashes.Count) { throw 'Missing file in the generated ZIP.' }
        } finally {
            $zip.Dispose()
        }
        Write-Host "Verified $name build and package."
        $archive
    }

    # Write local output only once all selected architectures pass validation.
    $checksums = foreach ($archive in $archives) {
        $hash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $([IO.Path]::GetFileName($archive))"
    }
    $checksums | Set-Content -LiteralPath (Join-Path $work 'SHA256SUMS.txt') -Encoding ASCII
    $null = New-Item -ItemType Directory -Path $outputDir -Force
    Copy-Item -LiteralPath (@($archives) + (Join-Path $work 'SHA256SUMS.txt')) -Destination $outputDir -Force
} finally {
    Remove-Item -LiteralPath $work -Recurse -Force
}
