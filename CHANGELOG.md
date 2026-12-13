# Change log / 変更履歴

ライセンス方針: Logitech のバイナリ・アセット・文書は使用しない（独自実装維持）。
OpenMouse (AGPL-3.0) や Solaar (GPL) からは**機能のアイデアと公開されたプロトコル情報**のみを
参考にし、**コードの流用は一切ない**（MIT のまま）。

バージョン管理方針（2026-12-05 決定）: 初版を 0.1.0 とし、ユーザー影響のある変更（コード/パッケージ）ごとに
+0.0.1。ドキュメントのみの変更ではバージョン番号を上げない。過去タグの整理: v0.2.0→v0.1.2、v1.1.0→v0.1.3 に改番
（v0.1.0/v0.1.1 は変更なし。0.1.3 のコミットで Cargo.toml のバージョン番号も 0.1.3 に統一）。

開発対象方針（2026-12-10 決定）: Windows版はベータ版として扱い、開発を停止。以後の変更はLinuxを主対象とする。
リリースには Windows 向けアーカイブを同梱しない（2026-12-13 改訂）。scoop bucket と winget の manifest は
Windows 向けアーカイブを最後に同梱した版に固定する。winget-pkgs への申請は当面行わない。

---

## 0.1.21 — 2026-12-13（表記・配置・公開アーカイブ / wording, layout, published archives）

**日本語**
- 公開するアーカイブは linux x86_64 と linux aarch64 の2つ。`.github/workflows/release.yml`
  のビルド行列から Windows を外した。Windows 自体のビルドとテストは
  `.github/workflows/test.yml` の windows ジョブで続く
- `scripts/check-manifests.py` に `WINDOWS_TAG = "v0.1.20"` を置き、scoop bucket と
  winget の manifest は Windows 向けアーカイブを最後に同梱した版を追うようにした
  （最新リリースに Windows アセットがなくても検査は通る）。scoop の `autoupdate` は
  存在しない zip を指すため削除
- `liGhtHUB update` は、最新リリースに自分のプラットフォーム向けアーカイブが無いことを
  日本語・英語で伝える
- 配置: `99-liGhtHUB.rules` と `liGhtHUB-monitor.service` を `packaging/linux/` へ、
  bench の生 trace を `bench/raw/` へ移動。実験用バイナリ、cargoの中間物、`.bak`、
  `.patch`、v0.1.16 のアーカイブは tracked から削除（gitの履歴には残る）。参照側
  （`install-tray.sh`、`packaging/aur/PKGBUILD`、`release.yml`、
  `docs/*/linux/install.md`、`docs/*/linux/tray.md`）を追随させた
- bench には人が読むファイルだけを残した。数値を出すには測りたい時点のバイナリを
  一時的にビルドする必要がある、と `bench/optimize-2026-12-10.md` に書いた
- 日本語の表記を一般的な日本語に直した（docs とCLIの文字列で計45箇所。
  `機体` のように機種そのものを指す文脈は `この機種`、動き続けている一台を指す
  文脈は `デバイス`）。
  usage には `profile show <番号|active>`、`profile set-default`、`profile dpi-index`、
  `raw` を追記
- 検査に `scripts/check-ja-terms.py` と `scripts/ja-terms.list` を追加し、
  `scripts/check.sh` に組み込んだ（docs と文字列テーブルの語を検出する）
- 実測（PRO X2 SUPERSTRIKE / 0xC54D）: `0x2202` の function 6 は試した全てのペイロードで
  `0x05`、`0x8061` にあるのは function 0-2 だけで function 3 以降は `InvalidFunctionId`。
  `profile set-dpi active "800,1200,1600"` の後、`0x2202` の function 3 は3段ぶん、
  function 4 は3個のフラグを答え、backup からの restore で元の5段に戻った。
  function 1 はどちらの状態でも `00 05 0F`（機種の収容能力で、使用中の段数ではない）

**English**
- Releases publish two archives: linux x86_64 and linux aarch64. Windows left the
  build matrix in `.github/workflows/release.yml`; building and testing Windows
  itself continues in the windows job of `.github/workflows/test.yml`
- `scripts/check-manifests.py` now pins the install manifests with
  `WINDOWS_TAG = "v0.1.20"`, the last release that carried a Windows archive, so
  the check passes when the newest release has none. The scoop `autoupdate`
  stanza was removed: it would point at a zip that does not exist
- `liGhtHUB update` says, in both languages, when the newest release has no
  archive for the platform it is running on
- Layout: `99-liGhtHUB.rules` and `liGhtHUB-monitor.service` moved to
  `packaging/linux/`, and the raw bench traces to `bench/raw/`. Experiment
  binaries, cargo intermediates, `.bak`, `.patch` and the v0.1.16 archives are no
  longer tracked (git history keeps them). The referencing side
  (`install-tray.sh`, `packaging/aur/PKGBUILD`, `release.yml`,
  `docs/*/linux/install.md`, `docs/*/linux/tray.md`) follows
- `bench/` keeps only the files a person reads. `bench/optimize-2026-12-10.md`
  says that reproducing a number needs a temporary build of the binary being
  measured
- Rewrote Chinese-flavoured Japanese (45 places across the docs and the CLI
  strings): the model's capability is 「この機種」, the one device that is answering
  is 「デバイス」. The usage text gained `profile show <number|active>`,
  `profile set-default`, `profile dpi-index` and `raw`
- Added `scripts/check-ja-terms.py` with the word list `scripts/ja-terms.list`, run
  by `scripts/check.sh` (it scans the docs and the string tables)
- Measured (PRO X2 SUPERSTRIKE / 0xC54D): `0x2202` function 6 answers `0x05` for
  every payload shape tried, and `0x8061` only has functions 0-2 (3 and above are
  `InvalidFunctionId`). After `profile set-dpi active "800,1200,1600"`, function 3
  answered three stages and function 4 three flags; restoring the backup brought
  the original five stages back. Function 1 answered `00 05 0F` in both states, so
  it is the model's capacity, not the number of stages in use

---

## Docs-only — 2026-12-14（公開アセットの数値を v0.1.21 に追随 / docs follow the published v0.1.21 assets）

**日本語**
- v0.1.21 の公開アセットを展開して実行ファイルサイズを実測した:
  linux x86_64 449.4 KB（tar.gz 221.9 KB）、linux aarch64 492.4 KB（tar.gz 275.3 KB）。
  `scripts/build-release.sh` のローカルビルドは 448.9 KB と 492.2 KB で、1 KB 前後の差は
  CI側ツールチェーンのパッチ差（0.1.19以降同じ傾向）。0.1.20からの増分は x86_64 で +1.0 KB、
  aarch64 で +0.9 KB
- README と docs の「単一バイナリ」の数値を、上の実測に追随させた。比較表の各版の行は残し、
  0.1.21 の行を追加。Windows の行は最後に同梱された 0.1.20 で止め、以後はアーカイブを
  出していないことを表の下に記した
- 「単一バイナリで0.5 MB未満」は v0.1.21でも成立（最大は aarch64 の 492.4 KB）
- `packaging/aur/PKGBUILD` の pkgver を 0.1.21 に更新。scoop と winget の manifest は
  v0.1.20 のまま（`scripts/check-manifests.py` が一致を確認）

**English**
- Unpacked the published v0.1.21 assets and measured the binaries: linux x86_64
  449.4 KB (tar.gz 221.9 KB), linux aarch64 492.4 KB (tar.gz 275.3 KB). A local
  `scripts/build-release.sh` build gives 448.9 KB and 492.2 KB — the ~1 KB gap is the
  CI toolchain patch difference, the same as since 0.1.19. The step from 0.1.20 is
  +1.0 KB on x86_64 and +0.9 KB on aarch64
- README and the docs now quote those numbers. The per-version rows in the comparison
  table stay, with a 0.1.21 row added; the Windows rows stop at the last release that
  shipped an archive (0.1.20), and a note under the table says the newer releases
  publish none
- "single binary under 0.5 MB" still holds for v0.1.21 (largest is the aarch64 build
  at 492.4 KB)
- `packaging/aur/PKGBUILD` moved to 0.1.21. The scoop and winget manifests stay at
  v0.1.20, which `scripts/check-manifests.py` confirms

---

## Docs-only — 2026-12-13（サイズ表記を v0.1.20 の公開アセットに追随 / size claims moved to the published v0.1.20 assets）

**日本語**
- v0.1.20 の公開アセットを展開して実行ファイルサイズを実測した:
  linux x86_64 448.4 KB（tar.gz 221.6 KB）、linux aarch64 491.5 KB（tar.gz 275.1 KB）、
  windows exe 434.7 KB（zip 224.4 KB）。`scripts/build-release.sh` のローカルビルドは
  447.9 KB（0.1.19の 445.2 KB から約 +2.7 KB）
- README.md / README.ja.md、`docs/ja/common/benchmarks.md`、`docs/en/common/benchmarks.md`、
  `docs/ja/linux/README.md`、`docs/en/linux/README.md` の公開アセット値をこの実測に差し替え、
  benchmarks には 0.1.20 行を追加（0.1.19以下の行は残す）
- 「単一バイナリで0.5 MB未満」は v0.1.20でも成立（最大は aarch64 の 491.5 KB）
- `docs/ja/windows/install.md` / `docs/en/windows/install.md` の公開exe値を v0.1.20 の実測へ更新
- scoopのbucket、wingetのmanifest、AURのPKGBUILDは `python3 scripts/check-manifests.py --fix`
  で 0.1.20 とCIが公開したハッシュへ追随させた

**English**
- Unpacked the published v0.1.20 assets and measured the binaries: linux x86_64
  448.4 KB (tar.gz 221.6 KB), linux aarch64 491.5 KB (tar.gz 275.1 KB),
  windows exe 434.7 KB (zip 224.4 KB). A local `scripts/build-release.sh` build
  is 447.9 KB (about +2.7 KB over 0.1.19)
- Replaced the published-asset numbers in both READMEs, both benchmarks pages and
  both Linux README pages, and added 0.1.20 rows to the benchmark tables
  (the older rows stay)
- "Single binary under 0.5 MB" still holds for v0.1.20: the largest is the
  aarch64 build at 491.5 KB
- The Windows install pages now quote the v0.1.20 exe size
- The scoop bucket, winget manifest and AUR PKGBUILD were moved to 0.1.20 and the
  hashes CI published with `python3 scripts/check-manifests.py --fix`

## Docs-only — 2026-12-13（サイズとメモリの表記を KB / MB の小数点1桁に統一 / sizes and memory rewritten in KB and MB）

**日本語**
- 表記方針: ドキュメント内のサイズとメモリは **KB / MB、小数点1桁まで**で書く
  （445.6 KB、2.8 MB。1 KB = 1000 B で、`/proc` の kB 目盛りと同じ）。
  1000バイトに満たない値（HID++の欄の長さ、小さな差分、
  `99-liGhtHUB.rules` 151 B など）と、コマンド出力をそのまま引用した箇所
  （`VmHWM: 2716 kB` のようなコード）だけはそのまま。ミリ秒（ms）、行数、処理回数、
  DPI値（400,800,1600）とDPI範囲、`0.5 MB未満`という主張そのものは触っていない
- 変換したのは README.md / README.ja.md、CHANGELOG.md の各版本の数値欄、
  `docs/{ja,en}/common/benchmarks.md`、`docs/{ja,en}/linux/README.md`、
  `docs/{ja,en}/windows/install.md`、`bench/` の測定ノート（ベンチマークページから
  参照している）。書き方は次のとおり:

