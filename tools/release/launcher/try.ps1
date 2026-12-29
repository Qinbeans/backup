# Starts the launcher from the archive that package.ps1 has made, with files of its own, and looks
# whether it opens a window and looks for releases. It presses nothing.

$ErrorActionPreference = 'Stop'

$zip = Get-ChildItem "$PSScriptRoot/../../../target/packages-launcher/*-windows-x86_64.zip" | Select-Object -Last 1
$place = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { [IO.Path]::GetTempPath() }
# As awkward as the names of some people's homes, with two umlauts. This file has to stay ASCII for the
# PowerShell that comes with Windows.
$awkward = "J$([char]0xF6)rg M$([char]0xFC)ller " + [guid]::NewGuid().ToString().Substring(0, 8)
$try = Join-Path $place $awkward
Expand-Archive $zip $try
$program = (Get-ChildItem $try -Recurse -Filter backup-launcher.exe).FullName
$usual = $env:LOCALAPPDATA
$env:LOCALAPPDATA = Join-Path $try 'files'
New-Item $env:LOCALAPPDATA -ItemType Directory | Out-Null

$launcher = Start-Process $program -PassThru
# Or it forgets how it has ended.
$null = $launcher.Handle
try {
    foreach ($i in 1..90) {
        Start-Sleep 1
        $log = Get-ChildItem "$env:LOCALAPPDATA/Qinbeans/Backup/logs" -File -ErrorAction Ignore | Get-Content
        $launcher.Refresh()
        if ($launcher.HasExited) { throw "it has ended with $($launcher.ExitCode): $log" }
        $looked = $log -match 'release_(found|failed)'
        if ($looked -and $launcher.MainWindowHandle -ne 0) { break }
    }
    if (-not $looked) { throw "it does not look for releases: $log" }
    if ($launcher.MainWindowHandle -eq 0) { throw "it has no window: $log" }
    Write-Output "$($launcher.MainWindowTitle): $looked"
} finally {
    if (-not $launcher.HasExited) { Stop-Process $launcher }
    $env:LOCALAPPDATA = $usual
}
