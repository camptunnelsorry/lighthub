#!/usr/bin/env bash
# Removes the self-update check installed by install-self-update.sh.
set -euo pipefail
systemctl --user disable --now liGhtHUB-self-update.timer 2>/dev/null || true
rm -f ~/.config/systemd/user/liGhtHUB-self-update.service \
      ~/.config/systemd/user/liGhtHUB-self-update.timer \
      ~/.local/share/lighthub/self-update.sh
systemctl --user daemon-reload
echo "self-update check removed (the liGhtHUB binary itself is untouched)"
