# 外部提案20項目の技術検証（2026-12-11 / 2026-12-12 実行）

実装はしていない。検証のためだけの一時ビルドは `target/probe-*`（git対象外）に作り、
リポジトリのソース・Cargo.toml は 1行も変えていない。HEAD は `6729ff1`（v0.1.16）のまま。

検証対象のソース構成（実測）: `src/main.rs` 2187行 / `src/hidpp.rs` 770行 / `src/hidpp/win.rs` /
`src/win.rs` / `src/lang.rs`。テスト `#[test]` は 10箇所（Linux側で見える実効8件、8 passed）。

---

## 0. 検証で使った一次データ

### 0.1 CPUとI/Oの配分（高速化系の項目の評価基準）

実機（G PRO X SUPERLIGHT / receiver 046d:c547 / hidraw3）が起きた状態で `status` を3回:

```
run1: wall=221ms  run2: wall=208ms  run3: wall=207ms
children total: user=1ms sys=2ms      （3回合計のCPU時間）
```

= 1コマンドあたりのCPU使用は約1ms、実時間の99.5%はHID往復待ち。
往復内訳（0.1.16で実測済み）: `--version` 0往復 / `dpi`・`rate` 3往復(25ms) / `status` 23往復(206ms) /
`profile list` 21(189ms) / `probe` 31(261ms) / `profile show` 37(332ms)。1往復=3〜9msでデバイス側の固定応答。

常駐monitorの実測リソース（稼働109分時点）:

```
CPUUsageNSec=6009000        # 109分でCPU 6.0ミリ秒（0.0015%）
MemoryCurrent=659456        # cgroup
VmRSS=2812 kB  RssAnon=176 kB
```

### 0.2 バイナリの内訳（cargo-bloatの代替: nm -S + readelf）

`strip=false` の暫定ビルド（2.9 MB）でシンボルサイズを集計。strip済み実体の `.text` は 418.6 KB。

| 分類 | KB | .textに占める |
|---|---|---|
| backtrace / gimli / addr2line | 158.8 KB | 37.9% |
| other（std/coreのジェネリックス） | 154.0 KB | 36.8% |
| liGhtHUB自身のコード | 70.0 KB | 16.7% |
| core::fmt | 18.3 KB | 4.4% |
| std::io/fs/process | 16.3 KB | 3.9% |
| panic機構 | 5.0 KB | 1.2% |
| alloc | 2.5 KB | 0.6% |

最大の単一シンボル: `liGhtHUB::main` 39.1 KB、`std::backtrace_rs::symbolize::gimli::Cache` 20.1 KB、
`liGhtHUB::cmd_profile` 11.9 KB、`std::sys::process::unix::Command::spawn` 11.4 KB。

セクション（x86_64 Linux, 577.3 KB）: `.text` 418.6 KB / `.rodata` 52.5 KB / `.eh_frame` 45.1 KB /
`.eh_frame_hdr` 7.2 KB / `.gcc_except_table` 5.9 KB。

Windows側（v0.1.16公開assetの liGhtHUB.exe 418.3 KB）: `.text` 312.8 KB / `.rdata` 91.1 KB /
`.pdata` 10.6 KB → コード+定数で 404.7 KB。Linux側の同種 471.1 KB より約14%小さい。
差は主にstdのプラットフォーム層（Linux側に `Command::spawn` 11.4KB、posix fs/process, ioctl系が入る）。
= 「Windowsが小さい」ことは異常ではなく、対策すべき無駄も検出されなかった。

### 0.3 ビルド設定の実測（Cargo.toml）

```
opt-level = "z"  lto = true  codegen-units = 1  panic = "abort"  strip = true
[dependencies]  （空）
```

### 0.4 プロトコル実測（スリープ時の挙動）

monitorを止めて、Pythonからhidraw3へ直接フレームを送った（deviceIndex 0xFF / 1 / 0 に Ping と
GetFeature 0x1D4B）:

```
hidraw3 idx=receiver 0xFF  Ping               frames=4 matched=0 first=10ff8f00110100
hidraw3 idx=receiver 0xFF  GetFeature 1D4B    frames=3 matched=0
hidraw3 idx=slot 1 mouse   Ping               frames=1 matched=1   first=1101001104025a000000
hidraw3 idx=slot 1 mouse   GetFeature 1D4B    frames=1 matched=1
hidraw3 idx=slot 0         Ping               frames=3 matched=0   first=10008f00110800
```

= 対象の端末が起きている限り slot 1 は即答する。receiver 自身の hidrawノード（0xFF/0）は
要求に応答せず、0x8F（HID++ 1.0の wireless status）の通知を出すだけ。
つまり「端末が寝ている」状態を、クエリで事前に知る手段はこのインターフェースには無い。
0.1.16 の 15.37秒（一度も応答なし）は仕様上の下限に近い。0xFF/0 への2往復（約0.3秒）は捨てられる。

