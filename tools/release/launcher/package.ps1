# Puts the launcher for Windows into target/packages-launcher/backup-launcher-VERSION-windows-x86_64.zip,
# with its licences. Needs Python, for those. First, in launcher: cargo build --release --locked

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path "$PSScriptRoot/../../..").Path
$cargo = Get-Content "$root/launcher/Cargo.toml" -Raw
if ($cargo -notmatch '(?s)\[package\].*?\nversion = "([0-9.]+)"') { throw 'no version in launcher/Cargo.toml' }
$name = "backup-launcher-$($Matches[1])-windows-x86_64"
$folder = Join-Path $root "target/$name"
$zip = Join-Path $root "target/packages-launcher/$name.zip"
$program = "$root/launcher/target/release/backup-launcher.exe"

# Not every computer has the Visual C++ runtime, so it has to be a part of the program.
$bytes = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($program))
if ($bytes -match '(?i)(vcruntime|msvcp)140\w*\.dll') { throw "the launcher needs $($Matches[0])" }

Remove-Item $folder, $zip -Recurse -Force -ErrorAction Ignore
New-Item $folder, "$root/target/packages-launcher" -ItemType Directory -Force | Out-Null
Copy-Item $program, "$PSScriptRoot/README.md", "$root/LICENSE", "$root/LICENSE-ART" $folder
# Its paths and what it asks cargo go by where it is started.
Push-Location $root
try {
    python tools/release/licences.py --launcher launcher/target $folder x86_64-pc-windows-msvc
    if ($LASTEXITCODE) { throw 'the licences could not be written down' }
} finally {
    Pop-Location
}

Compress-Archive $folder $zip
Write-Output $zip
