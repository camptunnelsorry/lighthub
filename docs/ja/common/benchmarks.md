<!-- lang: ja / os: common -->
# リソース比較（実測）

[README](../../../README.ja.md) へ戻る · English: [benchmarks.md](../../en/common/benchmarks.md)

同一マシンで 2026-12-05 に 0.1.6時点のコードで実測。G HUB の数値のみ
ユーザー報告（Linuxネイティブビルドが無いため本マシンでは直接比較不可）。

同日の朝・夕の2回分の実測を残す。夜間は2.4GHz経路の応答が遅くなり絶対値が
上がるが、比較倍率は変わらなかった（朝: 1,624ms/112ms ≒ 14倍、
夕: 2,893ms/207ms ≒ 14倍）。

## 常駐プロセス

| 常駐 | RSS | アイドルCPU |
| --- | --- | --- |
| liGhtHUB monitor | 約3.0 MB（稼働中サービス実測・夕再測。朝は約2.9 MB） | 0.00 秒/45秒 |
| liGhtHUB watch | 2.8 MB（夕再測。朝は2.7 MB） | 0.00 秒/45秒 |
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

## インストール規模

| | サイズ |
| --- | --- |
| liGhtHUB | 単一ファイル 約0.6 MB（0.1.8で 593,960 bytes） |
| Solaar+Piper+libratbag | 13.4 MB + Python/GTK一式 |
| G HUB（報告値） | 4 GB超 |

## G HUB の数値の出典

ユーザー報告（HardForum: 6プロセス計約700MB、ghub-fix: エージェント約100MB起動→
200〜330MB/日リーク、Reddit: RAM約4GB・ディスク4GB超）。

## 再現方法

測定スクリプトと生データは本リポジトリの [`bench/`](../../../bench/) にある:
`bench.py` / `bench2.py`、`bench-results.json` / `bench2-results.json`。
比較ページ `comparison.html`（同フォルダ）は `make_comparison.py` が
このJSONから再生成する。
