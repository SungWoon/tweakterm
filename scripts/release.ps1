# Builds the files of a GitHub release into target\dist:
#   tweakterm.exe, THIRD-PARTY-LICENSES.txt, SHA256SUMS.txt
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$target = 'x86_64-pc-windows-msvc'
$dist = Join-Path $root 'target\dist'
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }

function Invoke-Cargo {
    $output = & cargo @args
    if ($LASTEXITCODE) { throw "cargo $($args[0]) failed" }
    $output
}

Push-Location $root
try {
    # Panic messages hold source paths. Without this they would show the user folder of whoever builds.
    $flags = "target.$target.rustflags=['--remap-path-prefix=$cargoHome=cargo', '--remap-path-prefix=$root=tweakterm']"
    Invoke-Cargo build --release --locked --target $target --config $flags

    $used = Invoke-Cargo tree --locked --edges normal --target $target --prefix none --format '{p}' |
        ForEach-Object { ($_ -split ' ')[0..1] -join ' ' } | Sort-Object -Unique
    $packages = (Invoke-Cargo metadata --locked --format-version 1 | ConvertFrom-Json).packages |
        Where-Object { $_.name -ne 'tweakterm' -and $used -contains "$($_.name) v$($_.version)" }

    # Many crates share the same text, so each text is written once with the crates it belongs to.
    $texts = [ordered]@{}
    $lines = @('tweakterm contains the open source software and fonts below.', '')
    $lines += 'Rust standard library: MIT OR Apache-2.0, Copyright (c) The Rust Project Contributors'
    foreach ($package in $packages | Sort-Object name, version) {
        $name = "$($package.name) $($package.version)"
        $lines += "${name}: $($package.license) $($package.repository)"
        $files = Get-ChildItem (Split-Path $package.manifest_path) -File |
            Where-Object Name -Match '^(licen[sc]e|copying|copyright|notice|unlicense)'
        foreach ($file in $files) {
            $text = ([IO.File]::ReadAllText($file.FullName) -replace "`r", '').Trim()
            if (-not $texts.Contains($text)) { $texts[$text] = @() }
            $texts[$text] += $name
        }
    }
    foreach ($file in Get-ChildItem assets\fonts -Recurse -File | Where-Object Extension -In '.txt', '.md') {
        $texts[([IO.File]::ReadAllText($file.FullName) -replace "`r", '').Trim()] = @("font $($file.Directory.Name)")
    }
    foreach ($text in $texts.Keys) {
        $lines += '', ('=' * 80), (($texts[$text] | Sort-Object -Unique) -join ', '), ('=' * 80), '', $text
    }

    New-Item -ItemType Directory -Force $dist | Out-Null
    Copy-Item "target\$target\release\tweakterm.exe" $dist -Force
    [IO.File]::WriteAllText("$dist\THIRD-PARTY-LICENSES.txt", ($lines -join "`n") + "`n")
    $sums = foreach ($name in 'tweakterm.exe', 'THIRD-PARTY-LICENSES.txt') {
        "$((Get-FileHash "$dist\$name").Hash.ToLower())  $name"
    }
    [IO.File]::WriteAllText("$dist\SHA256SUMS.txt", ($sums -join "`n") + "`n")
    Get-ChildItem $dist | Select-Object Name, Length
} finally {
    Pop-Location
}
