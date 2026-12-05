# liGhtHUB

Lightweight alternative to Logitech G HUB **for Linux** — DPI, polling rate,
battery and onboard profiles. Written in Rust with **zero dependencies**
(std only), single binary ~0.6 MB.

依存ゼロ・単一ファイル約0.6MBの、Linux用 Logitech G HUB 代替CLI。
DPI・ポーリングレート・バッテリー・オンボードプロファイルを扱えます。

[English](#english) · [日本語](#日本語) · [更新内容 / Changelog](CHANGELOG.md)

> **Unofficial / 非公式**: not affiliated with Logitech. Logitech and G HUB are
> trademarks of Logitech. This is an independent implementation based solely on
> publicly available HID++ 2.0 protocol documentation; no Logitech binaries,
> assets or documents are included.
> Logitech公式ソフトウェア（国内ブランドはLogicool）のバイナリ・アセット・
> 文書は一切含まない、公開されているプロトコル情報に基づく独立実装です。

---

## Try it in 30 seconds / 30秒で試す

```sh
cargo build --release
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
./target/release/liGhtHUB status
```

`status` prints battery, DPI, polling rate and onboard profiles in one shot.
The output language follows `LANG` (override with `--lang en|ja`):

```text
$ ./target/release/liGhtHUB status
# node /dev/hidraw2 (product 0xC547) device-index 1
device: PRO X Wireless
bootloader: BL1 25.01 (build 0018)
component:  00.00 (build 00B6)
firmware: MPM 25.01 (build 0018)
battery: 89% (state: discharging)
DPI: current 1800 (profile default 800)
polling: 1000 Hz (configurable: 1000, 500, 250, 125)
onboard profiles: format 4, count 5, buttons 5, sector 255B
active: sector 1
link: not queryable on this unit (push events only)
led: firmware-driven (no query interface)
```

(In a `ja` locale the same command prints Japanese labels; the two languages
never mix inside one run. The panel applet tooltips follow the system locale
the same way.)

Optionally, put battery % + current DPI in your KDE panel with a resident
helper under 3 MB — real screenshot from this machine:

![KDE panel showing battery 95% and DPI 1800](assets/panel_context.png)

Close-up: ![the widget](assets/widget.png)

---

## English

### What it does (verified on real hardware)

Verified device: **Logitech G PRO X SUPERLIGHT** (the global product name).
In Japan the same mouse is sold by **Logicool** (Logitech's Japanese brand)
as "PRO X SUPERLIGHT ワイヤレス ゲーミングマウス", model G-PPD-003WL.
The mouse self-reports the internal codename "PRO X Wireless" via the HID++
`deviceName` feature (usb.ids lists the mouse itself, `046d:c094`, under
that same name); its LIGHTSPEED receiver enumerates as `046d:c547`.
Other HID++ 2.0 gaming mice are likely to work but are **untested**.

| Feature | Command | Notes |
| --- | --- | --- |
| Status (device/FW/battery/DPI/rate) | `liGhtHUB status` | |
| DPI (temporary) | `liGhtHUB dpi set 1600` | Volatile; resets to the onboard profile value after sleep |
| List settable DPI values | `liGhtHUB dpi list` | |
| Polling rate get/set | `liGhtHUB rate get` / `set 1000` | Volatile |
| List/show onboard profiles | `liGhtHUB profile show / show-all` | Reads what G HUB wrote, as-is |
| Persist DPI stages | `liGhtHUB profile set-dpi active 400,800,1600` | Written to mouse flash, read-back verified + CRC |
| Default DPI stage | `liGhtHUB profile set-default active 1` | |
| Button remap | `liGhtHUB profile set-button active 3 none` | e.g. disable back button |
| Switch/enable profiles | `liGhtHUB profile select 2` / `enable` | |
| Backup / restore a profile | `liGhtHUB profile backup 2 backup.hex` / `restore` | |
| Continuous monitor | `liGhtHUB watch 5` | Lightweight resident monitor |
| Write status JSON | `liGhtHUB monitor 60` | For the KDE panel applet; keeps battery history and reacts to device pushes |
| Battery history graph | (part of `monitor`) | Change-only samples, ~12 h at 60 s; drawn in the applet tooltip |
| Low-battery desktop notice | (part of `monitor`) | Once at 20%, once critical at 10%; edge-triggered, charged-suppressed, re-arms at 25%. Sent via `notify-send` — no extra resident process |
| Measure report rate | `liGhtHUB ratemeter 5` | Counts the reports actually on the wire; shows the device setting too |
| Device push events | `liGhtHUB listen 30` | configChange / link / sleep notifications |
| Button spy events | `liGhtHUB buttons 10` | MouseButtonSpy 0x8110 (count read verified; pushes device-dependent) |
| Notification path check | `liGhtHUB notify-test` | sends one test desktop notification (verifies the low-battery notice path on your desktop) |
| Copy onboard profile | `liGhtHUB profile copy 1 2` | Verified write (exercised on real hardware) |
| Raw HID++ request | `liGhtHUB raw 2201 2` | Debug; `--idx N` selects the device |
| HID++ feature table | `liGhtHUB probe` | |

Output language follows `LANG`/`LC_ALL` (ja -> Japanese, anything else ->
English); `--lang en|ja` overrides per run.

Add `--peak-rss` to print the process peak RSS at exit (for benchmarking).

### Build

```sh
cargo build --release   # -> target/release/liGhtHUB (no external crates)
```

Prebuilt binaries: see GitHub Releases (`liGhtHUB-<ver>-linux-x86_64.tar.gz`,
built against glibc 2.35 → runs on glibc ≥ 2.35). Arch-based distros:
`packaging/aur/PKGBUILD` builds from source with zero runtime deps.

### Device access (udev, one rule)

```sh
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
```

(Running with `sudo` also works as a temporary measure.)

### If something does not work

- **cannot open `/dev/hidraw`** → the udev rule is not applied. Check
  `ls -l /dev/hidraw*`, then re-run the two udevadm commands above.
- **mouse not found** → check the receiver is enumerated:
  `lsusb | grep -i 046d`. Bluetooth-only connection (no receiver) is not
  supported, since HID++ traffic does not reach the host that way.
- **panel widget shows the glyph but no numbers** → Plasma 6 blocks
  `file://` reads; re-run `bash install-tray.sh` (installs the drop-in).

### Optional: battery + DPI in the KDE panel

`install-tray.sh` installs a Plasma 6 applet plus a low-priority user service
(`liGhtHUB monitor 60`, ~3 MB RSS) that writes a small status JSON every 60 s —
or instantly when the device pushes a config/link event — and keeps a battery
history (change-only samples, ~12 h). The applet only reads that file
(15 s refresh, pure file I/O) and draws a battery glyph with % (charging bolt
while charging), the current DPI below it, and in the tooltip a battery-history
sparkline plus the version of the running monitor (the `ver` field of the
status JSON, so what you see is what is actually running).

```sh
cargo build --release
bash install-tray.sh
```

Then add it to the panel once: right-click panel → Edit Mode → Add Widgets →
“liGhtHUB battery”. Avoid the very edge of the panel (the % text can be clipped).
Note: Plasma 6 blocks `file://` XHR by default; the script installs a
`QML_XHR_ALLOW_FILE_READ=1` systemd drop-in for plasmashell, otherwise the
glyph shows but numbers stay empty.

### Uninstall (if you do not like it)

```sh
cd ~/projects/liGhtHUB            # your clone
bash uninstall.sh                 # removes the monitor service, applet, drop-in, status files
systemctl --user restart plasma-plasmashell.service   # drops the panel placeholder too
```

The script is safe to re-run. Things you opted into separately are kept —
remove them yourself if needed:

```sh
sudo rm /etc/udev/rules.d/99-liGhtHUB.rules
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
bash scripts/uninstall-self-update.sh    # if you enabled the self-update timer
rm ~/.local/bin/liGhtHUB ~/.local/bin/liGhtHUB.old   # Release-binary installs only
# source builds: deleting the clone folder is enough
```

Or just right-click the widget on the panel -> Remove from Panel, to drop
only the widget.

### Updating

Dev checkout (what a git clone gives you):

```sh
cd ~/projects/liGhtHUB        # clone の場所（違う場所ならそこへ）
bash scripts/update.sh        # git pull + cargo build/test + restart the monitor
```

Binary-only install (Release tar.gz, no checkout) — update automatically,
referencing GitHub Releases:

```sh
cd ~/path/to/liGhtHUB-clone   # scripts/ は clone 側にあります
bash scripts/install-self-update.sh   # one daily check; one-shot, no resident process
```

`self-update.sh` needs only curl + tar. It compares `liGhtHUB --version` with the
latest release tag, downloads the linux-x86_64 asset, swaps the binary atomically,
verifies it, restarts `liGhtHUB-monitor`, and rolls back to the old binary if the
new one misbehaves. It assumes `~/.local/bin/liGhtHUB` — if your binary lives
elsewhere, set `LIGHTHUB_BIN` in the generated `.service`. Manual check:
`~/.local/share/lighthub/self-update.sh --check`; logs:
`journalctl --user -u liGhtHUB-self-update.service`. The udev rule inside the
asset is not re-installed (needs root, rarely changes), and the applet QML is not
part of the asset — update that from a checkout with `bash install-tray.sh`.
Remove the check with `bash scripts/uninstall-self-update.sh`.

### Persistence note

`dpi set` / `rate set` are volatile (device-side until sleep). To persist DPI
surviving reboots and power cycles, write the **onboard profile** instead
(`profile set-dpi` + `profile set-default`) — the mouse reloads it on power-up,
so no software needs to run on the PC at all. Writes are always verified by
read-back; `profile backup` first if unsure.

### Limitations

- Linux only. Porting to Windows means re-implementing device discovery/IO
  (this uses `/sys/class/hidraw` and `/dev/hidraw`); the HID++ protocol layer
  itself is OS-independent.
- No macro editor, no lighting control (0x8070 is listed by the verified
  device but answers error 0x05 to every query — the charge LED is
  firmware-driven), no host-side button remap (this device lacks 0x1B04).
- Lift-off distance and per-axis DPI: not present/accepted by this device
  (feature table + rejected writes; see CHANGELOG.md).
- Tested on one device model. Expect rough edges on others; reports welcome.

### Resource comparison (same machine, measured 2026-12-05 on 0.1.6 code; G HUB = user reports)

Two same-day runs are kept (morning / evening) because the device answers
noticeably slower at night over the 2.4 GHz link — the ratio does not change.

| Resident | RSS | Idle CPU |
| --- | --- | --- |
| liGhtHUB monitor | ~3.0 MB (measured, live service, evening re-run; ~2.9 MB morning) | 0.00 s/45 s |
| liGhtHUB watch | 2.8 MB (evening re-run; 2.7 MB morning) | 0.00 s/45 s |
| ratbagd (libratbag) | 7.8 MB | ~0 |
| pxmouse daemon (Python) | 24.0 MB | 0.07 s/45 s |
| Solaar GUI | 119 MB | 0.36 s at start, then ~0 |
| G HUB (Windows, reference only) | ~350–700 MB reported | leak reports exist |

| One-shot | Duration | Peak RSS |
| --- | --- | --- |
| `liGhtHUB status` | ~112 ms (morning) / ~207 ms (evening re-run, same code) — device awake; first call after sleep takes a few seconds to wake it; process start alone is 0.45 ms | 2.8 MB |
| `solaar show` | ~1.6 s (morning) / ~2.9 s (evening re-run, same session as our evening number) | ~100 MB |

In both sessions `solaar show` was ~14x slower than `liGhtHUB status`.

G HUB figures come from user reports (HardForum, ghub-fix, Reddit); there is no
Linux build to measure directly. Measurement scripts and raw data are in this
repo (`bench.py`, `bench2.py`, `bench-results.json`, `bench2-results.json`);
the comparison page `comparison.html` is regenerated from that JSON by
`make_comparison.py`.

### Disclaimer

liGhtHUB is an unofficial community project. It is not affiliated with,
sponsored by, or endorsed by Logitech. Logitech, Logicool, G HUB,
G PRO X SUPERLIGHT and other names are trademarks of their respective owners;
the names this tool prints ("PRO X Wireless", product ID 0xC547) are what the
hardware itself reports.

Writing to the mouse's onboard memory (profiles, DPI stages, button maps)
changes state stored inside the device. Every write is CRC-checked and read
back, but hardware can still misbehave — and this tool can be wrong. It comes
with ABSOLUTELY NO WARRANTY; use it on your hardware at your own risk.

### License

[MIT](LICENSE). No Logitech binaries, assets or document text are used — the
protocol layer is an independent implementation written from public
specifications.

### Role difference vs OpenMouse (complementary, not competing)

[OpenMouse](https://openmouse.app) (AGPL-3.0) is a browser-based setup tool with
broad device coverage (269 of 787 catalogued devices, 40+ brands; Chromium/WebHID
required). It is neither a dependency nor a copy: no OpenMouse code is used and
neither license affects the other. The two tools serve different roles:

| | OpenMouse | liGhtHUB |
| --- | --- | --- |
| goal | device setup across many brands | monitoring + CLI automation for one verified device |
| where you use it | browser (Chromium only) + optional Bridge | terminal, scripts, cron/SSH, KDE panel |
| battery/DPI always visible | while the browser page is open | always (resident service ~3 MB) |
| resident cost | nothing resident; while open = browser-tab cost | ~3 MB resident, ~0.6 MB binary |
| device breadth | 269 devices / 40+ brands | 1 verified model (G PRO X SUPERLIGHT) |
| onboard-flash writes | setup changes | CRC-verified profile/DPI writes, backup/restore/copy |
| license | AGPL-3.0 | MIT (independent implementation) |

Practical combination: OpenMouse (or Solaar) for broad device setup; liGhtHUB for
the always-on panel readout and scripted control of the one mouse you own.

### References & acknowledgements

Protocol and device information (read during development; none of their code is
included — `[dependencies]` in `Cargo.toml` is empty):

- OpenLogi — HID++ feature and model-id tables: <https://openlogi.org/hidpp>
- Linux `hidraw` kernel documentation: <https://docs.kernel.org/hid/hidraw.html>
- `usb.ids` vendor/product database: <http://www.linux-usb.org/usb.ids>

Existing Logitech-on-Linux projects that inspired the design and served as the
comparison points (no code reuse):

- Solaar (GPL-2.0): <https://github.com/pwr-Solaar/Solaar>
- libratbag / ratbagd (MIT): <https://github.com/libratbag/libratbag>
- Piper (GPL-2.0): <https://github.com/libratbag/piper>
- logiops (GPL-3.0): <https://github.com/PixlOne/logiops>
- pxmouse (MIT) — <https://github.com/Gianlz/pxmouse>
- OpenMouse (AGPL-3.0; browser-based setup tool, cited as a comparison point —
  no code shared) — <https://openmouse.app> /
  <https://github.com/OpenMouse-Project/openmouse>
- device-hub (Windows GPUI app; see its repo for license) — <https://github.com/pity-zxcv/device-hub>

Thanks to the maintainers of all of them — Linux support for these devices
exists because they did the hard groundwork first. Official product pages:
<https://www.logitech.com> / <https://www.logicool.co.jp/>.

---

## 日本語

### できること（実機で検証済み）

検証機: **Logitech G PRO X SUPERLIGHT**（海外での製品名）。国内では
**Logicool（ロジクール）**が「PRO X SUPERLIGHT ワイヤレス ゲーミングマウス」
として販売（型番 G-PPD-003WL）。マウス自身が HID++ の `deviceName` で
報告する「PRO X Wireless」は内部コードネームです（USB ID台帳でもマウス
本体 `046d:c094` の名称はこの名。LIGHTSPEED レシーバーは `046d:c547`）。
他の HID++ 2.0 ゲーミングマウスで動く可能性は高いですが**未検証**です。

| 機能 | コマンド | 備考 |
| --- | --- | --- |
| 状態表示（デバイス/FW/バッテリー/DPI/ポーリング） | `liGhtHUB status` | |
| DPI の一時変更 | `liGhtHUB dpi set 1600` | 揮発性。スリープ復帰後はプロファイル値に戻る |
| 設定可能なDPI一覧 | `liGhtHUB dpi list` | |
| ポーリングレート表示・一時変更 | `liGhtHUB rate get/set 1000` | 揮発性 |
| オンボードプロファイル一覧・中身の表示 | `liGhtHUB profile show / show-all` | G HUBで設定した内容がそのまま読める |
| DPIステージの永続保存 | `liGhtHUB profile set-dpi active 400,800,1600` | 書き込み後に読み戻し検証+CRC |
| 既定DPIステージ | `liGhtHUB profile set-default active 1` | |
| ボタン割当 | `liGhtHUB profile set-button active 3 none` | 例: バックボタン無効化 |
| プロファイル切替/有効化 | `liGhtHUB profile select 2` / `enable` / `disable` | |
| 現在のDPIステージ表示 | `liGhtHUB profile dpi-index` | |
| プロファイルのバックアップ/復元 | `liGhtHUB profile backup 2 backup.hex` / `restore` | |
| 連続監視 | `liGhtHUB watch 5` | 軽量な常駐監視 |
| ステータスファイル出力 | `liGhtHUB monitor 60` | 60秒ごとにJSONを `status.json` へ（手動実行の既定は5秒）。電池履歴も保存し、デバイス通知では即座に再取得。パネルウィジェット用 |
| 電池履歴グラフ | （`monitor` に内蔵） | 変化点のみ最大720点（約12時間）。アプリットのツールチップに表示 |
| 低バッテリーのデスクトップ通知 | （`monitor` に内蔵） | 20%以下で1回、10%以下で緊急度を上げてさらに1回。しきい値を跨いだ縁のみで発火、充電中は抑止、25%以上に復帰で再構え。送信は `notify-send`（追加常駐なし） |
| レート実測 | `liGhtHUB ratemeter 5` | 実際に届いているレポートを計数。デバイスの設定値も併記 |
| デバイス通知の表示 | `liGhtHUB listen 30` | 設定変更・リンク・スリープなどのプッシュ |
| ボタンスパイ | `liGhtHUB buttons 10` | MouseButtonSpy 0x8110（ボタン数読取は実機確認済み。通知配信は機体依存） |
| 通知経路の確認 | `liGhtHUB notify-test` | テスト通知を1件送信（低バッテリー通知のデスクトップ経路を確認） |
| プロファイルコピー | `liGhtHUB profile copy 1 2` | 読み戻し検証付き（実機でコピー→復元を確認） |
| RAW HID++ リクエスト | `liGhtHUB raw 2201 2` | デバッグ用。`--idx N`で対象機指定 |
| HID++ 機能テーブル | `liGhtHUB probe` | |

`status` の出力例（LANG=ja の環境）:

```text
$ ./target/release/liGhtHUB status
# ノード /dev/hidraw2 (product 0xC547) device-index 1
デバイス名: PRO X Wireless
ブートローダ: BL1 25.01 (build 0018)
コンポーネント:  00.00 (build 00B6)
ファームウェア: MPM 25.01 (build 0018)
バッテリー: 89% (状態: discharging)
DPI: 現在 1800 (プロファイル既定 800)
ポーリング: 1000 Hz (設定可能な値: 1000, 500, 250, 125)
オンボードプロファイル: format 4, 数 5, ボタン数 5, sector 255B
アクティブ: sector 1
リンク: この機体は照会非対応（プッシュ通知経由で検知）
LED: ファームウェア駆動（照会インターフェースなし）
```

出力言語は LANG/LC_ALL に追従します（ja なら日本語、それ以外は英語）。
実行ごとに切り替えるには `--lang en|ja` を指定します。日本語/英語が一度の
出力の中で混ざることはありません。パネルappletのツールチップも同じ仕組みで
切り替わります。

`--peak-rss` を付けると終了時に自プロセスのピークRSSを表示します（比較用）。

### ビルド

```sh
cargo build --release   # 成果物: target/release/liGhtHUB
```

Rust stable のみでビルドできます（外部クレートなし）。

事前ビルド済みバイナリは GitHub Releases にあります（glibc 2.35 でビルド
→ glibc ≥ 2.35 で動作）。Arch系は `packaging/aur/PKGBUILD` がソースから
ビルドします（実行時依存ゼロ）。

### /dev/hidraw へのアクセス

一般ユーザーで開くために udev ルールを1つ入れます。

```sh
sudo cp 99-liGhtHUB.rules /etc/udev/rules.d/
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
```

（一時的に `sudo` で実行しても動作します。）

### うまく動かないとき

- **`/dev/hidraw` が開けない** → udevルール未適用。`ls -l /dev/hidraw*`
  で所有者を確認し、上の udevadm 2コマンドを実行し直してください。
- **マウスが見つからない** → `lsusb | grep -i 046d` でレシーバーの認識を確認。
  レシーバーなしのBluetooth接続は未対応（HID++が通らないため）。
- **ウィジェットにアイコンだけ出て数値が出ない** → Plasma 6の `file://`
  制限。`bash install-tray.sh` を再実行（drop-inを配置します）。

### パネル表示（バッテリー+DPIウィジェット）

「軽量な常駐 `liGhtHUB monitor`（実測 約3MB）がJSONを書く」＋
「PlasmaウィジェットがそのJSONを読むだけ（15秒ごと。ファイルのみでデバイス動作はしない。
デバイスへの照会は60秒間隔で、設定変更などの通知を受信時は即時更新）」という構成で、
電池グリフの中に %、その下に現在DPIを表示します。充電中は稲妻マーク、
20%以下・充電中は色が変化、ホバーで最終更新時刻と電池履歴グラフ
（履歴は `monitor` が変化点で記録、既定60秒で約12時間分）、
そして稼働中のmonitorのバージョン（status.jsonの `ver` フィールド。
表示される版＝実際に動いている版）を表示します。

```sh
cargo build --release          # target/release/liGhtHUB を用意
bash install-tray.sh           # applet + systemd user service を導入
```

`install-tray.sh` がやること:

- applet を `~/.local/share/plasma/plasmoids/com.liGhtHUB.battery/` へコピー
- ステータスファイルの場所を applet 設定（`contents/ui/config.json`）に書き込み
  （既定: `$XDG_RUNTIME_DIR/liGhtHUB/status.json`。`LIGHTHUB_STATUS_FILE` で変更可）
- `liGhtHUB-monitor.service`（`liGhtHUB monitor 60`）を user service として
  有効化・起動（ログイン時に自動起動。`Nice=10` で低優先）
- plasmashell への `QML_XHR_ALLOW_FILE_READ=1` drop-in 配置（Plasma 6 は
  `file://` XHR が既定で無効。無いとアイコンの枠だけ出て % 数値が表示されない）

パネルへの表示（1回だけ手動で追加）:

1. パネルを右クリック →「編集モードに入る」
2. 「ウィジェットを追加」→「liGhtHUB battery」を検索して追加
3. パネル右上などに電池アイコンが表示されます（左右端は % が切かれるため少し内側に）

ログオフしてもパネル設定に残るので、次回以降は自動で表示されます。

### 削除（気に入らなかった場合）

```sh
cd ~/projects/liGhtHUB        # clone の場所
bash uninstall.sh             # monitorサービス・applet・drop-in・状態ファイルを一括削除
systemctl --user restart plasma-plasmashell.service   # パネルのプレースホルダーも消える
```

スクリプトは何回実行しても安全です。別途オプトインしたものは消しません。
必要なら自分で削除してください:

```sh
sudo rm /etc/udev/rules.d/99-liGhtHUB.rules
sudo udevadm control --reload && sudo udevadm trigger --subsystem-match=hidraw
bash scripts/uninstall-self-update.sh    # 自動更新のtimerを入れた場合
rm ~/.local/bin/liGhtHUB ~/.local/bin/liGhtHUB.old   # Releaseバイナリ導入の場合
# ソースビルドは clone フォルダを消すだけで十分
```

ウィジェットだけ消したい場合は、パネルで右クリック → パネルから削除。

### 更新手順

git clone 済み（このマシンなど）:

```sh
cd ~/projects/liGhtHUB        # clone の場所（違う場所ならそこへ）
bash scripts/update.sh        # git pull + cargo build/test + monitor再起動 の一括
```

Release の tar.gz だけで入れた環境（チェックアウトなし）は、GitHub Releases を
参照して自動更新できます:

```sh
cd ~/path/to/liGhtHUB-clone   # scripts/ は clone 側にあります
bash scripts/install-self-update.sh   # 1日1回のチェック。都度起動で常駐なし
```

`self-update.sh` の依存は curl と tar だけ。`liGhtHUB --version` を最新リリースの
tag名と比較し、違えば linux-x86_64 アーカイブを取得して atomic に差し替え、
起動確認してから `liGhtHUB-monitor` を再起動、失敗したら旧バイナリに戻します。
既定の対象は `~/.local/bin/liGhtHUB`（別の場所なら生成される `.service` の
`LIGHTHUB_BIN` を編集）。手動確認は
`~/.local/share/lighthub/self-update.sh --check`、ログは
`journalctl --user -u liGhtHUB-self-update.service`。アーカイブ内の udev ルールは
自動で再導入しません（root が必要で、まず変わらないため）。applet の QML は
Release アーカイブに含まれないので、そこから入れる場合は `bash install-tray.sh`。
自動更新の解除は `bash scripts/uninstall-self-update.sh`。

### 永続化について

`dpi set` / `rate set` は揮発的です（再起動・スリープ復帰で消える）。
PCを再起動しても維持したい設定（DPIなど）は、**オンボードプロファイル側**
（`profile set-dpi` + `profile set-default`）に書き込みます。マウス自身の
Flashに保存されるため、PC側に何も常駐させなくても電源投入時に復帰します。
書き込みは必ず読み戻し+CRC検証を行いますが、不安な場合は先に
`profile backup` をおすすめします。

### 制限・注意

- Linux専用です。Windows移植はデバイスの発見とI/O
  （`/sys/class/hidraw`と`/dev/hidraw`）の差し替えが必要で、
  HID++プロトコル層自体はOS非依存です。
- ボタン割当はオンボードプロファイル内の記述を書き換えます。
  `back`, `copy`, `volume_up`, `left_click`, `key:<16進>`, `none` などの
  シンボルで指定できます（`profile buttons` で現在の一覧を表示）。
  マウス操作・メディア・音量・スクロールはオンボードで完結しますが、
  キーコード系はPC接続中にそのPCがキーを受け取る前提の割当です。
- マクロの詳細編集、lighting制御（本機の 0x8070 は全照会は error 0x05。
  充電LEDはファームウェア駆動）、ホスト側ボタン再定義
  （この機種は 0x1B04 非搭載）は対象外です。
- リフトオフ距離・軸別DPIはこの機種に機能なし／書き込み拒否（根拠は
  CHANGELOG.md に記録）。
- 実機検証は1機種のみ。他機種での動作報告やIssueを歓迎します。

### 検証環境

- Logitech G PRO X SUPERLIGHT（国内: Logicool G PRO X SUPERLIGHT / 型番
  G-PPD-003WL。デバイス自己申告名: PRO X Wireless / レシーバー 046d:c547）
- CachyOS, kernel 7.3, Wayland
- 実機で確認: ステータス、バッテリー、DPI読取、プロファイル5件すべての
  CRC-16/CCITT-FALSE 一致、DPIステージ書き込み→読み戻し一致、
  プロファイル有効化・切替・復元、電源再投入後のDPI自動復帰

### リソース比較（同一マシン実測 2026-12-05 / 0.1.6時点のコード / G HUB のみ報告値）

同日の朝・夕の2回分の実測を残す。夜間は2.4GHz経路の応答が遅くなり絶対値が上がるが、
比較倍率は変わらなかった（朝: 1,624ms/112ms ≒ 14倍、夕: 2,893ms/207ms ≒ 14倍）。

| 常駐 | RSS | アイドルCPU |
| --- | --- | --- |
| liGhtHUB monitor | 約3.0 MB（稼働中サービス実測・夕再測。朝は約2.9 MB） | 0.00 秒/45秒 |
| liGhtHUB watch | 2.8 MB（夕再測。朝は2.7 MB） | 0.00 秒/45秒 |
| ratbagd (libratbag) | 7.8 MB | ほぼ 0 |
| pxmouse daemon (Python) | 24.0 MB | 0.07 秒/45秒 |
| Solaar GUI | 119 MB | 起動0.36秒、以後ほぼ0 |
| G HUB (Windows・参考) | 約350〜700 MB+リーク報告 | スパイク報告あり |

| ワンショット | 経過時間 | ピークRSS |
| --- | --- | --- |
| `liGhtHUB status` | 約112 ms（朝）/ 約207 ms（夕再測・同一コード。実機起こし済み。スリープからの初回は起床待ちで約3.4秒。プロセス起動だけなら0.45 ms） | 2.8 MB |
| `solaar show` | 約1.6 秒（朝）/ 約2.9 秒（夕再測・liGhtHUB夕値と同セッション） | 約100 MB |

- G HUB の実測値は Windows ユーザーの報告（HardForum: 6プロセス計約700MB、
  ghub-fix: エージェント約100MB起動→200〜330MB/日リーク、Reddit: RAM約4GB・ディスク4GB超）。
  Linux ネイティブビルドは存在しないため本マシンでは直接比較不可。
- 測定スクリプト: `bench.py` / `bench2.py`、生データ: `bench-results.json` / `bench2-results.json`。
  比較ページ `comparison.html` は `make_comparison.py` がこのJSONから再生成します

### 免責

本プロジェクトは非公式のコミュニティプロジェクトで、Logitech とは一切関係が
ありません。Logitech・Logicool・G HUB・G PRO X SUPERLIGHT などの名称は
各社の商標です。ツールが表示する「PRO X Wireless」等はデバイス自体が返す
識別名です。

マウス内蔵Flashへの書き込み（プロファイル・DPI・ボタン割当）はデバイス側に
状態を変えます。すべての書き込みはCRC検証と読み戻し付きですが、機器の挙動も
このツールも完璧ではありません。本ソフトウェアは保証なし（AS-IS）で提供され、
利用は自己責任です。

### OpenMouse との役割の違い（競合ではなく補完）

[OpenMouse](https://openmouse.app)（AGPL-3.0）はブラウザ（Chromium系/WebHID）で
動かす対応範囲の広いセットアップツールです（公開カタログで787機種中269機種、
40ブランド以上）。liGhtHUB は OpenMouse のコードを一切流用していない独立実装で、
依存でもコピーでもなく、ライセンスも互いに影響しません。役割は次のように分かれます。

| | OpenMouse | liGhtHUB |
| --- | --- | --- |
| 目的 | 多ブランドの機器セットアップ | 検証済み1機種向けの監視・CLI自動化 |
| 使う場所 | ブラウザ（Chromium限定）+ 任意でBridge | ターミナル・スクリプト・cron/SSH・KDEパネル |
| 電池/DPIの常時表示 | ブラウザを開いている間だけ | 常に（常駐サービス 約3MB） |
| 常駐コスト | 常駐なし（起動中はブラウザタブ分の負荷） | 常駐約3MB・バイナリ約0.6MB |
| 対応の広さ | 269機種 / 40ブランド以上 | 1機種検証済み（G PRO X SUPERLIGHT） |
| マウス内蔵Flashへの書き込み | セットアップ変更 | CRC検証付きプロファイル/DPI書き込み・バックアップ/復元/コピー |
| ライセンス | AGPL-3.0 | MIT（独立実装） |

実用的な組み合わせは、幅広い機器のセットアップは OpenMouse（や Solaar）に任せ、
常に可视化する電池・DPI表示と自分の一機体のスクリプト制御は liGhtHUB、と
役割を分ける形です。

### 参考にしたプロジェクト（コードの流用なし。依存クレートは空です）

プロトコル・機種の情報源:

- OpenLogi（HID++ feature・機種ID表） — <https://openlogi.org/hidpp>
- Linux hidraw カーネルドキュメント — <https://docs.kernel.org/hid/hidraw.html>
- usb.ids（ベンダー/製品ID） — <http://www.linux-usb.org/usb.ids>

設計の参考・比較対象としたLinuxでの実装（コードは流用していません）:

- Solaar (GPL-2.0) — <https://github.com/pwr-Solaar/Solaar>
- libratbag / ratbagd (MIT) — <https://github.com/libratbag/libratbag>
- Piper (GPL-2.0) — <https://github.com/libratbag/piper>
- logiops (GPL-3.0) — <https://github.com/PixlOne/logiops>
- pxmouse (MIT) — <https://github.com/Gianlz/pxmouse>
- OpenMouse (AGPL-3.0; ブラウザ型セットアップツール。比較対象として参照。
  コードの共有なし) — <https://openmouse.app> /
  <https://github.com/OpenMouse-Project/openmouse>
- device-hub (WindowsのGPUIアプリ。ライセンスはリポジトリ参照) — <https://github.com/pity-zxcv/device-hub>

それぞれのメンテナーに感謝します。先人たちが基盤を作ってくれたからこそ、
LinuxでLogitechデバイスが使えます。公式製品ページ:
<https://www.logitech.com> / <https://www.logicool.co.jp/>

### ライセンス

MIT（[LICENSE](LICENSE)）。Logitechのバイナリ・アセット・文書の文言は一切
使っておらず、公開仕様からの独立実装です。