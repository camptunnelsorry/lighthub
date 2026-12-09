<!-- lang: en / os: windows -->

Japanese: [ja/windows/monitor.md](../../ja/windows/monitor.md)

# The resident monitor (Windows)

## The resident monitor (default: ON)

Since the 0.1.13 addendum the monitor lives inside `liGhtHUB.exe` itself.
Your first device command (`status` etc.) quietly registers the Task
Scheduler task `liGhtHUB-monitor` for the current user (no admin rights) and
starts it. `install-monitor.ps1` is no longer shipped in the zip since 0.1.15
(it was deprecated in 0.1.13, replaced by built-in auto-registration).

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
