<!-- lang: ja / os: common -->
# リソース比較（実測）

[README](../../../README.ja.md) へ戻る · English: [benchmarks.md](../../en/common/benchmarks.md)

同一マシンで 2026-12-05 に 0.1.6時点のコードで実測。G HUB の数値のみ
ユーザー報告（Linuxネイティブビルドが無いため本マシンでは直接比較不可）。

**サイズの表記は KB / MB、小数点1桁まで**（448.4 KB、2.8 MB。1 KB = 1000 B で、
`/proc` の kB 目盛りと同じ）。1000バイトに満たない値（プロトコルの欄、小さな差分）
と、コマンドの出力をそのまま引用した箇所（`VmHWM: 2716 kB` のようなコード）だけは
そのまま書きます。これは `scripts/check-size-units.py` が検査し、
`bash scripts/check.sh` に入っています。

同日の朝・夕の2回分の実測を残す。夜間は2.4GHz経路の応答が遅くなり絶対値が
上がるが、比較倍率は変わらなかった（朝: 1,624ms/112ms ≒ 14倍、
夕: 2,893ms/207ms ≒ 14倍）。

2026-12-12 に 0.1.17 で測り直した値を **2026-12-12 の行として併記**した。
古い行は 0.1.6 時点の記録としてそのまま残してある（いつ・どの版で測ったかが
分からなくならないようにするため）。

## 常駐プロセス

| 常駐 | RSS | アイドルCPU |
| --- | --- | --- |
| liGhtHUB monitor | 約3.0 MB（稼働中サービス実測・夕再測。朝は約2.9 MB） | 0.00 秒/45秒 |
| liGhtHUB watch | 2.8 MB（夕再測。朝は2.7 MB） | 0.00 秒/45秒 |
| liGhtHUB monitor（0.1.18 / 2026-12-13） | 2.8 MB（`monitor 60` を13分動かした後の `VmRSS` = `VmHWM`。受信機2台つながった状態） | 上の行と同じ |
| liGhtHUB monitor（0.1.17 / 2026-12-12） | 2.7 MB（`monitor 60` 起動の15秒と45秒時点。90秒で 2.8 MB） | 90秒窓では測定不能（`/proc` のCPU目盛りが10ms単位で、`monitor 60` は90秒で1回しか動かない）。59分間の strace 実測では 149.6 ms / 3,422 回 = CPU 0.004%（2026-12-11） |
| ratbagd (libratbag) | 7.8 MB | ほぼ 0 |
| pxmouse daemon (Python) | 24.0 MB | 0.07 秒/45秒 |
| Solaar GUI | 119 MB | 起動0.36秒、以後ほぼ0 |
| G HUB (Windows・参考) | 約350〜700 MB+リーク報告 | スパイク報告あり |

## ワンショット実行

| コマンド | 経過時間 | ピークRSS |
| --- | --- | --- |
| `liGhtHUB status` | 約112 ms（朝）/ 約207 ms（夕再測・同一コード。実機起こし済み。スリープからの初回は起床待ちで約3.4秒。プロセス起動だけなら0.45 ms） | 2.8 MB |
| `solaar show` | 約1.6 秒（朝）/ 約2.9 秒（夕再測・liGhtHUB夕値と同セッション） | 約100 MB |

両セッションとも `solaar show` は `liGhtHUB status` の約14倍遅い。

同じ表を 0.1.17 で測り直したもの（2026-12-12 08:51、交互に6回・同セッション）:

| コマンド | 経過時間（中央値） | ピークRSS |
| --- | --- | --- |
| `liGhtHUB status`（0.1.17） | 207 ms（最小204 / 最大209。スリープ明けの初回は1.9秒） | 2.7 MB |
| `liGhtHUB probe`（0.1.17） | 279 ms（最小278 / 最大281） | 2.7 MB |
| `solaar show`（solaar 1.1.20） | 336 ms（最小333 / 最大349） | 100.5 MB |

この日の倍率は 1.6倍だった。2026-12-05 の約14倍と同じ値にはならない。
比較の絶対値は、そのときの solaar の版・時間帯・機器の起き方に大きく依存する。
liGhtHUB 側のピークRSSは 0.1.6 のときと変わっていない。

## インストール規模

