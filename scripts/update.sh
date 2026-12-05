#!/usr/bin/env bash
# Dev-machine update: pull master, rebuild, test, restart the monitor service.
# For binary-only installs (no checkout) use self-update.sh instead.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "# fetching origin..."
git pull --ff-only

echo "# building + testing..."
cargo build --release
cargo test --release

echo "# restarting liGhtHUB-monitor..."
systemctl --user restart liGhtHUB-monitor 2>/dev/null || echo "note: no liGhtHUB-monitor.service here (skipped)"

echo "now at: $(./target/release/liGhtHUB --version)"
echo "if the applet's QML changed too: bash install-tray.sh, then restart plasmashell"
