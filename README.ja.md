# liGhtHUB

**Logitech G HUB の非公式な軽量代替 — Linux 対応（Windows版はベータ版）。**

HID++ 2.0 ゲーミングマウスの DPI・ポーリングレート・オンボードプロファイルを
1本のコマンドラインツールで確認・変更でき、バッテリーとDPIの常時表示もできます。
GUIスイート不要、常駐は自分で入れたときだけ動きます。

Rust製・**依存クレートゼロ**（stdのみ）:

- 単一バイナリ: linux x86_64 で 448.4 KB（tar.gz 221.6 KB）、
  linux aarch64 で 491.5 KB（tar.gz 275.1 KB）、Windows で 434.7 KB
  （zip 224.4 KB）。数値は v0.1.20 の公開アセットの中身そのものです。
  `scripts/build-release.sh` でのローカルビルドは 447.9 KBで、
  Windows の CI はサイズ最適化手順ではなく `cargo build --release` でビルドしています
- 任意の常駐モニタ: Linux で約2.7MB RSS（2026-12-12 実測）/ Windows で起動時 5.4MB WorkingSet
  （1試行。[数値と指標名](docs/ja/windows/README.md)）
- 検証機2台: **Logitech G PRO X SUPERLIGHT**（国内: Logicool 型番 G-PPD-003WL）を
  Linux・Windows 11 で実機実測。2台目として **Logicool PRO X2 SUPERSTRIKE**
  （HID++ 4.2）も Linux で実機実測（それぞれ別の LIGHTSPEED USBレシーバー経由）