| | サイズ |
| --- | --- |
| liGhtHUB（0.1.8 時点） | 単一ファイル 約594.0 KB |
| liGhtHUB 0.1.21（linux x86_64） | 449.4 KB（公開アーカイブ 221.9 KB。`scripts/build-release.sh` のローカルビルドは 448.9 KB） |
| liGhtHUB 0.1.21（linux aarch64） | 492.4 KB（musl静的リンク。公開アーカイブ 275.3 KB） |
| liGhtHUB 0.1.20（linux x86_64） | 448.4 KB（公開アーカイブ 221.6 KB。`scripts/build-release.sh` のローカルビルドは 447.9 KB） |
| liGhtHUB 0.1.20（linux aarch64） | 491.5 KB（musl静的リンク。公開アーカイブ 275.1 KB） |
| liGhtHUB 0.1.20（windows exe） | 434.7 KB（zip 224.4 KB。Windows の CI は `cargo build --release` のみで、サイズ最適化手順は使っていない） |
| liGhtHUB 0.1.19（linux x86_64） | 445.6 KB（公開アーカイブ 220.6 KB。`scripts/build-release.sh` のローカルビルドは 445.2 KB） |
| liGhtHUB 0.1.19（linux aarch64） | 488.9 KB（musl静的リンク。公開アーカイブ 274.1 KB） |
| liGhtHUB 0.1.19（windows exe） | 431.6 KB（zip 223.4 KB。Windows の CI は `cargo build --release` のみで、サイズ最適化手順は使っていない） |
| liGhtHUB 0.1.18（linux x86_64） | 439.9 KB（公開アーカイブ 217.8 KB。`scripts/build-release.sh` のローカルビルドは 439.4 KB） |
| liGhtHUB 0.1.18（linux aarch64） | 484.3 KB（musl静的リンク。公開アーカイブ 271.1 KB） |
| liGhtHUB 0.1.18（windows exe） | 426.0 KB（zip 220.3 KB。Windows の CI は `cargo build --release` のみで、サイズ最適化手順は使っていない） |
| liGhtHUB 0.1.17（linux x86_64） | 432.7 KB（公開アーカイブ 214.2 KB。`scripts/build-release.sh` のローカルビルドは 432.3 KB） |
| liGhtHUB 0.1.17（linux aarch64） | 477.6 KB（musl静的リンク。公開アーカイブ 267.7 KB） |
| liGhtHUB 0.1.17（windows exe） | 418.8 KB（zip 216.9 KB。Windows の CI は `cargo build --release` のみで、サイズ最適化手順は使っていない） |
| Solaar+Piper+libratbag | 13.4 MB + Python/GTK一式 |
| G HUB（報告値） | 4 GB超 |

0.1.21 から、リリースには Windows 向けアーカイブを含めない。Windows の数値は
最後に同梱された 0.1.20（434.7 KB。zip 224.4 KB）までが実測で、それ以降の版の
Windows バイナリは作っていない。

## G HUB の数値の出典

ユーザー報告（HardForum: 6プロセス計約700MB、ghub-fix: エージェント約100MB起動→
200〜330MB/日リーク、Reddit: RAM約4GB・ディスク4GB超）。

## 再現方法

測定スクリプトと生データは本リポジトリの [`bench/`](../../../bench/) にある:
`bench.py` / `bench2.py`、`bench-results.json` / `bench2-results.json`。
比較ページ `comparison.html`（同フォルダ）は `make_comparison.py` が
このJSONから再生成する。

2026-12-12 の測りは `bench/bench-version.py`（標準ライブラリのみ）:

```
bash: cd ~/projects/liGhtHUB
bash: systemctl --user stop liGhtHUB-monitor.service
bash: python3 bench/bench-version.py ./target/release/liGhtHUB 0.1.17 out.json
bash: systemctl --user start liGhtHUB-monitor.service
```

`--run "status"` で測るコマンドを替え、`--ab <別のバイナリ>` で2つのビルドを
交互に実行できる（機器の状態を揃えたまま比較するため）。生データは
`bench/version-0.1.17-vs-0.1.1-2026-12-12.json` と `bench/solaar-2026-12-12.json`、
測定ノートは `bench/bench-0.1.17-2026-12-12.md`。
