<!-- lang: en / os: common -->
# Resource comparison (measured)

Back to [README](../../../README.md) · Japanese: [benchmarks.md](../../ja/common/benchmarks.md)

Same machine, measured 2026-12-05 on the 0.1.6 codebase. G HUB figures are
user reports (there is no Linux build to measure directly).

**Sizes are written as KB / MB with at most one decimal** (448.4 KB, 2.8 MB, with
1 KB = 1000 B — the same scale `/proc` reports in). Only values under 1000 bytes —
protocol fields, small deltas — and quoted command output (code such as
`VmHWM: 2716 kB`) keep their original digits. `scripts/check-size-units.py`
enforces this and runs inside `bash scripts/check.sh`.

Two same-day runs are kept (morning / evening) because the device answers
noticeably slower at night over the 2.4 GHz link — the ratio does not change
(morning: 1,624 ms / 112 ms ≈ 14x, evening: 2,893 ms / 207 ms ≈ 14x).

On 2026-12-12 the same measurements were taken again on 0.1.17 and added as
**rows marked 2026-12-12**. The older rows stay as the 0.1.6 record, so the
date and version of every number remain visible.

## Resident processes

| Resident | RSS | Idle CPU |
| --- | --- | --- |
| liGhtHUB monitor | ~3.0 MB (measured, live service, evening re-run; ~2.9 MB morning) | 0.00 s/45 s |
| liGhtHUB watch | 2.8 MB (evening re-run; 2.7 MB morning) | 0.00 s/45 s |
| liGhtHUB monitor (0.1.18 / 2026-12-13) | 2.8 MB (`VmRSS` = `VmHWM` after 13 min of `monitor 60`, with two receivers connected) | same interval |
| liGhtHUB monitor (0.1.17 / 2026-12-12) | 2.7 MB (measured 15 s and 45 s after starting `monitor 60`; 2.8 MB at 90 s) | not measurable in a 90 s window (`/proc` CPU is counted in 10 ms ticks and `monitor 60` runs once in 90 s). Over 59 min under strace: 149.6 ms of CPU / 3,422 calls = 0.004% (2026-12-11) |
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

The same table re-measured on 0.1.17 (2026-12-12 08:51, six alternating runs in
one session):

| Command | Duration (median) | Peak RSS |
| --- | --- | --- |
| `liGhtHUB status` (0.1.17) | 207 ms (min 204 / max 209; the first call after sleep took 1.9 s) | 2.7 MB |
| `liGhtHUB probe` (0.1.17) | 279 ms (min 278 / max 281) | 2.7 MB |
| `solaar show` (solaar 1.1.20) | 336 ms (min 333 / max 349) | 100.5 MB |

That day the ratio was 1.6x, not 14x. Absolute comparison numbers depend on the
solaar build, the time of day and how awake the device is. Our own peak RSS is
unchanged since 0.1.6.

## Install footprint

| | size |
| --- | --- |
| liGhtHUB binary (as of 0.1.8) | ~594.0 KB single file |
| liGhtHUB 0.1.21 (linux x86_64) | 449.4 KB (published archive 221.9 KB; a local `scripts/build-release.sh` build is 448.9 KB) |
| liGhtHUB 0.1.21 (linux aarch64) | 492.4 KB (musl static; published archive 275.3 KB) |
| liGhtHUB 0.1.20 (linux x86_64) | 448.4 KB (published archive 221.6 KB; a local `scripts/build-release.sh` build is 447.9 KB) |
| liGhtHUB 0.1.20 (linux aarch64) | 491.5 KB (musl static; published archive 275.1 KB) |
| liGhtHUB 0.1.20 (windows exe) | 434.7 KB (zip 224.4 KB; the Windows CI job runs plain `cargo build --release`, no size-tuned recipe) |
| liGhtHUB 0.1.19 (linux x86_64) | 445.6 KB (published archive 220.6 KB; a local `scripts/build-release.sh` build is 445.2 KB) |
| liGhtHUB 0.1.19 (linux aarch64) | 488.9 KB (musl static; published archive 274.1 KB) |
| liGhtHUB 0.1.19 (windows exe) | 431.6 KB (zip 223.4 KB; the Windows CI job runs plain `cargo build --release`, no size-tuned recipe) |
| liGhtHUB 0.1.18 (linux x86_64) | 439.9 KB (published archive 217.8 KB; a local `scripts/build-release.sh` build is 439.4 KB) |
| liGhtHUB 0.1.18 (linux aarch64) | 484.3 KB (musl static; published archive 271.1 KB) |
| liGhtHUB 0.1.18 (windows exe) | 426.0 KB (zip 220.3 KB; the Windows CI job runs plain `cargo build --release`, no size-tuned recipe) |
| liGhtHUB 0.1.17 (linux x86_64) | 432.7 KB (published archive 214.2 KB; a local `scripts/build-release.sh` build is 432.3 KB) |
| liGhtHUB 0.1.17 (linux aarch64) | 477.6 KB (musl static; published archive 267.7 KB) |
| liGhtHUB 0.1.17 (windows exe) | 418.8 KB (zip 216.9 KB; the Windows CI job runs plain `cargo build --release`, no size-tuned recipe) |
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

The 2026-12-12 numbers come from `bench/bench-version.py` (stdlib only):

```
bash: cd ~/projects/liGhtHUB
bash: systemctl --user stop liGhtHUB-monitor.service
bash: python3 bench/bench-version.py ./target/release/liGhtHUB 0.1.17 out.json
bash: systemctl --user start liGhtHUB-monitor.service
```

`--run "status"` chooses what to time; `--ab <other binary>` alternates two
builds so the device state stays equal for both. Raw data:
`bench/version-0.1.17-vs-0.1.1-2026-12-12.json` and
`bench/solaar-2026-12-12.json`; measurement notes:
`bench/bench-0.1.17-2026-12-12.md`.
