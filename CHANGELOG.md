# Change log / 変更履歴

ライセンス方針: Logitech のバイナリ・アセット・文書は使用しない（独自実装維持）。
OpenMouse (AGPL-3.0) や Solaar (GPL) からは**機能のアイデアと公開されたプロトコル情報**のみを
参考にし、**コードの流用は一切ない**（MIT のまま）。

バージョン管理方針（2026-12-05 決定）: 初版を 0.1.0 とし、ユーザー影響のある変更（コード/パッケージ）ごとに
+0.0.1。ドキュメントのみの変更は版本号が進まない。過去タグの整理: v0.2.0→v0.1.2、v1.1.0→v0.1.3 に改番
（v0.1.0/v0.1.1 は変更なし。0.1.3 のコミットで Cargo.toml の版本号も 0.1.3 に統一）。

---

## 0.1.4 — 2026-12-05

- パッケージ修正: AUR PKGBUILD の pkgver が 0.2.0 のままだった(参照先 v0.2.0 タグは
  削除済みのため取得が壊れていた)。0.1.4 に更新。
- アプレット metadata.json の Version が "1.0" だったのをリリース版本号(0.1.4)に統一
  (デプロイ済みコピーの版確認を可能にするため)。
- `--version` / `-V` を追加(Cargo.toml の版本号をそのまま表示。タグとバイナリの
  自己申告を一致させる運用のため)。
- プロトコル処理(src/hidpp.rs)は 0.1.3 と同一。
- Packaging + version UX only: PKGBUILD pkgver was stale at 0.2.0 (its source tag no
  longer exists), applet metadata Version was "1.0" — both aligned to 0.1.4. Added
  `--version`/`-V`. Protocol handling unchanged.

---

## 0.1.3 — 2026-12-05（旧タグ名 v1.1.0。方針変更で 0.1.3 に改番）

monitor（常駐）側の強化版です。依存クレートは引き続きゼロ。

### 追加
- `ratemeter [秒]` — 実際に届いているレポートレートの実測（受信箱カウント）。
  デバイスの設定値（例 1000 Hz）も併記して差分を確認できる。
- `listen [秒]` — デバイスからのプッシュ通知（設定変更 configChange、リンク状態など）を表示。
  実装確認用の素直なストリーム出力。
- `buttons [秒]` — マウスボタンスパイ（0x8110）。押下/離スをイベントとして表示。
  USB に何も出ないファームウェア内ボタンも見える設計（対応機の例: G502 HERO の
  libratbag レポート）。検証機ではボタン数読み出し（5）まで成功、通知配信は未確認。
- `profile copy <元> <先>` — 読み戻し検証付きのプロファイルコピー。
  実機で `copy 1 2` → 内容一致 → 元ファイルへ復元まで確認済み。
- 電池履歴 — `monitor` が電池パーセントの**変化点**を最大720点（既定60秒間隔で約12時間）
  `status.hist` に保存。パネルアプリットのツールチップにスパークラインで表示。
- `status` にリンク状態・LED 能力の行を追加。**非対応の機体は「照会非対応」等と正直に表示**し、
  値を捏造しない（検証機: リンク照会 0x1D4B は error 0x07、LED 照会 0x8070 は error 0x05。
  どちらも推測ではなくエラーコードに基づく表示）。
- `raw <featureID> <fn> [hex...]]` — デバッグ用 RAW HID++ リクエスト。`--idx` で対象機指定。

### 変更
- `monitor` は接続を開きっぱなしにし、プッシュ通知（設定変更・リンク・スリープ復帰など）を
  待って即再サンプルする方式に変更。**定期ポーリング間隔（60秒）は従来どおり**で、
  無変化時のデバイスアクセス頻度は変わらない。DPI切替などの反映遅延が
  最大60秒 → 実質15秒以内（パネル側のファイル読み更新は15秒。ファイルのみでデバイス動作なし）。
- アプレット: ツールチップに電池履歴グラフ（2点以上ある時だけ表示）。

### 実機で実装見送り（プロトコルの証拠あり）
- **リフトオフ距離調整**: 検証機の feature table（27件）に対応機能なし。G HUB にもこの機の設定なし。
- **軸別 DPI**: 0x2201 GetSettings は X/Y 相当の2値を返すが、SetSettings 書き込みは
  2通りのフレームを試みいずれも読み戻しで不変（機体が受け付けない）。単一値運用が正しい。
- **LEDエフェクト制御**: feature table に 0x8070 は存在するが全関数が error 0x05。
  充電LEDはファームウェア駆動で制御点なし（status にもその旨表示）。

### English

0.1.3 (released first under tag v1.1.0; renumbered per versioning policy) strengthens
the resident/monitoring side. Still zero dependency crates.

Added: `ratemeter` (measure the report rate actually seen on the wire),
`listen` (print device push notifications: configChange, link events),
`buttons` (MouseButtonSpy 0x8110 press/release events; verified up to the button-count
read on our device), `profile copy` (verified copy; exercised on real hardware),
battery history in `monitor` (change-only samples, up to 720 points ~12 h at the
60 s default, rendered as a sparkline in the panel applet tooltip),
link/LED capability lines in `status` (honest "not queryable on this device" output
based on the actual error codes), and a `raw` debug command with `--idx`.

Changed: `monitor` keeps one persistent connection and re-samples immediately when
the device pushes a configChange/link/sleep event; the 60 s polling interval is
unchanged. Applet file refresh is now 15 s (file-only, no extra device I/O).

Deliberately not implemented, with device evidence: lift-off distance (feature absent
from the device's feature table), per-axis DPI (reads two values but rejects writes),
LED effect control (0x8070 answers error 0x05 for every function; the charging LED is
firmware-driven).

### 実測の再取得(2026-12-05、0.1.3時点)

- `bench.py` / `bench2.py` をv1.1.0ビルドで再実行(0.1.3と同一コード)。数値はv1.0比で大きな変化なし:
  常駐 monitor 2.9MB(VmRSS)・watch 2.7MB・CPU 0.00秒/45秒、`status` 約112ms
  (実機起こし済み。スリープからの初回は起床待ちで数秒)、プロセス起動のみ0.59ms、
  ピークRSS 2.7MB(VmHWM)、単一ファイル0.55MB。
  比較対象(同一マシン): ratbagd 7.8MB / pxmouse 24.0MB / Solaar GUI 119MB /
  solaar show 約1.6秒・ピーク約100MB。
- `make_comparison.py` を追加: 比較ページ `comparison.html` をベンチJSONから
  機械的に再生成するスクリプト(以後の数値更新は再測→このスクリプト一発実行)。
- 計測バグ修正: リネーム(liGhtHUB)以降 `bench.py` のプロセス検索文字列が古く、
  watch のRSSが0になっていた。本節の値は修正後の計測。

---

## 0.1.2 — 2026-12-03（旧タグ名 v0.2.0。方針変更で 0.1.2 に改番）

- 出力の日英二言語化（LANG 追従 + `--lang en|ja`）、パネルのツールチップも locale 追従。
- monitor 間隔の既定化、README/PUBLISH の二言語化。（詳細は git 履歴）

## v0.1.x — 2026-12-02 以前

- CLI 本体（status/dpi/rate/profile/watch/monitor）、オンボード書き込みの CRC 検証、
  KDE パネルアプレット、DPI 1800 のオンボード永続化。（詳細は git 履歴）
