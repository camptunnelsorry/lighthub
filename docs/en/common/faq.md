<!-- lang: en / os: common -->

Japanese: [ja/common/faq.md](../../ja/common/faq.md)

# FAQ (common)

- **first call after the mouse slept takes a few seconds** → normal; the
  device needs to wake up. Retries answer in ~0.1–0.2 s.
- **two mice are connected** → one process handles one device, by default
  whichever one answers first (a sleeping mouse is skipped). `liGhtHUB devices`
  lists the candidates and `liGhtHUB device <word>` pins one —
  [command list](cli.md)
