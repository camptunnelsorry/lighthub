@echo off
rem liGhtHUB uninstaller - double-click friendly.
rem 1) runs uninstall.ps1 -NoSelfDelete: unregisters liGhtHUB-monitor /
rem    liGhtHUB-update, stops the monitor, deletes %LOCALAPPDATA%\liGhtHUB
rem    (status/history/config). -NoSelfDelete because the .ps1 would schedule
rem    its own folder cleanup; this script does it instead (folder, bat, ps1).
rem 2) after you press a key, schedules a detached cleanup (3 s delay from
rem    %TEMP%) that deletes THIS folder, bat included - a running .bat cannot
rem    delete its own folder directly, hence the detour.
rem Not removed by design: any Defender exclusions you added (admin needed).
setlocal
cd /d "%~dp0"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0uninstall.ps1" -NoSelfDelete
echo.
echo Also deletes this folder (program included): %~dp0
pause
(
echo Start-Sleep -Seconds 3
echo Remove-Item -LiteralPath '%~dp0' -Recurse -Force
echo Remove-Item -LiteralPath $PSCommandPath -Force
) > "%TEMP%\lighthub-cleanup.ps1"
rem /d %TEMP% matters: a child powershell inheriting this folder as cwd
rem would lock it and Remove-Item would silently fail.
start "" /d "%TEMP%" powershell -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "%TEMP%\lighthub-cleanup.ps1"
exit
