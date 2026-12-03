#requires -Version 7.0
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Path $PSScriptRoot -Parent
$projectName = 'TwitchYapBotInstaller-Rust'
$version = "$repoRoot\src\version.txt"
$versionContents = ([IO.File]::ReadAllText($version)).Trim()
$releaseDir = "$repoRoot\target\release"
Set-Location -LiteralPath $repoRoot
