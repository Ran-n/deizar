<#
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 09:12:32.390966
+ Revised: 	2026/12/22 17:45:12.311902
#>

# Runs the test suite of every crate under coverage and fails when line coverage drops below the gate.
#   .\scripts\coverage.ps1             the line gate, listing each file's uncovered lines
#   .\scripts\coverage.ps1 -Branches   the branch gate instead (needs the nightly toolchain:
#                                      rustup toolchain install nightly --component llvm-tools-preview)
# The line gate is measured with the pinned toolchain only: which lines count as code (closing braces, lines
# ending in ?) changes from one compiler to the next, and nightly is a moving target. release-check.ps1 runs both.
# Needs cargo-llvm-cov (cargo install cargo-llvm-cov; rustup component add llvm-tools-preview).
#
# Raise the gates as coverage grows; never lower them. They start at 0 because deizar has never been measured:
# run this script, then set MinLines (and MinBranches) to the figure it reports, rounded down, before the first
# release. Lines left uncovered on purpose are listed here with the reason, one per line, as they appear.
param([switch]$Branches)
$MinLines = 0
# checked with -Branches only
$MinBranches = 0

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# branch data needs the nightly toolchain; asking for it without one is an error, never a skip
if ($Branches -and -not (rustup toolchain list | Select-String -Quiet '^nightly')) {
    throw 'branch coverage needs the nightly toolchain: rustup toolchain install nightly --component llvm-tools-preview'
}
# RUSTUP_TOOLCHAIN outranks the rust-toolchain.toml pin, for this script only.
# Restored at the end, so a caller (release-check.ps1) builds the release with the pinned toolchain.
$previousToolchain = $env:RUSTUP_TOOLCHAIN
if ($Branches) { $env:RUSTUP_TOOLCHAIN = 'nightly' }
# The nightly cargo puts every dependency in a folder of its own, which makes rustc's command line
# longer than Windows allows. Cargo then passes the arguments in a file, where cargo-llvm-cov's
# wrapper can't see the crate's name, so it instruments nothing and the report can't be read
# ("no coverage data found"). This asks cargo for the layout the pinned toolchain uses.
$layoutOptOut = '__CARGO_TEMPORARY_BUILD_DIR_NEW_LAYOUT_OPT_OUT'
$previousLayout = [Environment]::GetEnvironmentVariable($layoutOptOut)
# Each mode builds in a folder of its own: the report reads every test exe it finds, so one left by
# the other mode's toolchain (a run that failed halfway, for example) would be counted too.
$coverageDir = Join-Path $root $(if ($Branches) { 'target\llvm-cov-branches' } else { 'target\llvm-cov-target' })
$previousCoverageDir = $env:CARGO_LLVM_COV_TARGET_DIR
[Environment]::SetEnvironmentVariable($layoutOptOut, '1')
$env:CARGO_LLVM_COV_TARGET_DIR = $coverageDir
try {
    # @(...) keeps it an array: an if expression unwraps a one-item array into a string, which
    # splatting would then pass one character at a time
    $flags = @(if ($Branches) { '--branch' })

    # A file reported with more executable lines than it has means the coverage build kept stale
    # instrumented code from an earlier build, and the numbers mix two versions of the source.
    function Find-StaleFile {
        $summary = cargo llvm-cov report @flags --json --summary-only | ConvertFrom-Json
        if ($LASTEXITCODE -ne 0) { throw 'could not read the coverage report' }
        foreach ($file in $summary.data[0].files) {
            $physical = @(Get-Content -LiteralPath $file.filename).Count
            if ($file.summary.lines.count -gt $physical) {
                return "$($file.filename) reports $($file.summary.lines.count) executable lines but has $physical"
            }
        }
        return $null
    }

    foreach ($attempt in 1, 2) {
        # every crate's tests (--workspace), not only the app's, the default member
        cargo llvm-cov @flags --no-report --workspace
        if ($LASTEXITCODE -ne 0) { throw 'tests failed' }
        $stale = Find-StaleFile
        if (-not $stale) { break }
        if ($attempt -eq 2) { throw "coverage data is still inconsistent after a clean build: $stale" }
        Write-Warning "stale coverage build ($stale); cleaning it and measuring again"
        cargo llvm-cov clean
        if ($LASTEXITCODE -ne 0) { throw 'cargo llvm-cov clean failed' }
    }

    $lineGate = @(if (-not $Branches) { '--show-missing-lines', '--fail-under-lines', $MinLines })
    cargo llvm-cov report @flags @lineGate
    if ($LASTEXITCODE -ne 0) { throw $(if ($Branches) { 'could not read the coverage report' } else { "line coverage is under $MinLines %" }) }

    # cargo-llvm-cov can only fail on lines, functions and regions, so the branch total is read here
    if ($Branches) {
        $summary = cargo llvm-cov report @flags --json --summary-only | ConvertFrom-Json
        if ($LASTEXITCODE -ne 0) { throw 'could not read the branch coverage' }
        $branchPercent = [math]::Round($summary.data[0].totals.branches.percent, 2)
        if ($branchPercent -lt $MinBranches) { throw "branch coverage is $branchPercent %, under the gate of $MinBranches %" }
        Write-Host "branch coverage $branchPercent % (gate $MinBranches %)"
    }
} finally {
    $env:RUSTUP_TOOLCHAIN = $previousToolchain
    [Environment]::SetEnvironmentVariable($layoutOptOut, $previousLayout)
    $env:CARGO_LLVM_COV_TARGET_DIR = $previousCoverageDir
}
