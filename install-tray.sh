#!/usr/bin/env bash
# Installs the liGhtHUB Plasma tray applet + the monitor user service.
# Run after: cargo build --release  (and the udev rule if not yet installed)
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ID=com.liGhtHUB.battery
DEST="$HOME/.local/share/plasma/plasmoids/$ID"

mkdir -p "$DEST"
cp -r "$HERE/tray/." "$DEST/"

STATUS_PATH="${XDG_RUNTIME_DIR:-$HOME/.local/share/liGhtHUB}/liGhtHUB/status.json"
printf '{"statusPath": "%s"}\n' "$STATUS_PATH" > "$DEST/contents/ui/config.json"

mkdir -p "$HOME/.config/systemd/user"
cp "$HERE/packaging/linux/liGhtHUB-monitor.service" "$HOME/.config/systemd/user/"
systemctl --user daemon-reload
systemctl --user enable --now liGhtHUB-monitor.service

# Plasma 6 (Qt6) では file:// の XMLHttpRequest が既定で無効。
# applet が status.json を読めるよう plasmashell に環境変数を渡す drop-in を置く。
PSHELL_OVERRIDE_DIR="$HOME/.config/systemd/user/plasma-plasmashell.service.d"
mkdir -p "$PSHELL_OVERRIDE_DIR"
cat > "$PSHELL_OVERRIDE_DIR/liGhtHUB.conf" <<'EOF'
[Service]
Environment=QML_XHR_ALLOW_FILE_READ=1
EOF

echo "applet: $DEST"
echo "status file: $STATUS_PATH"
echo "service: $(systemctl --user is-active liGhtHUB-monitor.service) (ログイン時に自動起動)"
echo "plasmashell drop-in: $PSHELL_OVERRIDE_DIR/liGhtHUB.conf (QML_XHR_ALLOW_FILE_READ=1)"
echo
echo "有効化: systemctl --user restart plasma-plasmashell.service"
echo
echo "パネルへの追加: パネル右クリック -> 編集モードに入る -> ウィジェットを追加 -> 「liGhtHUB battery」"
echo "注意: パネルの一番端に置くと % 表示が画面外に切り抜かれることがあります。少し内側に置いてください。"