**[English](README.md)** · [日本語](README.ja.md) ·
[Releases](https://github.com/camptunnelsorry/lighthub/releases) ·
[変更履歴](CHANGELOG.md)

![build](https://github.com/camptunnelsorry/lighthub/actions/workflows/release.yml/badge.svg)
![license](https://img.shields.io/badge/license-MIT-blue)
![platform](https://img.shields.io/badge/platform-Linux_%26_Windows-lightgrey)

> **非公式**: Logitech公式ソフトウェア（国内ブランドはLogicool）のバイナリ・
> アセット・文書は一切含まない、公開されているプロトコル情報に基づく独立実装です。

> **状況（2026-12-13）**: 開発の主対象はLinuxです。Windows版は**ベータ版**として
> 扱い、開発を停止しています。Windows向けアーカイブを同梱した最後の版は v0.1.20 で、
> 新しいリリースには含まれません。Windows側の対応は報告された不具合のみです。

---

## 何ができるか

- `status` 1回でバッテリー・DPI・ポーリング・ファームウェア・オンボード
  プロファイルを一括表示。応答は約0.1〜0.2秒（同一マシン実測で `solaar show`
  の約14倍速、[数値と比較手法](docs/ja/common/benchmarks.md)）
- DPI変更（`dpi set 1600`）・ポーリング変更（`rate set 1000`）・
  オンボードプロファイルの選択/編集/バックアップ/復元。書き込みはマウス内蔵
  Flashへ CRC検証と読み戻し付きで行われ、電源投入時にマウス側が復元するため
  **PC側に何も常駐させなくても**設定が残ります
- `monitor 60`: 小さな常駐プロセスが `status.json` を常に更新。電池履歴の記録と
  低バッテリー通知（20%/10%、縁トリガー1回ずつ）付き
- スクリプト友好: ターミナル・cron・SSHから同じCLI、出力言語は `LANG` に追従し
  実行ごとに `--lang en|ja` で上書き、終了コードは安定

### 立ち位置（類似ツールとの比較）

| サービス | 形態 | Windows対応 | 強み | liGhtHUB との差 |
|---|---|---|---|---|
| Logitech G HUB（公式） | GUIスイート | ネイティブ | 全機能・マクロ・RGB | 重い、常駐前提、CLIなし |
| Solaar | GUI/CLI | 実質なし（Linux中心） | Linuxの定番、電池管理 | Windowsポートは要望止まり |
| OpenLogi | GUI+CLI | あり（Rust製） | JSON自動化API、DPI/SmartShift | GUI同梱のぶん大きい |
| Freenapse（Razer向け） | 単一EXE | ネイティブ | 約1MB、インストーラ不要 | Razer専用でLogitech非対応 |
| liGhtHUB | CLI特化 | あり | 単一バイナリ約434.7KB（Windows）/ 約448.4KB（Linux x86_64）・依存ゼロ・書込みはマウス内蔵Flashへ | Windows版はGUIなし（Linux版はKDEパネルウィジェットあり）、検証済みは2機種 |

直接の競合は **OpenLogi** です。「CLIがあること」自体はもう差別化では
ないため、前面に出すのは **GUIレス・単一バイナリ・依存ゼロ** という
極端な軽さ、CRC検証付きFlash書込み（電源を切ってもマウス側が設定を
復元）、そして終了コードが安定したスクリプト自動化です。マクロ・RGB・
ボタン割当のGUI編集は対象外です（必要なら G HUB や OpenLogi と組み合わせて
ください）。なお Linux 版には DPI と電池をパネルに常時表示する KDE
ウィジェットがあります（`bash install-tray.sh` で導入）。

## まずここ: 環境を選んでください

ドキュメントは **OS別に完全分離**、そこから日英に分かれます。各ページは
そのOSの手順だけで完結し、他OSの部分を飛ばしながら読む必要はありません。

| 環境 | 日本語 | English |
| --- | --- | --- |
| **Linux** | [docs/ja/linux/README.md](docs/ja/linux/README.md) | [docs/en/linux/README.md](docs/en/linux/README.md) |
| **Windows**（ベータ版） | [docs/ja/windows/README.md](docs/ja/windows/README.md) | [docs/en/windows/README.md](docs/en/windows/README.md) |

1行版:

- **Linux**: `git clone` + `cargo build --release`、udevルール1つ
  （`sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/` + `udevadm` 再読込）で
  `./target/release/liGhtHUB status`。AUR向けPKGBUILDは `packaging/aur/`。
- **Windows**（ベータ版）: [Releases](https://github.com/camptunnelsorry/lighthub/releases) の
  `liGhtHUB-<tag>-windows-x86_64.zip`（0.1.10から）を解凍して PowerShell で
  `.\liGhtHUB.exe status`。管理者権限・ドライバ・udevは不要。
  scoop で入れる場合は（このrepoはbucketも兼ねます）
  `scoop bucket add lighthub https://github.com/camptunnelsorry/lighthub` +
  `scoop install lighthub`。

マウスがスリープしていると実行は
`error: no HID++ device response (asleep? nudge the mouse)` で終わります。
マウスを動かしてから再実行してください。

<details>
<summary>出力例（Linux。Windowsはノード行の違いのみ）</summary>

```text
$ ./target/release/liGhtHUB status
# ノード /dev/hidraw2 (product 0xC547) device-index 1
デバイス名: PRO X Wireless
ブートローダ: BL1 25.01 (build 0018)
コンポーネント:  00.00 (build 00B6)
ファームウェア: MPM 25.01 (build 0018)
バッテリー: 89% (状態: discharging)
DPI: 現在 1800 (プロファイル既定 800)
ポーリング: 1000 Hz (設定可能な値: 1000, 500, 250, 125)
オンボードプロファイル: format 4, 数 5, ボタン数 5, sector 255B
アクティブ: sector 1
リンク: この機種は照会非対応（プッシュ通知経由で検知）
LED: ファームウェア駆動（照会インターフェースなし）
```

</details>

マウスを2台つないでいるときは `./target/release/liGhtHUB devices` で一覧が
出せ、`./target/release/liGhtHUB device <語>` で1台に固定できます（既定は最初に
答えた1台を表示）。詳細: [docs/ja/common/cli.md](docs/ja/common/cli.md)

## Linux と Windows の対応早見

| | Linux | Windows（ベータ版・開発停止中） |
| --- | --- | --- |
| CLI: status / dpi / rate / プロファイル / watch | 可 | 可（0.1.10から） |
| マウス内蔵Flashへの書き込み（CRC+読み戻し） | 可 | 可 |
| 常駐 `monitor` | 可（udevルールが必要） | 可（タスクスケジューラのログオントリガー） |
| 低バッテリー通知 | `notify-send` | トースト通知 |
| セットアップ手順 | udevルール1つ | なし（非管理者・ドライバ不要） |
| KDEパネルウィジェット | 任意導入 | 対象外 |
| 自動更新 | 組み込み `update` コマンド（日次チェックは任意登録） | 組み込み `update` コマンド（日次チェックは任意登録） |
| 検証済み接続 | LIGHTSPEEDレシーバー | LIGHTSPEEDレシーバー |
| Bluetooth直結 | 未検証 | 未検証 |

HID++ 2.0のプロトコル層は両OSで同一コードです。違うのはデバイスの発見とI/Oだけ
（`/dev/hidraw*` と SetupAPI + HID API、Windows側はソース内自己宣言FFI）。
依存クレートゼロは両OSで維持しています。

## 資料

| ページ | 対象 | 内容 |
| --- | --- | --- |
| [docs/README.md](docs/README.md) | 入口 | 言語索引（日本語 / English） |
| [docs/ja/linux/README.md](docs/ja/linux/README.md) | Linux | ビルド、udevルール、更新、削除、トラブル対処 |
| [docs/ja/windows/README.md](docs/ja/windows/README.md) | Windows | zip/ビルド、ログオンタスク、更新、削除、トラブル対処 |
| [docs/ja/common/cli.md](docs/ja/common/cli.md) | 両OS | コマンド全一覧、出力言語、設定の永続化 |
| [docs/ja/common/benchmarks.md](docs/ja/common/benchmarks.md) | Linux実測 | Solaar / ratbagd / pxmouse / G HUB との比較 |

英語版は `docs/en/` に同じ構成。`docs/` 配下の各ページは1言語・1OSのみ。

## 制限・注意

- 実機検証は1機種のみ。他機種での動作報告やIssueを歓迎します
- Bluetooth直結は両OSとも未検証（LIGHTSPEEDレシーバー経由はLinux・Windowsで実測済み）
- マクロの詳細編集、lighting制御（自分のPCの 0x8070 は全照会が error 0x05）、
  ホスト側ボタン再定義（この機種は 0x1B04 非搭載）は対象外
- リフトオフ距離・軸別DPIはこの機種に機能なし／書き込み拒否

<details>
<summary>OpenMouse との役割の違い（競合ではなく補完）</summary>

[OpenMouse](https://openmouse.app)（AGPL-3.0）はブラウザ（Chromium系/WebHID）で
動かす対応範囲の広いセットアップツールです（公開カタログで787機種中269機種、
40ブランド以上）。liGhtHUB は OpenMouse のコードを一切流用していない独立実装で、
依存でもコピーでもなく、ライセンスも互いに影響しません。

| | OpenMouse | liGhtHUB |
| --- | --- | --- |
| 目的 | 多ブランドの機器セットアップ | 検証済み1機種向けの監視・CLI自動化 |
| 使う場所 | ブラウザ（Chromium限定）+ 任意でBridge | ターミナル・スクリプト・cron/SSH・KDEパネル（Linux） |
| 電池/DPIの常時表示 | ブラウザを開いている間だけ | 常に（常駐サービス 約2.7MB） |
| 常駐コスト | 常駐なし（起動中はブラウザタブ分の負荷） | 常駐約2.7MB・バイナリ約448.4KB |
| 対応の広さ | 269機種 / 40ブランド以上 | 2機種検証済み（G PRO X SUPERLIGHT、PRO X2 SUPERSTRIKE） |
| マウス内蔵Flashへの書き込み | セットアップ変更 | CRC検証付きプロファイル/DPI書き込み・バックアップ/復元/コピー |
| ライセンス | AGPL-3.0 | MIT（独立実装） |

実用的な組み合わせは、幅広い機器のセットアップは OpenMouse（や Solaar）に任せ、
常に可視化する電池・DPI表示と、手持ちのPC1台のスクリプト制御は liGhtHUB です。

</details>

<details>
<summary>参考にしたプロジェクト（コードの流用なし。依存クレートは空です）</summary>

プロトコル・機種の情報源:

- OpenLogi（HID++ feature・機種ID表） — <https://openlogi.org/hidpp>
- Linux hidraw カーネルドキュメント — <https://docs.kernel.org/hid/hidraw.html>
- usb.ids（ベンダー/製品ID） — <http://www.linux-usb.org/usb.ids>

設計の参考・比較対象としたLinuxでの実装（コードは流用していません）:

- Solaar (GPL-2.0) — <https://github.com/pwr-Solaar/Solaar>
- libratbag / ratbagd (MIT) — <https://github.com/libratbag/libratbag>
- Piper (GPL-2.0) — <https://github.com/libratbag/piper>
- logiops (GPL-3.0) — <https://github.com/PixlOne/logiops>
- pxmouse (MIT) — <https://github.com/Gianlz/pxmouse>
- OpenMouse (AGPL-3.0; ブラウザ型セットアップツール。比較対象として参照。
  コードの共有なし) — <https://openmouse.app> /
  <https://github.com/OpenMouse-Project/openmouse>
- device-hub (WindowsのGPUIアプリ。ライセンスはリポジトリ参照) — <https://github.com/pity-zxcv/device-hub>

それぞれのメンテナーに感謝します。先人たちが基盤を作ってくれたからこそ、
LinuxでLogitechデバイスが使えます。公式製品ページ:
<https://www.logitech.com> / <https://www.logicool.co.jp/>

</details>

## 免責

本プロジェクトは非公式のコミュニティプロジェクトで、Logitech とは一切関係が
ありません。Logitech・Logicool・G HUB・G PRO X SUPERLIGHT などの名称は各社の
商標です。ツールが表示する「PRO X Wireless」等はデバイス自体が返す識別名です。
マウス内蔵Flashへの書き込み（プロファイル・DPI・ボタン割当）はデバイス側に
状態を変えます。すべての書き込みはCRC検証と読み戻し付きですが、機器の挙動も
このツールも完璧ではありません。本ソフトウェアは保証なし（AS-IS）で提供され、
利用は自己責任です。

## ライセンス

MIT（[LICENSE](LICENSE)）。Logitechのバイナリ・アセット・文書の文言は一切
使っておらず、公開仕様からの独立実装です。
