# liGhtHUB

Linux で Logitech G マウス（検証機: G PRO X Superlight / PRO X Wireless）の設定を
行う軽量 CLI。DPI・ポーリングレート・バッテリー・オンボードプロファイルを
G HUB の代わりに扱えることを目的としています。

- Rust・**依存ゼロ**（std のみ、hidraw を直接 open）
- リリースバイナリ約 0.47MB
- Logitech 公式ソフトウェアのバイナリ・アセット・文書は一切含みません。
  HID++ 2.0 の公開されたプロトコル情報に基づく独立実装です。
  Logitech および G HUB は Logitech の商標であり、本プロジェクトとは無関係です。

## できること（実機で検証済み）

| 機能 | コマンド | 備考 |
| --- | --- | --- |
| 状態表示（デバイス/FW/バッテリー/DPI/ポーリング） | `liGhtHUB status` | |
| DPI の一時変更 | `liGhtHUB dpi set 1600` | 揮発性。スリープ復帰後はプロファイル値に戻る |
| 設定可能なDPI一覧 | `liGhtHUB dpi list` | |
| ポーリングレート表示・一時変更 | `liGhtHUB rate get/set 1000` | 揮発性 |
| オンボードプロファイル一覧・中身の表示 | `liGhtHUB profile show / show-all` | G HUBで設定した内容がそのまま読める |
| DPIステージの永続保存 | `liGhtHUB profile set-dpi active 400,800,1600` | 書き込み後に読み戻し検証+CRC |
| 既定DPIステージ | `liGhtHUB profile set-default active 1` | |
| ボタン割当 | `liGhtHUB profile set-button active 3 none` | 例: バックボタン無効化 |
| プロファイル切替/有効化 | `liGhtHUB profile select 2` / `enable` / `disable` | |
| 現在のDPIステージ表示 | `liGhtHUB profile dpi-index` | |
| プロファイルのバックアップ/復元 | `liGhtHUB profile backup 2 backup.hex` / `restore` | |
| 連続監視 | `liGhtHUB watch 5` | 軽量な常駐監視 |
| ステータスファイル出力 | `liGhtHUB monitor 5` | 5秒ごとにJSONを `status.json` へ。パネルウィジェット用 |
| HID++ 機能テーブル | `liGhtHUB probe` | |

`--peak-rss` を付けると終了時に自プロセスのピークRSSを表示します（比較用）。

## ビルド

```sh
cargo build --release   # 成果物: target/release/liGhtHUB
```

Rust stable のみでビルドできます（外部クレートなし）。

## /dev/hidraw へのアクセス

一般ユーザーで開くために udev ルールを1つ入れます。

```sh
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
```

（一時的に `sudo` で実行しても動作します。）

## パネル表示（バッテリーウィジェット）

起動時にKDEパネルへバッテリー残量アイコン＋数値を表示します。
構成は「軽量な常駐 `liGhtHUB monitor` がJSONを書く」＋「Plasmaウィジェットが
そのJSONを読むだけ」で、常駐側は `watch` と同じ約2.7MBです。

Plasma 6（Qt6）では `file://` の XMLHttpRequest が既定で無効なため、
applet が status.json を読めるように `install-tray.sh` が
`~/.config/systemd/user/plasma-plasmashell.service.d/liGhtHUB.conf`
（`Environment=QML_XHR_ALLOW_FILE_READ=1`）を配置し、plasmashell の
再起動で有効化します。この環境変数がないと、アイコンの枠だけ出て % 数値が
表示されません（`journalctl --user -u plasma-plasmashell.service` に
`Set QML_XHR_ALLOW_FILE_READ to 1 to enable this feature.` と出ます）。

なお、パネルの左右端にウィジェットを置くと % 表示が画面外に切り抜かれる
ことがあるため、少し内側に配置してください。

```sh
cargo build --release          # target/release/liGhtHUB を用意
bash install-tray.sh           # applet + systemd user service を導入
```

`install-tray.sh` がやること:

- applet を `~/.local/share/plasma/plasmoids/com.liGhtHUB.battery/` へコピー
- ステータスファイルの場所を applet 設定（`config.json`）に書き込み
  （既定: `$XDG_RUNTIME_DIR/liGhtHUB/status.json`。`LIGHTHUB_STATUS_FILE` で変更可）
