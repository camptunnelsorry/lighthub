#!/usr/bin/env python3
"""Second pass: exact peak-RSS for lighthub, ratbagd+piper with root, pxmouse daemon."""
import json, os, subprocess, time, signal

HOME = os.path.expanduser("~")
L = f"{HOME}/projects/liGhtHUB/target/release/liGhtHUB"
HZ = os.sysconf("SC_CLK_TCK")
OUT = {}

def snapshot(pattern):
    pids = []
    for pid in os.listdir("/proc"):
        if not pid.isdigit():
            continue
        try:
            cmd = open(f"/proc/{pid}/cmdline", "rb").read().replace(b"\0", b" ").decode(errors="replace")
        except OSError:
            continue
        if pattern in cmd and "bench2" not in cmd:
            pids.append(int(pid))
    rss, cpu = 0, 0
    for pid in pids:
        try:
            for line in open(f"/proc/{pid}/status"):
                if line.startswith("VmRSS:"):
                    rss += int(line.split()[1])
            rest = open(f"/proc/{pid}/stat").read().split(") ", 1)[1].split()
            cpu += int(rest[11]) + int(rest[12])
        except (OSError, IndexError, ValueError):
            pass
    return {"pids": pids, "total_rss_kb": rss, "cpu_seconds_total": round(cpu / HZ, 2)}

def wait_until(t0, t):
    while time.monotonic() - t0 < t:
        time.sleep(1)

# 1) exact VmHWM for lighthub status
rows = []
for _ in range(3):
    p = subprocess.run([L, "status", "--peak-rss"], capture_output=True, text=True)
    hwm = sz = None
    for line in p.stdout.splitlines():
        if line.startswith("VmHWM:"): hwm = line.split()[1]
        if line.startswith("VmSize:"): sz = line.split()[1]
    rows.append({"hwm": hwm, "vmsize": sz})
OUT["lighthub_peak_rss"] = rows
print("lighthub peak-rss:", rows, flush=True)

# 2) startup-only cost (no device I/O): 'lighthub' with no args prints usage
t0 = time.monotonic()
N = 200
for _ in range(N):
    subprocess.run([L], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
ms = (time.monotonic() - t0) * 1000 / N
OUT["lighthub_startup_ms_avg"] = round(ms, 3)
print("startup avg ms:", ms, flush=True)

# 3) ratbagd via pkexec + piper
rb = subprocess.Popen(["pkexec", "ratbagd"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
print("waiting for ratbagd (polkit dialog)", flush=True)
t0 = time.monotonic()
deadline = t0 + 90
while time.monotonic() < deadline:
    if snapshot("ratbagd")["pids"]:
        break
    time.sleep(1)
time.sleep(5)
pi = subprocess.Popen(["piper"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
snaps = []
for t in (15, 45):
    wait_until(t0, t)
    snaps.append({"t_s": t, "ratbagd": snapshot("ratbagd"), "piper": snapshot("piper")})
OUT["ratbagd_piper"] = snaps
pi.terminate(); time.sleep(1); pi.kill()
subprocess.run(["pkexec", "kill", str(rb.pid)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
rb.terminate(); rb.kill()
print("ratbagd/piper:", snaps, flush=True)

# 4) pxmouse daemon if env available
venv = f"{HOME}/projects/pxmouse/.venv"
if os.path.exists(f"{venv}/bin/python"):
    t0 = time.monotonic()
    px = subprocess.Popen([f"{venv}/bin/python", "pxmoused"], cwd=f"{HOME}/projects/pxmouse",
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(5)
    alive = px.poll() is None
    snaps = []
    if alive:
        for t in (15, 45):
            wait_until(t0, t)
            snaps.append({"t_s": t, **snapshot("pxmoused")})
    px.terminate(); time.sleep(1); px.kill()
    OUT["pxmouse_daemon"] = {"started": alive, "samples": snaps}
    print("pxmouse:", OUT["pxmouse_daemon"], flush=True)
else:
    OUT["pxmouse_daemon"] = {"started": False, "reason": "no venv"}

with open(f"{HOME}/projects/liGhtHUB/bench/bench2-results.json", "w") as f:
    json.dump(OUT, f, indent=1)
print("DONE")
