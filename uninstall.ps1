# Uninstall: remove everything install-monitor.ps1 installed.
# Safe to re-run. The binary itself is reported but kept unless you remove it.
$ErrorActionPreference = 'SilentlyContinue'
Unregister-ScheduledTask -TaskName 'liGhtHUB-monitor' -Confirm:$false
Unregister-ScheduledTask -TaskName 'liGhtHUB-update' -Confirm:$false
Get-Process -Name liGhtHUB | Stop-Process -Force
$state = Join-Path $env:LOCALAPPDATA 'liGhtHUB'
if (Test-Path $state) { Remove-Item -Recurse -Force $state }
Write-Host 'removed: liGhtHUB-monitor logon task, optional liGhtHUB-update daily check, running monitor, status files'
Write-Host
Write-Host 'not removed (remove yourself if you want):'
Write-Host '  binary:   delete the folder containing liGhtHUB.exe (release zip or target\release\)'
