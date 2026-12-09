<!-- lang: ja / os: windows -->

英語版: [en/windows/install.md](../../en/windows/install.md)

# インストール・更新・削除（Windows）

## 実行（インストール不要）

[Releases](https://github.com/camptunnelsorry/lighthub/releases) から zip
（`liGhtHUB-<tag>-windows-x86_64.zip`、0.1.10〜）をダウンロードして解凍。中身:

| ファイル | 内容 |
|---|---|
| `liGhtHUB.exe` | 本体（約0.44 MB、依存クレートゼロ） |
| `launch.bat` | ダブルクリック起動（PowerShell 経由に渡す。0.1.13 追補〜） |
| `install-monitor.ps1` | 旧常駐登録スクリプト（0.1.13 追補〜は不要・deprecated） |
| `uninstall.ps1` / `uninstall.bat` | 削除（bat はダブルクリックで実行） |

解凍フォルダで PowerShell を開いて実行:

```powershell
.\liGhtHUB.exe status
```

（PowerShell では先頭の `.\` が必要）。ダブルクリックで使う場合は **`launch.bat` をダブルクリック**すると
PowerShell の窓が開いたままになり、そこで本体 exe にコマンドを入力できます
（Enter だけなら `status`、`dpi 800` のように打て、`q` で終了）。
PowerShell が未インストールなら導入確認のダイアログが出ます（「はい」で
winget 導入、winget も無ければダウンロードページを開きます）。
`liGhtHUB.exe` 自体のダブルクリックは従来どおり使い方表示だけで終了します
（コンソールアプリの仕様で、故障ではありません）。

出力言語は LANG/LC_ALL に追従し、未設定（cmd.exe やタスクスケジューラの
セッション）ではシステム表示言語にフォールバックします。実行ごとに切り替える
には `--lang en|ja`。コマンド一覧と出力例は [cli.ja.md](../common/cli.md)。

マウスがスリープ中の実行は
`error: no HID++ device response (asleep? nudge the mouse)`
で終了コード1になります（2026-12-06 実測）。マウスを動かして再実行してください。

### scoop で入れる場合（任意）

このリポジトリは scoop の bucket を兼ねています:

```powershell
scoop bucket add lighthub https://github.com/camptunnelsorry/lighthub
scoop install lighthub
liGhtHUB status        # PATH に載る
```

次の `liGhtHUB update`（下記）はこの copy も更新します。winget のマニフェストは
repo 内の `packaging/winget/` に用意済みですが、winget-pkgs への収録は未申請です
（winget は版ごとに PR が必要です）。

## 更新

```powershell
.\liGhtHUB.exe update             # 最新リリースを取得→検証→同じパスへ差し替え
.\liGhtHUB.exe update --check     # version比較のみ
.\liGhtHUB.exe update --install-autoupdate    # 任意: 06:30の日次チェック（一発起動）
.\liGhtHUB.exe update --uninstall-autoupdate  # 上記の解除
```

最新 GitHub リリースと比較して zip を取得し、新しい exe は `--version` を
検証してから同一パスへ差し替えます。失敗時は `.old` から復元され、monitor
タスクは自動再開します（`schtasks /Run`）。使用するのは OS同梱ツール
（curl.exe・tar.exe・schtasks）だけで、依存は増えません。（0.1.11 以前の
手動手順は「exe差し替え → `Get-Process liGhtHUB | Stop-Process -Force` →
install-monitor.ps1 再実行」でした。）

## アンインストール

**`uninstall.bat` をダブルクリック**してください。`uninstall.ps1`
（monitor タスク `liGhtHUB-monitor` と `liGhtHUB-update` を解除＋残留エントリも
COM で削除 → 起動中の monitor 停止 → `%LOCALAPPDATA%\liGhtHUB` 削除）を
実行し、Enter 後にそのフォルダごと自己削除します（0.1.13〜）。
monitor を ON にしていた場合、この操作で常駐も本体も完全に消えます
（タスクが残ることはありません）。
`.ps1` 単体はダブルクリックでは実行されず（メモ帳が開くだけ）、`.bat` は
実行されます。再実行しても安全です。

0.1.10〜0.1.12 の zip には `uninstall.bat` が無いので、
`powershell -ExecutionPolicy Bypass -File .\uninstall.ps1` を実行してから
フォルダを自分で削除してください。

## ソースからビルドする場合（zip の代わりに）

rustup で Rust を導入してから:

```powershell
cargo build --release    # -> target\release\liGhtHUB.exe
```

ローカル実測 578,560 bytes・依存クレートゼロ
（`x86_64-pc-windows-gnullvm` ツールチェーン、rustc 1.100.1）。Releases の zip
は GitHub既定のWindowsツールチェーンでCIビルド（0.1.10 で 439,808 bytes）。