```
445,600 bytes   ->  445.6 KB
2,824 kB        ->  2.8 MB
100,516 kB      ->  100.5 MB
```
- 丸めで失われる桁（0.1 KB = 100バイト未満）は、同じ節の「ローカルビルド値」と
  「公開アーカイブ値」の区別を壊さない範囲に留めた。元のバイト値は git 履歴と
  公開アセットそのものにそのまま残っている
- 検査を追加: `scripts/check-size-units.py`（README / CHANGELOG / docs / bench の
  マークダウンと `bench/comparison.html` で、引用したコードを除いて読みにくい
  バイト表記を見つけたら失敗）。`bash scripts/check.sh` に組み込み
- docs-only の変更（コードとパッケージはそのまま）なのでバージョンは上げていない

**English**
- Notation change: sizes and memory in the docs are now written as **KB / MB with at
  most one decimal** (445.6 KB, 2.8 MB, with 1 KB = 1000 B — the scale `/proc` uses).
  Only values under 1000 bytes stay in bytes (HID++ field widths, small diffs,
  `99-liGhtHUB.rules` at 151 B), together with quoted command output such as
  `VmHWM: 2716 kB`. Milliseconds, line
  counts, call counts, DPI values (400,800,1600) and DPI ranges, and the "under 0.5 MB"
  claim itself were left alone
- Converted: README.md / README.ja.md, the numbers sections of every CHANGELOG entry,
  both benchmarks pages, both Linux README pages, both Windows install pages and the
  measurement notes in `bench/` (the benchmarks pages link to them):

```
445,600 bytes   ->  445.6 KB
2,824 kB        ->  2.8 MB
100,516 kB      ->  100.5 MB
```
- Rounding only ever drops what is under 0.1 KB, and the distinction between the local
  build value and the published archive value in the same line was kept. The original
  byte counts remain in git history and in the published assets themselves
- New check: `scripts/check-size-units.py` fails when README, CHANGELOG, docs, the
  bench notes or `bench/comparison.html` state a size with a digit string a person
  cannot read; quoted command output is exempt. It runs inside `bash scripts/check.sh`
- Documentation and repo tooling only, so no version was released

---

## Docs-only — 2026-12-13（サイズ表記を v0.1.19 の公開アセットに追随 / size claims moved to the published v0.1.19 assets）

**日本語**
- v0.1.19 の公開アセットを展開して実行ファイルサイズを実測した:
  linux x86_64 445.6 KB（tar.gz 220.6 KB）、linux aarch64 488.9 KB（tar.gz 274.1 KB）、
  windows exe 431.6 KB（zip 223.4 KB）。`scripts/build-release.sh` のローカルビルドは
  445.2 KB で、数百バイトの差はCI側ツールチェーンのパッチ差（0.1.18でも同じ傾向）
- README.md / README.ja.md、`docs/ja/common/benchmarks.md`、`docs/en/common/benchmarks.md`、
  `docs/ja/linux/README.md`、`docs/en/linux/README.md` の 0.1.18 値をこの実測に差し替え、
  benchmarks には 0.1.19 行を追加（0.1.18・0.1.17 の行は残す）
- 「単一バイナリで0.5 MB未満」という表記は v0.1.19でも成立（最大は aarch64 の 488.9 KB）
- `docs/ja/windows/install.md` と `docs/en/windows/install.md` に書いてあった
  「サイズ最適化手順のローカルビルドは440.3 KB」という数値は 0.1.18 時点の測定なので、
  測定時点を示す形に直した。Windows側の公開exeサイズだけをv0.1.19の実測に更新

**English**
- Unpacked the published v0.1.19 assets and measured the binaries: linux x86_64
  445.6 KB (tar.gz 220.6 KB), linux aarch64 488.9 KB (tar.gz 274.1 KB),
  windows exe 431.6 KB (zip 223.4 KB). A local `scripts/build-release.sh` build
  gives 445.2 KB; the few hundred bytes of difference are CI toolchain patches,
  same as at 0.1.18
- Replaced the 0.1.18 numbers in README.md / README.ja.md, both benchmarks pages
  and both Linux README pages, and added 0.1.19 rows to the benchmark tables
  (the 0.1.18 and 0.1.17 rows stay)
- The "single binary under 0.5 MB" claim still holds for v0.1.19 (the largest
  published binary is the aarch64 one at 488.9 KB)
- The "440.3 KB from the size-tuned recipe on Windows" sentence in the Windows
  install pages was a v0.1.18 measurement, so it now says when it was measured;
  only the published Windows exe size was updated

## 0.1.20 — 2026-12-13 (PRO X2 SUPERSTRIKE のDPIステージを書ける / profile show の番号指定)

**日本語**

- 追加（形式8のDPI欄を書く）: `write_stages()` を入れて、`profile set-dpi` が
  プロファイル形式4・8の両方に対応。形式8は 4バイト目から5バイトずつ
  （X を LE、Y を LE、5バイト目に marker）で、使わないstageは5バイトとも 0x00。
  marker は実機の全stageに立っていた 0x02 を立てる。実測で、X2 の active
  （プロファイル1 / sector 1）に `800, 1200, 1600, 2400, 3200` と同じ値を書くと
  セクターは1バイトも変わらず、`800, 1200, 1600` に減らすと `profile show` は
  `DPIステージ: 800, 1200, 1600` と答え、stage 1 を 1500 にすると
  `profile show` が `CRC: OK (記憶 0x110E)` / `DPIステージ: 1500, ...`、
  `dpi get` が `DPI: 現在 1500 (プロファイル既定 1500)` になり、
  `profile select` も電源入れ直しなしでデバイスがそのDPIで動いた
- 追加（形式8で set-default は書くが効かない）: 1バイト目のstage indexは
  形式4・8で同じ位置なので `profile set-default` はそのまま書けるようにした。
  ただし実測では X2 の 0x01 を 3 → 1 に変えても `dpi get` は 800、
  `profile dpi-index` は 0 のまま（`profile select` で選び直しても変わらない）。
  形式8では「値は保存されたがデバイスが元のステージのまま」と注を出す。
  `profile show` も sector の index と実際に動いているステージが違うときに限り、
  その旨の注を出す（0x01 が何に使われる値かは未確認のまま）
- 追加（書き込まない範囲を分けた）: 従来はDPI欄とボタン欄を一つのガードで
  止めていた。DPIstageは両形式で書き、ボタン欄は形式4のみ（形式8のボタン
  レコードはまだデバイスへ書き戻していない）。メッセージも別々にした
- 変更（拒否されたときの案内）: `note_write_refused` を分けて、DPIは
  「`profile set-dpi` でプロファイルに書けます（書いた後はセンサーがその値で
  答える）」、レートは「プロファイル内にも欄が見つからず、書き込み先が
  未特定」と言うようにした
- 修正（`profile show` の番号指定）: `profile show 2` が常にアクティブの
  sector を出していた（`profile backup 2` の bytes と CRC が食い違う）。番号 /
  active を受け、指定された sector を読む。usage 文字列も追従
- 実測で変わらないこと（回帰確認）: PRO X Wireless（形式4）で自分の値
  （1800 x5）を書き戻すとセクターは1バイトも変わらず、`profile show` の
  `CRC: OK (記憶 0xA10B)` / `既定ステージ: 1800 (index 0)` はそのまま。
  X2 の方でも `800,...,3200` を書き戻して `/tmp` の元dumpと diff を取り、
  一致を確認した
- 検査: `bash scripts/check.sh` 合格。`cargo test` 23 passed（追加2: 同じ値を
  書き戻すとセクターが変わらない／stage を減らすと残りが read されない）。
  docs の内部リンク broken 0
- 実サイズ: 同じリリース手順（nightly + `-Z build-std` +
  `-C force-unwind-tables=n`）で linux x86_64 が 447.9 KB。0.1.19 の 445.2 KB
  から +2.8 KB（約0.6%増）で、0.5 MB 未満は維持

**English**

- Added (writing the DPI field of format 8): `write_stages()` makes
  `profile set-dpi` work on profile format 4 and 8 alike. Format 8 keeps
  five-byte records from byte 4 (X LE, Y LE, a marker in the fifth byte) and an
  unused stage is five zero bytes; the marker written is the 0x02 every stage on
  the real device carried. Measured on the X2 with the active profile (sector 1):
  writing back `800, 1200, 1600, 2400, 3200` left the sector unchanged byte for
  byte, shortening it to `800, 1200, 1600` made `profile show` answer
  `DPI stages: 800, 1200, 1600`, and setting stage 1 to 1500 gave
  `CRC: OK (memory 0x110E)`, `DPI stages: 1500, ...` and
  `DPI: now 1500 (profile default 1500)` — the mouse ran at that DPI with no
  `profile select` and no power cycle
- Added (set-default writes on format 8 but does not take effect there): the
  stage index sits at byte 1 in both formats, so `profile set-default` can write
  it. Measured on the X2, changing 0x01 from 3 to 1 left `dpi get` at 800 and
  `profile dpi-index` at 0, also after `profile select`. Format 8 now gets a note
  that the value was stored while the mouse stayed on its previous stage, and
  `profile show` prints such a note whenever the stored index differs from the
  stage the mouse is actually on. What that byte is used for is still unknown
- Added (separated what is not written): one guard used to stop the DPI field and
  the button table together. DPI stages are now written in both formats; the
  button table stays format 4 only, because a format 8 button record has never
  been written back to a device. The messages were split the same way
- Changed (notes on refused writes): `note_write_refused` was split. DPI now says
  the profile command does write it on that model (the sensor answers with the
  value afterwards), the report rate says its field was not found in the profile
  either and no write route is known
- Fixed (`profile show` with a number): `profile show 2` always printed the
  active sector, so its checks disagreed with `profile backup 2`. It now accepts a
  number or `active` and reads that sector; the usage text follows
- Unchanged, checked as a regression: on the PRO X Wireless (format 4) writing its
  own values back (1800 x5) left the sector byte-identical, with
  `CRC: OK (memory 0xA10B)` / `default stage: 1800 (index 0)` as before. On the
  X2 the restored five-stage bytes diffed clean against the original dump
- Checks: `bash scripts/check.sh` passed, `cargo test` 23 passed (2 new: writing
  a stage list back leaves a confirmed sector alone; shortening the list leaves
  nothing readable behind). Local doc links: 0 broken
- Measured size: the same release recipe (nightly + `-Z build-std` +
  `-C force-unwind-tables=n`) gives linux x86_64 at 447.9 KB, +2.8 KB over
  0.1.19's 445.2 KB (about 0.6%), still under 0.5 MB

---

## 0.1.19 — 2026-12-13 (PRO X2 SUPERSTRIKE の DPI・ポーリングレート・プロファイル読み取り)

**日本語**

- 追加（PRO X2 SUPERSTRIKE）: DPI とレポートレートの読み取り。この機種は
  `0x2201 adjustableDpi` / `0x8060 reportRate` を持たない（`probe` の機能35に
  無い）ため、`0x2202 extendedAdjustableDpi` と `0x8061 extendedReportRate` を
  使う。実測で `status` は `DPI: 現在 800 (プロファイル既定 800)` と
  `ポーリング: 2000 Hz (設定可能な値: 125, 250, 500, 1000, 2000, 4000, 8000)`、
  `dpi list` は 957 個（範囲 100-44000）、`rate list` は 125-8000 を返した
