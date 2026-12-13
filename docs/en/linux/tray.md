<!-- lang: en / os: linux -->

Japanese: [ja/linux/tray.md](../../ja/linux/tray.md)

# KDE panel widget (tray)

## Optional: KDE panel widget

```sh
cargo build --release
bash install-tray.sh
```

This installs the Plasma 6 applet plus a low-priority user service
(`liGhtHUB monitor 60`). How it works, what the script places where, and how
to add the widget to the panel are covered below. The first call after
the mouse slept can take a few seconds — the panel numbers refresh within a
second once the device wakes.

What it looks like on the desktop:

![KDE panel showing battery and DPI](assets/panel_context.png)

Close-up: ![the widget](assets/widget.png)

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

The applet reads status.json every 5 s and never touches the device. With no
file it shows its waiting state; when the JSON says `"ok": false` the tooltip
carries the reason (for example "device unavailable") and the last update time.
[How the monitor and applet are built](monitor.md) covers which mouse shows up
when two are connected.

CLI-only (no applet): `liGhtHUB monitor on` registers the same user service
itself since 0.1.14, pointing at the running binary — no script needed.
`liGhtHUB monitor status` shows whether it is enabled and running;
`liGhtHUB monitor off` disables it again.

## Add the widget to the panel (once)

1. Right-click the panel → "Edit Mode"
2. "Add Widgets" → search "liGhtHUB battery"
3. Place it near the right end — avoid the very edge, the % text can be clipped

The panel configuration survives logout, so it reappears automatically.

## Removing

`bash uninstall.sh` (from the clone) removes service, applet, drop-in and
status files — see [Install](install.md#uninstall-if-you-do-not-like-it).
To remove only the widget: right-click it → Remove from Panel.
