# liGhtHUB

Lightweight alternative to Logitech G HUB **for Linux and Windows** — DPI,
polling rate, battery and onboard profiles. Written in Rust with **zero
dependencies** (std only): one ~0.6 MB binary, a resident monitor under
3 MB RSS (Linux), and an optional KDE panel widget.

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

## Try it in 30 seconds

Linux (Windows: [docs/install-windows.md](docs/install-windows.md) — same
build command, no udev step).

```sh
git clone https://github.com/camptunnelsorry/lighthub && cd lighthub
cargo build --release
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
./target/release/liGhtHUB status
```

`status` prints battery, DPI, polling rate and onboard profiles in one shot.
Output language follows `LANG` (override per run with `--lang en|ja`).

<details>
<summary>example output</summary>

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

Optional KDE panel readout (battery % + current DPI, resident helper < 3 MB) —
real screenshot from this machine:

![KDE panel showing battery 95% and DPI 1800](assets/panel_context.png)

Close-up: ![the widget](assets/widget.png)

## Documentation

| Page | Contents |
| --- | --- |
| [docs/install-linux.md](docs/install-linux.md) | build, udev rule, updating, uninstall, troubleshooting |
| [docs/cli.md](docs/cli.md) | full command reference, output language, persistence |
| [docs/install-windows.md](docs/install-windows.md) | Install / update / uninstall (Windows) |
| [docs/panel.md](docs/panel.md) | KDE panel applet + resident monitor design |
| [docs/benchmarks.md](docs/benchmarks.md) | measured comparison vs Solaar / ratbagd / pxmouse / G HUB |

**Windows builds ship since 0.1.10** — the protocol layer carried over
untouched, only device discovery/IO was swapped (SetupAPI + HID API, still
zero dependency crates). Verified on the same single device via the USB
receiver on Windows 11; see [docs/install-windows.md](docs/install-windows.md).
The KDE panel widget stays Linux-only.

## Highlights

- Verified on **Logitech G PRO X SUPERLIGHT** (Japan: Logicool G-PPD-003WL);
  other HID++ 2.0 gaming mice are likely to work but untested
- DPI / polling / onboard profiles — writes to mouse flash are CRC-checked and
  read back, so settings survive power cycles with **nothing running on the PC**
- `monitor 60`: resident status writer (~3 MB RSS, ~0 CPU) with battery
  history and low-battery desktop notices (20% / 10%, edge-triggered)
- KDE Plasma 6 applet reading that status file; tooltips follow the system locale
- `status` answers in ~0.1–0.2 s — measured ~14x faster than `solaar show` on
  the same machine ([numbers](docs/benchmarks.md))

## Limitations

- Windows: CLI + monitor verified on Windows 11 via the USB receiver. The KDE panel widget is Linux-only; Bluetooth-direct connections untested
- No macro editor, no lighting control (0x8070 answers error 0x05 to every
  query on the verified device), no host-side button remap (device lacks 0x1B04)
- Lift-off distance and per-axis DPI: not present/accepted by this device
- Tested on one device model. Expect rough edges on others; reports welcome.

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
| resident cost | nothing resident; while open = browser-tab cost | ~3 MB resident, ~0.6 MB binary |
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