- 修正（0x2202 の読み位置）: GetSensorCapabilities の capability は reply の
  2バイト目（bit0=Y軸、bit1=LOD、bit2=校正、bit3=per-profile list）。実測の
  応答は `00 05 0f` で level count 5 / capability 0x0f。GetSensorDpiParameters
  は 1-2 が現在X、3-4 が既定X、5-6 が現在Y、7-8 が既定Y、9 が LOD（実測
  `00 0320 0320 0320 0320 02` = 800 / 800 / 800 / 800、LOD 2）。短い応答は
  エラー扱いにし、半分しかない値をDPIとして出さない。DPI range のページ上限は
  公開仕様の16に上げた（旧8）
- 追加（プロファイル形式8の読み取り）: sector の並びを `sector_layout(fmt)` の
  表にした。形式8はDPI欄が 0x04 から5バイト（X を LE、Y を LE、区切りに 0x02）、
  ボタン表が 0x30。実機 X2 の5つの sector すべてがこの並びで、`profile show` は
  `CRC: OK (記憶 0x48CD)` / `DPIステージ: 800, 1200, 1600, 2400, 3200` /
  `既定ステージ: 2400 (index 3)` / ボタン5件を返した。形式4の出力は変わらず、
  実機の PRO X Wireless で `CRC: OK (記憶 0xA10B)` / `既定ステージ: 1800
  (index 0)` のまま
- 追加（書き込まない判断）: 形式8のDPI欄・ボタン欄へは `profile set-dpi` /
  `set-default` / `set-button` を行わない。読み取りの並びは5 sector で一致したが、
  書き戻して読み直した実績が無い。Flashを上書きするための並びではなく、
  `profile dpi-index` / `copy` / `restore` は使える（X2 で dpi-index は 0）
- 追加（既定DPIが2箇所）: sector の 0x01 に入る index と、センサーが答える
  既定値が食い違う機種があった（実測で 2400 と 800）。`profile show` は sector
  の値を既定ステージとして出し、違うときに限りセンサーの値を注として書く。
  どちらを既定として扱うかは未確認のまま
- 追加（書き込みが拒否されたときの案内）: X2 では `dpi set` が
  `HID++ error 0x05（LogitechInternal）`、`rate set` は値を変えても
  `HID++ error 0x02（InvalidArgument）` を返した（現在の値 2000 Hz でも同じ）。
  このデバイスの値はオンボードプロファイルに載っているので、読み取り専用である旨の
  注を表示する。HID++ のエラーには公開仕様側の名前を添える（0x02
  InvalidArgument など）
- 追加（probe の機能名）: `0x2202 extendedAdjustableDpi` / `0x2250 xyStats` /
  `0x2251 wheelStats` / `0x8090 modeStatus`（公開されている機能索引の名前）。
  `0x80E0` / `0x1B0C` / `0x9403` は索引に載っていないので非公開扱いのまま
- 検査: `bash scripts/check.sh` 合格。`cargo test` 21 passed（追加4: extended
  report rate の一覧、DPI word list の step 展開、sector 配置の table、HID++
  エラー名）。docs の内部リンク 145 broken 0
- 実サイズ: 同じリリース手順（nightly + `-Z build-std` +
  `-C force-unwind-tables=n`）で linux x86_64 が 445.2 KB。0.1.18 の
  439.4 KB から +5.7 KB（約1.3%増）で、0.5 MB 未満は維持

**English**

- Added (PRO X2 SUPERSTRIKE): reading DPI and report rate. This model has no
  `0x2201 adjustableDpi` / `0x8060 reportRate` (not among its 35 features), so
  `0x2202 extendedAdjustableDpi` and `0x8061 extendedReportRate` are used.
  Measured: `status` reports `DPI: now 800 (profile default 800)` and
  `polling: 2000 Hz (settable: 125, 250, 500, 1000, 2000, 4000, 8000)`,
  `dpi list` returns 957 values (range 100-44000), `rate list` returns 125-8000
- Fixed (0x2202 read offsets): the capability byte in GetSensorCapabilities is
  reply byte 2 (bit0 = Y axis, bit1 = LOD, bit2 = calibration, bit3 = per-profile
  list); the measured reply is `00 05 0f` = 5 levels, capability 0x0f.
  GetSensorDpiParameters is 1-2 current X, 3-4 default X, 5-6 current Y, 7-8
  default Y, 9 = LOD (measured `00 0320 0320 0320 0320 02` = 800/800/800/800,
  LOD 2); a short reply is now an error instead of half a value. The DPI range
  page limit follows the published spec at 16 (was 8)
- Added (profile format 8 reading): sector layout is now a table,
  `sector_layout(fmt)`. Format 8 keeps DPI at 0x04 as 5-byte rows (X LE, Y LE,
  0x02 separator) and buttons at 0x30. All five sectors on the real mouse match
  that layout and `profile show` returns `CRC: OK (memory 0x48CD)`,
  `DPI stages: 800, 1200, 1600, 2400, 3200`, `default stage: 2400 (index 3)` and
  five buttons. Format 4 output is unchanged (verified on the real PRO X
  Wireless: `CRC: OK (memory 0xA10B)`, `default stage: 1800 (index 0)`)
- Added (a decision not to write): `profile set-dpi` / `set-default` /
  `set-button` do not touch a format 8 sector. The read layout matched five
  sectors, but it has never been written back and re-read, and that is what
  overwriting flash needs. `profile dpi-index` / `copy` / `restore` still work
  (dpi-index answered 0 on the X2)
- Added (two defaults): a unit whose sector stage index and sensor default
  disagreed (measured 2400 and 800). `profile show` prints the sector value as
  the default stage and, only when they differ, adds the sensor's number as a
  note. Which one is the profile default is still unresolved
- Added (note on refused writes): on the X2, `dpi set` answered
  `HID++ error 0x05 (LogitechInternal)` and `rate set` answered
  `HID++ error 0x02 (InvalidArgument)` for every rate, including the active
  2000 Hz. Those values live in the onboard profile on this model, so the CLI
  says it is read-only here. Protocol error codes are now shown with the name
  the public specification uses (0x02 InvalidArgument and so on)
- Added (probe feature names): `0x2202 extendedAdjustableDpi`, `0x2250 xyStats`,
  `0x2251 wheelStats`, `0x8090 modeStatus`, taken from the public feature index.
  `0x80E0` / `0x1B0C` / `0x9403` are not in that index and stay unnamed
- Checks: `bash scripts/check.sh` passed. `cargo test` 21 passed (4 new: the
  extended report rate table, DPI word-list step expansion, the sector offset
  table, HID++ error names). 145 local doc links, 0 broken
- Measured size: same release recipe (nightly + `-Z build-std` +
  `-C force-unwind-tables=n`) gives linux x86_64 at 445.2 KB, +5.7 KB over
  0.1.18's 439.4 KB (about 1.3%), still under 0.5 MB

## 0.1.18 — 2026-12-13 (パネルが動き続ける修正 / マウス2台の選び方 / PRO X2 SUPERSTRIKE 実機確認)

**日本語**
- 修正（applet）: Plasmaパネルのウィジェットが status.json を1度しか読んで
  いませんでした。`contents/ui/main.qml` の `Timer` に `repeat: true` が無く、
  plasmashell 起動の5秒後に1度発火して終わっていた（`git log -S "repeat: true"
  -- tray/` は0件で、当初から無い）。monitor は60秒ごとに正しく書いているのに
  数値が動かない状態。1行たし、実測で確認: installed applet に一時ログを入れて
  journal を見ると読み取りが 14:57:41 の1件だけ。修正後は5秒間隔で読み、
  monitor が PRO X Wireless（59% / DPI 1800）へ切り替わるとパネルも 71% → 59% と
  DPI 1800 に追随した（スクリーンショットで確認）
- 追加（applet）: status.json の `t` が無い、または15分以上古いときは電池グリフを
  薄くしてツールチップに「(更新停止)」（0.1.18 の追記）。書き手の monitor が
  止まっていることに panel 上で気付けるようにする
- 追加（CLI）: マウスが複数つながっているときの入口。`devices` は HID++ の
  話せるノードを一覧し（node / product ID / device-index / 機種名 / 電池）、
  実際に使われる1台を先頭に置く。`device <語>` で1台に固定（機種名の一部、
  product ID（`c547`）、ノード名のいずれか。設定に保存され、常駐 monitor も
  同じ1台を見る）、`device clear` で解除、`--device <語>` はその実行だけ上書き。
  2台をつないだ実機で `devices` が4ノードを出し、`device c547` で固定後に
  monitor を再起動すると status.json が PRO X Wireless（59% / DPI 1800）になり、
  `device clear` で応答した方（PRO X2 SUPERSTRIKE / 71%）に戻ることを確認
- 変更（既定は固定しない）: 既定は「OSが並べた順で最初に答えた1台」のまま。
  以前は `pid == 0xC547` の受信機だけを優先していて2台環境で順序が不安定、
  同じ hidraw 一覧のまま hidraw3（c547）→ hidraw10（c54d）に反転するのを観測した。
  判定を `is_receiver_pid()`（product ID が 0xC530..0xC54F。Bolt など他
  レシーバーも含む）に汎用化し、受信機ノードを前に並べるようにした
- 変更（設定の保存場所）: Linux で settings を `$XDG_RUNTIME_DIR/liGhtHUB/config.toml`
  から `$XDG_CONFIG_HOME/liGhtHUB/config.toml`（既定は
  `~/.config/liGhtHUB/config.toml`）へ移した。runtime dir はログアウトで消えるため、
  `monitor on` や pin が毎回初期化されていた。古い場所のファイルは初回に1度だけ
  自動で引き継ぐ。`uninstall.sh` はその settings ファイルと空のフォルダも消す。
  Windows は `%LOCALAPPDATA%\liGhtHUB\config.toml` のまま（消えない場所）
- 変更（手で触る設定）: `parse_settings` は値の前後の引用符を落とすので、
  `device = "PRO X2"` と TOML 風に書いても読める。`device clear` は
  空を明示する書き方（`device = ""`）にする
- 実機確認（機種追加）: **Logicool PRO X2 SUPERSTRIKE**（HID++ 4.2。受信機
  `046d:c54d` / hidraw10、本体 `046d:40bd` / hidraw11）。`status` は機種名、
  ブートローダ BL2 73.00 (build 0011)、ファームウェア MPM 42.01 (build 0014)、
  電池71%、オンボードプロファイル（format 8・5個・ボタン数5・sector 255B、
  active sector 1）を返した。`probe` は HID++ 4.2・機能35。未取得: DPIと
  レポートレート（`status` は「未取得」と出す。この機種は 0x8061
  extendedReportRate を持つが、現在の照会先は別の機能）とリンク状態（0x1D4B は
  機能表にあるが照会は error）
- 変更（applet の版）: `tray/metadata.json` の Version を 0.1.9 → 0.1.18（CLI と
  そろう）。導入済みでも `bash install-tray.sh` の再実行で反映される
- 検査: `cargo test` 17 passed（追加4: ノードの照合規則、`--device` が値を
  吞み込まないこと、受信機 product ID、settings の引用符と空白）。
  `bash scripts/check.sh` 合格（docs の内部リンク 137 broken 0 / SAFETY 注記）
- 実サイズ: 同じリリース手順（nightly + `-Z build-std` +
  `-C force-unwind-tables=n`）で linux x86_64 が 439.4 KB。0.1.17 の
  432.3 KB から +7.1 KB（約1.6%増）で、0.5 MB 未満は維持
