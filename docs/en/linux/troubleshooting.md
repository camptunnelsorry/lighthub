<!-- lang: en / os: linux -->

Japanese: [ja/linux/troubleshooting.md](../../ja/linux/troubleshooting.md)

# Troubleshooting (Linux)

- **cannot open `/dev/hidraw`** → the udev rule is not applied. Check
  `ls -l /dev/hidraw*`, then re-run the two udevadm commands above.
- **mouse not found** → check the receiver is enumerated:
  `lsusb | grep -i 046d`. Bluetooth-only connection (no receiver) is not
  supported, since HID++ traffic does not reach the host that way.

- **panel widget shows the glyph but no numbers** → Plasma 6 blocks
  `file://` reads; re-run `bash install-tray.sh` (installs the drop-in).
- **the numbers in the widget never change (stuck at `?` or on an old value)** →
  up to 0.1.17 the applet read status.json once, right after plasmashell
  started. From 0.1.18 it reads every 5 s, so reinstall the applet and restart
  the shell (`bash install-tray.sh` →
  `systemctl --user restart plasma-plasmashell.service`). The applet never
  touches the device, so check the writer side with
  `systemctl --user status liGhtHUB-monitor.service` and
  `cat /run/user/1000/liGhtHUB/status.json`. A failed read also shows up in the
  plasmashell log (`journalctl --user -u plasma-plasmashell.service -n 30`).
- **two mice are connected and the wrong one is shown** → by default whichever
  answers first wins, and that order is not fixed. `liGhtHUB devices` prints the
  candidates with product ids and battery. `liGhtHUB device <word>` pins one;
  the pin is saved, so the resident monitor follows the same mouse after
  `systemctl --user restart liGhtHUB-monitor.service`.
- Sleep/wake behaviour: [FAQ](../common/faq.md)

## Related docs

- All commands: [cli.md](../common/cli.md)
- Panel widget details: [tray.md](tray.md)
- Memory/CPU/latency measurements: [benchmarks.md](../common/benchmarks.md)
- Unofficial status & disclaimer: [README](../../../README.md)

MIT license.
