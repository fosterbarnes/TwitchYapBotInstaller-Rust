#requires -Version 7.0
param([Alias('h')][switch]$Help)
$ErrorActionPreference = 'Stop'
if ($Help) { Write-Host 'build.ps1: build the bundled apps, stage them, then build the installer'; return }
. "$PSScriptRoot\scriptHelper.ps1"
Set-Location -LiteralPath $repoRoot

# The installer embeds the staged exes at compile time, and the in-app updater downloads
# the same staged files from GitHub, so they must be built and staged before the installer.
$staging = @(
    @{ Exe = 'TwitchYapBot.exe'; Destinations = @("$repoRoot\TwitchYapBot.exe", "$repoRoot\resources\runner\TwitchYapBot.exe") }
    @{ Exe = 'YapBotUpdater.exe'; Destinations = @("$repoRoot\resources\updater\YapBotUpdater.exe") }
    @{ Exe = 'YapBotTray.exe'; Destinations = @("$repoRoot\resources\binaries\YapBotTray.exe") }
)

Write-Host '== 1/3: Building TwitchYapBot, YapBotUpdater, YapBotTray ==' -ForegroundColor Yellow
& cargo build --release --bin TwitchYapBot --bin YapBotUpdater --bin YapBotTray
if ($LASTEXITCODE) { throw "cargo build of bundled apps failed (exit $LASTEXITCODE)" }

Write-Host '== 2/3: Staging for the installer ==' -ForegroundColor Yellow
foreach ($item in $staging) {
    foreach ($dest in $item.Destinations) {
        Copy-Item -LiteralPath "$releaseDir\$($item.Exe)" -Destination $dest -Force
        Write-Host "Staged $($item.Exe) -> $dest"
    }
}

Write-Host '== 3/3: Building YapBotInstaller ==' -ForegroundColor Yellow
& cargo build --release --bin YapBotInstaller
if ($LASTEXITCODE) { throw "cargo build of YapBotInstaller failed (exit $LASTEXITCODE)" }

$installer = "$repoRoot\Yap Bot Installer v$versionContents.exe"
Copy-Item -LiteralPath "$releaseDir\YapBotInstaller.exe" -Destination $installer -Force
Write-Host "Staged YapBotInstaller.exe -> $installer"
