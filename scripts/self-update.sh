#!/usr/bin/env bash
# Release-channel self-update for binary-only installs (no git checkout needed).
# One-shot by design: run it from a systemd timer (see systemd/liGhtHUB-self-update.timer)
# or by hand. Needs only curl + tar. The 60 s monitor loop itself never touches the network.
#
# Which binary to replace: LIGHTHUB_BIN=/path/to/liGhtHUB (default: `command -v liGhtHUB`).
# `--check` prints current vs latest without changing anything.
set -euo pipefail

BIN="${LIGHTHUB_BIN:-$(command -v liGhtHUB || true)}"
if [ -z "$BIN" ] || [ ! -x "$BIN" ]; then
  echo "error: liGhtHUB not found; set LIGHTHUB_BIN=/path/to/liGhtHUB" >&2
  exit 1
fi

API="https://api.github.com/repos/camptunnelsorry/lighthub/releases/latest"
json=$(curl -fsSL --max-time 30 "$API") || { echo "note: GitHub API unreachable, keeping $BIN"; exit 0; }
latest=$(printf '%s' "$json" | sed -n 's/.*"tag_name": *"v\([^"]*\)".*/\1/p' | head -1)
case "$(uname -m)" in
  aarch64 | arm64) ARCH=aarch64 ;;
  *) ARCH=x86_64 ;;
esac
url=$(printf '%s' "$json" | sed -n "s/.*\"browser_download_url\": *\"\([^"]*linux-${ARCH}\.tar\.gz\)\".*/\1/p" | head -1)
if [ -z "$latest" ] || [ -z "$url" ]; then
  echo "error: no linux-${ARCH} asset in the latest release" >&2
  exit 1
fi

cur=$("$BIN" --version | sed 's/^[^ ]* //')
if [ "$cur" = "$latest" ]; then
  echo "up to date ($cur)"
  exit 0
fi
if [ "${1:-}" = "--check" ]; then
  echo "current: $cur / latest: $latest"
  exit 0
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
curl -fL --max-time 120 -o "$tmp/pkg.tar.gz" "$url"
tar xzf "$tmp/pkg.tar.gz" -C "$tmp"
if [ ! -x "$tmp/liGhtHUB" ]; then
  echo "error: release asset has no runnable liGhtHUB" >&2
  exit 1
fi

cp -p "$BIN" "$BIN.old" 2>/dev/null || true
install -m 755 "$tmp/liGhtHUB" "$BIN.new"
mv -f "$BIN.new" "$BIN"

newv=$("$BIN" --version 2>/dev/null | sed 's/^[^ ]* //') || true
if [ "$newv" != "$latest" ]; then
  echo "error: new binary reports '$newv', expected '$latest' — rolling back" >&2
  mv -f "$BIN.old" "$BIN"
  systemctl --user restart liGhtHUB-monitor 2>/dev/null || true
  exit 1
fi

systemctl --user restart liGhtHUB-monitor 2>/dev/null || echo "note: no liGhtHUB-monitor.service (skipped)"
echo "updated $cur -> $latest"
echo "note: 99-liGhtHUB.rules in the asset is not re-installed (it needs root); it rarely changes"
