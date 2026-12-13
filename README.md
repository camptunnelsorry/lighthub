# liGhtHUB

**A lightweight, unofficial alternative to Logitech G HUB — for Linux
(Windows build: beta).**

One small command-line tool to read and change DPI, polling rate and onboard
profiles of a HID++ 2.0 gaming mouse, and to keep battery / DPI always visible.
No GUI suite, and no daemon unless you opt in.

Written in Rust with **zero dependencies** (std only):

- one binary: 432,696 bytes on Linux x86_64 (inside a 214,239-byte .tar.gz),
  477,640 on Linux aarch64 (267,709-byte .tar.gz), 418,816 on Windows
  (216,913-byte .zip) — these are the contents of the published v0.1.17 assets; a
  local `scripts/build-release.sh` build gives 432,336 / 477,448, and the Windows
  CI job builds with plain `cargo build --release` rather than the size-tuned recipe
- optional resident monitor: ~2.7 MB RSS (Linux, measured 2026-12-12) / 5.4 MB
  WorkingSet at start
  (Windows, 1 sample; [numbers](docs/en/windows/README.md))
- verified on two devices: **Logitech G PRO X SUPERLIGHT** (Japan: Logicool
  G-PPD-003WL) on Linux and Windows 11, and **Logicool PRO X2 SUPERSTRIKE**
  (HID++ 4.2) on Linux — each on its own LIGHTSPEED USB receiver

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

> **Status (2026-12-10)**: Linux is the main development target. The Windows
> build is treated as a **beta**: its development is paused — releases keep
> shipping the Windows zip, and only reported breakage gets fixed there.

---

## What it does

- `status` in one shot: battery, DPI, polling rate, firmware versions, onboard
  profiles — answers in ~0.1–0.2 s (measured ~14x faster than `solaar show` on
  the same machine, [numbers](docs/en/common/benchmarks.md))
- change DPI (`dpi set 1600`), polling rate (`rate set 1000`), select, edit,
  back up and restore onboard profiles — writes go to the mouse's own flash,
  CRC-checked and read back, so settings survive power cycles with **nothing
  running on the PC**
- `monitor 60`: tiny resident process keeping `status.json` fresh, with
  battery history and low-battery desktop notices (20% / 10%, edge-triggered)
- script-friendly: plain CLI for terminal, cron, SSH; output language follows
  `LANG`, override per run with `--lang en|ja`; stable exit codes

### Positioning (vs. similar tools)

| Service | Form | Windows | Strength | vs liGhtHUB |
|---|---|---|---|---|
| Logitech G HUB (official) | GUI suite | native | full features, macros, RGB | heavy, resident, no CLI |
| Solaar | GUI/CLI | effectively none (Linux-centric) | the Linux standard, battery management | Windows port never landed |
| OpenLogi | GUI+CLI | yes (Rust) | JSON automation API, DPI/SmartShift | ships a GUI, larger footprint |
| Freenapse (Razer) | single EXE | native | ~1 MB, no installer, no resident | Razer only, no Logitech support |
| liGhtHUB | CLI only | yes | ~0.42 MB single binary (Windows) / 0.43 MB (Linux), zero deps, writes to the mouse's own flash | no GUI on Windows (KDE panel widget on Linux), two verified devices |

The closest competitor is **OpenLogi** — having a CLI is no longer the
differentiator, so the pitch is the extreme weightlessness (**no GUI, one
binary, zero dependencies**), CRC-checked flash writes that survive power
cycles with nothing running on the PC, and stable exit codes for
automation. Macros, RGB and button-remapping GUIs are out of scope.
On Linux there is a KDE panel widget showing DPI and battery (`bash
install-tray.sh`); the Windows build deliberately has no tray icon.

## Start here: pick your platform

Docs are split **platform first, then language**. Each platform page is
self-contained and covers install, update, uninstall and troubleshooting for
that platform only — you never have to skip the other platform's parts.

