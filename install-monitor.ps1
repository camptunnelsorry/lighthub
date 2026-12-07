# DEPRECATED (v0.1.13 addendum): liGhtHUB.exe now registers the resident
# monitor itself — on first run (default ON) or with `liGhtHUB.exe monitor
# on`. Uninstall (uninstall.bat / uninstall.ps1) removes the task and the
# program. This script is kept only for reference / manual re-registration.
#
# Installs the liGhtHUB battery monitor as a per-user logon task.
# The Windows counterpart of the systemd user service: Task Scheduler starts
# "liGhtHUB monitor 60" at each logon for the current user. No service, no
# admin rights needed. Re-running replaces the previous registration.
param([string]$Bin = '')
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $Bin) {
    foreach ($c in @("$here\liGhtHUB.exe", "$here\target\release\liGhtHUB.exe")) {
        if (Test-Path $c) { $Bin = $c; break }
    }
}
if (-not $Bin -or -not (Test-Path $Bin)) {
    Write-Error 'liGhtHUB.exe not found next to this script. Build it first (cargo build --release) or pass -Bin C:\path\to\liGhtHUB.exe'
}
$task = 'liGhtHUB-monitor'
$action  = New-ScheduledTaskAction -Execute $Bin -Argument 'monitor 60' -WorkingDirectory (Split-Path -Parent $Bin)
# Two triggers. (1) Logon: monitor is up at every session start. (2) Once at
# install time, repeating every 5 min forever: the self-heal net. A killed
# monitor is revived within one interval no matter how it died (measured
# 2026-12-07: console window closed -> exit 0xC000013A). Notes from that
# measurement: RestartOnFailure did NOT fire for an externally killed process,
# and a Repetition attached to the LOGON trigger never schedules while the
# session is already running — a separate Once trigger carries the repetition.
# TimeSpan.Zero for the duration serializes as PT0S and is rejected for
# triggers (0x80041318); 9999 days is the practical "no end date".
# MultipleInstances=IgnoreNew keeps exactly one instance across ticks.
$triggerLogon = New-ScheduledTaskTrigger -AtLogOn -User "$env:USERDOMAIN\$env:USERNAME"
$triggerRepeat = New-ScheduledTaskTrigger -Once -At (Get-Date) `
    -RepetitionInterval (New-TimeSpan -Minutes 5) -RepetitionDuration (New-TimeSpan -Days 9999)
$triggers = @($triggerLogon, $triggerRepeat)
# TimeSpan.Zero = no time limit; the default 3-day cap would stop the monitor.
# The loop itself survives device sleep and unplug. uninstall.ps1 unregisters
# the task before killing the process, so a deliberate removal stays removed.
# -Hidden hides ONLY the console window. The 0.1.11 experiment without it made
# the black window closable and one accidental click killed the monitor
# (0xC000013A = STATUS_CONTROL_C_EXIT). Hidden does not hide the process:
# Task Manager > Details still lists liGhtHUB.exe and the task stays visible
# in Task Scheduler.
$settings = New-ScheduledTaskSettingsSet -Hidden -MultipleInstances IgnoreNew -StartWhenAvailable -ExecutionTimeLimit ([TimeSpan]::Zero) -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
Register-ScheduledTask -TaskName $task -Action $action -Trigger $triggers -Settings $settings `
    -Description 'liGhtHUB battery monitor (writes status.json for tools and notifications)' -Force | Out-Null
Start-ScheduledTask -TaskName $task
Start-Sleep -Seconds 5
$status = Join-Path $env:LOCALAPPDATA 'liGhtHUB\status.json'
Write-Host "task:    $task (starts at logon, current user, no admin)"
Write-Host "binary:  $Bin"
if (Test-Path $status) {
    Write-Host "status file: $status (first sample already written)"
} else {
    Write-Host "status file: $status (not written yet: device asleep? wake it and wait one interval)"
}
Write-Host
Write-Host "remove later: double-click uninstall.bat (or run uninstall.ps1)"
