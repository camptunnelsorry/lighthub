<!-- lang: en / os: linux -->

Japanese: [ja/linux/monitor.md](../../ja/linux/monitor.md)

# How the monitor and applet are built (Linux)



## How it is built (two halves)

```
liGhtHUB monitor 60            Plasma 6 applet
(user service, ~2.7 MB RSS) ---> status.json ---> (reads the file only)
```

- The **monitor** talks to the mouse: writes a small status JSON every 60 s —
  or instantly when the device pushes a config/link event — keeps a battery
  history (change-only samples, ~12 h), and sends low-battery desktop notices
  (once at 20%, once critical at 10%, edge-triggered, charged-suppressed,
  re-arms at 25%). It spawns `notify-send` only when needed — no extra
  resident process.
- The **applet** never touches the device. It reads that file (15 s refresh,
  pure file I/O) and draws a battery glyph with % (charging bolt while
  charging), the current DPI below it, and in the tooltip: final update time,
  a battery-history sparkline, and the version of the **running monitor**
  (the `ver` field of the status JSON — what you see is what actually runs).