- 公開アセットの実数（v0.1.18）: linux x86_64 の liGhtHUB が 439.9 KB
  （tar.gz 217.8 KB）、linux aarch64 が 484.3 KB（271.1 KB）、windows exe が
  426.0 KB（zip 220.3 KB）。0.1.17 の公開値から +6.6〜+7.2 KB。
  常駐 monitor の RSS は 13分後に VmRSS=VmHWM=2.8 MB（受信機2台つながった状態）
  で、0.1.17 の 2.7 MB〜2.8 MB と同水準

**English**
- Fixed (applet): the panel widget read status.json only once. The `Timer` in
  `contents/ui/main.qml` had no `repeat: true`, so it fired a single time, five
  seconds after plasmashell started (`git log -S "repeat: true" -- tray/`: no
  commits — it was never there). The monitor kept writing every 60 s while the
  numbers stood still. One line added, verified on the device: with a temporary
  log in the installed applet the journal showed exactly one read at 14:57:41;
  after the fix reads happen on the 5 s interval, and when the monitor switched
  to PRO X Wireless (59% / DPI 1800) the widget followed from 71% to 59% and
  showed DPI 1800 (checked on screenshots)
- Added (applet): when status.json has no `t` or one older than 15 minutes the
  battery glyph dims and the tooltip says "(not updating)", so a stopped monitor
  is visible in the panel itself
- Added (CLI): entry points for several mice. `devices` lists the nodes that can
  speak HID++ (node / product id / device-index / name / battery) with the one
  actually used first. `device <word>` pins one (part of a name, a product id
  like `c547`, or a node name; saved, so the resident monitor follows the same
  mouse), `device clear` removes the pin, `--device <word>` overrides a single
  run. On a machine with two mice, `devices` printed four nodes; pinning
  `c547` and restarting the monitor moved status.json to PRO X Wireless
  (59% / DPI 1800), and `device clear` returned it to whichever answered
  (PRO X2 SUPERSTRIKE / 71%)
- Unchanged by design: no pin by default — the first node that answers wins.
  The old code preferred only `pid == 0xC547`, which made the order unstable
  with two receivers (the same hidraw list flipped from hidraw3 (c547) to
  hidraw10 (c54d)). The check is now `is_receiver_pid()` (product ids
  0xC530..0xC54F, which also covers Bolt and other receivers) and receiver
  nodes are simply sorted first
- Changed (where settings live): on Linux settings moved from
  `$XDG_RUNTIME_DIR/liGhtHUB/config.toml` to
  `$XDG_CONFIG_HOME/liGhtHUB/config.toml` (default
  `~/.config/liGhtHUB/config.toml`). The runtime directory is cleared at logout,
  so `monitor on` and any pin were reset on every session. A file in the old
  place is carried over once; `uninstall.sh` now removes that settings file and
  the empty directory too. Windows keeps `%LOCALAPPDATA%\liGhtHUB\config.toml`,
  which is not wiped
- Changed (hand-edited settings): `parse_settings` strips surrounding quotes, so
  `device = "PRO X2"` reads fine, and `device clear` writes the empty value
  explicitly (`device = ""`)
- Verified on new hardware: **Logicool PRO X2 SUPERSTRIKE** (HID++ 4.2; receiver
  `046d:c54d` / hidraw10, mouse `046d:40bd` / hidraw11). `status` reported the
  device name, bootloader BL2 73.00 (build 0011), firmware MPM 42.01
  (build 0014), 71% battery and the onboard profiles (format 8, 5 profiles,
  5 buttons, 255 B sectors, active sector 1); `probe` reported HID++ 4.2 with 35
  features. Still not read: DPI and report rate (`status` prints "not reported" —
  this device does expose 0x8061 extendedReportRate, while the current query
  targets another feature) and link state (0x1D4B is in the table but the query
  returns an error)
- Changed (applet version): `tray/metadata.json` Version 0.1.9 → 0.1.18 so it
  matches the CLI; re-running `bash install-tray.sh` applies it to an existing
  install
- Checks: `cargo test` 17 passed (4 new: node matching rules, `--device` not
  swallowing the subcommand, receiver product ids, quoting and spacing in the
  settings file). `bash scripts/check.sh` passes (137 internal doc links, 0
  broken; SAFETY note check)
- Size: with the same release recipe (nightly + `-Z build-std` +
  `-C force-unwind-tables=n`) linux x86_64 is 439.4 KB — +7.1 KB over
  0.1.17's 432.3 KB (about 1.6%), still under 0.5 MB
- Published assets (v0.1.18): linux x86_64 binary 439.9 KB (tar.gz 217.8 KB),
  linux aarch64 484.3 KB (271.1 KB), windows exe 426.0 KB (zip 220.3 KB) —
  +6.6 to +7.2 KB over the 0.1.17 assets. The resident monitor held
  VmRSS=VmHWM=2.8 MB after 13 min with two receivers connected, in line with
  0.1.17's 2.7-2.8 MB

## Docs-only — 2026-12-12（ベンチマークを 0.1.17 で測り直し / benchmarks re-measured on 0.1.17）

**日本語**
- `docs/ja/common/benchmarks.md` と `docs/en/common/benchmarks.md` に 2026-12-12 の
  0.1.17 行を追加。既存の 0.1.6（2026-12-05）行はそのまま残した
- 実測（同一マシン・同一セッションで交互に6回）: `status` 中央値207 ms / ピークRSS
  2.7 MB、`probe` 279 ms / 2.7 MB、`monitor 60` の常駐RSS 2.7 MB（15秒と45秒）→
  2.8 MB（90秒）。比較対象 `solaar 1.1.20` の `show` は 336 ms / 100.5 MB で、
  この日は 1.6倍。2026-12-05 に測った約14倍と同じ倍率にはならず、比較の絶対値は
  solaar の版・時間帯・機器の起き方に依存する
- 追加（検査ではなく測定用具）: `bench/bench-version.py`。標準ライブラリのみ。
  `--run "status"` で測るコマンドを指定、`--ab <別バイナリ>` で2つのビルドを交互に走らせて
  機器状態を揃える。ピークRSSは exec 後の `VmHWM` を直接サンプリングする — fork直後の子は
  python親の約10 MBを引き継ぎ、execでも `VmHWM` は消えないので、`wait4` の rusage を使うと
  9.0 MB台という誤った値になる。方法の妥当性はバイナリ自身の `--peak-rss`（2.7 MB）と
  一致することで確認
- v0.1.1 の tag を今日のstableでビルドして同じ測定をした: 実行ファイル 480.5 KB（0.1.17 の
  linux x86_64は 432.3 KB で約10%小さい）、ピークRSSは同じ（2.7 MB）、`status` は 0.1.1 が
  171 ms で 0.1.17 より約36 ms 速い。現在の `status` が `link_status` と `led_info` を照会する
  ためで、v0.1.1 の `src/hidpp.rs` にこれらのメソッドはない（grep 0件）
- 測定ノートは `bench/bench-0.1.17-2026-12-12.md`、生データは
  `bench/version-0.1.17-vs-0.1.1-2026-12-12.json` と `bench/solaar-2026-12-12.json`
- 公開アセットを展開して実行ファイルサイズを実測し、README と docs の古い数値を追随させた:
  linux x86_64 432.7 KB（tar.gz 214.2 KB）、linux aarch64 477.6 KB（tar.gz 267.7 KB）、
  windows exe 418.8 KB（zip 216.9 KB）。`scripts/build-release.sh` のローカルビルドは
  432.3 KB / 477.4 KB / 440.3 KB で、数百バイトの差はツールチェーンのパッチ差。
  Windows の公開 exe は 418.8 KB で 0.1.16（418.3 KB）とほぼ同じ。理由は
  `release.yml` の windows job が stable の `cargo build --release` を使っていて、
  サイズ最適化の手順が適用されていないため（効くのは Linux 側だけ）
- README と docs の linux/README・windows/install・linux/monitor に残っていた
  「0.58 MB」「常駐 3 MB」「常駐 1 MB 未満」「578.6 KB」「status 約0.1秒」を実測値へ更新
  （0.58→0.43 MB、3MB→2.7MB、1MB未満→約2.7MB、578.6→418.8 KB、0.1秒→0.2秒）。
  CHANGELOG の過去の節にある 432.3 KB はローカルビルドの値なのでそのまま
- バージョン番号は上げない（ソース・パッケージは不変で、変更は docs と bench/ のみ）

**English**
- Added 2026-12-12 / 0.1.17 rows to `docs/{ja,en}/common/benchmarks.md`. The existing
  0.1.6 (2026-12-05) rows are kept, so every number keeps its date and version
- Measured on the same machine, six alternating runs in one session: `status` median
  207 ms with peak RSS 2.7 MB, `probe` 279 ms / 2.7 MB, resident `monitor 60`
  2.7 MB at 15 s and 45 s, 2.8 MB at 90 s. `solaar 1.1.20 show` in the same window:
  336 ms / 100.5 MB — a 1.6x ratio that day, not the ~14x of 2026-12-05. Absolute
  comparison numbers depend on the solaar build, the hour and how awake the device is
- Added `bench/bench-version.py` (stdlib only): `--run` selects the command, `--ab`
  alternates two builds so both see the same device state. Peak RSS is sampled from
  `VmHWM` only after exec — right after fork the child inherits this python parent's
  ~10 MB and exec does not clear `VmHWM`, so `wait4`'s rusage reports ~9.0 MB. The
  method agrees with the binary's own `--peak-rss` report (2.7 MB)
- Built the v0.1.1 tag with today's stable toolchain and measured it the same way:
  480.5 KB (0.1.17 linux x86_64 is 432.3 KB, about 10% smaller), identical peak RSS
  (2.7 MB), and `status` at 171 ms — about 36 ms faster than 0.1.17, because the
  current `status` queries `link_status` and `led_info`, which v0.1.1 does not have
- Notes: `bench/bench-0.1.17-2026-12-12.md`; raw data:
  `bench/version-0.1.17-vs-0.1.1-2026-12-12.json`, `bench/solaar-2026-12-12.json`
- Unpacked the published assets and measured the real binary sizes, then updated the
  stale numbers in README and docs: linux x86_64 432.7 KB (tar.gz 214.2 KB), linux
  aarch64 477.6 KB (tar.gz 267.7 KB), windows exe 418.8 KB (zip 216.9 KB). A
  local `scripts/build-release.sh` build gives 432.3 KB / 477.4 KB / 440.3 KB — a few
  hundred bytes of toolchain drift. The published windows exe is 418.8 KB, i.e. the
  same as 0.1.16 (418.3 KB), because the windows job in `release.yml` runs stable
  `cargo build --release` and never applies the size-tuned recipe
