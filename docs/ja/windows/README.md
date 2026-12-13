<!-- lang: ja / os: windows -->
# liGhtHUB Windows版

> **ベータ版扱い**: 2026-12-10以降、Windows向けの開発は停止しています。
> 新しいリリースに Windows 版のzipは含まれません（最後に同梱された版は
> v0.1.20）。ここで対応するのは報告された不具合のみです。
> 開発の主対象はLinuxです。

このページは **Windows のみ** の内容です。他ページ:
[README.ja.md](../../../README.ja.md) · English: [windows.md](../../en/windows/README.md) ·
Linux版: linux.ja.md

以下は Windows 11 (build 26300) 実機で 2026-12-06 に実測した内容です。
検証機は Logicool G PRO X SUPERLIGHT（自己申告名 "PRO X Wireless"）、
LIGHTSPEED USBレシーバー（`046d:c547`）経由。他の HID++ マウスは Windows で
未検証です。マウス本体は `046d:c094`、実際に通信するノードは次のような
レシーバー側のHIDインターフェースです（liGhtHUB が自動で見つけます）。

```
\\?\hid#vid_046d&pid_c547&mi_02&col02#8&2134599d&0&0001#{4d1e55b2-f16f-11cf-88cb-001111000030}
```

udevルール・ドライバ導入・管理者権限は不要で、通常ユーザーでレシーバーを
読み書きできます。他アプリがエミュレートする仮想機器（パスに `lghubdevice`
を含むもの）には一切通信しません。

## Windows でできること

- `status`、`battery`、`dpi get/set`、`rate`、`profile show/select`、
  `profile buttons/copy`、`buttons`、`listen`、`raw`
- `monitor` — バテリー監視 + 低バッテリー**トースト通知**（追加常駐なし）
- `update` — GitHub Releases から自己更新（0.1.11〜）
- monitor は**デフォルトで常駐 ON**（スクリプトでの登録不要、0.1.13 追補〜）。
  `.\liGhtHUB.exe monitor off|on` で切替
- Windows に無いもの: KDEパネルウィジェット（Linux専用）、
  `scripts/update.sh`（同じ役割は組み込みの `liGhtHUB update`）

## 関連ドキュメント

- コマンド一覧: [cli.md](../common/cli.md)
- メモリ・CPU・遅延実測（Linux実測）: [benchmarks.md](../common/benchmarks.md)
- 非公式である旨・免責: [README.ja.md](../../../README.ja.md)

ライセンス: MIT
