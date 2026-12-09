<!-- lang: en / os: windows -->

Japanese: [ja/windows/install.md](../../ja/windows/install.md)

# Install, update, uninstall (Windows)

## Run it (nothing to install)

Download the zip from
[Releases](https://github.com/camptunnelsorry/lighthub/releases)
(`liGhtHUB-<tag>-windows-x86_64.zip`, since 0.1.10). It contains:

| File | What it is |
|---|---|
| `liGhtHUB.exe` | the app (~0.44 MB, zero dependency crates) |
| `launch.bat` | double-click launcher: hands the exe to PowerShell (asks to install PowerShell if none is found; since the 0.1.13 addendum) |
| `install-monitor.ps1` | old registration script (deprecated, not needed since the 0.1.13 addendum) |
| `uninstall.ps1` / `uninstall.bat` | remove everything (bat = double-click) |

Open PowerShell in the unzipped folder and run:

```powershell
.\liGhtHUB.exe status
```

(the leading `.\` is required in PowerShell). For a double-click workflow, **double-click
`launch.bat`**: it opens a kept-open PowerShell window and hands your commands
to the exe (Enter alone runs `status`, type e.g. `dpi 800`, `q` quits). If no
PowerShell is found, a dialog asks whether to install it (winget first,
otherwise the download page opens). Double-clicking `liGhtHUB.exe` itself
still prints the usage text and exits — normal for a console app, not a crash.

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

Measured locally: 578,560 bytes, zero dependency crates
(`x86_64-pc-windows-gnullvm` toolchain, rustc 1.100.1); release zips are
built by CI on GitHub's default Windows toolchain (439,808 bytes at 0.1.10).
