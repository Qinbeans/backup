# Puts what a player needs into target/packages/backup-VERSION-windows-x86_64.zip: the game, its
# content, the notes and licences, its debug symbols, for the backtraces in crash reports, and the
# Visual C++ runtime, which not every computer has. Needs Python, for the licences.
# First: cargo build --release

$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$cargo = Get-Content "$root/Cargo.toml" -Raw
if ($cargo -notmatch '(?s)\[workspace\.package\].*?\bversion = "([0-9.]+(?:-rc[0-9]+)?)"') { throw 'no version in Cargo.toml' }
$version = $Matches[1]
$name = "backup-$version-windows-x86_64"
$folder = Join-Path $root "target/$name"
$zip = Join-Path $root "target/packages/$name.zip"

$vswhere = "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe"
$studio = & $vswhere -latest -products * -property installationPath
$runtime = Get-ChildItem "$studio/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT" -Directory |
    Sort-Object { [version]$_.Parent.Parent.Name } | Select-Object -Last 1
if (-not $runtime) { throw 'the Visual C++ runtime was not found in Visual Studio' }

Remove-Item $folder, $zip -Recurse -Force -ErrorAction Ignore
New-Item "$folder/packs", "$root/target/packages" -ItemType Directory -Force | Out-Null
Copy-Item "$root/target/release/backup.exe", "$root/target/release/backup.pdb" $folder
Copy-Item "$root/packs/core" "$folder/packs" -Recurse
foreach ($dll in 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll') {
    Copy-Item (Join-Path $runtime $dll) $folder
}

Copy-Item "$root/tools/release/README.md", "$root/LICENSE", "$root/LICENSE-ART" $folder
$notes = "$root/docs/releases/$version.md"
if (Test-Path $notes) { Copy-Item $notes "$folder/NOTES.md" } else { Write-Warning "there are no notes in $notes" }
# Its paths and what it asks cargo go by where it is started.
Push-Location $root
try {
    python tools/release/licences.py target $folder x86_64-pc-windows-msvc
    if ($LASTEXITCODE) { throw 'the licences could not be written down' }
} finally {
    Pop-Location
}

Compress-Archive $folder $zip
Write-Output $zip
