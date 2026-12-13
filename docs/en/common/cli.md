<!-- lang: en / os: common -->
# CLI reference

Back to [README](../../../README.md) · Japanese: [cli.md](../../ja/common/cli.md) ·
Install/updates: [linux.md](../README.md)

Verified device: **Logitech G PRO X SUPERLIGHT** (the global product name).
In Japan the same mouse is sold by **Logicool** (Logitech's Japanese brand)
as "PRO X SUPERLIGHT ワイヤレス ゲーミングマウス", model G-PPD-003WL.
The mouse self-reports the internal codename "PRO X Wireless" via the HID++
`deviceName` feature (usb.ids lists the mouse itself, `046d:c094`, under that
same name); its LIGHTSPEED receiver enumerates as `046d:c547`. Other HID++
mice are likely to work, but the only devices tested on real hardware are the
two below.

Verified on real hardware: status, battery, DPI read; all 5 onboard profiles
match CRC-16/CCITT-FALSE; DPI-stage write → read-back match; profile
enable/switch/restore; DPI auto-restore after power cycle. Test environment:
CachyOS, kernel 7.3, Wayland.

A second device tested on real hardware (2026-12-13): **Logicool PRO X2
SUPERSTRIKE** (HID++ **4.2**; LIGHTSPEED receiver `046d:c54d`, mouse itself
`046d:40bd`). `status` / `devices` / `device` / `probe` were all run against it —
battery, bootloader and firmware, and the onboard profiles (5, format 8) all
read. Its DPI and report rate are not read yet and show as "not reported".

## Commands

| Feature | Command | Notes |
| --- | --- | --- |
| Status (device/FW/battery/DPI/rate) | `liGhtHUB status` | |
| List the mice that are connected | `liGhtHUB devices` | node / product id / device-index / name / battery. They are tried in this order and the first one that answers is used (rows that do not answer are shown too) |
| Choose which mouse to use | `liGhtHUB device <word>` / `device clear` | part of a name, a product id (`c547`) or a node name. Saved, so the resident `monitor` follows the same mouse; `--device <word>` overrides one run only |
| DPI (temporary) | `liGhtHUB dpi set 1600` | Volatile; resets to the onboard profile value after sleep |
| List settable DPI values | `liGhtHUB dpi list` | |
| Polling rate get/set | `liGhtHUB rate get` / `set 1000` | Volatile |
| List/show onboard profiles | `liGhtHUB profile show / show-all` | Reads what G HUB wrote, as-is |
| Persist DPI stages | `liGhtHUB profile set-dpi active 400,800,1600` | Written to mouse flash, read-back verified + CRC |
| Default DPI stage | `liGhtHUB profile set-default active 1` | |
| Current DPI stage | `liGhtHUB profile dpi-index` | |
| Button remap | `liGhtHUB profile set-button active 3 none` | e.g. disable back button |
| Switch/enable profiles | `liGhtHUB profile select 2` / `enable` / `disable` | |
| Backup / restore a profile | `liGhtHUB profile backup 2 backup.hex` / `restore` | |
| Copy onboard profile | `liGhtHUB profile copy 1 2` | Read-back verified (exercised on real hardware) |
| Continuous monitor | `liGhtHUB watch 5` | Lightweight resident monitor |
| Write status JSON | `liGhtHUB monitor 60` | For the KDE panel applet; keeps battery history and reacts to device pushes (manual runs without an argument default to 30 s) |
| Autostart the monitor | `liGhtHUB monitor on\|off\|status` | Toggles the resident monitor's autostart: the Windows logon task, or a systemd user service on Linux (`on` registers the unit when none exists, since 0.1.14). `status` reports the setting plus what the service manager actually does |
| Battery history graph | (part of `monitor`) | Change-only samples, ~12 h at 60 s; drawn in the applet tooltip |
| Low-battery desktop notice | (part of `monitor`) | Once at 20%, once critical at 10%; edge-triggered, charged-suppressed, re-arms at 25%. Sent via `notify-send` (Linux) or a Windows toast — one-shot spawn, no extra resident process |
| Measure report rate | `liGhtHUB ratemeter 5` | Counts the reports actually on the wire; shows the device setting too |
| Device push events | `liGhtHUB listen 30` | configChange / link / sleep notifications |
| Button spy events | `liGhtHUB buttons 10` | MouseButtonSpy 0x8110 (count read verified; pushes device-dependent) |
| Notification path check | `liGhtHUB notify-test` | sends one test desktop notification |
| Self-update (Windows) | `liGhtHUB update [--check]` | compares with the latest GitHub Release and swaps the binary in place (monitor task restarts); `--install-autoupdate` / `--uninstall-autoupdate` manage an optional daily check |
| Raw HID++ request | `liGhtHUB raw 2201 2` | Debug; `--idx N` selects the device |
| HID++ feature table | `liGhtHUB probe` | |
| Version | `liGhtHUB --version` / `-V` | |

## When more than one mouse is connected

One process handles one device (the status JSON holds one device too). With two
mice attached:

1. By default the receiver nodes that can speak HID++ are tried in the order the
   operating system lists them, and **the first one that answers** is used. A
   sleeping mouse does not answer, so the other one takes its place, and the
   panel follows whichever answers first
2. Pin one: `liGhtHUB device <word>`. It is saved, so later runs, the resident
   `monitor` and therefore the panel applet all follow that same mouse.
   `liGhtHUB device clear` removes the pin and returns to the rule above
3. Override one run only: `liGhtHUB --device <word> status`

`<word>` may be part of a device name (`x2`), a product id (`c547`) or a node
name (`hidraw10`); `liGhtHUB devices` prints the candidates. `device-index` is
how a receiver tells several mice apart — it is always 1 for one mouse per
receiver.

Settings (`monitor on|off` and `device`) live in `~/.config/liGhtHUB/config.toml`
on Linux and `%LOCALAPPDATA%\liGhtHUB\config.toml` on Windows.

## Output language

Output follows `LANG`/`LC_ALL` (ja → Japanese, anything else → English);
`--lang en|ja` overrides per run. The two languages never mix inside one run.
The panel applet tooltips follow the system locale the same way.
On Windows, when no locale variable is set (cmd.exe, scheduled tasks), the
installed system UI language is used instead.

`--peak-rss` prints the process peak resident set at exit: VmHWM on Linux,
PeakWorkingSetSize on Windows (labeled under its own name; for benchmarking).

## Button symbols

`profile set-button` rewrites what is inside the onboard profile. Symbols such
as `back`, `copy`, `volume_up`, `left_click`, `key:<hex>`, `none` are
accepted; `profile show` prints the current assignments. Mouse actions,
media, volume and scrolling are self-contained on the mouse; key codes work
only while connected to a PC that receives the key.

## Persistence note

`dpi set` / `rate set` are volatile (device-side until sleep). To persist DPI
surviving reboots and power cycles, write the **onboard profile** instead
(`profile set-dpi` + `profile set-default`) — the mouse reloads it on power-up,
so no software needs to run on the PC at all. Writes are always verified by
read-back; `profile backup` first if unsure.

## Device quirks (why some lines read "not queryable")

- link (0x1D4B): not queryable on this unit — link/sleep arrive as push
  events (`listen`)
- LED (0x8070): firmware-driven; every query answers HID++ error 0x05
- host-side button remap (0x1B04): not present on this device
- lift-off distance, per-axis DPI: not present / writes rejected
  (evidence in CHANGELOG.md)
