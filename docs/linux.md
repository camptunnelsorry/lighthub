# liGhtHUB on Linux

This page covers **Linux only**. Other pages:
[README](../README.md) · 日本語: [linux.ja.md](linux.ja.md) ·
Windows: [windows.md](windows.md)

Verified device: Logitech G PRO X SUPERLIGHT (it self-reports as
"PRO X Wireless"), reached through the LIGHTSPEED USB receiver
(`046d:c547`). Other HID++ mice are untested. liGhtHUB reads and writes the
mouse over HID++ 2.0: battery, DPI, polling rate, button remaps and DPI
shift — all stored on the mouse's onboard memory, so settings survive after
the app closes and on other operating systems. The binary is ~0.55 MB with
zero dependency crates; the resident monitor stays under 1 MB RSS.

## Try it

```sh
liGhtHUB status      # battery, DPI, polling rate, active profile — ~0.1 s
liGhtHUB watch       # live battery + DPI shift + button events (Ctrl-C ends)
```

All commands, flags and output examples: [cli.md](cli.md). Output language
follows `LANG`/`LC_ALL`; `--lang en|ja` overrides per run.

## Build from source

```sh
cargo build --release   # -> target/release/liGhtHUB (no external crates)
```

Rust stable is all it needs (`[dependencies]` is empty).

Prebuilt binaries: see GitHub Releases (`liGhtHUB-<ver>-linux-x86_64.tar.gz`,
built against glibc 2.35 → runs on glibc ≥ 2.35). Arch-based distros:
`packaging/aur/PKGBUILD` builds from source with zero runtime deps.

Windows builds ship since 0.1.10 — see [windows.md](windows.md).

## Device access (udev, one rule)

```sh
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
```

(Running with `sudo` also works as a temporary measure.)

## Optional: KDE panel widget

```sh
cargo build --release
bash install-tray.sh
```

This installs the Plasma 6 applet plus a low-priority user service
(`liGhtHUB monitor 60`). How it works, what the script places where, and how
to add the widget to the panel: [panel.md](panel.md). The first call after
the mouse slept can take a few seconds — the panel numbers refresh within a
second once the device wakes.

What it looks like on the desktop:

![KDE panel showing battery and DPI](../assets/panel_context.png)

Close-up: ![the widget](../assets/widget.png)

## Updating

Dev checkout (what a git clone gives you):

```sh
cd ~/projects/liGhtHUB        # the clone location (if it lives elsewhere, go there)
bash scripts/update.sh        # git pull + cargo build/test + restart the monitor
```

Binary-only install (Release tar.gz, no checkout) — update automatically,
referencing GitHub Releases:

```sh
cd ~/path/to/liGhtHUB-clone   # scripts/ live in the checkout
bash scripts/install-self-update.sh   # one daily check; one-shot, no resident process
```

`self-update.sh` needs only curl + tar. It compares `liGhtHUB --version` with
the latest release tag, downloads the linux-x86_64 asset, swaps the binary
atomically, verifies it, restarts `liGhtHUB-monitor`, and rolls back to the
old binary if the new one misbehaves. It assumes `~/.local/bin/liGhtHUB` — if
your binary lives elsewhere, set `LIGHTHUB_BIN` in the generated `.service`.
Manual check: `~/.local/share/lighthub/self-update.sh --check`; logs:
`journalctl --user -u liGhtHUB-self-update.service`. The udev rule inside the
asset is not re-installed (needs root, rarely changes), and the applet QML is
not part of the asset — update that from a checkout with `bash install-tray.sh`.
Remove the check with `bash scripts/uninstall-self-update.sh`.

## Uninstall (if you do not like it)

```sh
cd ~/projects/liGhtHUB            # your clone
bash uninstall.sh                 # removes the monitor service, applet, drop-in, status files
systemctl --user restart plasma-plasmashell.service   # drops the panel placeholder too
```

The script is safe to re-run. Things you opted into separately are kept —
remove them yourself if needed:

```sh
sudo rm /etc/udev/rules.d/99-liGhtHUB.rules
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
bash scripts/uninstall-self-update.sh    # if you enabled the self-update timer
rm ~/.local/bin/liGhtHUB ~/.local/bin/liGhtHUB.old   # Release-binary installs only
# source builds: deleting the clone folder is enough
```

Or just right-click the widget on the panel → Remove from Panel, to drop only
the widget.

## Troubleshooting

- **cannot open `/dev/hidraw`** → the udev rule is not applied. Check
  `ls -l /dev/hidraw*`, then re-run the two udevadm commands above.
- **mouse not found** → check the receiver is enumerated:
  `lsusb | grep -i 046d`. Bluetooth-only connection (no receiver) is not
  supported, since HID++ traffic does not reach the host that way.
- **first call after the mouse slept takes a few seconds** → normal; the
  device needs to wake up. Retries answer in ~0.1–0.2 s.
- **panel widget shows the glyph but no numbers** → Plasma 6 blocks
  `file://` reads; re-run `bash install-tray.sh` (installs the drop-in).

## Related docs

- All commands: [cli.md](cli.md)
- KDE panel widget details: [panel.md](panel.md)
- Memory/CPU/latency measurements: [benchmarks.md](benchmarks.md)
- Unofficial status & disclaimer: [README](../README.md)

MIT license.
