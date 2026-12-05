# KDE panel widget (battery + DPI)

Back to [README](../README.md) · Japanese: [panel.ja.md](panel.ja.md) ·
Install script details: [install-linux.md](install-linux.md)

## How it is built (two halves)

```
liGhtHUB monitor 60            Plasma 6 applet
(user service, ~3 MB RSS) ---> status.json ---> (reads the file only)
```

- The **monitor** talks to the mouse: writes a small status JSON every 60 s —
  or instantly when the device pushes a config/link event — keeps a battery
  history (change-only samples, ~12 h), and sends low-battery desktop notices
  (once at 20%, once critical at 10%, edge-triggered, charged-suppressed,
  re-arms at 25%). It spawns `notify-send` only when needed — no extra
  resident process.
- The **applet** never touches the device. It reads that file (15 s refresh,
  pure file I/O) and draws a battery glyph with % (charging bolt while
  charging), the current DPI below it, and in the tooltip: final update time,
  a battery-history sparkline, and the version of the **running monitor**
  (the `ver` field of the status JSON — what you see is what actually runs).

## Install

```sh
cargo build --release
bash install-tray.sh
```

What `install-tray.sh` does:

- copies the applet to `~/.local/share/plasma/plasmoids/com.liGhtHUB.battery/`
- writes the status-file location into the applet config
  (`contents/ui/config.json`; default `$XDG_RUNTIME_DIR/liGhtHUB/status.json`,
  overridable with `LIGHTHUB_STATUS_FILE`)
- enables and starts `liGhtHUB-monitor.service` as a user service
  (`liGhtHUB monitor 60`, auto-starts at login, `Nice=10` low priority)
- installs a `QML_XHR_ALLOW_FILE_READ=1` systemd drop-in for plasmashell —
  Plasma 6 blocks `file://` XHR by default; without this the glyph shows but
  the numbers stay empty

## Add the widget to the panel (once)

1. Right-click the panel → "Edit Mode"
2. "Add Widgets" → search "liGhtHUB battery"
3. Place it near the right end — avoid the very edge, the % text can be clipped

The panel configuration survives logout, so it reappears automatically.

## Removing

`bash uninstall.sh` (from the clone) removes service, applet, drop-in and
status files — see [install-linux.md](install-linux.md#uninstall-if-you-do-not-like-it).
To remove only the widget: right-click it → Remove from Panel.
