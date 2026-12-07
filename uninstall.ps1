# Uninstall: remove everything — the monitor (task, running process, state
# files) AND the program itself (the folder containing liGhtHUB.exe).
# Safe to re-run. uninstall.bat passes -NoSelfDelete because that .bat
# removes the folder itself after the key press.
param([switch]$NoSelfDelete)
$ErrorActionPreference = 'SilentlyContinue'
Unregister-ScheduledTask -TaskName 'liGhtHUB-monitor' -Confirm:$false
Unregister-ScheduledTask -TaskName 'liGhtHUB-update' -Confirm:$false
# Task Scheduler sometimes keeps a ghost after Unregister; delete via COM too
$sched = New-Object -ComObject Schedule.Service
$sched.Connect()
foreach ($n in 'liGhtHUB-monitor', 'liGhtHUB-update') { try { $sched.GetFolder('\').DeleteTask($n, 0) | Out-Null } catch {} }
Get-Process -Name liGhtHUB | Stop-Process -Force
$state = Join-Path $env:LOCALAPPDATA 'liGhtHUB'
if (Test-Path $state) { Remove-Item -Recurse -Force $state }
Write-Host 'removed: liGhtHUB-monitor logon task, optional liGhtHUB-update daily check, running monitor, state folder (status.json, battery history, config.toml)'
# the program itself: the folder this script sits in, when it is a real
# install (has the exe) and not a source checkout (has Cargo.toml)
$dir = $PSScriptRoot
if (-not $NoSelfDelete) {
    if ((Test-Path (Join-Path $dir 'liGhtHUB.exe')) -and -not (Test-Path (Join-Path $dir 'Cargo.toml'))) {
        # a running .ps1 cannot delete its own folder reliably; hand the job
        # to a hidden cleanup detached with cwd in %TEMP% (an inherited cwd
        # would lock the folder and Remove-Item fails silently)
        $tmp = Join-Path $env:TEMP 'lighthub-cleanup.ps1'
        @"
Start-Sleep -Seconds 2
Remove-Item -LiteralPath '$dir' -Recurse -Force
Remove-Item -LiteralPath $PSCommandPath -Force
"@ | Set-Content -LiteralPath $tmp
        Start-Process -WindowStyle Hidden powershell -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',$tmp -WorkingDirectory $env:TEMP
        Write-Host "program folder: scheduled to delete in 2 s — $dir"
    } else {
        Write-Host 'program folder: kept (no liGhtHUB.exe here, or this is a source checkout — delete target\release yourself)'
    }
}
