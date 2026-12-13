<!-- lang: ja / os: linux -->
# liGhtHUB Linux版

このページは **Linux のみ** の内容です。他ページ:
[README.ja.md](../../../README.ja.md) · English: [linux.md](../../en/linux/README.md) ·
Windows版: windows.ja.md

検証機: Logicool G PRO X SUPERLIGHT（自己申告名 "PRO X Wireless"）、
LIGHTSPEED USBレシーバー（`046d:c547`）経由。2台目の検証機として
**Logicool PRO X2 SUPERSTRIKE**（HID++ 4.2、レシーバー `046d:c54d`、本体
`046d:40bd`）でも Linux で実機確認しました。それ以外の機種は未検証です。
liGhtHUB は HID++ 2.0 でマウスを直接読み書きします（バッテリー、DPI、
ポーリングレート、ボタン割当、DPIシフト）。設定はすべてマウスのオンボード
メモリに保存され、アプリ終了後や別のOSでもそのまま効きます。バイナリは
0.45 MB（v0.1.19 のアーカイブで 445,600 bytes）・依存クレートゼロ、常駐monitorは
RSS 約2.7 MB です。

## まず試す

```sh
liGhtHUB status      # バッテリー・DPI・レート・profile — 約0.2秒
liGhtHUB watch       # リアルタイム: バッテリー + DPIシフト + ボタンイベント (Ctrl-Cで終了)
```

コマンド一覧・オプション・出力例は [cli.md](../common/cli.md)。出力言語は
LANG/LC_ALL に追従し、`--lang en|ja` で実行ごとに上書きできます。

## 関連ドキュメント

- コマンド一覧: [cli.md](../common/cli.md)
- KDEパネルウィジェット詳細: [tray.md](tray.md)
- メモリ・CPU・遅延実測: [benchmarks.md](../common/benchmarks.md)
- 非公式である旨・免責: [README.ja.md](../../../README.ja.md)

ライセンス: MIT
