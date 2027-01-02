# Downloads the latest tweakterm, checks it and registers it for "tw" and the Start menu:
#   irm https://raw.githubusercontent.com/SungWoon/tweakterm/main/scripts/install.ps1 | iex
# Works in Windows PowerShell 5.1 too. The block keeps its settings out of the shell it is run in.
& {
    $ErrorActionPreference = 'Stop'
    # Windows PowerShell downloads many times slower while it draws the progress.
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor 'Tls12'
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'tweakterm needs a 64-bit Windows.' }

    $source = 'https://github.com/SungWoon/tweakterm/releases/latest/download'
    $folder = Join-Path ([IO.Path]::GetTempPath()) "tweakterm-$([guid]::NewGuid())"
    New-Item -ItemType Directory $folder | Out-Null
    try {
        $program = Join-Path $folder 'tweakterm.exe'
        $sums = Join-Path $folder 'SHA256SUMS.txt'
        Write-Host 'Downloading tweakterm...'
        Invoke-WebRequest "$source/tweakterm.exe" -OutFile $program -UseBasicParsing
        Invoke-WebRequest "$source/SHA256SUMS.txt" -OutFile $sums -UseBasicParsing
        $expected = (Get-Content $sums | Where-Object { $_ -match '\stweakterm\.exe$' }) -replace '\s.*'
        # Get-FileHash is missing when Windows PowerShell is started from PowerShell 7.
        $hash = [Security.Cryptography.SHA256]::Create().ComputeHash([IO.File]::ReadAllBytes($program))
        if (-not $expected -or [BitConverter]::ToString($hash).Replace('-', '') -ne $expected) {
            throw 'The download does not match its checksum. Nothing was installed.'
        }
        Write-Host 'Installing...'
        $run = Start-Process $program '--register' -Wait -PassThru
        if ($run.ExitCode) { throw "The registration failed with code $($run.ExitCode)." }
        Write-Host 'Done. Press Win+R and type tw, or look for tweakterm in the Start menu.'
    } finally {
        Remove-Item $folder -Recurse -Force -ErrorAction SilentlyContinue
    }
}
