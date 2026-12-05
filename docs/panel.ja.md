# KDEパネルウィジェット（バッテリー+DPI）

[README](../README.ja.md) へ戻る · English: [panel.md](panel.md) ·
スクリプトの導入手順: [install-linux.ja.md](install-linux.ja.md)

## 構成（2つの部品）

```
liGhtHUB monitor 60            Plasma 6 applet
（user service・約3MB） ---> status.json --->（ファイルを読むだけ）
```

- **monitor** がデバイスと会話する側です。60秒ごとに小さな status JSON を
  書く＋デバイスが設定変更・リンクの通知を送った時は即座に再取得。
  電池履歴（変化点のみ・約12時間分）も保存します。低バッテリー通知
  （20%以下で1回、10%以下で緊急度を上げてさらに1回。しきい値を跨いだ縁のみで
  発火、充電中は抑止、25%以上で再構え）は必要な時だけ `notify-send` を
  起動します（追加の常駐プロセスなし）。
- **applet** はデバイスに一切触れません。そのJSONを15秒ごとに読むだけ
  （ファイルI/Oのみ）。電池グリフの中に %（充電中は稲妻マーク）、その下に
  現在DPI。ツールチップには最終更新時刻、電池履歴のスパークライン、そして
  **稼働中のmonitorのバージョン**（status.json の `ver`。表示される版＝
  実際に動いている版）を表示します。

## インストール

```sh
cargo build --release          # target/release/liGhtHUB を用意
bash install-tray.sh           # applet + systemd user service を導入
```

`install-tray.sh` がやること:

- applet を `~/.local/share/plasma/plasmoids/com.liGhtHUB.battery/` へコピー
- ステータスファイルの場所を applet 設定（`contents/ui/config.json`）に書き込み
  （既定: `$XDG_RUNTIME_DIR/liGhtHUB/status.json`。`LIGHTHUB_STATUS_FILE` で変更可）
- `liGhtHUB-monitor.service`（`liGhtHUB monitor 60`）を user service として
  有効化・起動（ログイン時に自動起動。`Nice=10` で低優先）
- plasmashell への `QML_XHR_ALLOW_FILE_READ=1` drop-in 配置（Plasma 6 は
  `file://` XHR が既定で無効。無いとアイコンの枠だけ出て % 数値が表示されない）

## パネルへの追加（1回だけ）

1. パネルを右クリック →「編集モードに入る」
2. 「ウィジェットを追加」→「liGhtHUB battery」を検索して追加
3. 右寄りへ（左右端は % が切かれるため少し内側に）

ログオフしてもパネル設定に残るので、次回以降は自動で表示されます。

## 削除

`bash uninstall.sh`（clone 内で実行）でサービス・applet・drop-in・状態ファイルを
一括削除します（[install-linux.ja.md](install-linux.ja.md#削除気に入らなかった場合)）。
ウィジェットだけ消す場合は、パネルで右クリック → パネルから削除。