- Replaced the remaining stale claims in README, docs/*/linux/README.md,
  docs/*/windows/install.md and docs/*/linux/monitor.md: 0.58 MB → 0.43 MB, "3 MB
  resident" → 2.7 MB, "under 1 MB RSS" → about 2.7 MB, 578.6 KB → 418.8 KB,
  status 0.1 s → 0.2 s. Earlier CHANGELOG entries quoting 432.3 KB stay as they
  were: those are local-build numbers
- No version bump (no source or packaging change: docs and bench/ only)

## 0.1.17 — 2026-12-12 (aarch64配布 / リリースビルドのstd再ビルドで約25%減 / 検査の自動化)

**日本語**
- 追加（配布）: Linuxのaarch64資産 `liGhtHUB-<ver>-linux-aarch64.tar.gz`。
  musl静的リンク（static-pie）で、Raspberry Pi OS arm64など追加のランタイムなしで
  動く。Raspberry Pi 5（DietPi / aarch64）で `--version` が 0.1.17 を返し、
  マウスを繋いでいないその環境では `status` が「hidrawノードが見つかりません」
  （rc=1）を返すことを確認。中身はx86_64版と同じバイナリ＋同じudevルール
- 変更（サイズ）: リリースビルドを nightly の `-Z build-std` と
  `-C force-unwind-tables=n` に切り替え。panic巻き戻し用のテーブルが消えて
  ダウンロードする実行ファイルが 577.3 KB → 432.3 KB（約25%減）。
  実行速度は変えず、`--version` / `status` / `dpi` / `rate` / `profile list` /
  `probe` / `--help` の出力は0.1.16とバイト単位で一致
- 変わらないこと: ソースはstableでビルドできるまま。nightlyを使うのは配布物を作る
  手順（`scripts/build-release.sh`）だけで、CIのテストjobはstableで走る
- 変更（自己更新）: `liGhtHUB update` が自分のarchの資産を選ぶ
  （x86_64の機械はx86_64、aarch64の機械はaarch64）。未知のarchは従来どおり
  x86_64を選ぶ
- 変更（debugコマンド）: `raw` のusageに `--idx <n>` を記載（実はずっと使えた）。
  16進引数が壊れている場合はデバイスを開く前に止まる
- 検証: `cargo test --release` 13 passed / 0 failed（引数パーサのテスト4件を追加）。
  実機（G PRO X SUPERLIGHT）で `status` / `dpi` / `rate` / `profile list` / `probe` /
  `raw` の出力が0.1.16と一致。windowsターゲットは `cargo check --tests` が警告0
- 内部（動作は変わらない）: unsafeブロック全35件に `// SAFETY:` を付記
  （win.rs 4 / hidpp/win.rs 30 / lang.rs 1）。引数解析を `src/cli.rs` に分離。
  hidpp.rs の公開item30件に `///`（`cargo doc --no-deps` が警告0で通る）。
  CIにテストjob（stable / linuxとwindows）と docsリンク検査、
  unsafe注釈検査を追加。scoop / winget / AUR の版とsha256を実公開と突き合わせる
  `scripts/check-manifests.py` を毎週実行し、違えば自動で直す
- 見送ったもの（実測0と確認したもの）: `#[cold]` などのinline系属性は
  配布バイナリ432.3 KBが1バイトも変わらず、`status` のCPU時間は1ms
  （残りはHID待ち）。monitorは59分でCPU 61.7ms（1コアの0.003%）、`status` の
  ピークRSS 約2.8MBで、間隔の自動調整やバッファ使い回しは効果が出ない。
  CHANGELOGの自動生成は、この実測値と日英併記の形を失うのでやらない

**English
- Added (distribution): a Linux aarch64 asset,
  `liGhtHUB-<ver>-linux-aarch64.tar.gz` — a static musl (static-pie) build that
  needs no extra runtime, for Raspberry Pi OS arm64 and similar. Verified on a
  Raspberry Pi 5 (DietPi, aarch64): `--version` reports 0.1.17 and `status`
  says no hidraw node was found (rc=1) because no mouse is attached there.
  Same binary content and the same udev rule as the x86_64 archive
- Changed (size): release builds now use nightly `-Z build-std` together with
  `-C force-unwind-tables=n`. The unwind tables disappear and the downloaded
  binary goes 577.3 KB → 432.3 KB (~25% smaller) with the same speed;
  `--version` / `status` / `dpi` / `rate` / `profile list` / `probe` / `--help`
  are byte-identical to 0.1.16
- Unchanged: the source still builds on stable. Nightly is only what
  `scripts/build-release.sh` uses to produce the published binaries, and the CI
  test job runs on stable to keep it that way
- Changed (self-update): `liGhtHUB update` picks the asset matching its own
  architecture; an unknown arch keeps taking x86_64 as before
- Changed (debug command): the `raw` usage line documents `--idx <n>` (it has
  always worked), and a malformed hex argument now stops before the device is
  opened
- Verified: `cargo test --release` 13 passed / 0 failed (4 new argument-parser
  tests). On the real device, `status` / `dpi` / `rate` / `profile list` /
  `probe` / `raw` match 0.1.16 output. `cargo check --tests` for the windows
  target is clean
- Internal (no behaviour change): every one of the 35 unsafe blocks now carries
  a `// SAFETY:` note (win.rs 4 / hidpp/win.rs 30 / lang.rs 1); argument
  parsing moved into `src/cli.rs`; 30 `///` comments on public items of
  hidpp.rs (`cargo doc --no-deps` builds without warnings); CI gained a test
  job (stable, linux and windows) plus docs-link and SAFETY-note checks;
  `scripts/check-manifests.py` compares the scoop / winget / AUR version and
  sha256 values against the published release weekly and fixes them
- Rejected after measuring: inline-style attributes such as `#[cold]` left the
  shipped binary byte-identical at 432.3 KB, and `status` spends 1 ms of CPU
  (the rest is HID waiting). The monitor uses 61.7 ms CPU in 59 minutes
  (0.003% of one core) and `status` peaks at about 2.8 MB RSS, so adaptive polling
  intervals and buffer reuse have nothing to win. The change log stays written
  by hand: generating it would lose these measurements and the bilingual form

## 0.1.16 — 2026-12-11 (スリープ明けの応答短縮 / サイズ約10%減 / Windows専用コードの分離 / パネル表示の反映)

**日本語**
- 修正（速度）: デバイスindex探索のタイムアウト設計。眠った機器は ping から
  約1秒後にしか応答を返さないのに、旧設計は8スロットすべてへ
  400/800/1200ms を3回払っていたため、最初の16要求がすべて空振りしていました。
  実測: マウスが休んだあとの `status` が 3,420ms（60〜120秒放置で再現）。
  → 応答が返るスロット（受信箱の1番目）だけが待てるようにし、他は短くした。
  60〜240秒放置後の `status`: 3,420ms → 112〜1,199ms。
  機器がまったく応答しないケースの失敗表示まで: 38.5秒 → 15.4秒。
  出力内容・終了コードは従来どおり
- 変更（サイズ）: リリースビルドを `opt-level = "z"` に。この処理はCPUではなく
  HIDの往復で律速されるため実行速度はそのままで、実行ファイルだけが約10%減る
  （ローカルリリースビルド 642.8 KB → 577.3 KB。`status` 出力はバイト単位で一致、
  `cargo test --release` 8 passed / 0 failed）。lto / strip / codegen-units は
  すでに入っていたので、これはその上に効く変更
- 変更（パネルウィジェット）: `status.json` の読み直しを15秒ごと → 5秒ごとに。
  常駐monitorは機器が push（DPIやレポートレートの変更など）を出した時点で
  約1秒で再取得してファイルを書き換えるが、applet側のタイマーが15秒だったため
  パネルの表示だけが遅れていた。読む対象はローカルの約3KBファイルで、
  デバイスI/Oは増えない。値が変わったときだけ再描画する仕組みはそのまま
- 内部（動作は変わらない）: Windows専用のコードを `src/win.rs` と `src/hidpp/win.rs`
  に分離。インラインだった `#[cfg(windows)]` 942行（クレートの24%）。
  Linuxの変更で読むファイルは main.rs 2,680 → 2,187行、hidpp.rs 1,110 → 770行。
  移動は機械的に行って行単位で照合（失われた行0）。Windowsターゲット
  （`cargo check --target x86_64-pc-windows-msvc`）は警告0で通り、
  Windows専用のテスト2件もそのまま走る
- 変わらないこと（実測記録）: コマンド別の要求数は下限に張り付いている —
  `--version` 0、`dpi`/`rate` 3、`status` 23、`profile list` 21、`probe` 31、
  `profile show` 37 往復。この実機で1往復は3〜9ms、`profile list` / `profile show` は
  `mem_read`（ワイヤで1要求16バイトが上限）が支配。`status` の約200msは実機の
  固定応答時間で、実装の overhead ではない
- 検証: 検証機（G PRO X SUPERLIGHT / 国内 G-PPD-003WL、HID++ 4.2、27機能）で
  `status` / `probe` / `monitor` / `dpi` / `rate` を実行。Linuxと
  Windowsターゲットのビルドは警告0、`cargo test --release` 8 passed / 0 failed。
  Windows版はベータ隔離のまま（windowsターゲットではビルド確認、実機未検証）

**English**
- Fixed (speed): the device-index probe paid a long timeout on every receiver
  slot. A sleeping unit answers only ~1 s after it is pinged, so the old ladder
  (400/800/1200 ms across 8 slots, 3 rounds) wasted its first 16 requests:
  3,420 ms for `status` after the mouse had been idle. Now only the slot that
  can answer gets patience. Measured: `status` after 60-240 s idle
  3,420 ms → 112-1,199 ms; the wait before "the device did not answer" when it
  never answers 38.5 s → 15.4 s. Output and exit codes unchanged
- Changed (size): release profile now `opt-level = "z"`. This code is HID
  round-trip bound rather than CPU bound, so the runtime is unchanged while the
  binary shrinks ~10% (local release build 642.8 KB → 577.3 KB; `status`
  output byte-identical, `cargo test --release` 8 passed / 0 failed).
  lto / strip / codegen-units were already set
- Changed (panel widget): `status.json` re-read every 5 s instead of 15 s. The
  resident monitor already refreshes the file ~1 s after a device push (DPI or
  polling-rate change), so only the applet's own timer was lagging. It reads a
  local ~3 KB file; no extra device I/O, repaints still only on change
- Internal (behaviour unchanged): Windows-only code moved into `src/win.rs` and
  `src/hidpp/win.rs` — 942 inline `#[cfg(windows)]` lines (24% of the crate).
  Files a Linux change touches: main.rs 2,680 → 2,187, hidpp.rs 1,110 → 770.
  Moved mechanically and verified line by line (0 lines lost);
  `cargo check --target x86_64-pc-windows-msvc` is clean and still runs its two
  windows-only tests
- Unchanged (measured): per-command request counts are at their floor —
  `--version` 0, `dpi`/`rate` 3, `status` 23, `profile list` 21, `probe` 31,
  `profile show` 37 round trips. One round trip on this device is 3-9 ms, and
  `profile list`/`profile show` are dominated by `mem_read` (wire limit 16 bytes
  per request). The ~200 ms `status` floor is fixed device latency, not overhead
- Verified on the reference device (G PRO X SUPERLIGHT / G-PPD-003WL, HID++ 4.2,
  27 features). Both targets build with 0 warnings, `cargo test --release`
  8 passed / 0 failed. Windows stays isolated as a beta (cross-checked build
  only, no Windows hardware test here)

## 0.1.15 — 2026-12-10 (Windows: exe を背景アプリ化 / zip 3点 / Windows版トレイは非実装を明示)

**日本語**
- 変更（Windows）: `liGhtHUB.exe` を GUI subsystem のexe（背景アプリ）に変更。
  どの起動方法でもコンソール窓は出ない。ターミナルから起動した時はその
  ターミナルの stdio を内部で取り直すため、出力と終了コードは従来どおり
  （cmd / PowerShell / パイプで実測）
- 追加（Windows）: 引数なしの起動（ダブルクリック、ショートカット）は
  常駐 monitor タスクの登録と稼働をサイレントに確認して終了。使い方表示は
  コンソール起動のときだけ
- 変更: 配布zipを3点（`liGhtHUB.exe`、`uninstall.ps1`、`uninstall.bat`）に。
  `launch.bat` を削除（exeの背景化で不要）、`install-monitor.ps1` も削除
  （0.1.13で本体の自動登録に置き換え済み）
- 明示（Windows版のみ）: Windows版にタスクバーのトレイアイコン（DPI数値や
  電池マーク）は方針として実装しない。低電池はトースト通知、DPIステージは
  マウス本体のLED。Linux版のKDEパネルウィジェット（`tray/`、
  `bash install-tray.sh`）は従来どおり提供
- 実機確認（Windows 11）: 窓なしのダブルクリック起動で `liGhtHUB-monitor`
  登録（最終結果 0x0）・monitor常駐・`status.json` 更新を確認。パイプ/
  ターミナルからの `--version`・`status` の出力と終了コードは従来どおり。
  `cargo test` 9 passed / 0 failed

**English**
- Changed (Windows): `liGhtHUB.exe` is now a GUI-subsystem (background) exe —
  no console window ever appears; when started from a terminal it re-adopts
  that terminal's stdio, so output and exit codes behave exactly as before
  (verified in cmd, PowerShell and pipes)
- Added (Windows): a bare start (double-click, shortcut) silently ensures the
  resident monitor task is registered and running, then exits; usage text
  only shows when a console is attached
- Changed: the zip now ships 3 files (`liGhtHUB.exe`, `uninstall.ps1`,
  `uninstall.bat`); `launch.bat` and `install-monitor.ps1` are dropped
  (obsolete thanks to the background exe and built-in auto-registration)
- Stated (Windows build only): the Windows version deliberately has no
  taskbar tray icon (no DPI or battery glyph) — low battery is a toast
  notification, the DPI stage lives on the mouse's LED. The Linux KDE panel
  widget (`tray/`, `bash install-tray.sh`) remains as before
- Verified (Windows 11): a windowless double-click registered
  `liGhtHUB-monitor` (last result 0x0), the monitor stayed resident and kept
  `status.json` fresh; piped and terminal output/exit codes unchanged.
  `cargo test` 9 passed / 0 failed

## 0.1.14 — 2026-12-10 (Linux: 内蔵自己更新と monitor 自動登録 / Windows: パッケージマネージャ導入)

**日本語**
- 追加: Linux に組み込み `liGhtHUB update`（Windowsと同じ流れ、curl と tar のみ）。
  `--check` は版の比較だけ。`--install-autoupdate` / `--uninstall-autoupdate` で
  systemdユーザータイマーによる日次チェックを登録/削除（06:30頃、都度実行で常駐なし）
- 追加: 差し替え前に新binaryの `--version` を検証（不良assetで本体を壊さない）。
  `liGhtHUB-monitor` が稼働中なら再起動。AUR等が管理するbinaryでは
  無言で失敗せず、パッケージマネージャ側での更新を案内してエラー
- 追加: Linux の `liGhtHUB monitor on` が unit 自作で登録
  （`~/.config/systemd/user/liGhtHUB-monitor.service`、実行中binaryを指す。
  unitが無い環境だけ。install-tray.sh 既導入環境のunitは触らない）
- 変更: Linux の `monitor status` がサービス有効化・稼働とunitパスを表示
- 追加: このrepoを scoop のbucketとして収録（`bucket/lighthub.json`、
  checkver/autoupdate付き）。`scoop bucket add lighthub <repo-url>` +
  `scoop install lighthub` で導入できる
- 追加: winget向けsingletonマニフェストを `packaging/winget/` に用意
  （wingetは版ごとにwinget-pkgsへPRが必要。0.1.14相当をStage、未申請）

**English**
- Added: built-in `liGhtHUB update` on Linux (same flow as Windows; curl + tar
  only). `--check` compares versions only; `--install-autoupdate` /
  `--uninstall-autoupdate` manage a daily check as a systemd user timer
  (around 06:30, one-shot, no resident process)
- Added: the new binary is verified (`--version`) BEFORE the swap, so a bad
  asset never breaks the installed one; a running `liGhtHUB-monitor` service
  is restarted. If a package manager (AUR) owns the binary the command says
  so and points to the package manager instead of failing silently
- Added: `liGhtHUB monitor on` on Linux registers the systemd user service
  itself when no unit exists (ExecStart = the running binary); units placed
  by install-tray.sh are left untouched
- Changed: Linux `monitor status` now reports the service enabled/active
  state and the unit path
- Added: the repo doubles as a scoop bucket (`bucket/lighthub.json`, with
  checkver/autoupdate): `scoop bucket add lighthub <repo-url>` +
  `scoop install lighthub`
- Added: winget singleton manifest staged at `packaging/winget/` (winget
  needs a pull request to winget-pkgs per release; staged for 0.1.14, not
  submitted yet)

## Docs-only — 2026-12-09（docs を 言語 × OS で完全分離 / full language x OS split）

- docs/ を docs/{ja,en}/{windows,linux,common}/ に再編。全ページ1言語×1OS。
  日英併記はルートREADMEと docs/README.md（入口）のみ。各ページ冒頭に
  `<!-- lang: .. os: .. -->` メタ。画像は各OSフォルダの assets/ 配下。
  linux/windows の各ガイドは install/tray/monitor/troubleshooting に分割、
  cli/benchmarks は common/、スリープ復帰記述は common/faq.md に集約
  （既存文のまま、翻訳の新規追加なし）。release-notes/ はCI入力のため現状維持。
- docs/ was split into docs/{ja,en}/{windows,linux,common}/ - one language and
  one OS per page; only the root READMEs and docs/README.md mix languages.
  Every page carries a `<!-- lang: .. os: .. -->` header; images live in the
  per-OS `assets/` folders. Text was moved verbatim, no new translations.
  release-notes/ stays as the CI input it is. Version number unchanged.

## 0.1.13 追記 — 2026-12-08 (Windows: monitor を本体に統合・デフォルトON)

バージョン番号は 0.1.13 のまま（再配布 zip は同名で差し替え）。

**日本語**
- 変更: monitor を `liGhtHUB.exe` 本体に統合。`liGhtHUB.exe monitor on|off|status`
  で ON/OFF と状態確認。`install-monitor.ps1` は不要化（deprecated、手動再登録用に残置）
- 追加: インストール後の初回デバイス操作（`status` 等）でタスク
  `liGhtHUB-monitor` を自動登録し即起動（**デフォルトON**）。
  ON/OFF は `%LOCALAPPDATA%\liGhtHUB\config.toml` の `monitor = on|off` に保存
- 変更: `monitor on` は常に登録し直し（exe の場所が変わってもタスクが
  古い exe を指し続けない）。Windows のセキュリティ方針がログオン
  トリガーの登録を拒否する環境では 5分ごと単独のトリガーに自動フォールバック
- 変更: `uninstall.ps1` はタスクを cmdlet + Task Scheduler COM の二重で削除
  （解除後に残留する ghost も消す）。`uninstall.bat` 経由でプログラム
  フォルダごと削除されるため、monitor も本体も完全に消える
- 追加: `launch.bat` — ダブルクリックで PowerShell 経由に起動する導線。窓が
  開いたままコマンド入力できる（Enter だけなら `status`、`q` で終了、
  `help` で使い方）。PowerShell が未インストールなら導入確認のダイアログを
  表示（「はい」で winget 導入、winget も無ければダウンロードページを開く）
- 実測（Windows 10.0.26300.9974）: 初期状態（config.toml 無し）で
  `status` 1回実行 → タスク Ready→Running、`config.toml` に `monitor = on`。
  `monitor off` でプロセス停止・タスク Disabled・`monitor = off`。
  隔離フォルダでの `uninstall.ps1` でタスク・残留エントリ・プロセス・
  状態ファイル・プログラムフォルダがすべて消えることを確認

**English**
- Changed: the monitor is built into `liGhtHUB.exe` — `monitor on|off|status`.
  `install-monitor.ps1` is deprecated (kept for manual re-registration only)
- Added: the first device command after install registers the
  `liGhtHUB-monitor` task and starts it (**default ON**); the switch is kept
  as `monitor = on|off` in `%LOCALAPPDATA%\liGhtHUB\config.toml`
- Changed: `monitor on` always re-registers, so the task never points at an
  old exe location; where group policy rejects the logon trigger the
  registration falls back to a 5-minute repetition only
- Changed: `uninstall.ps1` deletes the tasks via cmdlet **and** the
  Task Scheduler COM API (removes ghost entries left behind by
  `Unregister-ScheduledTask`); `uninstall.bat` also deletes the program
  folder, so monitor and app both disappear
- Added: `launch.bat` — a double-click entry point that runs the exe through
  a kept-open PowerShell window (Enter alone = `status`, `q` quits, `help`
  shows usage). With no PowerShell found it shows a dialog asking whether to
  install it (winget first, otherwise https://aka.ms/powershell)
- Measured (Windows 10.0.26300.9974): first `status` on a clean install
  registers the task (Ready→Running) and writes `monitor = on`;
  `monitor off` stops the process, disables the task, writes `monitor = off`;
  `uninstall.ps1` in an isolated folder removed task, ghost, process,
  state files and program folder

## ドキュメント再編 — 2026-12-07 (バージョン番号はそのまま: docs・CI文面のみの変更)

- ドキュメントを OS別→日英で完全分離: `docs/install-linux.(md|ja.md)` /
  `docs/install-windows.(md|ja.md)` → `docs/linux.md` / `docs/linux.ja.md` /
  `docs/windows.md` / `docs/windows.ja.md`。各ページはそのOSの内容だけで完結し、
  WinとLinuxが同一ページに混在しない。README（日英）は「OS → 言語」で分岐する
  ランディングに変更。docs/cli・docs/panel 内の相互リンクも新名前に追従。
- GitHub Releases の本文をバージョン別（更新内容・追加機能・修正バグ）に変更:
  `scripts/release-notes.py` が CHANGELOG.md の該当バージョン節から生成し、CI
  （`release.yml`）が `body_path` で渡す。これまで全リリースに同一文面が繰り返されていた
  定型文を撤去。CHANGELOG が薄い v0.1.1 / v0.1.2 は git 差分から
  `docs/release-notes/<tag>.md` で補足（v0.1.0→v0.1.1 は src 変更なしの
  8 files +158/−6・commit 71f715b。v0.1.1→v0.1.2 は日英二言語出力・
  10 files +710/−183）。既存13リリース（v0.1.1〜v0.1.13）の本文も同方式で書き換え。
- 同日の追補: トップページ（README 日英）から KDEパネル表示の節を削除し、スクリーンショット
  2枚とともに `docs/linux.(md|ja.md)` の KDE節へ移設（Linux項目にしか出さない）。OpenMouse比較表の
  「KDEパネル」にも（Linux）を明記。全リリースに `docs/release-notes/<tag>.md` の override を
  用意し、本文は「追加・修正・変更」の日英箇条書きのみ（実機確認・実測・数値は書かない）。
  override がない場合の CHANGELOG フォールバックでも測定行を除外するフィルタを
  `scripts/release-notes.py` に追加。

---

## 0.1.13 — 2026-12-07 (Windows: ダブルクリックで消せる uninstall.bat)

- 追加: `uninstall.bat`。ダブルクリックで 1) `uninstall.ps1`（タスク登録解除→
  プロセス停止→`%LOCALAPPDATA%\liGhtHUB` 削除）を実行、2) キー入力後に
  フォルダごと自己削除。実行中の .bat は自分の入ったフォルダを直接消せないため、
  %TEMP% に 3秒遅延のクリーンアップスクリプトを書いて切り離し実行する。
- CI の Windows zip は exe / install-monitor.ps1 / uninstall.ps1 / uninstall.bat
  の4点入り。`install-monitor.ps1` の完了メッセージも uninstall.bat 案内に変更。
- 補足: .ps1 はダブルクリックでメモ帳が開くだけ（実行されない）が、.bat は実行される。
  ダウンロード由来で SmartScreen 警告が出たら「詳細情報」→「実行」。
  Defender の除外設定はスクリプトでは解除しない（管理者が必要なので手動）。
- バージョン番号は Cargo.toml / Cargo.lock / packaging/aur/PKGBUILD の3箇所同期（0.1.13）。

---

## 0.1.12 — 2026-12-07 (Windows: モニターがkillで止まり続ける問題の修正)

- 原因（実測）: 0.1.11 の `-Hidden` 除去でコンソール窓が見えるようになり、その窓を
  × で閉じると exit 0xC000013A (STATUS_CONTROL_C_EXIT) で monitor が死ぬ。トリガーが
  ログオン単発だけのタスクは RestartCount 3 回を消費すると NextRun 空で次実行なし
  → 「起動してもすぐ消える」「タスクマネージャーに映らない」の実体（Defender は無罪:
  検出/遮断イベント 0件、WER クラッシュ 0件、exeハッシュはCI公開版と一致）。
- 変更: `install-monitor.ps1` を `-Hidden` に戻す。Hidden は窓だけを隠す。プロセスは
  タスクマネージャー（詳細タブ）に以前から表示される（2026-12-07 の要望も満たす）。
- 変更: ログオントリガーに加え、登録時刻起点の「5分間隔×9999日」再現実行トリガーを追加
  （ログオントリガーに付けたRepetitionは稼働中セッションでは次実行を作らない、という
  実測に基づく）。外部kill・クラッシュ後も遅くとも5分で自動復活。
- 実機確認（Windows 11 build 26300）: 再登録後 Hidden:True / Onceトリガー rep=PT5M
  dur=P9999D、20:06:00 に実プロセスをkill → 20:10:51（次の5分tick）に自動復活を計測、
  NextRun 継続・インスタンス1つ。注意2つ: RestartOnFailure(3回/分)は外部killでは
  発火しなかった。トリガーのDurationに PT0S は不可（0x80041318）→ 9999日采用。
- バージョン番号は Cargo.toml / Cargo.lock / packaging/aur/PKGBUILD の3箇所同期（0.1.12）。

---

## 0.1.11 — 2026-12-07 (Windows: 自己更新コマンド、タスク常時表示)

- 追加（Windows）: `liGhtHUB update` 自己更新。Linux版の scripts/self-update.sh +
  systemd timer に対応する組み込み実装。最新GitHubリリースの windows-x86_64.zip を
  curl.exe で取得、System32\tar.exe で解凍、`--version` 検証後に同一パスへ差し替え、
  `schtasks /Run` でmonitorを自動再開。OS同梱ツールだけをサブプロセス使用で
  新規crateなし（依存クレートゼロ維持）。JSON解析は最小自前（serde不入れ）。
- 追加（Windows）: `update --check`（比較のみ）と opt-in の日次自動チェック
  `update --install-autoupdate` / `--uninstall-autoupdate`（schtasks の 06:30 一発
  起動タスク `liGhtHUB-update`。常駐プロセスなし）。既定では登録しない。
- 安全策: 差し替え前に `.old` へ退避。新版の `--version` が期待値と違う、または
  起動不能なら `.old` を復元（bash版 self-update.sh と同じロールバック）。
  GitHub API 疎通不可は現状維持で RC=0。monitorの60秒ループはネットワーク不変
  （更新はこのコマンドを一発起動したときだけ）。
- 変更: `install-monitor.ps1` の `-Hidden` を除去。スケジュールされたタスクは
  デフォルトでタスクスケジューラ/タスクマネージャーから見える（実測 Hidden:False）。
- 変更: `uninstall.ps1` は `liGhtHUB-update`（日次チェック）も解除。
- 実機確認（Windows 11）: 0.1.10→0.1.11 の更新成功（exe差し替え、.old退避、
  monitor PID 7716 自動再開）、`update --check` up-to-date、`--install-autoupdate`
  登録→`schtasks /Run` 1回実行 RC=0→`--uninstall-autoupdate` 解除まで一気通貫。
- テスト: リリースJSON解析のユニットテスト3件（windows asset選択、asset欠落時に
  None、スペース混在JSON許容）。バージョン番号は Cargo.toml / Cargo.lock /
  packaging/aur/PKGBUILD の3箇所同期（0.1.11）。

---

## 0.1.10 — 2026-12-06 (Windowsビルド追加)

- 追加: Windows対応。HID++ 2.0のプロトコル層は不変で、デバイスの発見とI/Oだけを
  cfgで分離してSetupAPI/HID APIに差し替えた。Win32呼び出しはすべてソース内で
  自己宣言（extern "system"）し、依存クレートゼロを維持。読み取りは
  OVERLAPPED+WaitForSingleObject。他アプリがエミュレートする仮想機器
  （パスに "lghubdevice" を含むもの）には通信しない。
- 実機確認（Windows 11、Linuxと同じ機種: PRO X Wireless / レシーバー046D:C547）:
  status（英語/日本語）、バッテリー83%（discharging）、DPI現在1800、
  ポーリング1000Hz、オンボードプロファイル5件。exe 578.6 KB（0.1.10）。
  udevルール・ドライバ導入・管理者権限は不要（通常ユーザーで動作）。
- 追加: `install-monitor.ps1`（タスクスケジューラのログオントリガーで
  `liGhtHUB monitor 60` を常駐。systemdユーザーサービスのWindows相当。
  非管理者・単一インスタンス・実行時間制限なし）と `uninstall.ps1`
  （タスク・起動中プロセス・%LOCALAPPDATA%\liGhtHUB を削除。再実行可）。
- 実測: monitor常駐 WorkingSet 約5.4MB（ピーク約5.6MB、CPU 0.02秒、起動約4秒後、
  1試行）。WorkingSetは共有ページを含む指標なのでLinuxのRSS（VmRSS 2.9MBなど）と
  直接比較しないこと（docs/install-windows に指標名を併記）。
- 変更: WindowsでLANG/LC_ALLが空（cmd.exeやタスクスケジューラのセッション）の
  とき、システムUI言語（GetUserDefaultUILanguage、ja=0x11）にフォールバック。
  日本語Windowsで日本語出力をRC=0で実測。
- 変更: `--peak-rss` はWindowsでK32GetProcessMemoryInfoのPeakWorkingSetSizeを
  表示（実測5.8 MB。LinuxのVmHWMと混同しないよう指標名を明示）。
- 変更: Windowsのstatus既定ファイルは %LOCALAPPDATA%\liGhtHUB\status.json
  （LIGHTHUB_STATUS_FILE で上書き可。temp+rename挙動はそのまま）。
- 変更: デスクトップ通知はWindowsでトースト。unixと同じone-shot方式
  （powershell.exe を1回だけ起動。新常駐なし）。`notify-test` はRC=0で
  「通知を送信しました」を印字（トーストの画面表示そのものは目視確認遺留）。
- 追加: CI release に windows-x86_64 ジョブ（windows-latest既定のMSVCターゲット、
  exe+ps1 2本のzip。既存 linux-x86_64 ジョブは不変）。
  *CI実行済み・確認完了（2026-12-06、run #12 / tag v0.1.10）: linux-x86_64・
  windows-x86_64 とも success。zip内exe 439.8 KBをダウンロードして
  `liGhtHUB.exe --version` = liGhtHUB 0.1.10 を実測。

## 0.1.10 のまま行う修正 — 2026-12-06 (install-monitor.ps1のみ。exeバイナリ不変)

- 「タスクマネージャーにも何もない」の実測記録: monitorは23:11:33〜23:41:30まで常駐しstatus.jsonを更新（最終サンプル battery 81 / ok true）。その後プロセスは終了コード0xC000013Aで死亡（WER 0件・Application log異常0件＝クラッシュではない。タスクマネージャーの「タスクの終了」やtaskkill相当の外部kill）。タスクのトリガーはログオンのみなので、kill後は再度ログインするまで復活しなかった。
- install-monitor.ps1に `-RestartCount 3 -RestartInterval 1分` を追加（プロセス異常終了時に1分間隔で最大3回自動再起動）。自分のPCには Set-ScheduledTaskで即時適用し、実測で RestartCount=3 / PT1M / Hidden / IgnoreNew を確認。monitor再開も実測: PID 12088、status.json 23:53:02にサンプル書込み（battery 81・ok true）。
- uninstall.ps1は先にタスクを登録解除するため、意図的な削除は自動再起動しない（冪等性は維持）。
- 「exeを実行しても何も表示されません」はUX上の仕様: ダブルクリックはconsoleが瞬時に閉じる（使い方の表示のみ）。同じDownloadsのexeで `status` を直接実行しRC=0・通常出力（ポーリング1000Hz・profile情報）を再確認済み。実行方法はREADME/docsに `.\liGhtHUB.exe status` として記載済み。
- Release zip内のinstall-monitor.ps1は次回リリースまで0.1.10のまま旧版。自分のPCは Set-ScheduledTask 適用済みなので影響なし（Downloadsのps1を再実行すると自動再起動設定は外れる）。

## Docs-only — 2026-12-06 (バージョン番号はそのまま: 資料のみの変更)

- Windows実機での「起動しない」を再現・原因特定・対処を文書化（バージョンは0.1.10のまま）。
  - 原因1: GitHubからダウンロードしたzipの解凍ファイルに残るゾーンマーク（Zone.Identifier、ZoneId=3、HostUrl=github.com）+既定の実行ポリシーRemoteSignedにより、`install-monitor.ps1`が`UnauthorizedAccess`（about_Execution_Policies）で実行不可。自分のPCで再現。
  - 対処: `Get-ChildItem | Unblock-File`、または`powershell -ExecutionPolicy Bypass -File .\install-monitor.ps1`。対処後はRC=0、タスク登録、monitor常駐（status.json ver 0.1.10・battery 82）を実測。exe自体はポリシーの影響を受けず、同じDownloads経路で`--version`/`status`がRC=0（クラッシュレポート0件、Defender検疫なし）。
  - 原因2: exeのダブルクリックは使い方表示だけで終了する（コンソールアプリの仕様）。「起動しない」に見える。PowerShellでは先頭`.\`付きで実行する旨をREADME（日英）とdocs/install-windows（日英）に追記。
- README（日英）のWindows節: monitor導入コマンドを`powershell -ExecutionPolicy Bypass -File .\install-monitor.ps1`に変更し、マーク（Zone.Identifier）と`.\`前置の説明を追加。
- docs/install-windows（日英）に「起動しないとき」セクションを追加（上記の実測値つき）。

- README（日/英）をトップページとして再構成: 冒頭にアプリ説明と依存ゼロ・
  サイズの実数値、「すぐ試す」をLinux/Windowsの節に分割（WindowsはReleasesの
  zipとビルド併記、スリープ時のエラー文言を追加）、Linux/Windows対応早見表を
  新設、資料表に対象OSの列を追加、スリープ注意とKDEセクション（Linux限定明示）
  を移動。削除した事実はなく、移動と再配置のみ。
  - v0.1.10のRelease生成後、READMEのサイズ表記を実測値に修正:
    zip内のexeは439.8 KB（CIのMSVCビルド。自分のPCでのローカルビルドは578.6 KBでツールチェーン差）、Linux tar.gz内は594.0 KB。zip展開して
    `liGhtHUB.exe --version` = liGhtHUB 0.1.10 を実測（2026-12-06）。

README をランドページ化（参考: readme-checklist, GitHub Docs「セクションを折りたたむ」,
Documentation 101 の分割指針）。613行の日英1ファイル →
- README.md / README.ja.md（各 ~160行、うち折りたたみ済み。言語リンクで分岐）
- docs/install-linux.md / .ja.md（ビルド・udev・更新・削除・トラブル）
- docs/cli.md / cli.ja.md（コマンド全表・出力言語・ボタンシンボル・永続化・機種固有挙動）
- docs/panel.md / panel.ja.md（applet+monitor構成）
- docs/benchmarks.md / benchmarks.ja.md（実測比較・再現手順）
内容は削除せず移動。折衷: OS別分割は「運用資料(install)のみOS単位」。CLI表と実測は
OS非依存なので1組に統一し、Windows実装時に docs/install-windows.md を追加する枠を用意。
実在しないコマンド表記1件を修正（`profile buttons` → `profile show` が現在の割当を表示）。

リポジトリ整理（同じくユーザー影響なし）:
- bench系を `bench/` に集約（bench.py / bench2.py / *-results.json / make_comparison.py / comparison.html。相互パスは脚本内も追従、再生成動作を実走確認）
- 社内用の `PUBLISH.md` と `profile-backup/` をgit追跡から外し .gitignore へ（手元ファイルは残る。GitHub上だけ非表示）
- `PUBLISH.md` は履歴ごと削除（git filter-branchで全コミットから除去、タグ v0.1.0〜v0.1.9 は
  内容同一のまま新SHAへ付け替え直して再push。全ツリーの差分はゼロを実測で確認）

## 0.1.9 — 2026-12-05

追加 / Added
- `uninstall.sh`（気に入らなかった場合の一括削除: monitorサービス・applet・
  plasmashell drop-in・状態ファイル。再実行安全。udev rule・self-update timer・
  バイナリは別オプトインなので案内して残す）とREADME「Uninstall / 削除」節（日英）
- `uninstall.sh` (one-shot removal of everything install-tray.sh installed:
  monitor service, applet, plasmashell drop-in, status files; re-runnable.
  Opt-in extras — udev rule, self-update timer, binary — are reported, not
  removed) plus README "Uninstall" sections in both languages

数値 / Numbers
- バイナリ不変 594.0 KB（script・docsのみ）
- binary unchanged 594.0 KB (script + docs only)

## 0.1.8 — 2026-12-05

追加 / Added
- パネルappletのホバーツールチップに稼働中のmonitorのバージョンを表示。
  status.json へ `ver` を常時書く（スリープ中の ok:false でも書く）ため、
  表示される版は常に実際に動いている版。applet側は `ver` のない旧ファイルでは
  行を表示しない
- The applet's hover tooltip now shows the version of the running monitor.
  The status JSON always carries a `ver` field (also in the ok:false sleep
  state), so the shown version is the one actually running; the applet hides
  the line for old files without it

数値 / Numbers
- バイナリ 593.9 KB → 594.0 KB（+16 B、format文字列のみ）
- binary 593.9 KB → 594.0 KB (+16 B, format strings only)

## 0.1.7 — 2026-12-05

### 追加
- `scripts/update.sh`: git pull → cargo build/test → monitor再起動 の一括
  （開発用チェックアウト向けの更新手順）。
- `scripts/self-update.sh` + `scripts/install-self-update.sh` /
  `scripts/uninstall-self-update.sh` + systemd user timer
  （`liGhtHUB-self-update.timer`、1日1回・都度起動で常駐なし）:
  GitHub Releases の最新tagを `--version` と比較し、違えば linux-x86_64
  アーカイブを取得して atomic に差し替え → 起動確認 → service 再起動、
  失敗時は旧バイナリへロールバック。依存は curl と tar のみ。
  `--check` で差分表示のみ。既定の対象は `~/.local/bin/liGhtHUB`
  （`.service` の `LIGHTHUB_BIN` で変更可）。
- README に「Updating / 更新手順」節（日英）。

### 数値
- バイナリは不変（593.9 KB。追加はスクリプトとunitのみ）。

### English
- Added `scripts/update.sh` (pull + build + test + restart the monitor in one step)
  for dev checkouts.
- Added a Release-channel self-update: `scripts/self-update.sh` (+ install/uninstall
  helper and a daily systemd user timer, one-shot — no resident process). It
  compares `--version` with the latest GitHub Release tag, downloads the
  linux-x86_64 asset, swaps the binary atomically, verifies it, restarts
  `liGhtHUB-monitor`, and rolls back on failure. curl + tar only. `--check` is
  read-only. Default target is `~/.local/bin/liGhtHUB` (override with
  `LIGHTHUB_BIN` in the unit).
- README gained an "Updating / 更新手順" section (both languages).
- Binary unchanged (593.9 KB — scripts and units only).

---

## 0.1.6 — 2026-12-05

### 修正
- スリープ復帰直後のチャンク読み（デバイス名やメモリ-read）でデバイスが短い応答を
  返すことがあり、従来は Rust の panic（range end index out of range）で
  プロセスが落ちていた（実機で1回再現）。短い応答はエラーとして案内を返す
  （「デバイスからの応答が短い（起動直後？もう一度実行）」）ようにした。

### 数値
- バイナリ 593.6 KB → 593.9 KB。
- 同日夜（19:50-20:15）にこのビルドで再測し、朝の実測と併記した（README比較表）。
  夜間はデバイスの応答が遅くなる: monitor常駐 VmRSS 約3.0 MB、`watch` 2.9 MB、
  ワンショット VmHWM 2.8 MB、プロセス起動のみ 0.445 ms、`status` 約207 ms
  （スリープからの初回は約3.4秒）。同セッションで再測した `solaar show` は
  約2.9秒で、倍率（約14倍）は朝・夕で変わらなかった。

### English
- Fixed: right after waking up the device sometimes answers chunked reads (device
  name, memory) with short replies; that used to abort the process with a Rust panic
  (reproduced once on real hardware). Short replies now return a plain error telling
  you to run again.
- Binary 593.6 KB → 593.9 KB. Evening re-measure with this build (19:50-20:15)
  is kept next to the morning run in the README tables: monitor VmRSS ~3.0 MB,
  `watch` 2.9 MB, one-shot VmHWM 2.8 MB, startup 0.445 ms, `status` ~207 ms at
  night (vs 112 ms in the morning — the device answers slower at night). `solaar show`
  re-measured in the same session: ~2.9 s; the ~14x ratio is unchanged either way.

---

## 0.1.5 — 2026-12-05

### 追加
- 低バッテリーのデスクトップ通知（`monitor` に内蔵。Solaar と同じ目的、実装は独立）。
  20%以下で1回、10%以下で緊急度を上げてさらに1回。しきい値を**跨いだ縁のみ**で発火するので
  低い間は繰り返さない。充電中は抑止（意図的に上がるため）、25%以上に復帰で再構え。
  送信は freedesktop のデスクトップ通知（`notify-send` を一発起動するだけ。
  新しい常駐プロセスも Rust 側の依存も増えない）。`notify-send` が無い環境は
  journal へ1行出して監視はそのまま継続。
- `notify-test` — 自分のデスクトップで通知経路を確認するコマンド。
- 単体テストを2件追加（`cargo test`、依存ゼロのまま）。境界判定は純関数
  （`battery_crossing`）として分離し、10%までの放電を実機で用意できない代わりに
  網羅テスト。通知経路は dbus-monitor で Notify 呼び出し（アプリ名 liGhtHUB）を
  1回観測して確認。

### 変更
- 機種ごとの feature 挙動フォールバックを **QUIRKS テーブル**（静的データ）に集約
  （libratbag の機種クィークの考え方。コード流用なし）。0x1D4B「照会非対応
  （プッシュ通知経由で検知）」と 0x8070「ファームウェア駆動」は 0.1.3 と同じ文言。
  今後機種を増やすとき、ここに行を足すだけで新規 I/O はゼロ。

### 数値
- バイナリ 550.4 KB → 593.6 KB。

### English
- Low-battery desktop notices inside `monitor` (same goal as Solaar, independent code):
  once at 20%, once with critical urgency at 10%. Edge-triggered — no repeats while the
  level stays low — suppressed while charging, re-armed at 25%+. Sent by spawning
  `notify-send` (no new resident process, no new dependencies); a missing tool logs one
  journal line and monitoring continues. Added `notify-test` to verify the notification
  path on your own desktop. Two unit tests (`cargo test`, still zero dependencies):
  the crossing decision is isolated as a pure function since a discharge to 10% cannot
  be produced on demand; the notification path was verified by observing one Notify call
  on the session bus with dbus-monitor.
- Per-feature fallbacks now live in a static QUIRKS table (the libratbag device-quirk
  idea, no code reuse); same wording as 0.1.3 for 0x1D4B / 0x8070.
- Binary 550.4 KB → 593.6 KB.

---

## 0.1.4 — 2026-12-05

- パッケージ修正: AUR PKGBUILD の pkgver が 0.2.0 のままだった(参照先 v0.2.0 タグは
  削除済みのため取得が壊れていた)。0.1.4 に更新。
- アプレット metadata.json の Version が "1.0" だったのをリリースのバージョン番号(0.1.4)に統一
  (デプロイ済みコピーの版確認を可能にするため)。
- `--version` / `-V` を追加(Cargo.toml のバージョン番号をそのまま表示。タグとバイナリの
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
  USB に何も出ないファームウェア内ボタンも見える設計（対応機種の例: G502 HERO の
  libratbag レポート）。検証機ではボタン数読み出し（5）まで成功、通知配信は未確認。
- `profile copy <元> <先>` — 読み戻し検証付きのプロファイルコピー。
  実機で `copy 1 2` → 内容一致 → 元ファイルへ復元まで確認済み。
- 電池履歴 — `monitor` が電池パーセントの**変化点**を最大720点（既定60秒間隔で約12時間）
  `status.hist` に保存。パネルアプリットのツールチップにスパークラインで表示。
- `status` にリンク状態・LED 能力の行を追加。**非対応の機種は「照会非対応」等と正直に表示**し、
  値を捏造しない（検証機: リンク照会 0x1D4B は error 0x07、LED 照会 0x8070 は error 0x05。
  どちらも推測ではなくエラーコードに基づく表示）。
- `raw <featureID> <fn> [hex...]]` — デバッグ用 RAW HID++ リクエスト。`--idx` で対象デバイスを指定。

### 変更
- `monitor` は接続を開きっぱなしにし、プッシュ通知（設定変更・リンク・スリープ復帰など）を
  待って即再サンプルする方式に変更。**定期ポーリング間隔（60秒）は従来どおり**で、
  無変化時のデバイスアクセス頻度は変わらない。DPI切替などの反映遅延が
  最大60秒 → 実質15秒以内（パネル側のファイル読み更新は15秒。ファイルのみでデバイス動作なし）。
- アプレット: ツールチップに電池履歴グラフ（2点以上ある時だけ表示）。

### 実機で実装見送り（プロトコルの証拠あり）
- **リフトオフ距離調整**: 検証機の feature table（27件）に対応機能なし。G HUB にもこの機種の設定なし。
- **軸別 DPI**: 0x2201 GetSettings は X/Y 相当の2値を返すが、SetSettings 書き込みは
  2通りのフレームを試みいずれも読み戻しで不変（デバイスが受け付けない）。単一値運用が正しい。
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
  ピークRSS 2.7MB(VmHWM)、単一ファイル約550KB。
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

