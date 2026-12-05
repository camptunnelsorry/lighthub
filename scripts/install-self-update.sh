#!/usr/bin/env bash
# Installs the daily self-update check for binary-only installs:
#   script  -> ~/.local/share/lighthub/self-update.sh
#   units   -> ~/.config/systemd/user/liGhtHUB-self-update.{service,timer}
# The timer assumes the binary lives at ~/.local/bin/liGhtHUB; if it is elsewhere,
# edit LIGHTHUB_BIN in the .service afterwards. Remove with uninstall-self-update.sh.
set -euo pipefail
cd "$(dirname "$0")"

mkdir -p ~/.local/share/lighthub ~/.config/systemd/user
install -m 755 self-update.sh ~/.local/share/lighthub/self-update.sh
cp systemd/liGhtHUB-self-update.service systemd/liGhtHUB-self-update.timer ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now liGhtHUB-self-update.timer

echo "enabled: checks the latest GitHub Release daily around 06:30 (one-shot, no resident process)"
echo "manual run: ~/.local/share/lighthub/self-update.sh --check"
echo "logs: journalctl --user -u liGhtHUB-self-update.service"
