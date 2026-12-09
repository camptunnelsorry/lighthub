<!-- lang: en / os: common -->
# Resource comparison (measured)

Back to [README](../../../README.md) · Japanese: [benchmarks.ja.md](../../ja/common/benchmarks.md)

Same machine, measured 2026-12-05 on the 0.1.6 codebase. G HUB figures are
user reports (there is no Linux build to measure directly).

Two same-day runs are kept (morning / evening) because the device answers
noticeably slower at night over the 2.4 GHz link — the ratio does not change
(morning: 1,624 ms / 112 ms ≈ 14x, evening: 2,893 ms / 207 ms ≈ 14x).

## Resident processes

| Resident | RSS | Idle CPU |
| --- | --- | --- |
| liGhtHUB monitor | ~3.0 MB (measured, live service, evening re-run; ~2.9 MB morning) | 0.00 s/45 s |
| liGhtHUB watch | 2.8 MB (evening re-run; 2.7 MB morning) | 0.00 s/45 s |
| ratbagd (libratbag) | 7.8 MB | ~0 |
| pxmouse daemon (Python) | 24.0 MB | 0.07 s/45 s |
| Solaar GUI | 119 MB | 0.36 s at start, then ~0 |
| G HUB (Windows, reference only) | ~350–700 MB reported | leak reports exist |

## One-shot commands

| Command | Duration | Peak RSS |
| --- | --- | --- |
| `liGhtHUB status` | ~112 ms (morning) / ~207 ms (evening re-run, same code) — device awake; first call after sleep takes a few seconds to wake it; process start alone is 0.45 ms | 2.8 MB |
| `solaar show` | ~1.6 s (morning) / ~2.9 s (evening re-run, same session as our evening number) | ~100 MB |

In both sessions `solaar show` was ~14x slower than `liGhtHUB status`.

## Install footprint

| | size |
| --- | --- |
| liGhtHUB binary | ~0.6 MB single file (593,960 bytes at 0.1.8) |
| Solaar + Piper + libratbag | 13.4 MB + a Python/GTK stack |
| G HUB (reported) | > 4 GB |

## Where G HUB numbers come from

HardForum (6 processes ≈ 700 MB total), ghub-fix (agent ~100 MB at start,
leaking 200–330 MB/day), Reddit (RAM ~4 GB, disk >4 GB).

## Reproducing these numbers

Measurement scripts and raw data are in this repo, in [`bench/`](../../../bench/):
`bench.py`, `bench2.py`, `bench-results.json`, `bench2-results.json`. The
comparison page `comparison.html` (same folder) is regenerated from that JSON
by `make_comparison.py`.
