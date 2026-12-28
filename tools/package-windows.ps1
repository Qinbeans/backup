# Puts what a player needs into target/backup-windows-x86_64.zip: the game, its content, its
# debug symbols, for the backtraces in crash reports, and the Visual C++ runtime, which not
# every computer has. First: cargo build --release

$ErrorActionPreference = 'Stop'

$root = Split-Path $PSScriptRoot
$name = 'backup-windows-x86_64'
$folder = Join-Path $root "target/$name"
$zip = "$folder.zip"

$vswhere = "${env:ProgramFiles(x86)}/Microsoft Visual Studio/Installer/vswhere.exe"
$studio = & $vswhere -latest -products * -property installationPath
$runtime = Get-ChildItem "$studio/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT" -Directory |
    Sort-Object { [version]$_.Parent.Parent.Name } | Select-Object -Last 1
if (-not $runtime) { throw 'the Visual C++ runtime was not found in Visual Studio' }

Remove-Item $folder, $zip -Recurse -Force -ErrorAction Ignore
New-Item "$folder/packs" -ItemType Directory | Out-Null
Copy-Item "$root/target/release/backup.exe", "$root/target/release/backup.pdb" $folder
Copy-Item "$root/packs/core" "$folder/packs" -Recurse
foreach ($dll in 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll') {
    Copy-Item (Join-Path $runtime $dll) $folder
}
Compress-Archive $folder $zip
Write-Output $zip
