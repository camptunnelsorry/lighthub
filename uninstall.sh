#!/usr/bin/env bash
# Uninstall: remove everything install-tray.sh installed.
# Safe to re-run. Things you opted into separately (udev rule, self-update
# timer, the binary itself) are reported but kept unless you remove them too.
set -euo pipefail
ID=com.liGhtHUB.battery

systemctl --user disable --now liGhtHUB-monitor.service 2>/dev/null || true
rm -f "$HOME/.config/systemd/user/liGhtHUB-monitor.service"
rm -f "$HOME/.config/systemd/user/plasma-plasmashell.service.d/liGhtHUB.conf"
rmdir "$HOME/.config/systemd/user/plasma-plasmashell.service.d" 2>/dev/null || true
rm -rf "$HOME/.local/share/plasma/plasmoids/$ID"
rm -rf "${XDG_RUNTIME_DIR:-$HOME/.local/share/liGhtHUB}/liGhtHUB"
rm -f "$HOME/.config/liGhtHUB/config.toml"
rmdir "$HOME/.config/liGhtHUB" 2>/dev/null || true
systemctl --user daemon-reload

echo "removed: liGhtHUB-monitor service, applet ($ID), plasmashell drop-in, status files,"
echo "         settings (~/.config/liGhtHUB/config.toml: monitor switch, device pin)"
echo
echo "the panel placeholder disappears after: systemctl --user restart plasma-plasmashell.service"
echo "(or just right-click the widget -> Remove from Panel)"
echo
echo "not removed (opt-in or needs root; remove yourself if you set them up):"
echo "  udev rule:    sudo rm /etc/udev/rules.d/99-liGhtHUB.rules && sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw"
echo "  self-update:  bash scripts/uninstall-self-update.sh"
echo "  binary:       Release install -> rm ~/.local/bin/liGhtHUB ~/.local/bin/liGhtHUB.old"
echo "                source build    -> delete the clone folder (and cargo cache if any)"
echo "  AUR package:  sudo pacman -Rns lighthub-bin (if installed through AUR)"
