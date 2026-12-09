<!-- lang: en / os: linux -->
# Troubleshooting (Linux)

## Troubleshooting

- **cannot open `/dev/hidraw`** → the udev rule is not applied. Check
  `ls -l /dev/hidraw*`, then re-run the two udevadm commands above.
- **mouse not found** → check the receiver is enumerated:
  `lsusb | grep -i 046d`. Bluetooth-only connection (no receiver) is not
  supported, since HID++ traffic does not reach the host that way.

- **panel widget shows the glyph but no numbers** → Plasma 6 blocks
  `file://` reads; re-run `bash install-tray.sh` (installs the drop-in).

## Related docs

- All commands: [cli.md](cli.md)
- KDE panel widget details: [panel.md](panel.md)
- Memory/CPU/latency measurements: [benchmarks.md](benchmarks.md)
- Unofficial status & disclaimer: [README](../README.md)

MIT license.
