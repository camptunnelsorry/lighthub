@echo off
rem liGhtHUB launcher (since the 0.1.13 addendum)
rem Double-click: runs liGhtHUB.exe inside a PowerShell window and keeps the
rem window open, so you can type commands (status, dpi 800, monitor on, ...).
rem It uses powershell -Command (not a .ps1 file), so the "downloaded .ps1 is
rem blocked" problem does not apply here.
rem If no PowerShell is found, a dialog asks whether to install it.
setlocal
title liGhtHUB launcher
set "EXE=%~dp0liGhtHUB.exe"

if not exist "%EXE%" (
    echo ERROR: liGhtHUB.exe was not found in this folder.
    echo Extract the complete zip, then double-click this file again.
    pause
    exit /b 1
)

rem --- find a PowerShell (Windows PowerShell first, then pwsh) ---
set "PS="
if exist "%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" set "PS=%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe"
if not defined PS (where powershell.exe >nul 2>nul && set "PS=powershell.exe")
if not defined PS (where pwsh.exe >nul 2>nul && set "PS=pwsh.exe")
if defined PS goto :run

rem --- no PowerShell at all: ask through a dialog, then offer an install ---
set "VBS=%TEMP%\lighthub-nops.vbs"
>  "%VBS%" echo Set s = CreateObject("WScript.Shell")
>> "%VBS%" echo r = s.Popup("PowerShell is not installed on this PC, so liGhtHUB cannot start here. Install PowerShell now? (Yes runs winget; if winget is missing, the download page opens instead)", 60, "liGhtHUB", vbYesNo + vbQuestion)
>> "%VBS%" echo If r = vbYes Then
>> "%VBS%" echo   On Error Resume Next
>> "%VBS%" echo   rc = s.Run("cmd /c winget install --id Microsoft.PowerShell", 1, True)
>> "%VBS%" echo   If rc = 0 Then WScript.Quit
>> "%VBS%" echo   s.Run "https://aka.ms/powershell"
>> "%VBS%" echo End If
where wscript.exe >nul 2>nul
if errorlevel 1 (
    echo ERROR: PowerShell is not installed on this PC.
    echo Get it from https://aka.ms/powershell
    pause
    exit /b 1
)
start "" /wait wscript "%VBS%"
del "%VBS%" >nul 2>nul
exit /b 1

:run
"%PS%" -NoProfile -ExecutionPolicy Bypass -Command "$e='%EXE%'; Write-Host 'liGhtHUB launcher  -  Enter alone runs status, q quits'; Write-Host 'examples: battery / dpi 800 / profile list / monitor on / monitor off / help'; while ($true) { $l = Read-Host 'command'; if ($l -match '^(q|quit|exit)$') { break }; if ($l -match '^-?h(elp)?$') { & $e --help; continue }; if ($l -eq '') { $l = 'status' }; & $e ($l -split ' ') }"
endlocal
