# SPDX-License-Identifier: GPL-3.0-only
# Builds target\release\discify.exe and target\release\Discify-setup.exe.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(\d+\.\d+\.\d+)"').Matches[0].Groups[1].Value
$makensis = (Get-Command makensis -ErrorAction SilentlyContinue).Source
if (-not $makensis) { $makensis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
if (-not (Test-Path $makensis)) { throw 'NSIS is required: https://nsis.sourceforge.io/' }

cargo build --release
if ($LASTEXITCODE) { throw 'cargo build failed' }
& $makensis /V2 "/DVERSION=$version" installer\discify.nsi
if ($LASTEXITCODE) { throw 'makensis failed' }
Write-Host "Built Discify $version"
