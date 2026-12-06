# Install / update / uninstall (Windows)

Verified device: Logitech G PRO X SUPERLIGHT (it self-reports as
"PRO X Wireless"), reached through the LIGHTSPEED USB receiver
(`046d:c547`). Verified on Windows 11 real hardware 2026-12-06. Other HID++
mice are untested on Windows. The mouse body itself is `046d:c094`; the node
liGhtHUB actually talks to is a receiver HID interface such as

```
\\?\hid#vid_046d&pid_c547&mi_02&col02#8&2134599d&0&0001#{4d1e55b2-f16f-11cf-88cb-001111000030}
```

liGhtHUB finds it on its own. No udev rule, no driver install, no admin
rights: a normal user session can read and write the receiver. Paths
containing `lghubdevice` (virtual devices emulated by other applications) are
never touched.

## Build

Install Rust (rustup), then:

```powershell
cargo build --release    # -> target\release\liGhtHUB.exe
```

Measured at 0.1.10: 578,560 bytes, zero dependency crates. Locally verified
with the `x86_64-pc-windows-gnullvm` toolchain (rustc 1.100.1); release zips
are built by CI on GitHub's default Windows toolchain. Since 0.1.10 each
release tag also attaches `liGhtHUB-<tag>-windows-x86_64.zip` (exe + the two
scripts below); if a release has no zip yet, use the build command above.

## Try it

```powershell
.\liGhtHUB.exe status
```

Output language follows `LANG`/`LC_ALL`, falling back to the system UI
language when unset (cmd.exe, scheduled tasks); `--lang en|ja` overrides per
run. All commands: [cli.md](cli.md).

If the mouse is asleep the run reports
`error: no HID++ device response (asleep? nudge the mouse)` and exits 1
(observed 2026-12-06): move the mouse and retry.

## Keep the monitor running (optional)

```powershell
powershell -ExecutionPolicy Bypass -File .\install-monitor.ps1
```

- Registers a Task Scheduler logon task `liGhtHUB-monitor` for the current
  user running `liGhtHUB monitor 60`. No admin rights needed.
- Binary: `liGhtHUB.exe` next to the script, else `target\release\liGhtHUB.exe`;
  override with `-Bin C:\path\liGhtHUB.exe`.
- Single-instance (a second start is skipped), no execution-time limit.
- Update procedure: replace the binary, stop the running monitor
  (`Get-Process liGhtHUB | Stop-Process -Force`), then re-run the script.
  Re-running replaces the task registration and tries to start it, but the
  task keeps exactly one instance (`IgnoreNew`), so a still-alive old process
  must be stopped first for the switch to take effect. Verified 2026-12-06:
  after that restart, `status.json` reports `ver: 0.1.10`.
- Status file: `%LOCALAPPDATA%\liGhtHUB\status.json` (override with
  `LIGHTHUB_STATUS_FILE`; written via temp file + rename).

Measured resident cost (2026-12-06, single sample ~4 s after start):
WorkingSet 5.42 MB, peak WorkingSet 5.61 MB, CPU 0.02 s. Windows WorkingSet
includes shared pages, so do not compare this figure directly with the Linux
RSS numbers in the README.

Low-battery desktop notices arrive as Windows toasts, sent by spawning
`powershell.exe` once — no new resident process. `notify-test` returned 0
("通知を送信しました") on the verified machine; whether the toast is visible
on your desktop depends on your notification settings.

## Uninstall

```powershell
powershell -ExecutionPolicy Bypass -File .\uninstall.ps1
```

Removes the scheduled task, the running monitor and
`%LOCALAPPDATA%\liGhtHUB`. Safe to re-run. The binary itself is only
reported, never deleted — remove the folder yourself if wanted.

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
- Double-clicking `liGhtHUB.exe` prints the usage text and exits — by design
  for a console app. Run it in a terminal: `.\liGhtHUB.exe status` (PowerShell
  needs the leading `.\`).
- Verified 2026-12-06: the block reproduces on a freshly downloaded copy
  (`UnauthorizedAccess`); after `Unblock-File` / `-ExecutionPolicy Bypass` the
  script exits 0, the task registers and the monitor runs from the Downloads
  folder (`status.json` ver 0.1.10, battery 82).

## Limitations (Windows)

- The KDE panel widget is Linux-only.
- Bluetooth-direct connections are untested; only the LIGHTSPEED receiver path
  is verified.
- The self-update script (`scripts/update.sh`) is Linux-only; on Windows the
  built-in `.\liGhtHUB.exe update` covers the same job: it compares against the
  latest GitHub Release, downloads the zip, verifies the new binary reports the
  expected `--version` before swapping it in at the same path, and restarts the
  monitor task. An optional daily check can be registered with
  `.\liGhtHUB.exe update --install-autoupdate` (around 06:30, one-shot
  scheduled task, no resident process; `--uninstall-autoupdate` removes it).