- `liGhtHUB-monitor.service`（`liGhtHUB monitor 60`）を user service として
  有効化・起動（ログイン時に自動起動。`Nice=10` で低優先）

パネルへの表示（1回だけ手動で追加）:

1. パネルを右クリック →「編集モードに入る」
2. 「ウィジェットを追加」→「liGhtHUB battery」を検索して追加
3. パネル右上などに電池アイコンが表示されます

アイコンにはバッテリー残量そのものが反映されます:

- 非充電時: 電池の枠の中に `56%` のように数値を表示
- 充電中: 電池の中に稲妻マーク（中の塗りは充電状態の表示）
- 20%以下 / 充電中は色が変化
- ホバーでデバイス名・充電状態・最終更新時刻

`status.json` はサービス（`liGhtHUB monitor 60`）が60秒ごとに更新、ウィジェットも60秒ごとに
読み直します（ケーブルの抜き差しへの反映は約2分以内）。手動実行時の `liGhtHUB monitor` の
既定は5秒。`liGhtHUB monitor N` の
N（5〜3600秒）と `liGhtHUB-monitor.service` の ExecStart、applet の `main.qml` 内
`Timer.interval` で調整できます。ログオフしてもパネル設定に残るので、次回以降は
自動で表示されます。

## 検証環境

- Logitech G PRO X Superlight（PRO X SUPERLIGHT / LIGHTSPEED レシーバー 046d:c547）
- CachyOS, kernel 7.3, Wayland
- 実機で確認: ステータス、バッテリー、DPI読取、プロファイル5件すべての
  CRC-16/CCITT-FALSE 一致、DPIステージ書き込み→読み戻し一致、
  プロファイル有効化・切替・復元

## 制限・注意

- `dpi set` / `rate set` は揮発的（G HUBのUI操作に相当する処理は
  オンボードプロファイル書き込み側です）。
- ボタン割当はオンボードプロファイル内の記述を書き換えます。
  `back`, `copy`, `volume_up`, `left_click`, `key:<16進>`, `none` などの
  シンボルで指定できます（`profile buttons` で現在の一覧を表示）。
  マウス操作・メディア・音量・スクロールはオンボードで完結しますが、
  キーコード系はPC接続中にそのPCがキーを受け取る前提の割当です。
- マクロの詳細編集、 lighting（本機にLEDなし）、ホスト側ボタン再定義
  （この機種は 0x1B04 非搭載）は対象外です。
- 書き込みは必ず読み戻し検証を行いますが、不安な場合は先に
  `profile backup` をおすすめします。

## リソース比較（同一マシン実測 / G HUB のみ報告値）

| 常駐 | RSS | アイドルCPU |
| --- | --- | --- |
| liGhtHUB watch | 2.7 MB | 0.00 秒/45秒 |
| ratbagd (libratbag) | 6.8 MB | ほぼ 0 |
| pxmouse daemon (Python) | 26.9 MB | 0.11 秒/45秒 |
| Solaar GUI | 122 MB | 起動0.36秒、以後ほぼ0 |
| G HUB (Windows・参考) | 約350〜700 MB+リーク報告 | スパイク報告あり |

| ワンショット | 経過時間 | ピークRSS |
| --- | --- | --- |
| `liGhtHUB status` | 約171 ms（大半はスリープ中のDevicePing待ち。プロセス起動だけなら0.6 ms） | 2.7 MB |
| `solaar show` | 約1.9 秒 | 約100 MB |

- G HUB の実測値は Windows ユーザーの報告（HardForum: 6プロセス計約700MB、
  ghub-fix: エージェント約100MB起動→200〜330MB/日リーク、Reddit: RAM約4GB・ディスク4GB超）。
  Linux ネイティブビルドは存在しないため本マシンでは直接比較不可。
- 測定スクリプト: `bench.py` / `bench2.py`、生データ: `bench-results.json` / `bench2-results.json`

## 関連プロジェクト（参考にしました。コードは流用していません）

- Solaar / libratbag(piper) — GPLv2+/GPLv2。Linux での老舗実装
- logiops — 設定ファイル駆動のデーモン
- pxmouse (MIT) — 実機対応のシンプル実装
- device-hub (MIT) — GPUI 製 Windows ネイティブ設定アプリ
