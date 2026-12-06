# liGhtHUB

**A lightweight, unofficial alternative to Logitech G HUB — for Linux and Windows.**

One small command-line tool to read and change DPI, polling rate and onboard
profiles of a HID++ 2.0 gaming mouse, and to keep battery / DPI always visible.
No GUI suite, and no daemon unless you opt in.

Written in Rust with **zero dependencies** (std only):

- one binary: 594 KB (Linux release) / 440 KB (Windows release zip; the local
  build on this machine is 578 KB — toolchain difference)
- optional resident monitor: ~3 MB RSS (Linux) / 5.4 MB WorkingSet at start
  (Windows, 1 sample; [numbers](docs/install-windows.md))
- verified on one device: **Logitech G PRO X SUPERLIGHT** (Japan: Logicool
  G-PPD-003WL) via its LIGHTSPEED USB receiver, on Linux and on Windows 11

[English](README.md) · **[日本語](README.ja.md)** ·
[Releases](https://github.com/camptunnelsorry/lighthub/releases) ·
[Changelog](CHANGELOG.md)

![build](https://github.com/camptunnelsorry/lighthub/actions/workflows/release.yml/badge.svg)
![license](https://img.shields.io/badge/license-MIT-blue)
![platform](https://img.shields.io/badge/platform-Linux_%26_Windows-lightgrey)

> **Unofficial**: not affiliated with Logitech. Logitech and G HUB are
> trademarks of Logitech. Independent implementation based solely on publicly
> available HID++ 2.0 protocol documentation — no Logitech binaries, assets or
> documents are included.

---

## What it does

- `status` in one shot: battery, DPI, polling rate, firmware versions, onboard
  profiles — answers in ~0.1–0.2 s (measured ~14x faster than `solaar show` on
  the same machine, [numbers](docs/benchmarks.md))
- change DPI (`dpi set 1600`), polling rate (`rate set 1000`), select, edit,
  back up and restore onboard profiles — writes go to the mouse's own flash,
  CRC-checked and read back, so settings survive power cycles with **nothing
  running on the PC**
- `monitor 60`: tiny resident process keeping `status.json` fresh, with
  battery history and low-battery desktop notices (20% / 10%, edge-triggered)
- script-friendly: plain CLI for terminal, cron, SSH; output language follows
  `LANG`, override per run with `--lang en|ja`; stable exit codes

## Quick start

### Linux

```sh
git clone https://github.com/camptunnelsorry/lighthub && cd lighthub
cargo build --release
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
./target/release/liGhtHUB status
```

The udev rule is the only setup step (non-root access to `hidraw`). An AUR
PKGBUILD is provided in `packaging/aur/`. Full guide — updating, uninstall,
troubleshooting: [docs/install-linux.md](docs/install-linux.md).

### Windows

Download `liGhtHUB-<tag>-windows-x86_64.zip` from
[Releases](https://github.com/camptunnelsorry/lighthub/releases) (since 0.1.10),
unzip, and run:

```powershell
.\liGhtHUB.exe status
```

Or build it yourself — the command is the same as on Linux:

```powershell
git clone https://github.com/camptunnelsorry/lighthub && cd lighthub
cargo build --release   # -> target\release\liGhtHUB.exe
```

No admin rights, no driver, no udev. For an always-on monitor (Task Scheduler
logon task), from inside the unzipped folder:

```powershell
powershell -ExecutionPolicy Bypass -File .\install-monitor.ps1
```

Windows marks downloaded files (Zone.Identifier) and the default script policy
can reject `.ps1` files (`UnauthorizedAccess`); the `Bypass` above avoids that,
or clear the marks with `Get-ChildItem | Unblock-File`. Double-clicking
`liGhtHUB.exe` only prints usage and exits (console-app design) — run it in a
terminal as `.\liGhtHUB.exe status`. Remove everything again with
`.\uninstall.ps1`. Full guide: [docs/install-windows.md](docs/install-windows.md).

If the mouse has gone to sleep, a run ends with
`error: no HID++ device response (asleep? nudge the mouse)` — move the mouse
and run again.

<details>
<summary>example output (Linux; on Windows only the node line differs)</summary>

```text
$ ./target/release/liGhtHUB status
# node /dev/hidraw2 (product 0xC547) device-index 1
device: PRO X Wireless
bootloader: BL1 25.01 (build 0018)
component:  00.00 (build 00B6)
firmware: MPM 25.01 (build 0018)
battery: 89% (state: discharging)
DPI: current 1800 (profile default 800)
polling: 1000 Hz (configurable: 1000, 500, 250, 125)
onboard profiles: format 4, count 5, buttons 5, sector 255B
active: sector 1
link: not queryable on this unit (push events only)
led: firmware-driven (no query interface)
```

</details>

## Linux and Windows side by side

| | Linux | Windows |
| --- | --- | --- |
| CLI: status / dpi / rate / profiles / watch | yes | yes (since 0.1.10) |
| onboard-flash writes (CRC + read back) | yes | yes |
| always-on `monitor` | yes (needs the udev rule) | yes (Task Scheduler logon task) |
| low-battery notice | `notify-send` | toast notification |
| setup step | one udev rule | none (no admin, no driver) |
| KDE panel widget | optional add-on | not available |
| self-update | script + systemd timer | built-in `update` command (+ optional daily task) |
| verified transport | LIGHTSPEED receiver | LIGHTSPEED receiver |
| Bluetooth-direct | untested | untested |

The HID++ 2.0 protocol layer is the same code on both systems; only device
discovery and I/O differ (`/dev/hidraw*` vs SetupAPI + HID API, self-declared
FFI on Windows). Zero dependency crates on both.

## KDE panel readout (Linux, optional)

Battery % and current DPI in the Plasma 6 panel, fed by the resident monitor
(< 3 MB). Real screenshot from this machine:

![KDE panel showing battery 95% and DPI 1800](assets/panel_context.png)

Close-up: ![the widget](assets/widget.png)

Design and install: [docs/panel.md](docs/panel.md).

## Documentation

| Page | Platform | Contents |
| --- | --- | --- |
| [docs/install-linux.md](docs/install-linux.md) | Linux | build, udev rule, updating, uninstall, troubleshooting |
| [docs/install-windows.md](docs/install-windows.md) | Windows | zip or build, logon task, updating, uninstall, troubleshooting |
| [docs/cli.md](docs/cli.md) | both | full command reference, output language, persistence |
| [docs/panel.md](docs/panel.md) | Linux | KDE applet + resident monitor design |
| [docs/benchmarks.md](docs/benchmarks.md) | Linux (measured) | comparison vs Solaar / ratbagd / pxmouse / G HUB |

## Limitations

- Tested on one device model. Expect rough edges on others; reports welcome.
- Bluetooth-direct connections untested on both OSes (LIGHTSPEED receiver
  verified on Linux and Windows).
- No macro editor, no lighting control (0x8070 answers error 0x05 to every
  query on the verified device), no host-side button remap (device lacks 0x1B04)
- Lift-off distance and per-axis DPI: not present/accepted by this device

<details>
<summary>How this differs from OpenMouse (complementary, not competing)</summary>

[OpenMouse](https://openmouse.app) (AGPL-3.0) is a browser-based setup tool
with broad device coverage (269 of 787 catalogued devices, 40+ brands;
Chromium/WebHID required). It is neither a dependency nor a copy: no OpenMouse
code is used and neither license affects the other. The two tools serve
different roles:

| | OpenMouse | liGhtHUB |
| --- | --- | --- |
| goal | device setup across many brands | monitoring + CLI automation for one verified device |
| where you use it | browser (Chromium only) + optional Bridge | terminal, scripts, cron/SSH, KDE panel |
| battery/DPI always visible | while the browser page is open | always (resident service ~3 MB) |
| resident cost | nothing resident; while open = browser-tab cost | ~3 MB resident, ~0.4–0.6 MB binary |
| device breadth | 269 devices / 40+ brands | 1 verified model (G PRO X SUPERLIGHT) |
| onboard-flash writes | setup changes | CRC-verified profile/DPI writes, backup/restore/copy |
| license | AGPL-3.0 | MIT (independent implementation) |

Practical combination: OpenMouse (or Solaar) for broad device setup; liGhtHUB
for the always-on panel readout and scripted control of the one mouse you own.

</details>

<details>
<summary>References & acknowledgements (no code reuse; dependency list is empty)</summary>

Protocol and device information (read during development; none of their code is
included — `[dependencies]` in `Cargo.toml` is empty):

- OpenLogi — HID++ feature and model-id tables: <https://openlogi.org/hidpp>
- Linux `hidraw` kernel documentation: <https://docs.kernel.org/hid/hidraw.html>
- `usb.ids` vendor/product database: <http://www.linux-usb.org/usb.ids>

Existing Logitech-on-Linux projects that inspired the design and served as the
comparison points (no code reuse):

- Solaar (GPL-2.0): <https://github.com/pwr-Solaar/Solaar>
- libratbag / ratbagd (MIT): <https://github.com/libratbag/libratbag>
- Piper (GPL-2.0): <https://github.com/libratbag/piper>
- logiops (GPL-3.0): <https://github.com/PixlOne/logiops>
- pxmouse (MIT): <https://github.com/Gianlz/pxmouse>
- OpenMouse (AGPL-3.0; browser-based setup tool, cited as a comparison point) —
  <https://openmouse.app> / <https://github.com/OpenMouse-Project/openmouse>
- device-hub (Windows GPUI app; license in its repo): <https://github.com/pity-zxcv/device-hub>

Thanks to the maintainers of all of them — Linux support for these devices
exists because they did the hard groundwork first. Official product pages:
<https://www.logitech.com> / <https://www.logicool.co.jp/>.

</details>

## Disclaimer

liGhtHUB is an unofficial community project, not affiliated with, sponsored by,
or endorsed by Logitech. Names it prints ("PRO X Wireless", product ID 0xC547)
are what the hardware itself reports. Writes to the mouse's onboard memory
(profiles, DPI stages, button maps) change device state; every write is
CRC-checked and read back, but hardware can still misbehave — and this tool can
be wrong. It comes with ABSOLUTELY NO WARRANTY; use it at your own risk.

## License

[MIT](LICENSE). No Logitech binaries, assets or document text are used — the
protocol layer is an independent implementation written from public
specifications.
