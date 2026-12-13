<!-- lang: en / os: windows -->
# liGhtHUB on Windows

> **Beta.** Since 2026-12-10 the Windows build's development is paused:
> newer releases do not carry a Windows zip (the last one that did was
> v0.1.20). Only reported breakage gets fixed here.
> Linux is the main development target.

This page covers **Windows only**. Other pages:
[README](../../../README.md) · Japanese: [README.md](../../ja/windows/README.md) ·
Linux: linux.md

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

## Related docs

- All commands: [cli.md](../common/cli.md)
- Memory/CPU/latency measurements (Linux measurements): [benchmarks.md](../common/benchmarks.md)
- Unofficial status & disclaimer: [README](../../../README.md)

MIT license.
