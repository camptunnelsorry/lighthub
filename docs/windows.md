# liGhtHUB on Windows

This page covers **Windows only**. Other pages:
[README](../README.md) · 日本語: [windows.ja.md](windows.ja.md) ·
Linux: [linux.md](linux.md)

Everything here was measured on Windows 11 (build 26300) real hardware on
2026-12-06 with a Logitech G PRO X SUPERLIGHT (it self-reports as
"PRO X Wireless"), reached through the LIGHTSPEED USB receiver
(`046d:c547`). Other HID++ mice are untested on Windows. The mouse body
itself is `046d:c094`; the node liGhtHUB actually talks to is a receiver HID
interface such as

```
\\?\hid#vid_046d&pid_c547&mi_02&col02#8&2134599d&0&0001#{4d1e55b2-f16f-11cf-88cb-001111000030}
```

liGhtHUB finds it on its own. No udev rule, no driver install, no admin
rights: a normal user session can read and write the receiver. Paths
containing `lghubdevice` (virtual devices emulated by other applications) are
never touched.

## What works on Windows

- `status`, `battery`, `dpi get/set`, `rate`, `profile show/select`,
  `profile buttons/copy`, `buttons`, `listen`, `raw`
- `monitor` — battery monitor with low-battery **toasts** (no extra service)
- `update` — self-update from GitHub Releases (since 0.1.11)
- the monitor is **resident ON by default** (no registration script needed,
  since the 0.1.13 addendum); toggle with `.\liGhtHUB.exe monitor off|on`
- not on Windows: the KDE panel widget (Linux only), `scripts/update.sh`
  (the built-in `liGhtHUB update` does the same job)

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
run. All commands and output examples: [cli.md](cli.md).

If the mouse is asleep the run reports
`error: no HID++ device response (asleep? nudge the mouse)` and exits 1
(observed 2026-12-06): move the mouse and retry.

## The resident monitor (default: ON)

Since the 0.1.13 addendum the monitor lives inside `liGhtHUB.exe` itself.
Your first device command (`status` etc.) quietly registers the Task
Scheduler task `liGhtHUB-monitor` for the current user (no admin rights) and
starts it. `install-monitor.ps1` is no longer needed.

```powershell
.\liGhtHUB.exe monitor status   # show ON/OFF and registration state
.\liGhtHUB.exe monitor off      # stop the resident run + disable the task
.\liGhtHUB.exe monitor on       # re-register and start now
```

- The switch is stored as `monitor = on|off` in
  `%LOCALAPPDATA%\liGhtHUB\config.toml`. **No key = ON (default)**; once set
  to `off`, later first runs do not auto-register.
- Triggers: logon **and** every 5 minutes (where group policy blocks the
  logon trigger the registration falls back to the 5-minute repetition, so
  startup is at worst 5 minutes after logon). An accidental kill or crash
  self-heals within 5 minutes (measured: killed at 20:06, back at 20:10).
- The run window stays hidden; the `liGhtHUB.exe` process itself is always
  visible in Task Manager (Details tab). To inspect the task:
  `schtasks /query /tn liGhtHUB-monitor /v /fo LIST`, or Task Scheduler
  (`taskschd.msc`) → Task Scheduler Library → `liGhtHUB-monitor`.
- Single instance (a second start is skipped — by design), no
  execution-time limit.
- Status file: `%LOCALAPPDATA%\liGhtHUB\status.json` (override with
  `LIGHTHUB_STATUS_FILE`; written via temp file + rename, so partial reads
  cannot happen).
- Low-battery notices arrive as Windows toasts, sent by spawning
  `powershell.exe` once — no new resident process. `notify-test` returned 0
  ("通知を送信しました") on the verified machine; whether the toast is
  visible depends on your notification settings.

Measured resident cost (2026-12-06, single sample ~4 s after start):
WorkingSet 5.42 MB, peak WorkingSet 5.61 MB, CPU 0.02 s. Windows WorkingSet
includes shared pages, so do not compare this figure directly with the Linux
RSS numbers in the README.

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

## Nothing launches? (Windows marks downloaded files)

Files unzipped from a downloaded zip keep a zone mark (Zone.Identifier), and
the default PowerShell policy (RemoteSigned) refuses marked unsigned scripts:

```text
File C:\...\install-monitor.ps1 cannot be run because it was loaded from the
internet and would not run by all network users
UnauthorizedAccess / about_Execution_Policies
```

Fix — clear the marks, or run with a one-shot policy bypass:

```powershell
Get-ChildItem | Unblock-File                       # clear the mark
powershell -ExecutionPolicy Bypass -File .\install-monitor.ps1
```

- `liGhtHUB.exe` itself is not affected by script policy. If SmartScreen shows
  "Windows protected your PC", choose More info → Run anyway, or right-click
  the file → Properties → Unblock.
- Verified 2026-12-06: the block reproduces on a freshly downloaded copy
  (`UnauthorizedAccess`); after `Unblock-File` / `-ExecutionPolicy Bypass` the
  script exits 0, the task registers and the monitor runs from the Downloads
  folder (`status.json` ver 0.1.10, battery 82).
- If the monitor "starts then disappears": that was 0.1.11 (closing the
  console window killed the task; three restarts exhausted → stopped). Fixed
  in 0.1.12 (hidden window + 5-minute re-fire). Check
  `Get-ScheduledTaskInfo -TaskName liGhtHUB-monitor` — `NextRunTime` must not
  be empty for self-healing to be active.

## Build from source (instead of the zip)

Install Rust via rustup, then:

```powershell
cargo build --release    # -> target\release\liGhtHUB.exe
```

Measured locally: 578,560 bytes, zero dependency crates
(`x86_64-pc-windows-gnullvm` toolchain, rustc 1.100.1); release zips are
built by CI on GitHub's default Windows toolchain (439,808 bytes at 0.1.10).

## Limitations (Windows)

- The KDE panel widget is Linux-only — see [linux.md](linux.md) and
  [panel.md](panel.md).
- Bluetooth-direct connections are untested; only the LIGHTSPEED receiver
  path is verified.

## Related docs

- All commands: [cli.md](cli.md)
- Memory/CPU/latency measurements (Linux measurements): [benchmarks.md](benchmarks.md)
- Unofficial status & disclaimer: [README](../README.md)

MIT license.
