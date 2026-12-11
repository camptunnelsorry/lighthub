<!-- lang: ja / os: linux -->

英語版: [en/linux/install.md](../../en/linux/install.md)

# インストール・更新・削除（Linux）

## ビルド（ソースから）

```sh
cargo build --release   # 成果物: target/release/liGhtHUB
```

Rust stable のみでビルドできます（外部クレートなし）。

事前ビルド済みバイナリは GitHub Releases にあります（glibc 2.35 でビルド
→ glibc ≥ 2.35 で動作）。Arch系は `packaging/aur/PKGBUILD` がソースから
ビルドします（実行時依存ゼロ）。

Windowsビルドは0.1.10から提供（windows.ja.md参照）。

## /dev/hidraw へのアクセス

一般ユーザーで開くために udev ルールを1つ入れます。

```sh
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
```

（一時的に `sudo` で実行しても動作します。）

## 更新手順

git clone 済み（このマシンなど）:

```sh
cd ~/projects/liGhtHUB        # clone の場所（違う場所ならそこへ）
bash scripts/update.sh        # git pull + cargo build/test + monitor再起動 の一括
```

Release の tar.gz だけで入れた環境（チェックアウトなし）は、内蔵の自己更新
コマンドで更新できます（Windowsと同じ流れ、0.1.14〜）:

```sh
liGhtHUB update             # 最新リリースを取得 -> 検証 -> 同一パスで差し替え
liGhtHUB update --check     # 版の比較だけ
liGhtHUB update --install-autoupdate    # 日次チェックの登録（任意）。systemd
                                        # ユーザータイマーで06:30頃、都度実行で常駐なし
liGhtHUB update --uninstall-autoupdate  # そのタイマーを削除
```

依存は curl と tar だけ。`liGhtHUB --version` を最新リリースのtag名と比較し、
違えばそのマシンと同じarchのアーカイブ（linux-x86_64 / linux-aarch64）を
取得し、差し替える前に新バイナリの `--version` を確認し、`liGhtHUB-monitor` が稼働中なら再起動します。差し替え
対象はコマンドを実行したバイナリの場所です。パッケージマネージャ（AUR）が
管理する binary は、パッケージマネージャ側で更新してください。アーカイブ内の
udev ルールは自動で再導入しません（root が必要で、まず変わらないため）。applet の
QML は Release アーカイブに含まれないので、そこから入れる場合は `bash install-tray.sh`。

内蔵コマンドより前に作った、スクリプトベースの代替（既定の対象は
`~/.local/bin/liGhtHUB`、`LIGHTHUB_BIN` で変更）:

```sh
cd ~/path/to/liGhtHUB-clone   # scripts/ は clone 側にあります
bash scripts/install-self-update.sh   # 1日1回のチェック。都度起動で常駐なし
```

手動確認は
`~/.local/share/lighthub/self-update.sh --check`、ログは
`journalctl --user -u liGhtHUB-self-update.service`。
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
bash scripts/uninstall-self-update.sh    # 自動更新のtimerを入れた場合（スクリプト版）
liGhtHUB update --uninstall-autoupdate   # 内蔵の日次チェックを入れた場合
rm ~/.local/bin/liGhtHUB ~/.local/bin/liGhtHUB.old   # Releaseバイナリ導入の場合
# ソースビルドは clone フォルダを消すだけで十分
```

ウィジェットだけ消したい場合は、パネルで右クリック → パネルから削除。
