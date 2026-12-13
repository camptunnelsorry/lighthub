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
`046d:40bd`). `status` / `devices` / `device` / `probe` / `rate` / `dpi` /
`profile show` were all run against it — battery, bootloader and firmware, the
DPI stages and button assignments inside the onboard profiles (5, format 8),
the current and default DPI with the full set of settable values, and the
report rate with its settable values all read. This model has no old `0x2201`
/ `0x8060`, so the same numbers are read through `0x2202` and `0x8061`
instead. `profile set-dpi` writes its DPI stages on this device too. The live
writes `dpi set` / `rate set`, on the other hand, were refused by this device
(measured; the error codes are under "Device quirks" below).

## Commands

| Feature | Command | Notes |
| --- | --- | --- |
| Status (device/FW/battery/DPI/rate) | `liGhtHUB status` | |
| List the mice that are connected | `liGhtHUB devices` | node / product id / device-index / name / battery. They are tried in this order and the first one that answers is used (rows that do not answer are shown too) |
| Choose which mouse to use | `liGhtHUB device <word>` / `device clear` | part of a name, a product id (`c547`) or a node name. Saved, so the resident `monitor` follows the same mouse; `--device <word>` overrides one run only |
| DPI (temporary) | `liGhtHUB dpi set 1600` | Volatile; resets to the onboard profile value after sleep. Only values listed by `dpi list` are accepted. On the HID++ 4.2 model the device refuses the write (see "Device quirks") |
| List settable DPI values | `liGhtHUB dpi list` | On newer models this is hundreds of values (fine steps over a wide range) |
| Polling rate get / list / set | `liGhtHUB rate get` / `rate list` / `set 1000` | Volatile. Values are Hz; what is allowed is per model and `rate list` shows it (older models up to 1000, newer ones up to 8000) |
| List/show onboard profiles | `liGhtHUB profile show` / `profile show 3` / `show-all` | Reads what G HUB wrote, as-is; a number or `active` names the profile, and `backup`/`restore`/`set-dpi` take the same form |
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
read-back; `profile backup` first if unsure. On the PRO X2 SUPERSTRIKE
`profile set-dpi` works even though `dpi set` is refused (measured): writing
1500 into the active sector had `dpi get` answering 1500 before the profile was
selected again, and the mouse ran at that DPI. `rate set` is refused and no
field for the rate was found in the profile either, so that model has no rate
change route yet ("Device quirks" below).

## Device quirks (why some lines read "not queryable")

PRO X SUPERLIGHT (HID++ 4.1, profile format 4):

- link (0x1D4B): not queryable on this unit — link/sleep arrive as push
  events (`listen`)
- LED (0x8070): firmware-driven; every query answers HID++ error 0x05
- host-side button remap (0x1B04): not present on this device
- lift-off distance, per-axis DPI: not present / writes rejected
  (evidence in CHANGELOG.md)

PRO X2 SUPERSTRIKE (HID++ 4.2, profile format 8):

- DPI (0x2201) and report rate (0x8060): this model does not have them. The
  same numbers come from `0x2202` (per-axis DPI, sensor defaults) and
  `0x8061` (125-8000 Hz)
- there is no live write path at all. `0x2202` function 6 (set DPI) answers
  `HID++ error 0x05` for every payload shape tried, and so do functions 7-10.
  `0x8061` has only functions 0-2: function 1 is the supported-rate bitmap,
  function 2 answers the rate per connection index, and function 3 and above
  answer `InvalidFunctionId`, so the report rate cannot be written there
  either. Reading works; the only write path is the onboard profile
- what the profile writes is what the mouse runs on: after
  `profile set-dpi active 800,1200,1600`, `0x2202` function 3 (the live DPI
  list) and function 4 (the per-stage flags) answered three stages, and
  restoring the saved sector brought the original five back. `0x2202`
  function 1 answered `00 05 0F` in both states, so that value is the
  model's capacity, not the number of stages in use
- LED: there is no lighting feature to talk to at all (it is not in `probe`).
  The light is driven by the mouse itself and there is nothing for liGhtHUB
  to control
- the DPI field of profile format 8 runs from byte 4 in five-byte records
  (X, Y, marker), and `profile set-dpi` writes it. The layout was confirmed on
  the device: writing the same stage list back left the sector unchanged, byte
  for byte (the bytes the mouse already held), shortening it to three stages
  made `profile show` answer three stages, and changing the value of stage 1
  moved `dpi get` and the mouse itself at once
- the button table of format 8 (at 0x30) is read-only: no button record has
  been written back to a device, so `profile set-button` is not offered there
- the byte holding the default stage index sits at the same offset in both
  formats, but on this format 8 device that byte does not decide what it runs
  on (measured; see the two-defaults point below)
- `dpi set` and `rate set` were refused by the device (measured): `dpi set`
  answers `HID++ error 0x05 (LogitechInternal)` and `rate set` answers
  `HID++ error 0x02 (InvalidArgument)` for every rate tried, including the one
  already active. This model carries its DPI and report rate inside the onboard
  profile (readable with `profile show`); why the firmware refuses the live
  write is not known. When a write is refused, the CLI also prints a note
  saying the value is read-only on this model
- there are two defaults: the stage index stored at sector offset 0x01
  (measured: 3 = 2400) and what `dpi get` answers (measured: 800, the first
  stage). They disagreed. Rewriting 0x01 to 1 and selecting the profile again
  left `dpi get` at 800 and `profile dpi-index` at 0; only changing a stage's
  value moved them. So the value that decides what the mouse runs on is the
  stage value, not that index. `profile show` prints the sector's value as the
  default stage and, only when it differs from the stage the mouse is on, adds
  a note about the difference. What offset 0x01 is used for is unknown
