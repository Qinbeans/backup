# Starts the game from the archive that package-windows.ps1 has made: it has to find its pack and know its
# version. With -Window it also opens for a moment and saves a picture, which needs a graphics card.
# It has files of its own meanwhile, and never sees anybody's stash.

param([switch]$Window)
$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$cargo = Get-Content "$root/Cargo.toml" -Raw
if ($cargo -notmatch '(?s)\[workspace\.package\].*?\bversion = "([0-9.]+(?:-rc[0-9]+)?)"') { throw 'no version in Cargo.toml' }
$version = $Matches[1]
$name = "backup-$version-windows-x86_64"
# As awkward as the names of some people's homes, with two umlauts. This file has to stay ASCII for the
# PowerShell that comes with Windows.
$awkward = "J$([char]0xF6)rg M$([char]0xFC)ller " + [guid]::NewGuid().ToString().Substring(0, 8)
$place = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
$try = Join-Path $place $awkward
Expand-Archive "$root/target/packages/$name.zip" $try
$game = Join-Path $try "$name/backup.exe"

$usual = $env:LOCALAPPDATA, $env:APPDATA
$files = Join-Path $try 'files'
$null = New-Item $files -ItemType Directory
$env:LOCALAPPDATA = $env:APPDATA = $files
try {
    # To list the maps that there are, it has to find and read its pack. It says so as an error, which is
    # not to end this.
    $ErrorActionPreference = 'Continue'
    $maps = (& $game --map nowhere 2>&1) -join ' '
    $title = & $game --version
    $ended = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($maps -notmatch 'factory') { throw "it does not find its pack: $maps" }
    if ($ended -or "$title" -notlike "backup $version*") { throw "it says: $title" }
    Write-Output "$title"

    if ($Window) {
        $say = '--windowed --stash everything --start 2,6,0,0 --frames 120 --shot picture.png'
        $running = Start-Process $game $say -WorkingDirectory $try -PassThru
        # Or it forgets how it has ended.
        $null = $running.Handle
        if (-not $running.WaitForExit(120000)) {
            Stop-Process $running
            throw 'it did not close within two minutes'
        }
        $picture = Join-Path $try 'picture.png'
        if ($running.ExitCode) { throw "it has ended with $($running.ExitCode). Its files are in $files" }
        if (-not (Test-Path $picture)) { throw 'it has saved no picture' }
        Write-Output "Look at $picture"
    }
} finally {
    $env:LOCALAPPDATA, $env:APPDATA = $usual
}
