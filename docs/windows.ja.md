# liGhtHUB Windows版

このページは **Windows のみ** の内容です。他ページ:
[README.ja.md](../README.ja.md) · English: [windows.md](windows.md) ·
Linux版: [linux.ja.md](linux.ja.md)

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
には `--lang en|ja`。コマンド一覧と出力例は [cli.ja.md](cli.ja.md)。

マウスがスリープ中の実行は
`error: no HID++ device response (asleep? nudge the mouse)`
で終了コード1になります（2026-12-06 実測）。マウスを動かして再実行してください。

## 常駐 monitor（デフォルト: ON）

0.1.13 追補から monitor は `liGhtHUB.exe` 本体に統合されました。初回の
デバイス操作（`status` 等）でタスクスケジューラに `liGhtHUB-monitor`
（現在のユーザー、非管理者）を**自動登録**し、そのまま起動します。
`install-monitor.ps1` は不要になりました（残してあっても無視されます）。

```powershell
.\liGhtHUB.exe monitor status   # ON/OFF と登録状態を表示
.\liGhtHUB.exe monitor off      # OFF: 常駐停止+タスク無効化（設定は off に）
.\liGhtHUB.exe monitor on       # ON: 登録し直し即起動
```

- ON/OFF は `%LOCALAPPDATA%\liGhtHUB\config.toml` の `monitor = on|off` に
  保存されます。**キーが無い＝ON（デフォルト）**。`off` にすると以降の
  初回起動でも自動登録されません。
- トリガーは**ログオン時 + 5分ごと**（Windows のセキュリティ方針がログオン
  トリガーの登録を拒否する環境では 5分ごとに自動フォールバック。ログオン
  後おそくとも5分で起動）。誤って kill してもクラッシュしても遅くとも5分で
  自動復活します（実測: 20:06 にkill → 20:10 に復活）。
- 実行窓は隠れたままです。`liGhtHUB.exe` プロセス自体はタスクマネージャー
  （詳細タブ）に常時表示されます。タスクの状態を見るには
  `schtasks /query /tn liGhtHUB-monitor /v /fo LIST`、または
  タスクスケジューラ（`taskschd.msc`）→ ライブラリ → `liGhtHUB-monitor`。
- 単一インスタンス（起動中は2番目はスキップ。仕様です）、実行時間の制限なし。
- 状態ファイル: `%LOCALAPPDATA%\liGhtHUB\status.json`
  （`LIGHTHUB_STATUS_FILE` で変更可。temp+rename で書かれるので途中読みが起きません）。
- 低バッテリー通知はトーストで届きます（powershell.exe を1回だけ起動する
  one-shot 方式で、新しい常駐プロセスは増えません）。`notify-test` は実機で
  RC=0・「通知を送信しました」を印字。トーストが画面に出るかどうかは
  Windows の通知設定によります。

常駐コストの実測（2026-12-06、起動約4秒後・1試行）: WorkingSet 5.42 MB、
ピーク WorkingSet 5.61 MB、CPU 0.02 秒。WorkingSet は共有ページを含む指標の
ため、README の Linux RSS 数値と直接比較しないでください。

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
- 2026-12-06実測: ダウンロード直後のコピーで `UnauthorizedAccess` を再現。
  `Unblock-File` または `-ExecutionPolicy Bypass` 後はスクリプトがRC=0で
  完了し、タスク登録とmonitor常駐（`status.json` ver 0.1.10・battery 82）を
  確認しました。
- 「起動してもすぐ消える」は 0.1.11 の既知不具合（コンソール窓を×で閉じると
  タスクが死に、再起動3回を消費すると停止）。0.1.12 で修正済み
  （窓は隠し + 5分ごとに再実行）。
  `Get-ScheduledTaskInfo -TaskName liGhtHUB-monitor` の `NextRunTime` が
  空でなければ自動復活が有効です。

## ソースからビルドする場合（zip の代わりに）

rustup で Rust を導入してから:

```powershell
cargo build --release    # -> target\release\liGhtHUB.exe
```

ローカル実測 578,560 bytes・依存クレートゼロ
（`x86_64-pc-windows-gnullvm` ツールチェーン、rustc 1.100.1）。Releases の zip
は GitHub既定のWindowsツールチェーンでCIビルド（0.1.10 で 439,808 bytes）。

## 制限（Windows）

- KDEパネルウィジェットは Linux 専用です（[linux.ja.md](linux.ja.md) /
  [panel.ja.md](panel.ja.md) 参照）。
- Bluetooth直結は未検証（USBレシーバー経由のみ実測）。

## 関連ドキュメント

- コマンド一覧: [cli.ja.md](cli.ja.md)
- メモリ・CPU・遅延実測（Linux実測）: [benchmarks.ja.md](benchmarks.ja.md)
- 非公式である旨・免責: [README.ja.md](../README.ja.md)

ライセンス: MIT
