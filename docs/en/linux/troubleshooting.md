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
- Sleep/wake behaviour: [FAQ](../common/faq.md)

## Related docs

- All commands: [cli.md](../common/cli.md)
- Panel widget details: [tray.md](tray.md)
- Memory/CPU/latency measurements: [benchmarks.md](../common/benchmarks.md)
- Unofficial status & disclaimer: [README](../../../README.md)

MIT license.
