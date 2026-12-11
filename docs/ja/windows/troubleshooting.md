<!-- lang: ja / os: windows -->

英語版: [en/windows/troubleshooting.md](../../en/windows/troubleshooting.md)

# 起動しない・制限（Windows）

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
powershell -ExecutionPolicy Bypass -File .\uninstall.ps1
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

## 制限（Windows）

- KDEパネルウィジェットは Linux 専用です（
  [パネルウィジェット（Linux）](../linux/tray.md) 参照）。
- Bluetooth直結は未検証（USBレシーバー経由のみ実測）。

## 関連ドキュメント

- コマンド一覧: [cli.md](../common/cli.md)
- メモリ・CPU・遅延実測（Linux実測）: [benchmarks.md](../common/benchmarks.md)
- 非公式である旨・免責: [README.ja.md](../../../README.ja.md)

ライセンス: MIT
