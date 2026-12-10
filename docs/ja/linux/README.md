<!-- lang: ja / os: linux -->
# liGhtHUB Linux版

このページは **Linux のみ** の内容です。他ページ:
[README.ja.md](../../../README.ja.md) · English: [linux.md](../../en/linux/README.md) ·
Windows版: windows.ja.md

検証機: Logicool G PRO X SUPERLIGHT（自己申告名 "PRO X Wireless"）、
LIGHTSPEED USBレシーバー（`046d:c547`）経由。他の HID++ マウスは未検証です。
liGhtHUB は HID++ 2.0 でマウスを直接読み書きします（バッテリー、DPI、
ポーリングレート、ボタン割当、DPIシフト）。設定はすべてマウスのオンボード
メモリに保存され、アプリ終了後や別のOSでもそのまま効きます。バイナリは
約0.58 MB・依存クレートゼロ、常駐monitorは RSS 1 MB 未満です。

## まず試す

```sh
liGhtHUB status      # バッテリー・DPI・レート・profile — 約0.1秒
liGhtHUB watch       # リアルタイム: バッテリー + DPIシフト + ボタンイベント (Ctrl-Cで終了)
```

コマンド一覧・オプション・出力例は [cli.ja.md](../common/cli.md)。出力言語は
LANG/LC_ALL に追従し、`--lang en|ja` で実行ごとに上書きできます。

## 関連ドキュメント

- コマンド一覧: [cli.ja.md](../common/cli.md)
- KDEパネルウィジェット詳細: [tray.md](tray.md)
- メモリ・CPU・遅延実測: [benchmarks.ja.md](../common/benchmarks.md)
- 非公式である旨・免責: [README.ja.md](../../../README.ja.md)

ライセンス: MIT
