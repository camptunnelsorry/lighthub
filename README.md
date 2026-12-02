# liGhtHUB

Lightweight alternative to Logitech G HUB **for Linux** — DPI, polling rate,
battery and onboard profiles. Written in Rust with **zero dependencies**
(std only), single binary under 0.5 MB.

依存ゼロ・単一ファイル0.5MB未満の、Linux用 Logitech G HUB 代替CLI。
DPI・ポーリングレート・バッテリー・オンボードプロファイルを扱えます。

[English](#english) · [日本語](#日本語)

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
# node /dev/hidraw3 (product 0xC547) device-index 1
device: PRO X Wireless
firmware: MPM 25.01 (build 0018)
battery: 93% (state: discharging)
DPI: current 1800 (profile default 800)
polling: 1000 Hz (configurable: 1000, 500, 250, 125)
onboard profiles: format 4, count 5, buttons 5, sector 255B
active: sector 1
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
| Write status JSON | `liGhtHUB monitor 60` | For the KDE panel applet |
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
(`liGhtHUB monitor 60`, ~2.9 MB RSS) that writes a small status JSON every 60 s;
the applet only reads that file and draws a battery glyph with % (charging bolt
while charging) and the current DPI below it.

```sh
cargo build --release
bash install-tray.sh
```

Then add it to the panel once: right-click panel → Edit Mode → Add Widgets →
“liGhtHUB battery”. Avoid the very edge of the panel (the % text can be clipped).
Note: Plasma 6 blocks `file://` XHR by default; the script installs a
`QML_XHR_ALLOW_FILE_READ=1` systemd drop-in for plasmashell, otherwise the
glyph shows but numbers stay empty.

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
- No macro editor, no lighting (verified device has no LED feature), no
  host-side button remap (this device lacks 0x1B04).
- Tested on one device model. Expect rough edges on others; reports welcome.

### Resource comparison (same machine, measured; G HUB = user reports)

| Resident | RSS | Idle CPU |
| --- | --- | --- |
| liGhtHUB monitor | ~2.9 MB (measured) | 0.00 s/45 s |
| liGhtHUB watch | 2.7 MB | 0.00 s/45 s |
| ratbagd (libratbag) | 6.8 MB | ~0 |
| pxmouse daemon (Python) | 26.9 MB | 0.11 s/45 s |
| Solaar GUI | 122 MB | 0.36 s at start, then ~0 |
| G HUB (Windows, reference only) | ~350–700 MB reported | leak reports exist |

| One-shot | Duration | Peak RSS |
| --- | --- | --- |
| `liGhtHUB status` | ~171 ms (mostly waiting for a sleeping mouse to wake; process start alone is 0.45 ms) | 2.7 MB |
| `solaar show` | ~1.9 s | ~100 MB |

G HUB figures come from user reports (HardForum, ghub-fix, Reddit); there is no
Linux build to measure directly. Measurement scripts and raw data are in this
repo (`bench.py`, `bench2.py`, `bench-results.json`, `bench2-results.json`).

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
- pxmouse (MIT): <https://github.com/Gianlz/pxmouse>
- device-hub (Windows GPUI app; license per repository): <https://github.com/pity-zxcv/device-hub>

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
| ステータスファイル出力 | `liGhtHUB monitor 60` | 60秒ごとにJSONを `status.json` へ（手動実行の既定は5秒）。パネルウィジェット用 |
| HID++ 機能テーブル | `liGhtHUB probe` | |

`status` の出力例（LANG=ja の環境）:

```text
$ ./target/release/liGhtHUB status
# ノード /dev/hidraw3 (product 0xC547) device-index 1
デバイス名: PRO X Wireless
バッテリー: 93% (状態: discharging)
DPI: 現在 1800 (プロファイル既定 800)
ポーリング: 1000 Hz (設定可能な値: 1000, 500, 250, 125)
オンボードプロファイル: format 4, 数 5, ボタン数 5, sector 255B
アクティブ: sector 1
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

「軽量な常駐 `liGhtHUB monitor`（実測 約2.9MB）がJSONを書く」＋
「PlasmaウィジェットがそのJSONを読むだけ（60秒ごと）」という構成で、
電池グリフの中に %、その下に現在DPIを表示します。充電中は稲妻マーク、
20%以下・充電中は色が変化、ホバーで最終更新時刻など。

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
- マクロの詳細編集、lighting（本機にLEDなし）、ホスト側ボタン再定義
  （この機種は 0x1B04 非搭載）は対象外です。
- 実機検証は1機種のみ。他機種での動作報告やIssueを歓迎します。

### 検証環境

- Logitech G PRO X SUPERLIGHT（国内: Logicool G PRO X SUPERLIGHT / 型番
  G-PPD-003WL。デバイス自己申告名: PRO X Wireless / レシーバー 046d:c547）
- CachyOS, kernel 7.3, Wayland
- 実機で確認: ステータス、バッテリー、DPI読取、プロファイル5件すべての
  CRC-16/CCITT-FALSE 一致、DPIステージ書き込み→読み戻し一致、
  プロファイル有効化・切替・復元、電源再投入後のDPI自動復帰

### リソース比較（同一マシン実測 / G HUB のみ報告値）

| 常駐 | RSS | アイドルCPU |
| --- | --- | --- |
| liGhtHUB monitor | 約2.9 MB（実測） | 0.00 秒/45秒 |
| liGhtHUB watch | 2.7 MB | 0.00 秒/45秒 |
| ratbagd (libratbag) | 6.8 MB | ほぼ 0 |
| pxmouse daemon (Python) | 26.9 MB | 0.11 秒/45秒 |
| Solaar GUI | 122 MB | 起動0.36秒、以後ほぼ0 |
| G HUB (Windows・参考) | 約350〜700 MB+リーク報告 | スパイク報告あり |

| ワンショット | 経過時間 | ピークRSS |
| --- | --- | --- |
| `liGhtHUB status` | 約171 ms（大半はスリープ中のDevicePing待ち。プロセス起動だけなら0.45 ms） | 2.7 MB |
| `solaar show` | 約1.9 秒 | 約100 MB |

- G HUB の実測値は Windows ユーザーの報告（HardForum: 6プロセス計約700MB、
  ghub-fix: エージェント約100MB起動→200〜330MB/日リーク、Reddit: RAM約4GB・ディスク4GB超）。
  Linux ネイティブビルドは存在しないため本マシンでは直接比較不可。
- 測定スクリプト: `bench.py` / `bench2.py`、生データ: `bench-results.json` / `bench2-results.json`

### 免責

本プロジェクトは非公式のコミュニティプロジェクトで、Logitech とは一切関係が
ありません。Logitech・Logicool・G HUB・G PRO X SUPERLIGHT などの名称は
各社の商標です。ツールが表示する「PRO X Wireless」等はデバイス自体が返す
識別名です。

マウス内蔵Flashへの書き込み（プロファイル・DPI・ボタン割当）はデバイス側に
状態を変えます。すべての書き込みはCRC検証と読み戻し付きですが、機器の挙動も
このツールも完璧ではありません。本ソフトウェアは保証なし（AS-IS）で提供され、
利用は自己責任です。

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
- device-hub (WindowsのGPUIアプリ。ライセンスはリポジトリ参照) — <https://github.com/pity-zxcv/device-hub>

それぞれのメンテナーに感謝します。先人たちが基盤を作ってくれたからこそ、
LinuxでLogitechデバイスが使えます。公式製品ページ:
<https://www.logitech.com> / <https://www.logicool.co.jp/>

### ライセンス

MIT（[LICENSE](LICENSE)）。Logitechのバイナリ・アセット・文書の文言は一切
使っておらず、公開仕様からの独立実装です。