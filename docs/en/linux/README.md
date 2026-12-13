<!-- lang: en / os: linux -->
# liGhtHUB on Linux

This page covers **Linux only**. Other pages:
[README](../../../README.md) · Japanese: [README.md](../../ja/linux/README.md) ·
Windows: windows.md

Verified device: Logitech G PRO X SUPERLIGHT (it self-reports as
"PRO X Wireless"), reached through the LIGHTSPEED USB receiver
(`046d:c547`). A second device, **Logicool PRO X2 SUPERSTRIKE** (HID++ 4.2,
receiver `046d:c54d`, mouse itself `046d:40bd`), is also verified on Linux;
other models remain untested. liGhtHUB reads and writes the
mouse over HID++ 2.0: battery, DPI, polling rate, button remaps and DPI
shift — all stored on the mouse's onboard memory, so settings survive after
the app closes and on other operating systems. The binary is 0.43 MB
(432,696 bytes in the v0.1.17 archive) with zero dependency crates; the resident
monitor uses about 2.7 MB RSS.

## Try it

```sh
liGhtHUB status      # battery, DPI, polling rate, active profile — ~0.2 s
liGhtHUB watch       # live battery + DPI shift + button events (Ctrl-C ends)
```

All commands, flags and output examples: [cli.md](../common/cli.md). Output language
follows `LANG`/`LC_ALL`; `--lang en|ja` overrides per run.

## Related docs

- All commands: [cli.md](../common/cli.md)
- KDE panel widget details: [tray.md](tray.md)
- Memory/CPU/latency measurements: [benchmarks.md](../common/benchmarks.md)
- Unofficial status & disclaimer: [README](../../../README.md)

MIT license.
