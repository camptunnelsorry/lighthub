<!-- lang: en / os: windows -->

Japanese: [ja/windows/install.md](../../ja/windows/install.md)

# Install, update, uninstall (Windows)

## Run it (nothing to install)

Download the zip still listed in
[Releases](https://github.com/camptunnelsorry/lighthub/releases)
(`liGhtHUB-<tag>-windows-x86_64.zip`, 0.1.10 through v0.1.20). Newer releases
carry no Windows archive, so for anything newer use the "build from source"
section below. It contains:

| File | What it is |
|---|---|
| `liGhtHUB.exe` | the app (~434.7 KB, zero dependency crates; background app + CLI in one) |
| `uninstall.ps1` / `uninstall.bat` | remove everything (bat = double-click) |

The exe is a **background app**. It runs with no console window: **double-click
the exe** and it silently makes sure the resident monitor (the
`liGhtHUB-monitor` scheduled task — logon autostart plus a 5-minute self-heal)
is registered and running, then exits without printing anything. There are no
taskbar tray icons at all (no DPI or battery-percent glyph): low battery is a
toast notification, and the DPI stage shows on the mouse's own LED.

Type commands in **your own terminal** (PowerShell / cmd.exe). Output comes
back as usual and exit codes reach the shell:

```powershell
.\liGhtHUB.exe status
.\liGhtHUB.exe dpi 800
```

(the leading `.\` is required in PowerShell). The first `status` / `dpi` run
also auto-registers the monitor task, so double-clicking the exe is never
required.

Output language follows `LANG`/`LC_ALL`, falling back to the system UI
language when unset (cmd.exe, scheduled tasks); `--lang en|ja` overrides per
run. All commands and output examples: [cli.md](../common/cli.md).

If the mouse is asleep the run reports
`error: no HID++ device response (asleep? nudge the mouse)` and exits 1
(observed 2026-12-06): move the mouse and retry.

### Or install with scoop (optional)

This repo doubles as a scoop bucket:

```powershell
scoop bucket add lighthub https://github.com/camptunnelsorry/lighthub
scoop install lighthub
liGhtHUB status        # now on PATH
```

The built-in `liGhtHUB update` (next section) updates that copy too. A winget
manifest is staged under `packaging/winget/` in the repo; the package is not
in winget-pkgs yet (winget needs a pull request per release).

## Update

```powershell
.\liGhtHUB.exe update             # latest release -> verify -> swap in place
.\liGhtHUB.exe update --check     # compare versions only
.\liGhtHUB.exe update --install-autoupdate    # optional daily check (06:30, one-shot task)
.\liGhtHUB.exe update --uninstall-autoupdate  # remove that check
```

It compares against the latest GitHub Release, downloads the zip, and the
new exe is verified (`--version`) before replacing the old one; on failure
the `.old` copy is restored, and the monitor task restarts automatically
(`schtasks /Run`). Only OS-bundled tools are used (curl.exe, tar.exe,
schtasks) — no dependencies are added. (Before 0.1.11 the manual recipe was:
replace the exe, `Get-Process liGhtHUB | Stop-Process -Force`, re-run
`install-monitor.ps1`.)

## Uninstall

**Double-click `uninstall.bat`.** It runs `uninstall.ps1` (removes the
`liGhtHUB-monitor` and `liGhtHUB-update` scheduled tasks — including ghost
entries via the Task Scheduler COM API —, stops the running monitor, deletes
`%LOCALAPPDATA%\liGhtHUB`), then — after you press Enter — deletes the whole
folder it sits in. So a resident monitor and the app itself both disappear
(since 0.1.13). Safe to re-run. A `.ps1` alone does not run on double-click
(Notepad opens); a `.bat` does.

Zips from 0.1.10–0.1.12 have no `uninstall.bat`: run
`powershell -ExecutionPolicy Bypass -File .\uninstall.ps1`, then delete the
folder yourself.

## Build from source (instead of the zip)

Install Rust via rustup, then:

```powershell
cargo build --release    # -> target\release\liGhtHUB.exe
```

The published v0.1.20 exe is 434.7 KB with zero dependency crates — CI
builds it with plain `cargo build --release` on GitHub's default Windows
toolchain. The size-tuned nightly recipe was tried for a Windows build once, at
v0.1.18, and came out larger than the plain build (440.3 KB against 426.0 KB),
so it is not used on Windows: it only pays off on Linux.
