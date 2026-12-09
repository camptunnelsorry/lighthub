<!-- lang: ja / os: linux -->
# うまく動かないとき（Linux）

## うまく動かないとき

- **`/dev/hidraw` が開けない** → udevルール未適用。`ls -l /dev/hidraw*`
  で所有者を確認し、上の udevadm 2コマンドを実行し直してください。
- **マウスが見つからない** → `lsusb | grep -i 046d` でレシーバーの認識を確認。
  レシーバーなしのBluetooth接続は未対応（HID++が通らないため）。

- **ウィジェットにアイコンだけ出て数値が出ない** → Plasma 6の `file://`
  制限。`bash install-tray.sh` を再実行（drop-inを配置します）。

## 関連ドキュメント

- コマンド一覧: [cli.ja.md](cli.ja.md)
- KDEパネルウィジェット詳細: [panel.ja.md](panel.ja.md)
- メモリ・CPU・遅延実測: [benchmarks.ja.md](benchmarks.ja.md)
- 非公式である旨・免責: [README.ja.md](../README.ja.md)

ライセンス: MIT
