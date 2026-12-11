<!-- lang: en / os: linux -->

Japanese: [ja/linux/install.md](../../ja/linux/install.md)

# Install, update, uninstall (Linux)

## Build from source

```sh
cargo build --release   # -> target/release/liGhtHUB (no external crates)
```

Rust stable is all it needs (`[dependencies]` is empty).

Prebuilt binaries: see GitHub Releases. Two Linux archives are published:

- `liGhtHUB-<ver>-linux-x86_64.tar.gz` — built against glibc 2.35, so it runs
  on glibc ≥ 2.35.
- `liGhtHUB-<ver>-linux-aarch64.tar.gz` — a static musl build for 64-bit ARM
  (Raspberry Pi OS arm64 and similar); nothing to install alongside it.

Both contain `liGhtHUB` and `99-liGhtHUB.rules`. Arch-based distros:
`packaging/aur/PKGBUILD` builds from source with zero runtime deps.

Windows builds ship since 0.1.10 — see windows.md.

## Device access (udev, one rule)

```sh
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
```

(Running with `sudo` also works as a temporary measure.)

## Updating

Dev checkout (what a git clone gives you):

```sh
cd ~/projects/liGhtHUB        # the clone location (if it lives elsewhere, go there)
bash scripts/update.sh        # git pull + cargo build/test + restart the monitor
```

Binary-only install (Release tar.gz, no checkout) — the built-in updater,
same flow as Windows (since 0.1.14):

```sh
liGhtHUB update             # latest release -> verify -> swap in place
liGhtHUB update --check     # compare versions only
liGhtHUB update --install-autoupdate    # optional daily check: a systemd user
                                        # timer around 06:30 (one-shot, no resident process)
liGhtHUB update --uninstall-autoupdate  # remove that timer
```

Only curl + tar are used. It compares `liGhtHUB --version` with the latest
release tag, downloads the asset for the machine's own architecture
(`linux-x86_64` or `linux-aarch64`), verifies the new binary
(`--version`) before replacing anything, and restarts `liGhtHUB-monitor` if
that user service is active. The binary being replaced is the one the command
was run from — if a package manager (AUR) owns the installed copy, update
through it instead. The udev rule inside the asset is not re-installed (needs
root, rarely changes), and the applet QML is not part of the asset — update
that from a checkout with `bash install-tray.sh`.

Script-based alternative that predates the built-in updater (it targets
`~/.local/bin/liGhtHUB`, override with `LIGHTHUB_BIN`):

```sh
cd ~/path/to/liGhtHUB-clone   # scripts/ live in the checkout
bash scripts/install-self-update.sh   # one daily check; one-shot, no resident process
```

Manual check: `~/.local/share/lighthub/self-update.sh --check`; logs:
`journalctl --user -u liGhtHUB-self-update.service`.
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
bash scripts/uninstall-self-update.sh    # if you enabled the script-based timer
liGhtHUB update --uninstall-autoupdate   # if you enabled the built-in daily check
rm ~/.local/bin/liGhtHUB ~/.local/bin/liGhtHUB.old   # Release-binary installs only
# source builds: deleting the clone folder is enough
```

Or just right-click the widget on the panel → Remove from Panel, to drop only
the widget.
