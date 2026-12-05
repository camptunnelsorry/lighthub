#!/usr/bin/env python3
"""Resource benchmark: lighthub vs solaar vs ratbagd/piper.

One-shots are measured with rusage(child peak RSS) + wall time.
Resident processes are sampled after 15s and 45s: total VmRSS, and CPU
jiffies (utime+stime) from /proc/<pid>/stat.
"""
import json
import os
import subprocess
import resource
import time

HOME = os.path.expanduser("~")
L = f"{HOME}/projects/liGhtHUB/target/release/liGhtHUB"
HZ = os.sysconf("SC_CLK_TCK")

def run_one_shot(argv, n=8):
    rows = []
    for _ in range(n):
        t0 = time.monotonic()
        before = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        p = subprocess.run(argv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        after = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
        wall_ms = (time.monotonic() - t0) * 1000
        peak_kb = max(after, before)  # rusage maxrss is cumulative max; take delta-safe upper bound
        rows.append({"wall_ms": round(wall_ms, 1), "exit": p.returncode,
                     "children_maxrss_kb": after})
    return rows

def proc_snapshot(pattern):
    pids = []
    for pid in os.listdir("/proc"):
        if not pid.isdigit():
            continue
        try:
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                cmd = f.read().replace(b"\0", b" ").decode(errors="replace")
        except OSError:
            continue
        if pattern in cmd and "bench.py" not in cmd:
            pids.append(int(pid))
    total_rss_kb, total_cpu = 0, 0
    for pid in pids:
        try:
            status = open(f"/proc/{pid}/status").read()
            for line in status.splitlines():
                if line.startswith("VmRSS:"):
                    total_rss_kb += int(line.split()[1])
            st = open(f"/proc/{pid}/stat").read().split()
            # comm may contain spaces; stat fields are positional after the last ')'
            tail = st[-1]  # not reliable; parse after last ')'
            rest = open(f"/proc/{pid}/stat").read().split(") ", 1)[1].split()
            utime, stime = int(rest[11]), int(rest[12])
            total_cpu += utime + stime
        except (OSError, IndexError, ValueError):
            pass
    return {"pids": pids, "total_rss_kb": total_rss_kb,
            "cpu_seconds_total": round(total_cpu / HZ, 2)}

def watch_resident(argv, env=None, label=""):
    p = subprocess.Popen(argv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                         env={**os.environ, **(env or {})})
    snaps = []
    for t in (15, 45):
        while time.monotonic() - t0 < t:
            time.sleep(1)
        snaps.append({"t_s": t, **proc_snapshot(label)})
    p.terminate()
    time.sleep(2)
    p.kill()
    p.wait()
    return snaps

def main():
    out = {}
    print("one-shot: lighthub status", flush=True)
    out["lighthub_status"] = run_one_shot([L, "status"])
    print("one-shot: solaar show", flush=True)
    out["solaar_show"] = run_one_shot(["solaar", "show"], n=6)
    print("one-shot: solaar show (again, for rusage peak of that tool alone)", flush=True)

    # resident: lighthub watch
    print("resident: lighthub watch 5", flush=True)
    t0 = time.monotonic()
    p = subprocess.Popen([L, "watch", "5"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    snaps = []
    for t in (15, 45):
        while time.monotonic() - t0 < t:
            time.sleep(1)
        snaps.append({"t_s": t, **proc_snapshot("release/liGhtHUB watch")})
    p.terminate(); p.kill(); p.wait()
    out["lighthub_watch"] = snaps

    # resident: ratbagd (user) + piper
    print("resident: ratbagd + piper", flush=True)
    t0 = time.monotonic()
    rb = subprocess.Popen(["ratbagd"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(3)
    rb_alive = rb.poll() is None
    pi = subprocess.Popen(["piper"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    snaps = []
    for t in (15, 45):
        while time.monotonic() - t0 < t:
            time.sleep(1)
        snaps.append({"t_s": t,
                      "ratbagd": proc_snapshot("ratbagd"),
                      "piper": proc_snapshot("piper")})
    pi.terminate(); pi.kill()
    rb.terminate(); rb.kill()
    out["ratbagd_piper"] = {"ratbagd_started_as_user": rb_alive, "samples": snaps}

    # resident: solaar GUI
    print("resident: solaar GUI", flush=True)
    t0 = time.monotonic()
    so = subprocess.Popen(["solaar"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    snaps = []
    for t in (15, 45):
        while time.monotonic() - t0 < t:
            time.sleep(1)
        snaps.append({"t_s": t, **proc_snapshot("solaar")})
    so.terminate()
    time.sleep(2)
    # kill any leftovers (solaar may fork a helper)
    for pid in proc_snapshot("solaar")["pids"]:
        try:
            os.kill(pid, 9)
        except OSError:
            pass
    out["solaar_gui"] = snaps

    with open(f"{HOME}/projects/liGhtHUB/bench/bench-results.json", "w") as f:
        json.dump(out, f, indent=1)
    print(json.dumps(out, indent=1)[:4000])

if __name__ == "__main__":
    main()