HID++ 2.0 の仕様（osoyoo HID++2.0 / github gist 60ac9d383e80b5583894）でも
1関数 = 1リクエスト + 1応答、パラメータは short 3バイト / long 16バイトまで。
**複数 feature を1レポートで問い合わせるバッチリクエストは存在しない。**

---

## 1. 軽量化の実測ラダー（build-std 系）

`-C force-unwind-tables=n` だけstableで足しても変化なし（stdがプリコンパイル済みのため）。
nightly + rust-src を入れて再ビルドすると効果がでた。

| 構成 | size | 増減 | 備考 |
|---|---|---|---|
| 現状（stable, 0.1.16） | 577.3 KB | 基準 | |
| stable + `-C force-unwind-tables=n` | 577.3 KB | 0% | 効果なし（stdが別ビルド） |
| nightly + `-Zbuild-std=std,panic_abort` | 509.2 KB | -11.8% | panicメッセージは残る |
| 同上 + `-C force-unwind-tables=n` | **431.5 KB** | **-25.3%** | `.eh_frame` 45.1 KB → 48 B。panicメッセージ15種そのまま |
| nightly + `-Cpanic=immediate-abort` | 250.6 KB | -56.6% | 提案の `build-std-features=panic_immediate_abort` は 1.102-nightly では廃止、`panic = "immediate-abort"`（Cargoのunstable feature）または `-Zunstable-options -Cpanic=immediate-abort` に変更 |
| 同上 + `-C force-unwind-tables=n` | **209.5 KB** | **-63.7%** | panicメッセージ文字列 0、backtrace/gimli文字列 0 = パニック時に無言でabort |

動作確認: `-Cpanic=immediate-abort` で作った 250.6 KB のバイナリで実機 `status` を実行 →
`rc=0`、出力641バイト、**既存バイナリの出力と差分0行**。ユーザー向けの表示経路はpanicを使っていないため
影響しない（`src/hidpp.rs` のテスト1件の `unwrap()` を除き unwrap/expect は6箇所、`panic!` は0、
境界チェックのある添字アクセスが40箇所）。

ビルド時間: 通常3.1秒 → build-stdで11〜17秒。

導入の代价: nightly と rust-src の固定、Cargo.toml に `cargo-features = ["panic-immediate-abort"]` が要る形、
nightlyの仕様変更への追随（実際に上記のflag変更がこのnightlyで起きた）。

---

## 2. クロスコンパイル（aarch64）の実測

`rustup target add aarch64-unknown-linux-musl` 後、`cargo build --release --target aarch64-unknown-linux-musl`
はリンクで失敗: `/usr/bin/ld: unrecognized option '--fix-cortex-a53-843419'`（CachyOSのldがmusl用errata引数を知らない）。
`RUSTFLAGS="-C linker=rust-lld"` で解決し、追加のシステムパッケージは不要だった（rust-lldはtoolchain同梱）。

生成物 603.7 KB（statically linked, stripped）を Raspberry Pi 5（DietPi, aarch64）へ転送して実行:

```
aarch64
liGhtHUB 0.1.16
エラー: hidrawノードが見つかりません
```

= ARM機で動くことが実機で確認できた。Logitech マウスを繋いでいないPiなので2行目は正しい挙動。

---

## 3. その他の確認

- `docs/{en,ja}/README.md` は**手動のページ表**（page + contentsの2列）。見出しの自動抽出は無い。
  見出し数は最大5個/ページ（cli.md, benchmarks.md）。docs直下は24ページ、`docs/release-notes/` は16ファイルでCI入力。
- ローカル相対リンクの機械検査は既に一度実行済み: 134検査 / broken 0。
- CI workflow は `.github/workflows/release.yml` のみ。テスト/ベンチ/リンク検査のworkflowは無い。
  GitHub Runner に HID デバイスは無いので、実機レイテンシの回帰検知はCIでは原理的にできない。
- `git-cliff` / `cargo-bloat` は未導入。`cargo doc --no-deps` は導入済み同等で動作し 78 HTML を生成
  （ただし `src/main.rs` の `pub` アイテムは0、`src/hidpp.rs` は8）。
- `cargo miri` は miri component 未導入＋`unsafe` 35箇所はすべてWindows側のWin32 FFI
  （`src/win.rs` / `src/hidpp/win.rs` / `src/lang.rs`）で、miriはWin32 APIを解釈できない。
- CHANGELOG は 624行・21節の日英手書き（実測値を含む表あり）。コミットメッセージは一部
  `docs:` / `feat(windows):` / `release(vX):` の形になっているが、release notes は
  `docs/release-notes/<tag>.md` の override（数値を書かない規約）が正で、CHANGELOGとは目的が違う。
- udev: `99-liGhtHUB.rules` は `SUBSYSTEM=="hidraw", ATTRS{idVendor}=="046d", TAG+="uaccess"` のみ。
  個別 product ID は使っておらず、既に「Logitech全体をuaccessで許可」の形。
