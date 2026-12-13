<!-- lang: ja / os: common -->
# コマンドリファレンス

[README](../../../README.ja.md) へ戻る · English: [cli.md](../../en/common/cli.md) ·
インストール・更新: [README.md](../README.md)

検証機: **Logitech G PRO X SUPERLIGHT**（海外での製品名）。国内では
**Logicool（ロジクール）**が「PRO X SUPERLIGHT ワイヤレス ゲーミングマウス」
として販売（型番 G-PPD-003WL）。マウス自身が HID++ の `deviceName` で
報告する「PRO X Wireless」は内部コードネームです（USB ID台帳でもマウス
本体 `046d:c094` の名称はこの名。LIGHTSPEED レシーバーは `046d:c547`）。
他の機種で動く可能性は高いですが、実機で確認しているのは下記2機種だけです。

実機で確認済み: ステータス、バッテリー、DPI読取、プロファイル5件すべての
CRC-16/CCITT-FALSE 一致、DPIステージ書き込み→読み戻し一致、
プロファイル有効化・切替・復元、電源再投入後のDPI自動復帰。
検証環境: CachyOS, kernel 7.3, Wayland。

2機種目として実機確認（2026-12-13）: **Logicool PRO X2 SUPERSTRIKE**
（HID++ **4.2**。LIGHTSPEEDレシーバー `046d:c54d`、マウス本体 `046d:40bd`）。
`status` / `devices` / `device` / `probe` / `rate` / `dpi` / `profile show` を
実機で確認 — 電池、ブートローダとファームウェア、オンボードプロファイル
（5件・format 8）のDPIステージとボタン割当、DPI（現在値・既定値・設定可能な
値）、ポーリングレート（現在値・設定可能な値）が読めます。この機種は古い
`0x2201` / `0x8060` を持たないので、DPIは `0x2202`、レートは `0x8061` 経由で
同じ意味になるよう読みます。`profile set-dpi` でDPIステージの書き込みも実機で
確認しました。一方 `dpi set` / `rate set` のライブ変更はこの機種で拒否された
（実測。下記「機種固有の挙動」にerrorコードを残してある）。

## コマンド一覧

| 機能 | コマンド | 備考 |
| --- | --- | --- |
| 状態表示（デバイス/FW/バッテリー/DPI/ポーリング） | `liGhtHUB status` | |
| 接続中のマウス一覧 | `liGhtHUB devices` | ノード / product ID / device-index / 機種名 / 電池。この順で試し、最初に答えた1台が使われる（応答なしの行も表示される） |
| 使う1台の指定・解除 | `liGhtHUB device <語>` / `device clear` | 機種名の一部・product ID（`c547`）・ノード名のいずれか。設定に保存され、常駐 `monitor` も同じ1台を見る。その実行だけ変えるには `--device <語>` |
| DPI の一時変更 | `liGhtHUB dpi set 1600` | 揮発性。スリープ復帰後はプロファイル値に戻る。`dpi list` に出る値のみ受け付ける。HID++ 4.2 の機種ではデバイスが拒否する（「機種固有の挙動」）|
| 設定可能なDPI一覧 | `liGhtHUB dpi list` | 機種によって数百個になることがある（新しい機種は5刻みの域が広い） |
| ポーリングレート表示・一覧・一時変更 | `liGhtHUB rate get` / `rate list` / `rate set 1000` | 揮発性。値はHz指定。設定できる値は機種依存で `rate list` に出る（古い機種は125-1000、新しい機種は8000まで）。HID++ 4.2 の機種では読み取りのみで、書き込みはデバイスが拒否する |
| オンボードプロファイル一覧・中身の表示 | `liGhtHUB profile show` / `profile show 3` / `show-all` | G HUBで設定した内容がそのまま読める。番号か `active` でprofileを名指しでき、`backup`/`restore`/`set-dpi`も同じ指定 |
| DPIステージの永続保存 | `liGhtHUB profile set-dpi active 400,800,1600` | 書き込み後に読み戻し検証+CRC |
| 既定DPIステージ | `liGhtHUB profile set-default active 1` | |
| 現在のDPIステージ表示 | `liGhtHUB profile dpi-index` | |
| ボタン割当 | `liGhtHUB profile set-button active 3 none` | 例: バックボタン無効化 |
| プロファイル切替/有効化 | `liGhtHUB profile select 2` / `enable` / `disable` | |
| プロファイルのバックアップ/復元 | `liGhtHUB profile backup 2 backup.hex` / `restore` | |
| プロファイルコピー | `liGhtHUB profile copy 1 2` | 読み戻し検証付き（実機でコピー→復元を確認） |
| 連続監視 | `liGhtHUB watch 5` | 軽量な常駐監視 |
| ステータスファイル出力 | `liGhtHUB monitor 60` | 60秒ごとにJSONを `status.json` へ（引数なしの手動実行の既定は30秒）。電池履歴も保存し、デバイス通知では即座に再取得。パネルウィジェット用 |
| 常駐monitorの自動開始 | `liGhtHUB monitor on\|off\|status` | 常駐monitorの自動開始を切り替え（Windows=ログオンの定型タスク、Linux=systemdユーザーサービス。`on` はunitが無い場で登録、0.1.14〜）。`status` は設定値とサービスの実際の状態を表示 |
| 電池履歴グラフ | （`monitor` に内蔵） | 変化点のみ最大720点（約12時間）。アプリットのツールチップに表示 |
| 低バッテリーのデスクトップ通知 | （`monitor` に内蔵） | 20%以下で1回、10%以下で緊急度を上げてさらに1回。しきい値を跨いだ縁のみで発火、充電中は抑止、25%以上に復帰で再構え。送信は Linux で `notify-send`、Windows でトースト（どちらも one-shot 起動で追加常駐なし） |
| レート実測 | `liGhtHUB ratemeter 5` | 実際に届いているレポートを計数。デバイスの設定値も併記 |
| デバイス通知の表示 | `liGhtHUB listen 30` | 設定変更・リンク・スリープなどのプッシュ |
| ボタンスパイ | `liGhtHUB buttons 10` | MouseButtonSpy 0x8110（ボタン数読取は実機確認済み。通知配信は機種依存） |
| 通知経路の確認 | `liGhtHUB notify-test` | テスト通知を1件送信（低バッテリー通知のデスクトップ経路を確認） |
| 自己更新 | `liGhtHUB update [--check]` | 最新GitHubリリースと比較してバイナリを同一パスで差し替え（常駐monitorも自動再開）。`--install-autoupdate` / `--uninstall-autoupdate` で日次チェックの登録/解除（任意、Windows=ログオンの定型タスク、Linux=systemdユーザータイマー） |
| RAW HID++ リクエスト | `liGhtHUB raw 2201 2` | デバッグ用。`--idx N`で対象デバイスを指定 |
| HID++ 機能テーブル | `liGhtHUB probe` | |
| バージョン表示 | `liGhtHUB --version` / `-V` | |

