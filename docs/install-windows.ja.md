# インストール / 更新 / アンインストール（Windows）

検証機: Logicool G PRO X SUPERLIGHT（自己申告名 "PRO X Wireless"）、
LIGHTSPEED USBレシーバー（`046d:c547`）経由。Windows 11 実機で 2026-12-06 に
実測済み。他の HID++ マウスは Windows で未検証です。マウス本体は
`046d:c094`、実際に通信するノードは次のようなレシーバー側のHIDインターフェース
です（liGhtHUB が自動で見つけます）。

```
\\?\hid#vid_046d&pid_c547&mi_02&col02#8&2134599d&0&0001#{4d1e55b2-f16f-11cf-88cb-001111000030}
```

udevルール・ドライバ導入・管理者権限は不要で、通常ユーザーでレシーバーを
読み書きできます。他アプリがエミュレートする仮想機器（パスに `lghubdevice`
を含むもの）には一切通信しません。

## ビルド

rustup で Rust を導入してから:

```powershell
cargo build --release    # -> target\release\liGhtHUB.exe
```

0.1.10 実測で 578,560 bytes、依存クレートゼロ。ローカル実証は
`x86_64-pc-windows-gnullvm`（rustc 1.100.1）。0.1.10 のタグから Releases にも
`liGhtHUB-<tag>-windows-x86_64.zip`（exe と下記スクリプト2本）が付随する
予定です。zipが無い場合は上のビルドを使ってください。

## 試す

```powershell
.\liGhtHUB.exe status
```

出力言語は LANG/LC_ALL に追従し、未設定（cmd.exe やタスクスケジューラの
セッション）ではシステム表示言語にフォールバックします。実行ごとに切り替える
には `--lang en|ja`。コマンド一覧は [cli.ja.md](cli.ja.md)。

マウスがスリープ中の実行は
`error: no HID++ device response (asleep? nudge the mouse)`
で終了コード1になります（2026-12-06 実測）。マウスを動かして再実行してください。

## monitor を常駐させる（任意）

```powershell
powershell -ExecutionPolicy Bypass -File .\install-monitor.ps1
```

- タスクスケジューラにログオントリガー `liGhtHUB-monitor`（現在のユーザー、
  非管理者）を登録し、`liGhtHUB monitor 60` を起動します。
- 実行ファイルはスクリプトと同じフォルダの `liGhtHUB.exe`、無ければ
  `target\release\liGhtHUB.exe` を自動選択。`-Bin C:\path\liGhtHUB.exe`
  で明示も可。
- 単一インスタンス（起動中はスキップ）、実行時間の制限なし。
- 更新手順: exe を差し替え、起動中の monitor を止めて
  （`Get-Process liGhtHUB | Stop-Process -Force`）からスクリプトを再実行します。
  再実行はタスク登録を差し替えて起動を試みますが、タスクは単一インスタンス
  （IgnoreNew）なので、古いプロセスが生きている間は新しい起動はスキップされます。
  2026-12-06 実測: 停止→再実行で新 exe が起動し、`status.json` は `ver: 0.1.10` を報告。
- 状態ファイル: `%LOCALAPPDATA%\liGhtHUB\status.json`
  （`LIGHTHUB_STATUS_FILE` で変更可。temp+rename で書かれるので途中読みが起きません）。

常駐コストの実測（2026-12-06、起動約4秒後・1試行）: WorkingSet 5.42 MB、
ピーク WorkingSet 5.61 MB、CPU 0.02 秒。WorkingSet は共有ページを含む指標の
ため、README の Linux RSS 数値と直接比較しないでください。

低バッテリー通知はトーストで届きます（powershell.exe を1回だけ起動する
one-shot 方式で、新しい常駐プロセスは増えません）。`notify-test` は実機で
RC=0・「通知を送信しました」を印字。トーストが画面に出るかどうかは
Windows の通知設定によります。

## アンインストール

```powershell
powershell -ExecutionPolicy Bypass -File .\uninstall.ps1
```

タスク・起動中の monitor・`%LOCALAPPDATA%\liGhtHUB` を削除します。
再実行しても安全です。実行ファイル自体は表示するだけで削除しないので、
必要ならフォルダごと消してください。

## 起動しないときは（ダウンロードしたファイルはマークされる）

ダウンロードしたzipを解凍するとファイルにゾーンマーク (Zone.Identifier) が
残り、既定のPowerShellポリシー (RemoteSigned) ではマーク付きの未署名スクリプト
は実行を拒否されます:

```text
このプログラムは実行によってシステムに負担をかける操作を行うよう
認められていないため、ファイル ... を実行できません
UnauthorizedAccess / about_Execution_Policies
```

対処は、マークを外すか、1回だけポリシーを回避して実行します:

```powershell
Get-ChildItem | Unblock-File                       # マークを外す
powershell -ExecutionPolicy Bypass -File .\install-monitor.ps1
```

- `liGhtHUB.exe` 自体はスクリプトポリシーの影響を受けません。SmartScreenが
  「WindowsがPCを保護しました」と出す場合は「詳細情報」→「実行」、または
  右クリック→プロパティ→許可。
- `liGhtHUB.exe` をダブルクリックすると使い方表示だけで終了します
  （コンソールアプリの仕様）。ターミナルで `.\liGhtHUB.exe status` のように
  実行してください（PowerShellでは先頭の `.\` が必要です）。
- 2026-12-06実測: ダウンロード直後のコピーで `UnauthorizedAccess` を再現。
  `Unblock-File` または `-ExecutionPolicy Bypass` 後はスクリプトがRC=0で
  完了し、タスク登録とmonitor常駐（`status.json` ver 0.1.10・battery 82）を
  確認しました。

## 制限（Windows）

- KDEパネルウィジェットは Linux 専用です。
- Bluetooth直結は未検証（USBレシーバー経由のみ実測）。
- 自動更新スクリプト（`scripts/update.sh`）は Linux 専用です。Windows では組み込みの
  `.\liGhtHUB.exe update` が同じ役割を果たします（最新 GitHub リリースと比較、新しい
  exe は `--version` を検証してから同一パスへ差し替え、monitor タスクも自動再開）。
  日次チェックは `.\liGhtHUB.exe update --install-autoupdate` で任意登録（06:30 の
  一発起動タスク、常駐プロセスなし）。
