<!-- lang: ja / os: linux -->

英語版: [en/linux/troubleshooting.md](../../en/linux/troubleshooting.md)

# うまく動かないとき（Linux）

- **`/dev/hidraw` が開けない** → udevルール未適用。`ls -l /dev/hidraw*`
  で所有者を確認し、上の udevadm 2コマンドを実行し直してください。
- **マウスが見つからない** → `lsusb | grep -i 046d` でレシーバーの認識を確認。
  レシーバーなしのBluetooth接続は未対応（HID++が通らないため）。

- **ウィジェットにアイコンだけ出て数値が出ない** → Plasma 6の `file://`
  制限。`bash install-tray.sh` を再実行（drop-inを配置します）。
- **ウィジェットの数値が変わらない（`?` のまま、または古い値のまま）** →
  0.1.17 までの applet は plasmashell の起動後に1度しか status.json を読んで
  いませんでした。0.1.18 から5秒ごとに読むので、applet を入れ直して
  plasmashell をやり直してください（`bash install-tray.sh` →
  `systemctl --user restart plasma-plasmashell.service`）。applet はデバイスへ
  直接は触らないので、書く側が生きているかは
  `systemctl --user status liGhtHUB-monitor.service` と
  `cat /run/user/1000/liGhtHUB/status.json` で確かめます。読み取りに失敗すると
  plasmashell のログにも出ます
  （`journalctl --user -u plasma-plasmashell.service -n 30`）。
- **マウスを2台つないでいて、違う方が表示される** → 既定は最初に答えた1台で、
  どちらになるかは固定ではありません。`liGhtHUB devices` に候補（product ID と
  電池つき）が出ます。`liGhtHUB device <語>` で1台に固定でき、pin は設定に
  保存されるので常駐 monitor も同じ1台を見ます（反映には
  `systemctl --user restart liGhtHUB-monitor.service`）。
- スリープ・起床時の挙動: [FAQ](../common/faq.md)

## 関連ドキュメント

- コマンド一覧: [cli.md](../common/cli.md)
- KDEパネルウィジェット詳細: [tray.md](tray.md)
- メモリ・CPU・遅延実測: [benchmarks.md](../common/benchmarks.md)
- 非公式である旨・免責: [README.ja.md](../../../README.ja.md)

ライセンス: MIT