## マウスを2台以上つないでいるとき

liGhtHUB は1プロセスで1台を扱います（status JSON も1件）。2台以上がつながって
いるときの選び方:

1. 既定: HID++ の話せるレシーバーノードをOSが並べた順に試し、**最初に答えた
   1台**を使います。スリープ中のマウスは答えないのでもう1台が選ばれ、
   起きた方が先に来れば表示も入れ替わります
2. 固定する: `liGhtHUB device <語>`。設定に保存されるので、以後の実行も
   常駐 `monitor`（＝パネルapplet）も同じ1台を見ます。`liGhtHUB device clear`
   で解除（既定に戻る）
3. その実行だけ変える: `liGhtHUB --device <語> status`

`<語>` は機種名の一部（`x2` など）、product ID（`c547`）、ノード名
（`hidraw10`）のどれでもかまいません。候補は `liGhtHUB devices` に出ます。
`device-index` は1台のレシーバーが複数のマウスを区別する番号で、1台1レシーバー
なら常に 1 です。

設定（`monitor on|off` と `device`）は Linux では `~/.config/liGhtHUB/config.toml`、
Windows では `%LOCALAPPDATA%\liGhtHUB\config.toml` に保存されます。

## 出力言語

出力は LANG/LC_ALL に追従します（ja なら日本語、それ以外は英語）。
実行ごとに切り替えるには `--lang en|ja` を指定します。日本語/英語が一度の
出力の中で混ざることはありません。パネルappletのツールチップも同じ仕組みで
切り替わります。Windows で LANG/LC_ALL が未設定（cmd.exe やタスク
スケジューラのセッション）の場合は、システムの表示言語にフォールバックします。

`--peak-rss` を付けると終了時に自プロセスのピーク常駐サイズを表示します
（Linux は VmHWM、Windows は PeakWorkingSetSize。指標名を明示。比較用）。

## ボタン割当のシンボル

`profile set-button` はオンボードプロファイル内の記述を書き換えます。
`back`, `copy`, `volume_up`, `left_click`, `key:<16進>`, `none` などの
シンボルで指定でき、現在の割当は `profile show` で表示されます。
マウス操作・メディア・音量・スクロールはオンボードで完結しますが、
キーコード系はPC接続中にそのPCがキーを受け取る前提の割当です。

## 設定の永続化

