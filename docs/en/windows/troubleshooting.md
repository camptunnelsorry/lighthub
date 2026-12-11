<!-- lang: en / os: windows -->

Japanese: [ja/windows/troubleshooting.md](../../ja/windows/troubleshooting.md)

# Troubleshooting (Windows)

## Nothing launches? (Windows marks downloaded files)

Files unzipped from a downloaded zip keep a zone mark (Zone.Identifier), and
the default PowerShell policy (RemoteSigned) refuses marked unsigned scripts:

```text
File C:\...\uninstall.ps1 cannot be run because it was loaded from the
internet and would not run by all network users
UnauthorizedAccess / about_Execution_Policies
```

Fix — clear the marks, or run with a one-shot policy bypass:

```powershell
Get-ChildItem | Unblock-File                       # clear the mark
powershell -ExecutionPolicy Bypass -File .\uninstall.ps1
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

## Limitations (Windows)

- The KDE panel widget is Linux-only — see
  [the Linux panel widget page](../linux/tray.md).
- Bluetooth-direct connections are untested; only the LIGHTSPEED receiver
  path is verified.

## Related docs

- All commands: [cli.md](../common/cli.md)
- Memory/CPU/latency measurements (Linux measurements): [benchmarks.md](../common/benchmarks.md)
- Unofficial status & disclaimer: [README](../../../README.md)

MIT license.
