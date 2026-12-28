# Tests, builds and packs the game and the launcher on this computer, and opens both from their
# archives. No workflow does that, so somebody runs it on Windows before a release:
#
#     powershell -ExecutionPolicy Bypass -File tools\check-windows.ps1
#
# It says at the end what has passed and what has failed. Windows open and close by themselves meanwhile.
# What it builds has no addresses in it, so the game is played alone and nobody signs in. It leaves alone
# what belongs to the player, apart from one password for the test, which it removes again.

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot

# What is needed, and where it is to be had.
$missing = @()
function Test-Program($name) { [bool](Get-Command $name -CommandType Application -ErrorAction Ignore) }
if ($env:OS -ne 'Windows_NT') { throw 'this is only for Windows' }
if ((Test-Program 'cargo') -and (Test-Program 'rustc')) {
    # The launcher needs a newer one than the game.
    $null = (Get-Content "$root/launcher/Cargo.toml" -Raw) -match '\brust-version = "([0-9.]+)"'
    $needed = [version]$Matches[1]
    $rust = (& rustc -vV) -join "`n"
    if ($rust -notmatch 'release: ([0-9]+\.[0-9]+)' -or [version]$Matches[1] -lt $needed) {
        $missing += "Rust $needed or newer: rustup update"
    }
    if ($rust -notmatch 'host: x86_64-pc-windows-msvc') {
        $missing += 'Rust for Visual C++: rustup default stable-x86_64-pc-windows-msvc'
    }
} else {
    $missing += 'Rust: https://rustup.rs'
}
if (-not (Test-Program 'git')) { $missing += 'Git, for the engine: https://git-scm.com' }
$vswhere = "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe"
$tools = 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64'
$studio = if (Test-Path $vswhere) { & $vswhere -latest -products * -requires $tools -property installationPath }
if (-not $studio) {
    $missing += 'Visual Studio or its Build Tools, with "Desktop development with C++": https://visualstudio.microsoft.com/downloads'
} elseif (-not (Test-Program 'cmake') -and
    -not (Test-Path "$studio/Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin/cmake.exe")) {
    $missing += 'CMake, for the engine: a part of "Desktop development with C++", or https://cmake.org'
}
# Windows has a python that only opens its shop.
$python = if (Test-Program 'python') { & python -c 'print(3)' }
if ("$python" -ne '3') { $missing += 'Python 3, for the licences in the archives: https://python.org' }
if ($missing) {
    Write-Output 'This is missing:'
    $missing | ForEach-Object { Write-Output "  - $_" }
    exit 1
}

$script:results = [ordered]@{}
# Does something and notes how it went. Without what it comes after, it is left out.
function Step([string]$name, [string]$after, [scriptblock]$what) {
    if ($after -and $script:results[$after] -ne 'passed') {
        $script:results[$name] = "left out, because of: $after"
        return
    }
    Write-Host "`n=== $name ===" -ForegroundColor Cyan
    try {
        & $what | Out-Host
        $script:results[$name] = 'passed'
    } catch {
        Write-Host "$_" -ForegroundColor Red
        $script:results[$name] = "FAILED: $_"
    }
}

function Invoke-Cargo([string]$folder, [string[]]$say) {
    # What it tells is no error, even if somebody writes all of this into a file.
    $ErrorActionPreference = 'Continue'
    Push-Location $folder
    try { & cargo $say } finally { Pop-Location }
    if ($LASTEXITCODE) { throw "cargo $say has ended with $LASTEXITCODE" }
}

$names = 'BACKUP_SERVER', 'BACKUP_ISSUER', 'BACKUP_CLIENT_ID', 'BACKUP_RELEASE_KEY', 'BACKUP_RELEASES',
    'CARGO_PROFILE_RELEASE_DEBUG', 'CARGO_TARGET_DIR', 'LOCALAPPDATA', 'APPDATA'
$usual = @{}
foreach ($name in $names) { $usual[$name] = [Environment]::GetEnvironmentVariable($name) }
$launcher = "$root/launcher"
$files = Join-Path ([IO.Path]::GetTempPath()) "backup-check-$([guid]::NewGuid().ToString().Substring(0, 8))"
$since = Get-Date
try {
    foreach ($name in $names[0..4] + 'CARGO_TARGET_DIR') { [Environment]::SetEnvironmentVariable($name, $null) }
    # Or the backtraces in crash reports miss most of the game's own functions.
    $env:CARGO_PROFILE_RELEASE_DEBUG = 'line-tables-only'
    # Whatever a test should write by mistake does not land in anybody's stash.
    $null = New-Item $files -ItemType Directory
    $env:LOCALAPPDATA = $env:APPDATA = $files

    # As a release, so that the engine is built only once.
    Step 'game: tests' '' { Invoke-Cargo $root 'test', '--release', '--locked' }
    Step 'game: tests that open windows' '' {
        Invoke-Cargo $root 'test', '--release', '--locked', '--test', 'window', '--test', 'scenes', '--', '--ignored'
    }
    Step 'game: build' '' { Invoke-Cargo $root 'build', '--release', '--locked' }
    Step 'game: pack' 'game: build' { & "$root/tools/package-windows.ps1" }
    Step 'game: open it from the archive' 'game: pack' { & "$root/tools/try-windows.ps1" -Window }

    # Among them the Credential Manager, starting a game and talking to it, unpacking, and a folder with
    # spaces and umlauts in its name.
    Step 'launcher: tests' '' { Invoke-Cargo $launcher 'test', '--release', '--locked' }
    Step 'launcher: build' '' { Invoke-Cargo $launcher 'build', '--release', '--locked' }
    Step 'launcher: pack' 'launcher: build' { & "$root/tools/release/launcher/package.ps1" }
    Step 'launcher: open it from the archive' 'launcher: pack' { & "$root/tools/release/launcher/try.ps1" }
} finally {
    foreach ($name in $names) { [Environment]::SetEnvironmentVariable($name, $usual[$name]) }
    Remove-Item $files -Recurse -Force -ErrorAction Ignore
}

Write-Output "`n=== After $([int]((Get-Date) - $since).TotalMinutes) minutes ==="
$script:results.GetEnumerator() | ForEach-Object { Write-Output ('{0,-36} {1}' -f $_.Key, $_.Value) }
Write-Output "The archives are in $root\target\packages and $root\target\packages-launcher"
if (@($script:results.Values) -ne 'passed') {
    Write-Output 'NOT ALL IS WELL'
    exit 1
}
Write-Output 'ALL IS WELL'
