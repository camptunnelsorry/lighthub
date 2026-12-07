# liGhtHUB Linux版

このページは **Linux のみ** の内容です。他ページ:
[README.ja.md](../README.ja.md) · English: [linux.md](linux.md) ·
Windows版: [windows.ja.md](windows.ja.md)

検証機: Logicool G PRO X SUPERLIGHT（自己申告名 "PRO X Wireless"）、
LIGHTSPEED USBレシーバー（`046d:c547`）経由。他の HID++ マウスは未検証です。
liGhtHUB は HID++ 2.0 でマウスを直接読み書きします（バッテリー、DPI、
ポーリングレート、ボタン割当、DPIシフト）。設定はすべてマウスのオンボード
メモリに保存され、アプリ終了後や別のOSでもそのまま効きます。バイナリは
約0.55 MB・依存クレートゼロ、常駐monitorは RSS 1 MB 未満です。

## まず試す

```sh
liGhtHUB status      # バッテリー・DPI・レート・profile — 約0.1秒
liGhtHUB watch       # リアルタイム: バッテリー + DPIシフト + ボタンイベント (Ctrl-Cで終了)
```

コマンド一覧・オプション・出力例は [cli.ja.md](cli.ja.md)。出力言語は
LANG/LC_ALL に追従し、`--lang en|ja` で実行ごとに上書きできます。

## ビルド（ソースから）

```sh
cargo build --release   # 成果物: target/release/liGhtHUB
```

Rust stable のみでビルドできます（外部クレートなし）。

事前ビルド済みバイナリは GitHub Releases にあります（glibc 2.35 でビルド
→ glibc ≥ 2.35 で動作）。Arch系は `packaging/aur/PKGBUILD` がソースから
ビルドします（実行時依存ゼロ）。

Windowsビルドは0.1.10から提供（[windows.ja.md](windows.ja.md)参照）。

## /dev/hidraw へのアクセス

一般ユーザーで開くために udev ルールを1つ入れます。

```sh
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
```

（一時的に `sudo` で実行しても動作します。）

## 任意: KDEパネルウィジェット

```sh
cargo build --release          # target/release/liGhtHUB を用意
bash install-tray.sh           # applet + systemd user service を導入
```

何を入れるスクリプトで、どう動く構造なのか、パネルへの追加手順は
[panel.ja.md](panel.ja.md) にまとめました。マウススリープ後の最初の取得だけ
数秒かかることがあります（起床後1秒以内に数値は復旧します）。

実機での表示:

![KDEパネルに電池とDPIを表示](../assets/panel_context.png)

拡大: ![ウィジェット](../assets/widget.png)

## 更新手順

git clone 済み（このマシンなど）:

```sh
cd ~/projects/liGhtHUB        # clone の場所（違う場所ならそこへ）
bash scripts/update.sh        # git pull + cargo build/test + monitor再起動 の一括
```

Release の tar.gz だけで入れた環境（チェックアウトなし）は、GitHub Releases を
参照して自動更新できます:

```sh
cd ~/path/to/liGhtHUB-clone   # scripts/ は clone 側にあります
bash scripts/install-self-update.sh   # 1日1回のチェック。都度起動で常駐なし
```

`self-update.sh` の依存は curl と tar だけ。`liGhtHUB --version` を最新リリースの
tag名と比較し、違えば linux-x86_64 アーカイブを取得して atomic に差し替え、
起動確認してから `liGhtHUB-monitor` を再起動、失敗したら旧バイナリに戻します。
既定の対象は `~/.local/bin/liGhtHUB`（別の場所なら生成される `.service` の
`LIGHTHUB_BIN` を編集）。手動確認は
`~/.local/share/lighthub/self-update.sh --check`、ログは
`journalctl --user -u liGhtHUB-self-update.service`。アーカイブ内の udev ルールは
自動で再導入しません（root が必要で、まず変わらないため）。applet の QML は
Release アーカイブに含まれないので、そこから入れる場合は `bash install-tray.sh`。
自動更新の解除は `bash scripts/uninstall-self-update.sh`。

## 削除（気に入らなかった場合）

```sh
cd ~/projects/liGhtHUB        # clone の場所
bash uninstall.sh             # monitorサービス・applet・drop-in・状態ファイルを一括削除
systemctl --user restart plasma-plasmashell.service   # パネルのプレースホルダーも消える
```

スクリプトは何回実行しても安全です。別途オプトインしたものは消しません。
必要なら自分で削除してください:

```sh
sudo rm /etc/udev/rules.d/99-liGhtHUB.rules
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
bash scripts/uninstall-self-update.sh    # 自動更新のtimerを入れた場合
rm ~/.local/bin/liGhtHUB ~/.local/bin/liGhtHUB.old   # Releaseバイナリ導入の場合
# ソースビルドは clone フォルダを消すだけで十分
```

ウィジェットだけ消したい場合は、パネルで右クリック → パネルから削除。

## うまく動かないとき

- **`/dev/hidraw` が開けない** → udevルール未適用。`ls -l /dev/hidraw*`
  で所有者を確認し、上の udevadm 2コマンドを実行し直してください。
- **マウスが見つからない** → `lsusb | grep -i 046d` でレシーバーの認識を確認。
  レシーバーなしのBluetooth接続は未対応（HID++が通らないため）。
- **スリープ後の最初の操作だけ数秒かかる** → 正常です（デバイスの起床待ち）。
  以降は 約0.1〜0.2秒 で応答します。
- **ウィジェットにアイコンだけ出て数値が出ない** → Plasma 6の `file://`
  制限。`bash install-tray.sh` を再実行（drop-inを配置します）。

## 関連ドキュメント

- コマンド一覧: [cli.ja.md](cli.ja.md)
- KDEパネルウィジェット詳細: [panel.ja.md](panel.ja.md)
- メモリ・CPU・遅延実測: [benchmarks.ja.md](benchmarks.ja.md)
- 非公式である旨・免責: [README.ja.md](../README.ja.md)

ライセンス: MIT
