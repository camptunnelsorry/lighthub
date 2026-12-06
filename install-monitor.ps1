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
$trigger = New-ScheduledTaskTrigger -AtLogOn -User "$env:USERDOMAIN\$env:USERNAME"
# TimeSpan.Zero = no time limit; the default 3-day cap would stop the monitor.
# IgnoreNew keeps exactly one instance; the loop itself survives device sleep
# and unplug. Restart x3 (1 min apart) covers the measured kill case: a process
# ended from outside (Task Manager / taskkill, exit 0xC000013A) stayed dead
# forever because the only trigger is logon. uninstall.ps1 unregisters the
# task before killing the process, so a deliberate removal stays removed.
# deliberately NOT -Hidden: the task stays visible in Task Scheduler by default
$settings = New-ScheduledTaskSettingsSet -MultipleInstances IgnoreNew -StartWhenAvailable -ExecutionTimeLimit ([TimeSpan]::Zero) -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
Register-ScheduledTask -TaskName $task -Action $action -Trigger $trigger -Settings $settings `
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
Write-Host "remove later: uninstall.ps1"