| Platform | English | 日本語 |
| --- | --- | --- |
| **Linux** | [docs/en/linux/README.md](docs/en/linux/README.md) | [docs/ja/linux/README.md](docs/ja/linux/README.md) |
| **Windows** (beta) | [docs/en/windows/README.md](docs/en/windows/README.md) | [docs/ja/windows/README.md](docs/ja/windows/README.md) |

One-line version:

- **Linux**: `git clone` + `cargo build --release`, one udev rule
  (`sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/` + `udevadm` reload), then
  `./target/release/liGhtHUB status`. AUR PKGBUILD in `packaging/aur/`.
- **Windows** (beta): download `liGhtHUB-<tag>-windows-x86_64.zip` from
  [Releases](https://github.com/camptunnelsorry/lighthub/releases) (since
  0.1.10), unzip, run `.\liGhtHUB.exe status` in PowerShell. No admin rights,
  no driver, no udev. Or install with scoop (this repo is also a bucket):
  `scoop bucket add lighthub https://github.com/camptunnelsorry/lighthub` +
  `scoop install lighthub`.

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

With two mice attached, `./target/release/liGhtHUB devices` lists what is
connected and `./target/release/liGhtHUB device <word>` pins one; by default
whichever mouse answers first is the one reported. Details:
[docs/en/common/cli.md](docs/en/common/cli.md)

## Linux and Windows side by side

| | Linux | Windows (beta; development paused) |
| --- | --- | --- |
| CLI: status / dpi / rate / profiles / watch | yes | yes (since 0.1.10) |
| onboard-flash writes (CRC + read back) | yes | yes |
| always-on `monitor` | yes (needs the udev rule) | yes (Task Scheduler logon task) |
| low-battery notice | `notify-send` | toast notification |
| setup step | one udev rule | none (no admin, no driver) |
| KDE panel widget | optional add-on | not available |
| self-update | built-in `update` command (+ optional systemd user timer) | built-in `update` command (+ optional daily task) |
| verified transport | LIGHTSPEED receiver | LIGHTSPEED receiver |
| Bluetooth-direct | untested | untested |

The HID++ 2.0 protocol layer is the same code on both systems; only device
discovery and I/O differ (`/dev/hidraw*` vs SetupAPI + HID API, self-declared
FFI on Windows). Zero dependency crates on both.

## Documentation

| Page | Platform | Contents |
| --- | --- | --- |
| [docs/README.md](docs/README.md) | entry | language index (日本語 / English) |
| [docs/en/linux/README.md](docs/en/linux/README.md) | Linux | build, udev rule, updating, uninstall, troubleshooting |
| [docs/en/windows/README.md](docs/en/windows/README.md) | Windows | zip or build, logon task, updating, uninstall, troubleshooting |
| [docs/en/common/cli.md](docs/en/common/cli.md) | both | full command reference, output language, persistence |
| [docs/en/common/benchmarks.md](docs/en/common/benchmarks.md) | Linux (measured) | comparison vs Solaar / ratbagd / pxmouse / G HUB |

`docs/ja/` carries the same tree in 日本語; each page under `docs/` is one
language and one OS.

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
| where you use it | browser (Chromium only) + optional Bridge | terminal, scripts, cron/SSH, KDE panel (Linux) |
| battery/DPI always visible | while the browser page is open | always (resident service ~2.7 MB) |
| resident cost | nothing resident; while open = browser-tab cost | ~2.7 MB resident, ~0.43 MB binary |
| device breadth | 269 devices / 40+ brands | 2 verified models (G PRO X SUPERLIGHT, PRO X2 SUPERSTRIKE) |
| onboard-flash writes | setup changes | CRC-verified profile/DPI writes, backup/restore/copy |
| license | AGPL-3.0 | MIT (independent implementation) |

Practical combination: OpenMouse (or Solaar) for broad device setup; liGhtHUB
for the always-on readout (KDE panel on Linux) and scripted control of the one
mouse you own.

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
