#!/usr/bin/env python3
"""Measure one liGhtHUB build on the real device, so builds can be compared.

Usage:
  python3 bench/bench-version.py <binary> <label> [outfile.json]
      [--run "status"] [--run "dpi list"]   which one-shots to time
                                            (default: status, probe)
      [--ab <other-binary>]                 run both binaries alternately
      [--oneshot-only]                      skip the 90 s resident part

The session matters: the 2.4 GHz path is slower at night than in the morning,
so a number from another day is not comparable. --ab exists for exactly that
case: two builds measured alternally see the same device state.

One-shots report wall time and that process's peak RSS. Resident mode samples
VmRSS and CPU at 15/45/90 s; CPU in /proc is in clock ticks (10 ms units), so
a 90 s window of `monitor 60` reads 0 - use strace for sub-tick CPU work.

Stdlib only. Stop liGhtHUB-monitor.service first: two daemons polling the same
device raise every latency number.
"""
import json
import os
import subprocess
import sys
import time

SYS = "/sys/class/hidraw"
DEFAULT_RUNS = ["status", "probe"]


def hidraw_visible():
    """False means the receiver/mouse is absent: the result would be timeouts."""
    return os.path.isdir(SYS) and any(
        os.path.isdir(os.path.join(SYS, d, "device")) for d in os.listdir(SYS))


def run_once(argv):
    """Fork/exec one command; return (wall_ms, peak_rss_kb, exit_code).

    Memory needs care. Right after fork the child carries this python parent's
    ~10 MB peak, and exec does not clear VmHWM, so wait4()'s rusage and an
    early VmHWM read both report the parent. The peak is therefore sampled only
    after the child's command line stops being ours - the moment the target
    image is actually running.
    """
    t0 = time.monotonic()
    pid = os.fork()
    if pid == 0:
        try:
            devnull = os.open(os.devnull, os.O_WRONLY)
            os.dup2(devnull, 1)
            os.dup2(devnull, 2)
            os.execv(argv[0], argv)
        except OSError:
            os._exit(127)
    mine = open(f"/proc/{os.getpid()}/cmdline", "rb").read()
    while True:
        try:
            if open(f"/proc/{pid}/cmdline", "rb").read() != mine:
                break
        except OSError:
            break
        if os.waitpid(pid, os.WNOHANG)[0]:
            break
        time.sleep(0.001)
    peak_kb = 0
    status = 0
    while True:
        try:
            for line in open(f"/proc/{pid}/status"):
                if line.startswith("VmHWM:"):
                    peak_kb = max(peak_kb, int(line.split()[1]))
                    break
        except OSError:
            pass
        if os.waitpid(pid, os.WNOHANG)[0]:
            break
        time.sleep(0.002)
    try:
        _, status = os.waitpid(pid, 0)
    except ChildProcessError:
        pass
    wall = round((time.monotonic() - t0) * 1000, 1)
    return wall, peak_kb, os.waitstatus_to_exitcode(status)


def stats(rows):
    walls = sorted(r[0] for r in rows)
    return {
        "runs": [{"wall_ms": w, "peak_rss_kb": p, "exit": c} for w, p, c in rows],
        "median_wall_ms": walls[len(walls) // 2],
        "min_wall_ms": walls[0],
        "max_wall_ms": walls[-1],
        "peak_rss_kb": max(r[1] for r in rows),
    }


def one_shot(binaries, args, n=6):
    """Per-binary statistics. With two binaries the calls alternate, so the
    device is equally warm for both."""
    samples = {b: [] for b in binaries}
    for _ in range(n):
        for b in binaries:
            samples[b].append(run_once([b] + args))
    return {"args": args,
            "results": [{"binary": b, **stats(samples[b])} for b in binaries]}


def sample(pid):
    rss, cpu_jiffies = 0, 0
    try:
        for line in open(f"/proc/{pid}/status"):
            if line.startswith("VmRSS:"):
                rss = int(line.split()[1])
        rest = open(f"/proc/{pid}/stat").read().split(") ", 1)[1].split()
        cpu_jiffies = int(rest[11]) + int(rest[12])
    except (OSError, IndexError, ValueError):
        pass
    return rss, cpu_jiffies


def resident(binary, args=("monitor", "60"), span=90):
    hz = os.sysconf("SC_CLK_TCK")
    p = subprocess.Popen([binary, *args],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    out = {"args": list(args), "samples": []}
    t0 = time.monotonic()
    for at in (15, 45, span):
        while time.monotonic() - t0 < at:
            time.sleep(1)
        rss, cpu = sample(p.pid)
        out["samples"].append({"t_s": at, "rss_kb": rss,
                               "cpu_ms": round(cpu / hz * 1000, 1)})
    p.terminate()
    time.sleep(1)
    if p.poll() is None:
        p.kill()
    p.wait()
    return out


def main():
    argv = sys.argv[1:]
    binary, label = argv[0], argv[1]
    out_file = argv[2] if len(argv) > 2 and not argv[2].startswith("--") else None
    runs, ab, oneshot_only = [], None, "--oneshot-only" in argv
    for i, a in enumerate(argv):
        if a == "--run":
            runs.append(argv[i + 1].split())
        if a == "--ab":
            ab = os.path.abspath(argv[i + 1])
    runs = runs or DEFAULT_RUNS
    binary = os.path.abspath(binary)
    binaries = [binary] + ([ab] if ab else [])
    result = {
        "label": label,
        "binaries": {b: {"label": label if b == binary else "ab",
                         "size_bytes": os.path.getsize(b)} for b in binaries},
        "measured_at": time.strftime("%Y-%m-%d %H:%M:%S%z"),
        "hidraw_visible": hidraw_visible(),
        "one_shot": [],
    }
    for args in runs:
        print("one-shot:", " ".join(args), flush=True)
        result["one_shot"].append(one_shot(binaries, args))
    if not oneshot_only:
        print("resident: monitor 60 (90 s)", flush=True)
        result["resident"] = resident(binary)
        if ab:
            result["resident_ab"] = resident(ab)
    text = json.dumps(result, indent=1, ensure_ascii=False)
    if out_file:
        with open(out_file, "w") as fh:
            fh.write(text + "\n")
    print(text)


if __name__ == "__main__":
    main()
