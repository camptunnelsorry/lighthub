<!-- lang: ja / os: windows -->

英語版: [en/windows/install.md](../../en/windows/install.md)

# インストール・更新・削除（Windows）

## 実行（インストール不要）

[Releases](https://github.com/camptunnelsorry/lighthub/releases) に残っている zip
（`liGhtHUB-<tag>-windows-x86_64.zip`、0.1.10〜v0.1.20）をダウンロードして解凍。
新しい版は Windows 向けアーカイブを同梱しないので、新しい版が必要な場合は
「ソースからビルドする場合」の節へ。中身:

| ファイル | 内容 |
|---|---|
| `liGhtHUB.exe` | 本体（約434.7 KB、依存クレートゼロ。背景アプリ兼CLI） |
| `uninstall.ps1` / `uninstall.bat` | 削除（bat はダブルクリックで実行） |

exe は**バックグラウンド アプリ**です。コンソール窓を作らずに稼働し、
**exe をダブルクリックするだけ**で常駐 monitor（`liGhtHUB-monitor` タスク、
ログオン自動起動＋5分自己修復）をサイレントに確認・登録して起動し、
何も表示せずに終了します。タスクバーのトレイアイコン（DPI 数値や電池
マーク）は一切出しません。低電池はトースト通知、DPI ステージは
マウス本体の LED に表示されます。

コマンドは**自分のターミナル**（PowerShell / cmd.exe）で打ちます。
出力は通常どおりターミナルに返り、終了コードも shell に戻ります:

```powershell
.\liGhtHUB.exe status
.\liGhtHUB.exe dpi 800
```

（PowerShell では先頭の `.\` が必要）。`status` / `dpi` 等を最初に実行した
時に monitor タスクの自動登録も行われるので、必ずしも exe を
ダブルクリックする必要はありません。

出力言語は LANG/LC_ALL に追従し、未設定（cmd.exe やタスクスケジューラの
セッション）ではシステム表示言語にフォールバックします。実行ごとに切り替える
には `--lang en|ja`。コマンド一覧と出力例は [cli.md](../common/cli.md)。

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

Releases に載っている exe は 434.7 KB・依存クレートゼロです
（GitHub既定のWindowsツールチェーンで `cargo build --release` を実行してビルド）。
サイズ最適化用のnightly手順は v0.1.18 で一度Windows向けに試したところ、
そのままのビルドより大きくなったので（440.3 KB 対 426.0 KB）、Windowsでは使いません。
効くのはLinux側だけのようです。