`dpi set` / `rate set` は揮発的です（再起動・スリープ復帰で消える）。
PCを再起動しても維持したい設定（DPIなど）は、**オンボードプロファイル側**
（`profile set-dpi` + `profile set-default`）に書き込みます。マウス自身の
Flashに保存されるため、PC側に何も常駐させなくても電源投入時に復帰します。
書き込みは必ず読み戻し+CRC検証を行いますが、不安な場合は先に
`profile backup` をおすすめします。
PRO X2 SUPERSTRIKEでは `dpi set` はデバイスに拒否されますが、`profile set-dpi` は
通ります（実測）。active のセクターに1500を書き込むと、プロファイルを選び直す
前に `dpi get` が 1500 と答え、マウスもそのDPIで動きました。
`rate set` は拒否され、プロファイル内に対応する欄も見つかっていないので、
この機種向けのレート変更経路はまだありません（下記「機種固有の挙動」）。

## 機種固有の挙動（「照会非対応」と出る行の理由）

PRO X SUPERLIGHT（HID++ 4.1、プロファイル形式4）:

- リンク (0x1D4B): この機種は照会非対応。リンク・スリープはプッシュ通知で
  届く（`listen` で確認）
- LED (0x8070): ファームウェア駆動。すべての照会が error 0x05 を返す
- ホスト側ボタン再定義 (0x1B04): この機種は非搭載
- リフトオフ距離・軸別DPI: 機能なし／書き込み拒否（根拠は CHANGELOG.md）

PRO X2 SUPERSTRIKE（HID++ 4.2、プロファイル形式8）:

- DPI (0x2201) とポーリングレート (0x8060): この機種は持たない。同じ情報を
  `0x2202`（軸別DPI・センサー既定値）と `0x8061`（125-8000 Hz）から読む
- ライブ変更の経路はこの機種には無い。`0x2202` の function 6（DPI設定）は
  ペイロードの形を変えてもすべて `HID++ error 0x05`、function 7-10 も同じ。
  `0x8061` にあるのは function 0-2 だけで、function 1 は対応レートのビットマップ、
  function 2 は connection index ごとの現在レート、function 3 以降は
  `InvalidFunctionId` を返す。つまりレートも書き込む先が存在しない。読み取りは
  でき、書き込みはオンボードプロファイル経由のみ
- プロファイルに書いたとおりに動く。`profile set-dpi active "800,1200,1600"` の後、
  `0x2202` の function 3（現在使われているDPI一覧）と function 4（段ごとの有効
  フラグ）は3段ぶんを答え、backup から復元すると元の5段に戻った。`0x2202` の
  function 1 はどちらの状態でも `00 05 0F` なので、この値は機種の収容能力で、
  使われている段数ではない
- LED: 発光機能のfeature自体が無い（`probe` に出ない）。点灯はデバイス側で、
  liGhtHUB 側から制御できるものがない
- プロファイル形式8のDPI欄は 4バイト目から5バイトずつ（X, Y, marker）で、
  `profile set-dpi` の書き込みに対応した。並びは実測で確定している:
  同じ値リストを書き戻すとセクターは1バイトも変わらなかった（デバイスが持っていた
  bytesそのもの）、3stageに減らすと `profile show` も3stageと答え、
  stage 1 の値を変えると `dpi get` と実際の動きがただちにその値になった
- 形式8のボタン欄（0x30）は読み取りのみ。割当レコードをデバイスへ書き戻した
  実測がないので `profile set-button` は行わない
- 既定ステージを入れる 1バイト目は両形式で同じ位置だが、形式8の機種では
  そこの値が動作を決めていない（実測。上の「既定DPIが2箇所」参照）
- `dpi set` と `rate set` はデバイスに拒否された（実測）。`dpi set` は
  `HID++ error 0x05（LogitechInternal）`、`rate set` は値を変えても
  `HID++ error 0x02（InvalidArgument）`。この機種のDPIとレポートレートは
  オンボードプロファイルに載っており（`profile show` で読める）、拒否する
  理由はfirmwareの実装依存で未確認。拒否された場合は読み取り専用である旨の
  「注」もあわせて表示する
- 既定DPIが2箇所に分かれている: sector の 0x01 に入っている index（実測では 3 =
  2400）と、`dpi get` が答える値（実測では 800 = 最初のステージ）が食い違った。
  0x01 を 1 に書き換えて `profile select` で選び直しても `dpi get` は 800、
  `profile dpi-index` は 0 のままだった。stage 1 の値を書き換えたときだけ
  追随したので、この機種で実際に動くDPIを決めているのはステージの値の方。
  `profile show` は sector の値を「既定ステージ」として出し、デバイスの実際の
  ステージと違う場合に限り「注」で違いを書く。0x01 が何に使われる値かは未確認
