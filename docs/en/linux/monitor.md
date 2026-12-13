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
- The **applet** never touches the device. It reads that file (every 5 s,
  pure file I/O) and draws a battery glyph with % (charging bolt while
  charging), the current DPI below it, and in the tooltip: final update time,
  a battery-history sparkline, and the version of the **running monitor**
  (the `ver` field of the status JSON — what you see is what actually runs).

## When two mice are connected

The status JSON describes one device, picked by the same rule the CLI uses: the
nodes listed by `liGhtHUB devices` are tried in that order and **the first one
that answers** wins. A sleeping mouse
does not answer, so the awake one is written instead, and the panel switches to
whichever answers first.

`liGhtHUB device <word>` pins one mouse. A pinned monitor only opens that one,
so while it sleeps the status JSON carries `"ok": false, "error": "device
unavailable"` and the applet shows its waiting state; the monitor retries every
≤10 s and resumes as soon as the mouse wakes. `liGhtHUB device clear` removes
the pin and goes back to following whichever answers.

## Where settings live

`monitor on|off` and the `device` pin are stored in
`~/.config/liGhtHUB/config.toml` (up to 0.1.17 this file sat next to
status.json in the runtime directory and disappeared at logout; an old file is
carried over once, automatically). A running monitor does not re-read settings,
so after changing a pin: `systemctl --user restart liGhtHUB-monitor.service`.
