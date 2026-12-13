<!-- lang: ja / os: linux -->

英語版: [en/linux/tray.md](../../en/linux/tray.md)

# KDEパネルウィジェット（tray）

## 任意: KDEパネルウィジェット

```sh
cargo build --release          # target/release/liGhtHUB を用意
bash install-tray.sh           # applet + systemd user service を導入
```

何を入れるスクリプトで、どう動く構造なのか、パネルへの追加手順は
[tray.md](tray.md) にまとめました。マウススリープ後の最初の取得だけ
数秒かかることがあります（起床後1秒以内に数値は復旧します）。

実機での表示:

![KDEパネルに電池とDPIを表示](assets/panel_context.png)

拡大: ![ウィジェット](assets/widget.png)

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

applet が status.json を読むのは5秒ごとで、デバイスには触れません。ファイルが
無いときは「計測待ち」、`"ok": false` が書かれているときはツールチップに理由
（例: デバイス取得不可）と最終更新時刻が出ます。マウスを2台つないでいるときに
どの1台が出るかは [monitorとappletの構成](monitor.md) を参照。

applet なしで常駐monitorだけの場合は、0.1.14〜は `liGhtHUB monitor on` が
同じuser serviceを自分で登録します（実行中のbinaryを指す。スクリプト不要）。
`liGhtHUB monitor status` で有効・稼働の状態が見え、`liGhtHUB monitor off`
で解除できます。

## パネルへの追加（1回だけ）

1. パネルを右クリック →「編集モードに入る」
2. 「ウィジェットを追加」→「liGhtHUB battery」を検索して追加
3. 右寄りへ（左右端は % が切かれるため少し内側に）

ログオフしてもパネル設定に残るので、次回以降は自動で表示されます。

## 削除

`bash uninstall.sh`（clone 内で実行）でサービス・applet・drop-in・状態ファイルを
一括削除します（[インストール](install.md#削除気に入らなかった場合)の「削除」も
参照）。
ウィジェットだけ消す場合は、パネルで右クリック → パネルから削除。
