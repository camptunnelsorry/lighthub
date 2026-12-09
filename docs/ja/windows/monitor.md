<!-- lang: ja / os: windows -->

英語版: [en/windows/monitor.md](../../en/windows/monitor.md)

# 常駐monitor（Windows）

## 常駐 monitor（デフォルト: ON）

0.1.13 追補から monitor は `liGhtHUB.exe` 本体に統合されました。初回の
デバイス操作（`status` 等）でタスクスケジューラに `liGhtHUB-monitor`
（現在のユーザー、非管理者）を**自動登録**し、そのまま起動します。
`install-monitor.ps1` は 0.1.15 から zip に同梱されません（0.1.13 で
deprecated 化、本体の自動登録に置き換え済み）。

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
