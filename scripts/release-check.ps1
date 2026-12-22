<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:12:32.621895
+ Revised: 	2026/12/22 17:45:12.178112
#>

# The test gate before a release is tagged, run on the commit to release: the CI checks (scripts/ci.sh: formatting,
# Clippy with warnings as errors, the tests, cargo audit), the line and branch coverage gates (scripts/coverage.ps1),
# then the installer, built and tested on this PC. The installer test writes the app's record and shortcuts while it
# runs, and refuses to run while Deizar is installed here. Run it before bumping the version and tagging
# (docs/development.md, Releases).
#   .\scripts\release-check.ps1
#   .\scripts\release-check.ps1 -GitBash <bash.exe>   another Git Bash, for scripts/ci.sh

param(
    [string]$GitBash = 'C:\Program Files\Git\bin\bash.exe'
)

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not (Test-Path -LiteralPath $GitBash -PathType Leaf)) { throw "Git Bash not found at $GitBash; pass -GitBash" }

# The CI checks, the same ones CI runs (the shell's bash, not WSL's).
& $GitBash scripts/ci.sh
if ($LASTEXITCODE -ne 0) { throw 'the CI checks failed (scripts/ci.sh)' }

& "$PSScriptRoot\coverage.ps1"
& "$PSScriptRoot\coverage.ps1" -Branches

# The installer, as the release workflow builds and tests it, on this PC.
cargo build --release --locked -p deizar
if ($LASTEXITCODE -ne 0) { throw 'cargo build --release failed' }
$setup = & "$PSScriptRoot\..\packaging\windows\build-installer.ps1" -Binary 'target\release\deizar.exe' -OutputDir 'target\release-check' | Select-Object -Last 1
if (-not $setup) { throw 'build-installer.ps1 printed no installer' }
& "$PSScriptRoot\..\packaging\windows\test-installer.ps1" -Installer $setup

Write-Host 'Release checks passed. Next: bump the version, update CHANGELOG.md, tag vX.Y.Z and push.'
