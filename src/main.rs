//! liGhtHUB — lightweight G HUB-style tool for the Logitech PRO X Superlight.
//! Subcommand entry point; protocol handling lives in hidpp.rs.
//! Output language: see lang.rs (--lang en|ja, else follows LANG).

// Windows: the exe is a background app first. It is built as GUI-subsystem, so
// starting it — double-click, shortcut, Task Scheduler — allocates no console
// window and shows nothing: bare (no-argument) start just makes sure the
// resident monitor is registered and running, then exits. There is
// deliberately no taskbar/tray icon (no DPI or battery
// glyph beside the clock: the battery notice is a toast, the DPI lives in the
// mouse's own LED). stdio::bootstrap() below re-attaches to the parent console,
// so `liGhtHUB status` typed in a terminal still prints and still returns its
// exit code to the shell.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod cli;
mod hidpp;
mod lang;

// The whole Windows-only surface lives in one file; on Linux this is
// not compiled at all. `use win::*;` keeps the call sites plain.
#[cfg(windows)]
mod win;
#[cfg(windows)]
use win::*;

use hidpp::{crc_ccitt_false, find_nodes, HidError, Hidpp, Node};
use lang::{fmt, lang, t, Lang};
use std::io::Write;
use std::process::Command;

/// Give a helper process no console of its own.
///
/// Our Windows exe has no console, so a child (powershell, schtasks, curl,
/// tar) that is a console program would be given a brand-new visible window by
/// the OS — a black box flashing for a second every time the monitor registers
/// a task or raises a toast. `-WindowStyle Hidden` does not prevent that; the
/// creation flag does.
#[cfg(windows)]
fn no_window(c: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    c.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn no_window(_c: &mut Command) {}

fn mouse_buttons() -> [&'static str; 5] {
    if lang() == Lang::Ja {
        [
            "左クリック",
            "右クリック",
            "中クリック",
            "バック",
            "フォワード",
        ]
    } else {
        ["left", "right", "middle", "back", "forward"]
    }
}

/// Short names for the feature ids seen on this class of device. These come
/// from the public/community protocol registry (feature-id -> conventional
/// name); ids not listed are shown as hex only.
const FEATURE_NAMES: &[(u16, &str)] = &[
    (0x0000, "root"),
    (0x0001, "featureSet"),
    (0x0002, "featureInfo"),
    (0x0003, "fwVersion"),
    (0x0005, "deviceName"),
    (0x0007, "deviceFriendlyName"),
    (0x0020, "configChange"),
    (0x00C0, "mouseButtons"),
    (0x1000, "batteryStatus"),
    (0x1004, "batteryStatusUnified"),
    (0x1B00, "reprogControls"),
    (0x1B04, "reprogControlsV4"),
    (0x1D4B, "wirelessDeviceStatus"),
    (0x2200, "mousePointer"),
    (0x2201, "adjustableDpi"),
    (0x2202, "extendedAdjustableDpi"),
    (0x2250, "xyStats"),
    (0x2251, "wheelStats"),
    (0x8060, "reportRate"),
    (0x8061, "extendedReportRate"),
    (0x8070, "colorLedEffects"),
    (0x8071, "rgbLedEffects"),
    (0x8090, "modeStatus"),
    (0x8100, "onboardProfiles"),
    (0x8110, "mouseButtonSpy"),
    (0x8111, "latencyMonitoring"),
];

fn feature_name_static(fid: u16) -> Option<&'static str> {
    FEATURE_NAMES
        .iter()
        .find(|(f, _)| *f == fid)
        .map(|(_, n)| *n)
}

/// Firmware quirks (the libratbag pattern): known per-feature behaviour kept
/// as one data table instead of scattered error branches. When a listed
/// feature rejects a query, the note below is reported as-is — never a fake
/// value, never a silent omission. One row per confirmed device quirk.
/// (feature id, row label, note when the query fails)
const QUIRKS: &[(u16, &str, &str, &str, &str)] = &[
    (
        0x1D4B,
        "link",
        "リンク",
        "not queryable on this unit (push events only)",
        "この機種は照会非対応（プッシュ通知経由で検知）",
    ),
    (
        0x8070,
        "led",
        "LED",
        "firmware-driven (no query interface)",
        "ファームウェア駆動（照会インターフェースなし）",
    ),
];

/// Report a failed feature query through the quirk table: prints the row when
/// the quirk is known (true); unknown failures stay silent for the caller.
fn quirk_row(feature: u16) -> bool {
    if let Some(&(_, le, lj, ne, nj)) = QUIRKS.iter().find(|(f, ..)| *f == feature) {
        println!("{}: {}", t(le, lj), t(ne, nj));
        true
    } else {
        false
    }
}

fn describe_button(b: &[u8]) -> String {
    if b.len() < 4 {
        return t("unknown", "不明").into();
    }
    match (b[0], b[1]) {
        (0x80, 0x01) => {
            let mask = ((b[2] as u16) << 8) | b[3] as u16;
            let names: Vec<String> = (0..16u16)
                .filter(|i| mask >> i & 1 != 0)
                .map(|i| {
                    let buttons = mouse_buttons();
                    if i < 5 {
                        buttons[i as usize].to_string()
                    } else {
                        format!("{}{}", t("button ", "ボタン"), i + 1)
                    }
                })
                .collect();
            if names.is_empty() {
                t("none", "なし").into()
            } else {
                names.join(" + ")
            }
        }
        (0x80, 0x02) => format!("{} 0x{:02X}", t("key", "キー"), b[2]),
        (0x80, 0x03) => t("media key", "メディアキー").into(),
        (0x90, _) => format!("{} 0x{:02X}", t("special function", "特殊機能"), b[1]),
        (0x00, _) => t("macro", "マクロ").into(),
        (0xFF, _) => t("disabled", "無効").into(),
        _ => format!("{} (0x{:02X})", t("unknown", "不明"), b[0]),
    }
}

/// Does this node answer to the request? An empty request matches everything.
/// Otherwise it may be a piece of the OS node path (`hidraw10`), a product id
/// (`c54d`, `0x40bd`) or a piece of the device name (`superlight`, `x2`) -
/// anything the `devices` list prints.
fn node_matches(n: &Node, name: &str, want: &str) -> bool {
    let want = want.trim().to_lowercase();
    if want.is_empty() {
        return true;
    }
    let hex = want.trim_start_matches("0x");
    let pid = format!("{:04x}", n.pid);
    n.path.to_lowercase().contains(&want)
        || n.name.to_lowercase().contains(&want)
        || name.to_lowercase().contains(&want)
        || (!hex.is_empty() && (pid == hex || pid.trim_start_matches('0') == hex))
}

/// Open the device to talk to: the one the user asked for when they asked for
/// one, otherwise the first node that answers (`find_nodes` documents that
/// order). Two mice can be connected at once; one call answers one of them.
fn open_device() -> Result<Hidpp, HidError> {
    let want = device_request();
    let nodes: Vec<_> = find_nodes().into_iter().filter(|n| n.hidpp).collect();
    if nodes.is_empty() {
        return Err(HidError::NoNode);
    }
    let mut last = HidError::NoDevice;
    let mut others: Vec<String> = Vec::new();
    for n in &nodes {
        let mut d = match Hidpp::open(&n.path) {
            Ok(d) => d,
            Err(e) => {
                last = e;
                continue;
            }
        };
        match d.probe_index() {
            Ok(()) => {
                // the name costs one round trip, so ask only when filtering
                let name = if want.is_empty() {
                    String::new()
                } else {
                    d.device_name().unwrap_or_default()
                };
                if node_matches(n, &name, &want) {
                    eprintln!(
                        "{} {} (product 0x{:04X}) device-index {}{}",
                        t("# node", "# ノード"),
                        n.path,
                        n.pid,
                        d.idx,
                        if name.is_empty() {
                            String::new()
                        } else {
                            format!(" {name}")
                        }
                    );
                    return Ok(d);
                }
                others.push(format!(
                    "{} {}",
                    n.path,
                    if name.is_empty() { "?" } else { &name }
                ));
            }
            Err(e) => {
                last = e;
                continue;
            }
        }
    }
    if !want.is_empty() {
        // Nothing matched. Say what *is* there: with two mice the wanted one
        // is usually asleep rather than unsupported.
        for o in others {
            eprintln!("{} {}", t("# not a match", "# 一致しません"), o);
        }
    }
    Err(last)
}

/// List every node that can be talked to, in the order the code would try
/// them, with what answered there. This is what a `--device` / `device` filter
/// is picked from.
fn cmd_devices() -> Result<(), HidError> {
    let nodes: Vec<_> = find_nodes().into_iter().filter(|n| n.hidpp).collect();
    if nodes.is_empty() {
        return Err(HidError::NoNode);
    }
    let pin = setting("device", "");
    if !pin.trim().is_empty() {
        println!(
            "{}: device = {pin}",
            t("# pinned by config", "# 設定で固定中")
        );
    }
    println!(
        "{:<16} {:<9} {:<4} {}",
        t("node", "ノード"),
        "product",
        "idx",
        t("device", "デバイス")
    );
    for n in &nodes {
        let mut d = match Hidpp::open(&n.path) {
            Ok(d) => d,
            Err(e) => {
                println!(
                    "{:<16} 0x{:04X}   {:<4} {} ({e})",
                    n.path,
                    n.pid,
                    "-",
                    t("cannot open", "開けません")
                );
                continue;
            }
        };
        if d.probe_index().is_err() {
            println!(
                "{:<16} 0x{:04X}   {:<4} {}",
                n.path,
                n.pid,
                "-",
                t("no answer", "応答なし")
            );
            continue;
        }
        let name = d.device_name().unwrap_or_else(|_| "?".into());
        let battery = match d.battery() {
            Ok((pct, _, _)) => format!("{pct}%"),
            Err(_) => "-".into(),
        };
        println!(
            "{:<16} 0x{:04X}   {:<4} {} ({})",
            n.path, n.pid, d.idx, name, battery
        );
    }
    println!(
        "{}",
        t(
            "# the first line that answers is the one used; `liGhtHUB device <name>` pins another",
            "# 最初に応答した行が使われます。他を選ぶには `liGhtHUB device <名前>`"
        )
    );
    Ok(())
}

/// Show or change which device the panel and every command should follow.
fn cmd_device(args: &[String]) -> Result<(), HidError> {
    match args.first().map(|s| s.as_str()) {
        None => {
            let cur = setting("device", "");
            if cur.trim().is_empty() {
                println!(
                    "{}",
                    t(
                        "not pinned: the first device that answers is used",
                        "固定していません: 最初に応答したデバイスが使われます"
                    )
                );
            } else {
                println!("device = {cur}");
            }
            Ok(())
        }
        Some("clear") | Some("none") | Some("") => {
            set_setting("device", "")?;
            println!("{}", t("pin removed", "固定を解除しました"));
            Ok(())
        }
        Some(want) => {
            set_setting("device", want)?;
            println!("device = {want}");
            // Resolve it now, so a typo is a message here and not a panel that
            // quietly stops updating later.
            open_device().map(|_| ())
        }
    }
}

fn cmd_probe(mut d: Hidpp) -> Result<(), HidError> {
    let (maj, min) = d.protocol_version()?;
    println!("{}: {maj}.{min}", t("HID++ protocol", "HID++ プロトコル"));
    let table = d.feature_table()?;
    println!("{}: {}", t("features", "機能数"), table.len());
    println!("{:<6} {:<8} {}", "idx", "id", t("feature", "機能"));
    for (idx, fid, _kind) in &table {
        let name = feature_name_static(*fid)
            .unwrap_or(t("(undocumented/dev feature)", "(非公開/開発機能)"));
        println!("{idx:<6} 0x{fid:04X}   {name}");
    }
    Ok(())
}

fn print_status_core(d: &mut Hidpp) -> Result<(), HidError> {
    println!(
        "{}: {}",
        t("device", "デバイス名"),
        d.device_name().unwrap_or_else(|_| "?".into())
    );
    if let Ok(fws) = d.firmware() {
        for (kind, name, ver, build) in fws {
            let k = match kind {
                0 => t("firmware", "ファームウェア"),
                1 => t("bootloader", "ブートローダ"),
                _ => t("component", "コンポーネント"),
            };
            println!("{k}: {name} {ver} (build {build:04X})");
        }
    }
    match d.battery() {
        Ok((pct, _next, st)) => println!(
            "{}: {pct}% ({}: {st})",
            t("battery", "バッテリー"),
            t("state", "状態")
        ),
        Err(e) => println!(
            "{}: {} ({e})",
            t("battery", "バッテリー"),
            t("unavailable", "取得できず")
        ),
    }
    // The two features are independent: a device can answer one and not the other, and each
    // generation answers on a different feature id.
    let dpi = d.dpi_get().ok().filter(|(cur, _)| *cur > 0);
    let rate = d.rate_hz().ok().filter(|hz| *hz > 0);
    match (dpi, rate) {
        (None, None) => println!(
            "DPI/{}: {}",
            t("polling", "ポーリング"),
            t("not available", "未取得")
        ),
        (dpi, rate) => {
            if let Some((cur, def)) = dpi {
                if def > 0 {
                    println!(
                        "DPI: {} {cur} ({} {def})",
                        t("current", "現在"),
                        t("profile default", "プロファイル既定")
                    );
                } else {
                    println!("DPI: {} {cur}", t("current", "現在"));
                }
            }
            if let Some(hz) = rate {
                match d.rate_list() {
                    Ok(list) if !list.is_empty() => println!(
                        "{}: {hz} Hz ({}: {})",
                        t("polling", "ポーリング"),
                        t("configurable", "設定可能な値"),
                        list.iter()
                            .map(|r| r.to_string())
                            .collect::<Vec<String>>()
                            .join(", ")
                    ),
                    _ => println!("{}: {hz} Hz", t("polling", "ポーリング")),
                }
            }
        }
    }
    if let Ok(info) = d.profiles_info() {
        let (_, fmt, _, count, _count_oob, buttons, _sectors, sector_size) = info;
        println!(
            "{}: format {fmt}, {} {count}, {} {buttons}, sector {sector_size}B",
            t("onboard profiles", "オンボードプロファイル"),
            t("count", "数"),
            t("buttons", "ボタン数")
        );
        if let Ok(active) = d.active_sector() {
            println!("{}: sector {active}", t("active", "アクティブ"));
        }
    }
    // Link / LED capabilities. Many firmwares only PUSH the wireless status and
    // keep the charge LED firmware-driven: that is reported, not faked.
    // The fallback wording comes from the QUIRKS table, not from here.
    match d.link_status() {
        Ok(s) => println!("{}: {s}", t("link", "リンク")),
        Err(_) => {
            quirk_row(0x1D4B);
        }
    }
    match d.led_info() {
        Ok((zones, caps)) => println!("{}: {zones} zones, caps 0x{caps:04X}", t("led", "LED")),
        Err(_) => {
            quirk_row(0x8070);
        }
    }
    Ok(())
}

fn cmd_status(d: Hidpp) -> Result<(), HidError> {
    let mut d = d;
    print_status_core(&mut d)
}

/// Measure the report rate actually observed on the wire (motion reports/s),
/// alongside the device's configured value.
fn cmd_ratemeter(args: &[String], mut d: Hidpp) -> Result<(), HidError> {
    let secs = args
        .first()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(5)
        .clamp(1, 60);
    let configured = d.rate_hz().ok();
    println!(
        "{}",
        fmt(
            "measuring {secs}s — move the mouse slightly during the count",
            "{secs}秒間計測します。計測中はマウスをわずかに動かしてください。",
            &[("{secs}", secs.to_string())]
        )
    );
    let n = d.count_reports(std::time::Duration::from_secs(secs));
    let hz = (n as f64 / secs as f64 * 10.0).round() / 10.0;
    println!(
        "{}: {n} {} / {secs}s = {hz} Hz",
        t("measured report rate", "実測レポートレート"),
        t("reports", "レポート")
    );
    if let Some(c) = configured {
        println!("{}: {c} Hz", t("device setting", "デバイス設定"));
    }
    Ok(())
}

/// Debug listener: print the notifications the device pushes
/// (configChange, wirelessDeviceStatus, battery state...).
fn cmd_listen(args: &[String], mut d: Hidpp) -> Result<(), HidError> {
    let secs = args
        .first()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(15)
        .clamp(1, 600);
    d.cache_features();
    println!(
        "{}",
        fmt(
            "listening {secs}s. Move/click the device to generate events.",
            "{secs}秒間イベントを待ちます。イベントを起こすためマウスを動かしたりクリックしたりしてください。",
            &[("{secs}", secs.to_string())]
        )
    );
    let end = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let mut got = 0u32;
    loop {
        let left = end.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            break;
        }
        match d.wait_note(left) {
            Some((fid, data)) => {
                let hex: Vec<String> = data.iter().take(12).map(|b| format!("{b:02X}")).collect();
                let name =
                    feature_name_static(fid).unwrap_or(t("(unknown feature)", "(未知の機能)"));
                println!("[{}] 0x{fid:04X} {name}: {}", epoch_secs(), hex.join(" "));
                let _ = std::io::stdout().flush();
                got += 1;
            }
            None => break,
        }
    }
    if got == 0 {
        println!(
            "{}",
            t("no events observed.", "イベントは観測されませんでした。")
        );
    }
    Ok(())
}

fn cmd_dpi(args: &[String], mut d: Hidpp) -> Result<(), HidError> {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("get");
    match sub {
        "get" => {
            let (cur, def) = d.dpi_get()?;
            println!(
                "DPI: {} {cur} ({} {def})",
                t("current", "現在"),
                t("profile default", "プロファイル既定")
            );
        }
        "list" => {
            let list = d.dpi_list()?;
            let s: Vec<String> = list.iter().map(|v| v.to_string()).collect();
            if list.len() > 14 {
                let (a, b) = s.split_at(7);
                let (b, c) = b.split_at(b.len() - 7);
                println!(
                    "{}: {} ... {} ... {}",
                    t("configurable DPI", "設定可能なDPI"),
                    a.join(", "),
                    b[b.len() / 2 - 3..b.len() / 2 + 3].join(", "),
                    c.join(", ")
                );
                println!(
                    "({} {}, {} {}-{})",
                    list.len(),
                    t("values", "個"),
                    t("range", "範囲"),
                    list[0],
                    list[list.len() - 1]
                );
            } else {
                println!(
                    "{}: {}",
                    t("configurable DPI", "設定可能なDPI"),
                    s.join(", ")
                );
            }
        }
        "set" => {
            let Some(v) = args.get(1).and_then(|s| s.parse::<u16>().ok()) else {
                println!(
                    "{}: liGhtHUB dpi set <{}>",
                    t("usage", "使い方"),
                    t("value", "値")
                );
                return Ok(());
            };
            let list = d.dpi_list().unwrap_or_default();
            if !list.is_empty() && !list.contains(&(v as u32)) {
                println!(
                    "{}: {v} {}",
                    t("warning", "警告"),
                    t(
                        "is outside the range reported by the device",
                        "はデバイスが報告する値の範囲外です"
                    )
                );
            }
            if let Err(e) = d.dpi_set(v) {
                note_dpi_write_refused(&mut d);
                return Err(e);
            }
            let (cur, _) = d.dpi_get()?;
            println!(
                "{}",
                fmt(
                    "DPI set to {v} (current: {cur})",
                    "DPI: {v} を設定（現在値: {cur}）",
                    &[("{v}", v.to_string()), ("{cur}", cur.to_string())]
                )
            );
            println!(
                "{}",
                t(
                    "note: this setting is volatile. After power-off or wake, the onboard profile value applies again.",
                    "注: この設定は揮発性です。電源断/スリープ復帰後はオンボードプロファイルの値に戻ります。"
                )
            );
        }
        _ => println!(
            "{}: liGhtHUB dpi [get|list|set <{}>]",
            t("usage", "使い方"),
            t("value", "値")
        ),
    }
    Ok(())
}

/// On the HID++ 4.2 models the live DPI write is answered with an error by the firmware
/// (measured on the PRO X2 SUPERSTRIKE: `0x2202` SetSensorDpiParameters ->
/// LogitechInternal) because the DPI is carried inside the on-board profile. The profile can
/// be written, so the note says where the value actually goes.
fn note_dpi_write_refused(d: &mut Hidpp) {
    if d.has(0x2202) {
        println!(
            "{}",
            t(
                "note: this model carries its DPI inside the onboard profile and the firmware refused the live change. profile set-dpi writes the same value into the profile, and the sensor answers with it after that.",
                "注: この機種はDPIをオンボードプロファイルに載せており、ライブ変更はfirmwareに拒否されました。profile set-dpi で同じ値をプロファイルに書き込めます（書き込んだ後はセンサーがその値で答えることを実機で確認）。",
            )
        );
    }
}

/// The report rate of those models is also refused as a live change (`0x8061`
/// SetReportRate -> InvalidArgument), and unlike the DPI it was not found inside the
/// profile sectors either, so there is no route to point at yet.
fn note_rate_write_refused(d: &mut Hidpp) {
    if d.has(0x8061) {
        println!(
            "{}",
            t(
                "note: this model refuses the live rate change and its report rate was not found inside the onboard profile sectors either. Reading it works; no write route is known yet.",
                "注: この機種はライブのレート変更を拒否し、オンボードプロファイルのセクター内にもレートは見つかりませんでした。読み取りはできますが、書き込み先はまだ特定できていません。",
            )
        );
    }
}

fn cmd_rate(args: &[String], mut d: Hidpp) -> Result<(), HidError> {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("get");
    match sub {
        "get" => {
            let hz = d.rate_hz()?;
            if hz <= 1000 {
                println!(
                    "{}: {} Hz ({} ms)",
                    t("polling", "ポーリング"),
                    hz,
                    1000 / hz as u32
                );
            } else {
                println!("{}: {} Hz", t("polling", "ポーリング"), hz);
            }
        }
        "list" => {
            let rates = d.rate_list()?;
            let hz: Vec<String> = rates.iter().map(|r| r.to_string()).collect();
            println!(
                "{} (Hz): {}",
                t("configurable values", "設定可能な値"),
                hz.join(", ")
            );
        }
        "set" => {
            let Some(hz) = args.get(1).and_then(|s| s.parse::<u16>().ok()) else {
                println!("usage: liGhtHUB rate set <125|250|500|1000|2000|4000|8000>");
                return Ok(());
            };
            if d.rate_list()?.contains(&hz) {
                if let Err(e) = d.rate_set_hz(hz) {
                    note_rate_write_refused(&mut d);
                    return Err(e);
                }
                let cur = d.rate_hz()?;
                println!(
                    "{}",
                    fmt(
                        "polling: {hz} Hz set (current: {cur} Hz)",
                        "ポーリング: {hz} Hz を設定（現在値: {cur} Hz）",
                        &[("{hz}", hz.to_string()), ("{cur}", cur.to_string())]
                    )
                );
                println!(
                    "{}",
                    t(
                        "note: this setting is volatile. After wake, the onboard profile value applies again.",
                        "注: この設定は揮発性です。スリープ復帰後はオンボードプロファイルの値に戻ります。"
                    )
                );
            } else {
                println!(
                    "{}",
                    t(
                        "that value is not supported",
                        "その値はサポートされていません"
                    )
                );
            }
        }
        _ => println!("usage: liGhtHUB rate [get|list|set <Hz>]"),
    }
    Ok(())
}

/// Directory of profile sectors stored in sector 0.
fn profile_dir(d: &mut Hidpp, sector_size: u16) -> Result<Vec<(u16, bool)>, HidError> {
    let dir = d.dump_sector(0, sector_size)?;
    let mut entries: Vec<(u16, bool)> = Vec::new();
    let mut i = 0usize;
    while i + 3 < dir.len() {
        if dir[i] == 0xFF && dir[i + 1] == 0xFF {
            break;
        }
        entries.push((u16::from_be_bytes([dir[i], dir[i + 1]]), dir[i + 2] != 0));
        i += 4;
    }
    Ok(entries)
}

/// "active" or a 1-based profile number -> sector number.
fn resolve_sector(d: &mut Hidpp, arg: &str, entries: &[(u16, bool)]) -> Result<u16, HidError> {
    if arg == "active" {
        return d.active_sector();
    }
    let n: usize = arg.parse().map_err(|_| {
        HidError::Io(
            t(
                "profile must be a profile number or 'active'",
                "プロファイル番号または 'active' を指定してください",
            )
            .to_string(),
        )
    })?;
    entries
        .get(n.saturating_sub(1))
        .map(|(s, _)| *s)
        .ok_or_else(|| {
            HidError::Io(format!(
                "{}",
                if lang() == Lang::Ja {
                    format!("プロファイル {n} は存在しません")
                } else {
                    format!("profile {n} does not exist")
                }
            ))
        })
}

fn set_crc(sec: &mut [u8]) {
    let l = sec.len();
    let c = crc_ccitt_false(&sec[..l - 2]);
    sec[l - 2..].copy_from_slice(&c.to_be_bytes());
}

fn write_verified(d: &mut Hidpp, sector: u16, sec: &[u8]) -> Result<(), HidError> {
    d.mem_write_sector(sector, sec)?;
    let back = d.dump_sector(sector, sec.len() as u16)?;
    if back != sec {
        let diffs: Vec<usize> = (0..sec.len()).filter(|i| back[*i] != sec[*i]).collect();
        return Err(HidError::Io(format!(
            "{}",
            if lang() == Lang::Ja {
                format!(
                    "書き込み検証に失敗（{} バイト不一致: {:?}）",
                    diffs.len(),
                    &diffs[..diffs.len().min(16)]
                )
            } else {
                format!(
                    "write verification failed ({} bytes differ: {:?})",
                    diffs.len(),
                    &diffs[..diffs.len().min(16)]
                )
            }
        )));
    }
    Ok(())
}

/// Where a profile sector keeps its DPI stages and its button table.
///
/// Format 4 (G PRO X SUPERLIGHT, read off a live sector) keeps five DPI values as u16-LE
/// two bytes apart from byte 3, and its button table at 0x20. Format 8 (PRO X2 SUPERSTRIKE,
/// read off all five of its sectors) starts the same list at byte 4 with one five-byte
/// record per stage — X and Y as u16-LE followed by a marker byte — and moves the button
/// table to 0x30. The default stage index stays at byte 1 in both.
fn sector_layout(fmt: u8) -> (usize, usize, usize) {
    match fmt {
        8 => (4, 5, 0x30),
        _ => (3, 2, 0x20),
    }
}

/// DPI stages inside a sector, stopping at the first empty entry.
fn profile_stages(sec: &[u8], dpi_at: usize, stride: usize) -> Vec<u16> {
    let mut out: Vec<u16> = Vec::new();
    for k in 0..8 {
        let at = dpi_at + k * stride;
        if at + 1 >= sec.len() {
            break;
        }
        let v = u16::from_le_bytes([sec[at], sec[at + 1]]);
        if v == 0 || v == 0xFFFF {
            break;
        }
        out.push(v);
    }
    out
}

fn show_profile(
    d: &mut Hidpp,
    sector: u16,
    sector_size: u16,
    button_count: u8,
    prof_fmt: u8,
) -> Result<(), HidError> {
    let sec = d.dump_sector(sector, sector_size)?;
    println!(
        "\n=== {} (sector {sector}) ===",
        t("profile", "プロファイル")
    );
    let stored_crc =
        u16::from_be_bytes([sec[sector_size as usize - 2], sec[sector_size as usize - 1]]);
    let calc_crc = crc_ccitt_false(&sec[..sector_size as usize - 2]);
    println!(
        "CRC: {} ({} 0x{stored_crc:04X})",
        if stored_crc == calc_crc {
            "OK"
        } else {
            t("MISMATCH!", "不一致!")
        },
        t("stored", "記憶")
    );
    let (dpi_at, stride, buttons_at) = sector_layout(prof_fmt);
    if prof_fmt != 4 && prof_fmt != 8 {
        println!(
            "{}: format {prof_fmt} {}",
            t("warning", "警告"),
            t(
                "layout not confirmed; reading it as format 4",
                "の並びは未確認のため format 4 として読みます"
            )
        );
    }
    let stages = profile_stages(&sec, dpi_at, stride);
    println!(
        "{}: {}",
        t("DPI stages", "DPIステージ"),
        stages
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    // Byte 1 of a sector holds a stage index in both layouts on the tested devices, so it is
    // reported as what the profile itself stores. On a format 8 device it is not what the
    // mouse runs on: byte 1 said index 3 = 2400 while the sensor answered 800, which is the
    // first stage, and writing a different index there left the sensor on 800 (measured, also
    // after profile select). What byte 1 is used for is unknown, so the difference is shown
    // rather than resolved, and the DPI command is named as the way that does work.
    let default_idx = sec[1] as usize;
    if default_idx < stages.len() {
        println!(
            "{}: {} (index {default_idx})",
            t("default stage", "既定ステージ"),
            stages[default_idx]
        );
    }
    if prof_fmt != 4 {
        if let Ok((cur, _)) = d.dpi_get() {
            if let Some(at) = stages.iter().position(|v| *v == cur) {
                if at != default_idx {
                    println!(
                        "{}: {}",
                        t("note", "注"),
                        fmt(
                            "the mouse is running on stage index {at} ({cur}), not on the index this sector stores ({default_idx}). Writing that byte did not move the sensor; what it is used for is unknown. profile set-dpi is the way that changes the DPI.",
                            "デバイスは index {at}（{cur}）で動いており、このセクターが持つ index（{default_idx}）ではありません。このバイトを書き換えてもセンサーは動きませんでした（実測）。何に使われる値かは未確認です。DPIを変えるには profile set-dpi を使ってください。",
                            &[
                                ("{at}", at.to_string()),
                                ("{cur}", cur.to_string()),
                                ("{default_idx}", default_idx.to_string()),
                            ]
                        )
                    );
                }
            }
        }
    }
    let buttons = mouse_buttons();
    for b in 0..button_count as usize {
        let off = buttons_at + 4 * b;
        if off + 3 >= sec.len() {
            break;
        }
        let desc = describe_button(&sec[off..off + 4]);
        let label = buttons.get(b).copied().unwrap_or(t("button", "ボタン"));
        println!(
            "{} {b} ({label}): {desc}  [raw {:02X} {:02X} {:02X} {:02X}]",
            t("button", "ボタン"),
            sec[off],
            sec[off + 1],
            sec[off + 2],
            sec[off + 3]
        );
    }
    Ok(())
}

fn parse_binding(spec: &str) -> Result<[u8; 4], HidError> {
    let bad = || {
        HidError::Io(
            t(
                "button spec must be left|right|middle|back|forward|none|key:<hex>|macro:<hex>|raw:<8 hex digits>",
                "ボタン指定は left|right|middle|back|forward|none|key:<16進>|macro:<16進>|raw:<8桁16進>",
            )
            .to_string(),
        )
    };
    if let Some(v) = spec.strip_prefix("raw:") {
        if v.len() != 8 {
            return Err(bad());
        }
        let mut out = [0u8; 4];
        for i in 0..4 {
            out[i] = u8::from_str_radix(&v[i * 2..i * 2 + 2], 16).map_err(|_| bad())?;
        }
        return Ok(out);
    }
    match spec {
        "left" => Ok([0x80, 0x01, 0x00, 0x01]),
        "right" => Ok([0x80, 0x01, 0x00, 0x02]),
        "middle" => Ok([0x80, 0x01, 0x00, 0x04]),
        "back" => Ok([0x80, 0x01, 0x00, 0x08]),
        "forward" => Ok([0x80, 0x01, 0x00, 0x10]),
        "none" => Ok([0xFF, 0xFF, 0xFF, 0xFF]),
        _ => {
            if let Some(hex) = spec.strip_prefix("key:") {
                let k = u16::from_str_radix(hex, 16).map_err(|_| bad())?;
                return Ok([0x80, 0x02, (k >> 8) as u8, k as u8]);
            }
            if let Some(hex) = spec.strip_prefix("macro:") {
                let m = u16::from_str_radix(hex, 16).map_err(|_| bad())?;
                return Ok([0x00, (m >> 8) as u8, m as u8, 0x00]);
            }
            Err(bad())
        }
    }
}

// MouseButtonSpy (0x8110): live press/release view of buttons that produce no
// USB traffic. Notification params carry a 16-bit pressed-button bitmap.
fn cmd_buttons(args: &[String], mut d: Hidpp) -> Result<(), HidError> {
    let secs = args
        .first()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(10)
        .clamp(1, 300);
    let resp = d.call(0x8110, 0, &[])?;
    let count = *resp.first().ok_or(HidError::Unsupported(0x8110))?;
    d.cache_features();
    println!("{}: {count}", t("buttons", "ボタン数"));
    println!(
        "{}",
        fmt(
            "listening {secs}s - click buttons on the mouse to see events.",
            "{secs}秒間待ちます。マウスのボタンを押してイベントを確認してください。",
            &[("{secs}", secs.to_string())]
        )
    );
    let names = mouse_buttons();
    let mut prev: u16 = 0;
    let mut events = 0u32;
    let end = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    loop {
        let left = end.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            break;
        }
        match d.wait_note(left.min(std::time::Duration::from_millis(500))) {
            Some((fid, data)) => {
                if fid != 0x8110 || data.len() < 2 {
                    continue;
                }
                let bm = (u16::from(data[0]) << 8) | u16::from(data[1]);
                let pressed = bm & !prev;
                let released = prev & !bm;
                prev = bm;
                for bit in 0..16u32 {
                    let name = if pressed & (1 << bit) != 0 {
                        events += 1;
                        Some(t("pressed", "押し"))
                    } else if released & (1 << bit) != 0 {
                        Some(t("released", "離し"))
                    } else {
                        None
                    };
                    if let Some(act) = name {
                        let idx = bit as usize;
                        let btn = names.get(idx).copied().unwrap_or("?");
                        println!(
                            "[{}] {} #{bit} ({btn}) {act}",
                            epoch_secs(),
                            t("button", "ボタン"),
                        );
                        let _ = std::io::stdout().flush();
                    }
                }
            }
            None => continue,
        }
    }
    if events == 0 {
        println!(
            "{}",
            t(
                "No button events observed (this device may not push the bitmap; try clicking).",
                "ボタンイベントは観測されませんでした（この機種はボタン情報を通知しない可能性があります。クリックして試してください）。"
            )
        );
    }
    Ok(())
}

/// The DPI stage list can be written back in both confirmed layouts (format 4 and format 8).
/// Anything else keeps those commands read-only; `profile dpi-index`, copy and restore work
/// on every format.
fn refuse_stage_write(prof_fmt: u8) -> bool {
    if prof_fmt != 4 && prof_fmt != 8 {
        println!(
            "{}",
            fmt(
                "writing DPI stages is not supported for profile format {prof_fmt} (read-only). profile dpi-index, copy and restore still work.",
                "プロファイル形式 {prof_fmt} のDPIステージの書き込みには未対応です（読み取りのみ）。profile dpi-index / copy / restore はそのまま使えます。",
                &[("{prof_fmt}", prof_fmt.to_string())]
            )
        );
        return true;
    }
    false
}

/// The button table has only been written back on a format 4 device, so a format 8 device
/// keeps button edits read-only: the table position is known, the records were never sent
/// back to a device.
fn refuse_button_write(prof_fmt: u8) -> bool {
    if prof_fmt != 4 {
        println!(
            "{}",
            fmt(
                "writing button fields is not supported for profile format {prof_fmt} (read-only). The button table is read; a record has never been written back. profile backup and restore still work.",
                "プロファイル形式 {prof_fmt} のボタン欄の書き込みには未対応です（読み取りのみ）。ボタン欄は読めますが、割り当てをデバイスへ書き戻したことがありません。profile backup / restore はそのまま使えます。",
                &[("{prof_fmt}", prof_fmt.to_string())]
            )
        );
        return true;
    }
    false
}

/// Write a DPI stage list into a sector, in the layout that format uses.
///
/// Format 4: five u16-LE values from byte 3, an unused stage left as 0xFFFF.
/// Format 8: one five-byte record per stage from byte 4 (X u16-LE, Y u16-LE, marker byte).
/// X and Y are written the same because one DPI value was asked for. Both halves of the
/// record were confirmed on a device: a list was written, read back and the sensor then
/// answered with it. The marker is the 0x02 every stage of the tested device carried, and an
/// all-zero record reads back as no stage at all (also written and read).
fn write_stages(sec: &mut [u8], prof_fmt: u8, list: &[u16]) {
    let (at, stride, _) = sector_layout(prof_fmt);
    for k in 0..5 {
        let base = at + k * stride;
        match list.get(k) {
            Some(v) if stride == 5 => {
                sec[base..base + 2].copy_from_slice(&v.to_le_bytes());
                sec[base + 2..base + 4].copy_from_slice(&v.to_le_bytes());
                sec[base + 4] = 0x02;
            }
            Some(v) if stride == 2 => {
                sec[base] = (v & 0xFF) as u8;
                sec[base + 1] = (v >> 8) as u8;
            }
            None if stride == 5 => sec[base..base + 5].fill(0),
            None => {
                sec[base] = 0xFF;
                sec[base + 1] = 0xFF;
            }
            _ => {}
        }
    }
}

fn cmd_profile(args: &[String], mut d: Hidpp) -> Result<(), HidError> {
    let (mem_model, prof_fmt, macro_fmt, _count, _count_oob, button_count, _sectors, sector_size) =
        d.profiles_info()?;
    println!(
        "{} {mem_model} / {} {prof_fmt} / {} {macro_fmt}",
        t("memory model", "メモリモデル"),
        t("profile format", "プロファイル形式"),
        t("macro format", "マクロ形式")
    );
    match d.profiles_mode() {
        Ok(1) => println!(
            "{}: {}",
            t("mode", "動作モード"),
            t("onboard", "オンボード")
        ),
        Ok(2) => println!(
            "{}: {}",
            t("mode", "動作モード"),
            t("host-controlled", "ホスト制御")
        ),
        Ok(x) => println!("{}: {}({x})", t("mode", "動作モード"), t("unknown", "未知")),
        Err(_) => {}
    }
    let active = d.active_sector()?;
    let entries = profile_dir(&mut d, sector_size)?;
    for (n, (sector, enabled)) in entries.iter().enumerate() {
        let mark = if *sector == active {
            t(" ← ACTIVE", " ← アクティブ")
        } else {
            ""
        };
        println!(
            "{} {}: sector {sector} {}{mark}",
            t("profile", "プロファイル"),
            n + 1,
            if *enabled {
                t("enabled", "有効")
            } else {
                t("disabled", "無効")
            }
        );
    }
    let sub = args.first().map(|s| s.as_str()).unwrap_or("list");
    match sub {
        "list" => {}
        "show" => {
            let sector = match args.get(1) {
                Some(v) => resolve_sector(&mut d, v, &entries)?,
                None => active,
            };
            show_profile(&mut d, sector, sector_size, button_count, prof_fmt)?
        }
        "show-all" => {
            for (sector, _) in &entries {
                show_profile(&mut d, *sector, sector_size, button_count, prof_fmt)?;
            }
        }
        "select" => {
            let Some(n) = args.get(1).and_then(|s| s.parse::<u8>().ok()) else {
                println!("usage: liGhtHUB profile select <1..{}>", entries.len());
                return Ok(());
            };
            d.set_active_profile(n - 1)?;
            println!(
                "{}",
                fmt(
                    "active profile switched to {n} (now sector {act})",
                    "アクティブをプロファイル {n} に切り替えました（現在 sector {act}）",
                    &[
                        ("{n}", n.to_string()),
                        ("{act}", d.active_sector()?.to_string()),
                    ]
                )
            );
        }
        "dpi-index" => {
            if let Some(idx) = args.get(1).and_then(|s| s.parse::<u8>().ok()) {
                d.set_dpi_index(idx)?;
                println!(
                    "{}",
                    fmt(
                        "DPI stage switched to index {idx}",
                        "DPIステージ index {idx} に切替",
                        &[("{idx}", idx.to_string())]
                    )
                );
            }
            match d.get_dpi_index() {
                Ok(i) => println!("{}: {i}", t("current DPI index", "現在のDPI index")),
                Err(e) => println!(
                    "DPI index {}: {e}",
                    t("read failed", "読み出し不可")
                ),
            }
        }
        "set-dpi" => {
            if refuse_stage_write(prof_fmt) {
                return Ok(());
            }
            let Some(target) = args.get(1) else {
                println!("usage: liGhtHUB profile set-dpi <number|active> <v1,v2,...>");
                return Ok(());
            };
            let Some(vals) = args.get(2) else {
                println!("usage: liGhtHUB profile set-dpi <number|active> <v1,v2,...>");
                return Ok(());
            };
            let sector = resolve_sector(&mut d, target, &entries)?;
            let list: Vec<u16> = vals
                .split(',')
                .map(|s| s.trim().parse::<u16>())
                .collect::<Result<_, _>>()
                .map_err(|_| {
                    HidError::Io(
                        t(
                            "DPI values must be comma-separated integers",
                            "DPI値はカンマ区切りの整数で指定してください",
                        )
                        .to_string(),
                    )
                })?;
            if list.is_empty() || list.len() > 5 {
                return Err(HidError::Io(
                    t("stages must be 1 to 5", "ステージは1〜5個です").to_string(),
                ));
            }
            let allowed = d.dpi_list()?;
            let hi = allowed.last().copied().unwrap_or(25600) as u16;
            for v in &list {
                if *v < 10 || *v > hi {
                    return Err(HidError::Io(format!(
                        "{}",
                        if lang() == Lang::Ja {
                            format!("DPI {v} が範囲外です（上限 {hi}）")
                        } else {
                            format!("DPI {v} out of range (max {hi})")
                        }
                    )));
                }
            }
            let mut sec = d.dump_sector(sector, sector_size)?;
            write_stages(&mut sec, prof_fmt, &list);
            if sec[1] as usize >= list.len() {
                sec[1] = 0;
            }
            set_crc(&mut sec);
            write_verified(&mut d, sector, &sec)?;
            println!(
                "{}",
                fmt(
                    "DPI stages of sector {sector} set to {vals} (verified)",
                    "sector {sector} のDPIステージを {vals} に設定しました（検証済み）",
                    &[
                        ("{sector}", sector.to_string()),
                        (
                            "{vals}",
                            list.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
                        ),
                    ]
                )
            );
            println!(
                "{}",
                t(
                    "note: if not applied, reseat the receiver or reload with profile select.",
                    "注: 反映されない場合はレシーバーの抜き差しまたは profile select で再読み込みしてください。"
                )
            );
        }
        "set-default" => {
            if refuse_stage_write(prof_fmt) {
                return Ok(());
            }
            let Some(target) = args.get(1) else {
                println!("usage: liGhtHUB profile set-default <number|active> <0..4>");
                return Ok(());
            };
            let Some(idx) = args.get(2).and_then(|s| s.parse::<u8>().ok()) else {
                println!("usage: liGhtHUB profile set-default <number|active> <0..4>");
                return Ok(());
            };
            let sector = resolve_sector(&mut d, target, &entries)?;
            let mut sec = d.dump_sector(sector, sector_size)?;
            sec[1] = idx;
            set_crc(&mut sec);
            write_verified(&mut d, sector, &sec)?;
            println!(
                "{}",
                fmt(
                    "default DPI stage of sector {sector} set to index {idx} (verified)",
                    "sector {sector} の既定DPIステージを index {idx} に設定しました（検証済み）",
                    &[("{sector}", sector.to_string()), ("{idx}", idx.to_string())]
                )
            );
            if prof_fmt != 4 {
                println!(
                    "{}",
                    t(
                        "note: this index was stored, but on the tested format 8 device the sensor stayed on the stage it was already on. The DPI itself is written by profile set-dpi.",
                        "注: 値は保存されましたが、実測した形式8の機種ではセンサーは元のステージのまま動きました。DPIそのものは profile set-dpi で書き換えます。"
                    )
                );
            }
        }
        "set-button" => {
            if refuse_button_write(prof_fmt) {
                return Ok(());
            }
            let Some(target) = args.get(1) else {
                println!(
                    "usage: liGhtHUB profile set-button <number|active> <0..{}> <left|right|middle|back|forward|none|key:XX|macro:XX|raw:XXXXXXXX>",
                    button_count - 1
                );
                return Ok(());
            };
            let Some(b) = args.get(2).and_then(|s| s.parse::<usize>().ok()) else {
                println!(
                    "{}",
                    fmt(
                        "specify a button number 0..{max}",
                        "ボタン番号 0..{max} を指定してください",
                        &[("{max}", (button_count - 1).to_string())]
                    )
                );
                return Ok(());
            };
            let Some(spec) = args.get(3) else {
                println!(
                    "{}",
                    t(
                        "a binding is required (e.g. back / none / key:00E0)",
                        "バインド指定が必要です（例: back / none / key:00E0）"
                    )
                );
                return Ok(());
            };
            let binding = parse_binding(spec)?;
            let sector = resolve_sector(&mut d, target, &entries)?;
            let mut sec = d.dump_sector(sector, sector_size)?;
            let off = 0x20 + 4 * b;
            if off + 4 > sec.len() {
                return Err(HidError::Io(
                    t("button offset out of range", "ボタンオフセットが範囲外です").to_string(),
                ));
            }
            sec[off..off + 4].copy_from_slice(&binding);
            set_crc(&mut sec);
            write_verified(&mut d, sector, &sec)?;
            println!(
                "{}",
                fmt(
                    "sector {sector} button {b} set to {spec} (verified)",
                    "sector {sector} ボタン{b} を {spec} に設定しました（検証済み）",
                    &[
                        ("{sector}", sector.to_string()),
                        ("{b}", b.to_string()),
                        ("{spec}", spec.to_string()),
                    ]
                )
            );
        }
        "enable" | "disable" => {
            let Some(n) = args.get(1).and_then(|s| s.parse::<usize>().ok()) else {
                println!("usage: liGhtHUB profile enable|disable <1..{}>", entries.len());
                return Ok(());
            };
            if n == 0 || n > entries.len() {
                return Err(HidError::Io(
                    t(
                        "profile number out of range",
                        "プロファイル番号が範囲外です",
                    )
                    .to_string(),
                ));
            }
            let mut dir = d.dump_sector(0, sector_size)?;
            dir[(n - 1) * 4 + 2] = if sub == "enable" { 1 } else { 0 };
            set_crc(&mut dir);
            write_verified(&mut d, 0, &dir)?;
            println!(
                "{}",
                fmt(
                    "profile {n} set to {sub} (verified)",
                    "プロファイル {n} を {sub} にしました（検証済み）",
                    &[("{n}", n.to_string()), ("{sub}", sub.to_string())]
                )
            );
        }
        "copy" => {
            let (Some(a), Some(b)) = (args.get(1), args.get(2)) else {
                println!("usage: liGhtHUB profile copy <from> <to> (numbers or 'active')");
                return Ok(());
            };
            let sa = resolve_sector(&mut d, a, &entries)?;
            let sb = resolve_sector(&mut d, b, &entries)?;
            if sa == sb {
                return Err(HidError::Io(
                    t("source and destination are the same profile", "コピー元とコピー先が同じプロファイルです").to_string(),
                ));
            }
            let sec = d.dump_sector(sa, sector_size)?;
            write_verified(&mut d, sb, &sec)?;
            println!(
                "{}",
                fmt(
                    "profile {a} (sector {sa}) copied to {b} (sector {sb}), verified",
                    "プロファイル {a} (sector {sa}) を {b} (sector {sb}) にコピーしました（検証済み）",
                    &[
                        ("{a}", a.to_string()),
                        ("{b}", b.to_string()),
                        ("{sa}", sa.to_string()),
                        ("{sb}", sb.to_string()),
                    ]
                )
            );
        }
        "backup" => {
            let Some(target) = args.get(1) else {
                println!("usage: liGhtHUB profile backup <number|active> <file>");
                return Ok(());
            };
            let Some(path) = args.get(2) else {
                println!(
                    "{}",
                    t("specify a file path", "ファイルパスを指定してください")
                );
                return Ok(());
            };
            let sector = resolve_sector(&mut d, target, &entries)?;
            let sec = d.dump_sector(sector, sector_size)?;
            std::fs::write(path, hex_dump(&sec)).map_err(|e| HidError::Io(e.to_string()))?;
            println!(
                "{}",
                fmt(
                    "sector {sector} saved to {path}",
                    "sector {sector} を {path} に保存しました",
                    &[("{sector}", sector.to_string()), ("{path}", path.to_string())]
                )
            );
        }
        "restore" => {
            let Some(target) = args.get(1) else {
                println!("usage: liGhtHUB profile restore <number|active> <file>");
                return Ok(());
            };
            let Some(path) = args.get(2) else {
                println!(
                    "{}",
                    t("specify a file path", "ファイルパスを指定してください")
                );
                return Ok(());
            };
            let text = std::fs::read_to_string(path).map_err(|e| HidError::Io(e.to_string()))?;
            let sec = hex_parse(&text)?;
            if sec.len() != sector_size as usize {
                return Err(HidError::Io(format!(
                    "{}",
                    if lang() == Lang::Ja {
                        format!(
                            "ファイルの長さ（{}B）がセクタサイズ（{sector_size}B）と違います",
                            sec.len()
                        )
                    } else {
                        format!(
                            "file length ({}B) does not match sector size ({sector_size}B)",
                            sec.len()
                        )
                    }
                )));
            }
            let sector = resolve_sector(&mut d, target, &entries)?;
            write_verified(&mut d, sector, &sec)?;
            println!(
                "{}",
                fmt(
                    "sector {sector} restored from {path} (verified)",
                    "sector {sector} を {path} から復元しました（検証済み）",
                    &[("{sector}", sector.to_string()), ("{path}", path.to_string())]
                )
            );
        }
        _ => println!(
            "{}: liGhtHUB profile [list|show|show-all|select <n>|dpi-index [i]|copy <from> <to>|set-dpi <number|active> <values,...>|set-default <number|active> <i>|set-button <number|active> <b> <binding>|enable|disable <n>|backup|restore <number|active> <file>]",
            t("usage", "使い方")
        ),
    }
    Ok(())
}

fn hex_dump(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2 + b.len() / 16 + 1);
    for (i, x) in b.iter().enumerate() {
        s.push_str(&format!("{x:02x}"));
        if i % 16 == 15 {
            s.push('\n');
        }
    }
    s
}

pub(crate) fn hex_parse(text: &str) -> Result<Vec<u8>, HidError> {
    let bad = || HidError::Io(t("malformed hex dump", "16進ダンプの形式が不正です").to_string());
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() % 2 != 0 {
        return Err(HidError::Io(
            t("hex dump length is invalid", "16進ダンプの長さが不正です").to_string(),
        ));
    }
    let mut out = Vec::with_capacity(compact.len() / 2);
    let b = compact.as_bytes();
    for pair in b.chunks(2) {
        let s = std::str::from_utf8(pair).map_err(|_| bad())?;
        out.push(u8::from_str_radix(s, 16).map_err(|_| bad())?);
    }
    Ok(out)
}

fn cmd_watch(args: &[String], mut d: Hidpp) -> Result<(), HidError> {
    let secs: u64 = args
        .first()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5)
        .max(1);
    println!(
        "{}",
        fmt(
            "Ctrl+C to stop. Printing status every {secs} seconds.",
            "Ctrl+C で終了。{secs} 秒ごとに状態を表示します。",
            &[("{secs}", secs.to_string())]
        )
    );
    loop {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let battery = match d.battery() {
            Ok((pct, _, st)) => format!("{pct}% {st}"),
            Err(e) => format!("{} ({e})", t("unavailable", "取得不可")),
        };
        let dpi = match d.dpi_get() {
            Ok((cur, _)) => cur.to_string(),
            Err(_) => "?".into(),
        };
        let rate = match d.rate_hz() {
            Ok(hz) => format!("{hz} Hz"),
            Err(_) => "?".into(),
        };
        println!(
            "[{now}] DPI {dpi} / {rate} / {}: {battery}",
            t("battery", "バッテリー")
        );
        let _ = std::io::stdout().flush();
        std::thread::sleep(std::time::Duration::from_secs(secs));
    }
}

/// Daemon mode for desktop widgets: writes a small status JSON periodically.
/// Path: $LIGHTHUB_STATUS_FILE, else the per-user data dir + liGhtHUB/
/// status.json (unix: $XDG_RUNTIME_DIR, else $XDG_DATA_HOME|~/.local/share;
/// Windows: %LOCALAPPDATA%). Written via a temp file + rename so readers
/// never see partial content.
fn status_json_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("LIGHTHUB_STATUS_FILE") {
        if !p.is_empty() {
            return p.into();
        }
    }
    #[cfg(windows)]
    let dir = {
        let data = std::env::var("LOCALAPPDATA")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| std::env::temp_dir().display().to_string());
        format!("{data}\\liGhtHUB")
    };
    #[cfg(not(windows))]
    let dir = match std::env::var("XDG_RUNTIME_DIR")
        .ok()
        .filter(|s| !s.is_empty())
    {
        Some(r) => format!("{r}/liGhtHUB"),
        None => {
            let data = std::env::var("XDG_DATA_HOME")
                .ok()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| {
                    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
                    format!("{home}/.local/share")
                });
            format!("{data}/liGhtHUB")
        }
    };
    std::path::PathBuf::from(dir).join("status.json")
}

fn epoch_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Battery history file (side-car of status.json): "t:pct t:pct ..." pairs.
fn hist_file(path: &std::path::Path) -> std::path::PathBuf {
    path.with_extension("hist")
}

const HIST_MAX: usize = 720; // 12h at the 60s default

// ---- resident-monitor switch (lives inside this exe) ----
// `key = value` lines, next to status.json, so the uninstaller (which deletes
// that folder) also removes the setting. `monitor = on|off`, default on:
// the monitor loop is compiled into liGhtHUB.exe; the setting only decides
// whether it runs. On Windows `liGhtHUB monitor on|off` also enables or
// disables the logon task that starts it — no separate script required.

/// Settings that must outlive a session: the monitor switch and the `device`
/// pin. On Windows they sit next to status.json, which lives in
/// %LOCALAPPDATA% and stays. On Linux the runtime directory that holds
/// status.json is cleared at logout, so these go to ~/.config/liGhtHUB.
fn settings_path() -> std::path::PathBuf {
    #[cfg(windows)]
    return status_json_path().with_file_name("config.toml");
    #[cfg(not(windows))]
    {
        let conf = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("{}/.config", std::env::var("HOME").unwrap_or_default()));
        let to = std::path::PathBuf::from(conf)
            .join("liGhtHUB")
            .join("config.toml");
        carry_old_settings(&to);
        to
    }
}

/// Builds up to 0.1.17 kept the settings file next to status.json, which on
/// Linux is the runtime directory and is gone after logout. Copy it once so the
/// monitor switch and a device pin survive the update.
#[cfg(not(windows))]
fn carry_old_settings(to: &std::path::Path) {
    if to.exists() {
        return;
    }
    let old = status_json_path().with_file_name("config.toml");
    if old == to || !old.exists() {
        return;
    }
    if let Some(dir) = to.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = std::fs::read_to_string(&old) {
        let _ = std::fs::write(to, text);
    }
}

fn parse_settings(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .filter_map(|l| {
            l.split_once('=').map(|(k, v)| {
                // a hand-edited file may quote the value; the pin is matched
                // case-insensitively, so normalising here is safe
                (
                    k.trim().to_lowercase(),
                    v.trim().trim_matches('"').to_lowercase(),
                )
            })
        })
        .collect()
}

fn setting(key: &str, default: &str) -> String {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|text| {
            parse_settings(&text)
                .into_iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v)
        })
        .unwrap_or_else(|| default.to_string())
}

fn set_setting(key: &str, value: &str) -> Result<(), HidError> {
    let path = settings_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| HidError::Io(e.to_string()))?;
    }
    // rewrite in place: keep other lines, drop any old row for this key
    let mut lines: Vec<String> = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .map(|l| l.to_string())
        .filter(|l| !l.trim().starts_with('#'))
        .filter(|l| {
            l.split_once('=')
                .map_or(true, |(k, _)| k.trim().to_lowercase() != key)
        })
        .collect();
    lines.push(format!("{key} = {value}"));
    std::fs::write(&path, lines.join("\n") + "\n").map_err(|e| HidError::Io(e.to_string()))
}

fn monitor_enabled() -> bool {
    setting("monitor", "on") != "off"
}

fn read_hist(path: &std::path::Path) -> Vec<(u64, u8)> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|s| {
            let (a, b) = s.split_once(':')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .rev()
        .take(HIST_MAX)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

fn write_hist(path: &std::path::Path, hist: &[(u64, u8)]) {
    let s: Vec<String> = hist.iter().map(|(t, p)| format!("{t}:{p}")).collect();
    let _ = std::fs::write(path, s.join(" "));
}

/// Low-battery notice (the Solaar feature): the applet already shows the
/// level, this covers the hours nobody is looking at the panel. One desktop
/// notification when the charge crosses 20%, another at 10%.
const BATTERY_WARN: [u8; 2] = [20, 10];

/// Pure decision for the low-battery notice: given a reading and the threshold
/// already notified, return (notice to fire now, new state). Unit-tested below
/// because a real discharge to 10% cannot be produced on demand.
fn battery_crossing(
    pct: u8,
    charging: bool,
    notified: Option<u8>,
) -> (Option<(u8, bool)>, Option<u8>) {
    if pct == 0 || charging {
        // pct==0 is "unknown", not data; charging raises the level by design
        return (None, notified);
    }
    if pct <= BATTERY_WARN[1] && notified != Some(BATTERY_WARN[1]) {
        (Some((BATTERY_WARN[1], true)), Some(BATTERY_WARN[1]))
    } else if pct <= BATTERY_WARN[0] && notified.is_none() {
        (Some((BATTERY_WARN[0], false)), Some(BATTERY_WARN[0]))
    } else if pct >= BATTERY_WARN[0] + 5 {
        (None, None) // recovered: re-arm the pair for the next discharge
    } else {
        (None, notified)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writing_stages_back_leaves_a_confirmed_sector_alone() {
        // Writing the same list back must not disturb a sector, in either layout. The
        // format 8 bytes below are the record shape a PRO X2 SUPERSTRIKE stores (X, Y and
        // the marker byte every stage carried); the format 4 one is the G PRO X SUPERLIGHT
        // shape with 0xFFFF for the unused stages. Both were also checked against the
        // devices: the sector came back byte for byte.
        let fmt8 = [800u16, 1200, 1600, 2400, 3200];
        let mut sec = vec![0u8; 255];
        sec[1] = 3;
        for (i, v) in fmt8.iter().enumerate() {
            let o = 4 + 5 * i;
            sec[o..o + 2].copy_from_slice(&v.to_le_bytes());
            sec[o + 2..o + 4].copy_from_slice(&v.to_le_bytes());
            sec[o + 4] = 0x02;
        }
        let before = sec.clone();
        write_stages(&mut sec, 8, &fmt8);
        assert_eq!(
            sec, before,
            "format 8 sector changed by writing its own list"
        );

        let fmt4 = [400u16, 800, 1600];
        let mut sec = vec![0u8; 255];
        sec[1] = 0;
        for (i, v) in fmt4.iter().enumerate() {
            sec[3 + 2 * i..5 + 2 * i].copy_from_slice(&v.to_le_bytes());
        }
        for i in 3..5 {
            sec[3 + 2 * i..5 + 2 * i].copy_from_slice(&0xFFFFu16.to_le_bytes());
        }
        let before = sec.clone();
        write_stages(&mut sec, 4, &fmt4);
        assert_eq!(
            sec, before,
            "format 4 sector changed by writing its own list"
        );
    }

    #[test]
    fn a_shorter_stage_list_clears_the_rest_in_both_layouts() {
        let mut sec = vec![0u8; 255];
        write_stages(&mut sec, 8, &[800, 1200, 1600]);
        assert_eq!(
            profile_stages(&sec, 4, 5),
            vec![800u16, 1200, 1600],
            "the stages after the list must read back as no stage"
        );
        assert!(sec[4 + 5 * 3..4 + 5 * 5].iter().all(|b| *b == 0));

        let mut sec = vec![0u8; 255];
        write_stages(&mut sec, 4, &[800, 1200]);
        assert_eq!(profile_stages(&sec, 3, 2), vec![800u16, 1200]);
    }

    #[test]
    fn profile_offsets_follow_the_sector_format() {
        // A format 8 sector as read off the PRO X2 SUPERSTRIKE: default stage index at byte
        // 1, DPI stages as X/Y pairs from byte 4, button table at 0x30.
        let mut sec = vec![0u8; 255];
        sec[1] = 3;
        for (i, v) in [800u16, 1200, 1600, 2400, 3200].iter().enumerate() {
            let o = 4 + 5 * i;
            sec[o..o + 2].copy_from_slice(&v.to_le_bytes());
            sec[o + 2..o + 4].copy_from_slice(&v.to_le_bytes());
            sec[o + 4] = 2;
        }
        sec[0x30..0x34].copy_from_slice(&[0x80, 0x01, 0x00, 0x01]);
        assert_eq!(sector_layout(8), (4, 5, 0x30));
        assert_eq!(
            profile_stages(&sec, 4, 5),
            vec![800, 1200, 1600, 2400, 3200]
        );

        // The older format keeps its own offsets and a two-byte stage record.
        let mut old = vec![0u8; 255];
        old[1] = 1;
        old[3..5].copy_from_slice(&800u16.to_le_bytes());
        old[5..7].copy_from_slice(&1800u16.to_le_bytes());
        assert_eq!(sector_layout(4), (3, 2, 0x20));
        assert_eq!(profile_stages(&old, 3, 2), vec![800, 1800]);
    }

    #[test]
    fn asset_needle_selects_the_machines_arch() {
        // The release ships both names; every machine must pick its own.
        let json = r#"{ "tag_name": "v9.9.9", "assets": [ { "name": "a",
            "browser_download_url": "https://x/liGhtHUB-v9.9.9-linux-x86_64.tar.gz" },
            { "name": "b", "browser_download_url": "https://x/liGhtHUB-v9.9.9-linux-aarch64.tar.gz" } ] }"#;
        let needle = linux_asset_needle();
        assert!(needle == "linux-x86_64.tar.gz" || needle == "linux-aarch64.tar.gz");
        let (tag, url) = release_tag_and_url(json, &needle).expect("pick own arch");
        assert_eq!(tag, "v9.9.9");
        assert!(url.ends_with(&needle), "{url}");
    }

    #[test]
    fn notices_fire_once_per_crossing() {
        assert_eq!(battery_crossing(21, false, None).0, None);
        assert_eq!(battery_crossing(20, false, None).0, Some((20, false))); // warn
        assert_eq!(battery_crossing(15, false, Some(20)).0, None); // no repeat
        assert_eq!(battery_crossing(10, false, Some(20)).0, Some((10, true))); // critical
        assert_eq!(battery_crossing(9, false, Some(10)).0, None);
        assert_eq!(battery_crossing(8, true, None).0, None); // charging: suppressed
        assert_eq!(battery_crossing(0, false, None).0, None); // unknown: not data
        assert_eq!(battery_crossing(30, false, Some(10)).1, None); // re-arm
        assert_eq!(battery_crossing(20, false, None).0, Some((20, false))); // fires again
    }

    #[test]
    fn quirk_table_covers_the_confirmed_quirks() {
        // the rows print through one println; the data must exist for both
        // confirmed unit quirks, with non-empty text in both languages
        for fid in [0x1D4Bu16, 0x8070] {
            let q = QUIRKS.iter().find(|(f, ..)| *f == fid).expect("quirk row");
            assert!(q.1.len() > 0 && q.2.len() > 0 && q.3.len() > 0 && q.4.len() > 0);
        }
    }

    #[test]
    fn settings_parse_tolerates_comments_and_spacing() {
        let s = parse_settings("# comment\nmonitor = OFF\nother = keep me\n\nbroken line\n");
        assert_eq!(
            s.iter()
                .find(|(k, _)| k == "monitor")
                .map(|(_, v)| v.as_str()),
            Some("off")
        );
        assert_eq!(
            s.iter()
                .find(|(k, _)| k == "other")
                .map(|(_, v)| v.as_str()),
            Some("keep me")
        );
        assert!(!s.iter().any(|(k, _)| k == "broken line"));
        // quoting by hand is the TOML habit
        let q = parse_settings("device = \"PRO X2\"\nempty = \"\"\n");
        assert_eq!(
            q.iter()
                .find(|(k, _)| k == "device")
                .map(|(_, v)| v.as_str()),
            Some("pro x2")
        );
        assert_eq!(
            q.iter()
                .find(|(k, _)| k == "empty")
                .map(|(_, v)| v.as_str()),
            Some("")
        );
    }
}

/// Desktop notification via notify-send (freedesktop Notifications). A spawned
/// one-shot tool keeps the zero-dependency and single-resident design intact;
/// a missing tool is reported once to stderr (the journal), monitoring goes on.
#[cfg(unix)]
fn notify_desktop(summary: &str, body: &str, critical: bool) -> bool {
    let urgency = if critical { "critical" } else { "normal" };
    std::process::Command::new("notify-send")
        .args(["-a", "liGhtHUB", "-u", urgency, summary, body])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn cmd_notify_test() -> Result<(), HidError> {
    if notify_desktop(
        t("notification test", "通知テスト"),
        t(
            "the desktop-notification path works",
            "デスクトップ通知の経路は動作しています",
        ),
        false,
    ) {
        println!("{}", t("notification sent", "通知を送信しました"));
    } else {
        #[cfg(windows)]
        eprintln!(
            "{}",
            t(
                "not sent: is powershell.exe available?",
                "送信されません: powershell.exe が利用できません"
            )
        );
        #[cfg(not(windows))]
        eprintln!(
            "{}",
            t(
                "not sent: is notify-send installed?",
                "送信されません: notify-send はインストールされていますか?"
            )
        );
    }
    Ok(())
}

/// Non-Windows: `liGhtHUB monitor on|off|status` — the same switch as on
/// Windows, backed by the systemd USER service (per-user, no admin).
/// `on` registers `~/.config/systemd/user/liGhtHUB-monitor.service` pointing
/// at the running image when no unit exists yet (CLI-only installs); a unit
/// placed by install-tray.sh is left as-is and just enabled. `status` reports
/// what systemd actually does, not only the settings file.
#[cfg(not(windows))]
fn cmd_monitor_toggle(sub: &str) -> Result<(), HidError> {
    let unit_dir = user_unit_dir().ok_or_else(|| HidError::Io("HOME is not set".into()))?;
    let unit_path = unit_dir.join("liGhtHUB-monitor.service");
    let systemctl = |q: &str| {
        run_cmd("systemctl", &["--user", q, "liGhtHUB-monitor.service"])
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default()
    };
    if sub == "status" {
        println!(
            "monitor: {}  (setting: {})",
            if monitor_enabled() { "ON" } else { "OFF" },
            settings_path().display()
        );
        if !unit_path.exists() {
            println!("service: not installed (register it with `liGhtHUB monitor on`)");
        } else {
            println!(
                "service: {} / {} (unit: {})",
                systemctl("is-enabled"),
                systemctl("is-active"),
                unit_path.display()
            );
        }
        return Ok(());
    }
    let on = sub == "on";
    set_setting("monitor", if on { "on" } else { "off" })?;
    if on {
        let mut registered = false;
        if !unit_path.exists() {
            let exe =
                std::env::current_exe().map_err(|e| HidError::Io(format!("current_exe: {e}")))?;
            // same shape as the shipped liGhtHUB-monitor.service, ExecStart =
            // this binary (quoted: paths may contain spaces)
            let unit = format!(
                "[Unit]\nDescription=liGhtHUB battery monitor (writes status JSON for the panel applet)\nAfter=graphical-session.target\n\n[Service]\nExecStart=\"{}\" monitor 60\nRestart=always\nRestartSec=15\nNice=10\n\n[Install]\nWantedBy=default.target\n",
                exe.display()
            );
            std::fs::create_dir_all(&unit_dir)
                .map_err(|e| HidError::Io(format!("{}: {e}", unit_dir.display())))?;
            std::fs::write(&unit_path, unit)
                .map_err(|e| HidError::Io(format!("write {}: {e}", unit_path.display())))?;
            let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
            registered = true;
        }
        let o = run_cmd(
            "systemctl",
            &["--user", "enable", "--now", "liGhtHUB-monitor.service"],
        )?;
        if !o.status.success() {
            println!(
                "{}",
                fmt(
                    "monitor: setting saved, but the service could not be enabled ({e}) — run `liGhtHUB monitor 60` manually if no systemd session is available",
                    "monitor: 設定は保存しましたがサービスを有効化できません（{e}）。systemdセッションが無い場合は `liGhtHUB monitor 60` を手動実行してください",
                    &[("{e}", String::from_utf8_lossy(o.stderr.as_slice()).trim().to_string())]
                )
            );
        } else if registered {
            println!(
                "{}",
                t(
                    "monitor: ON — user service registered; it starts at login and runs now",
                    "monitor: ON — ユーザーサービスに登録しました。ログイン時に自動開始、今も起動しています"
                )
            );
        } else {
            println!(
                "{}",
                t(
                    "monitor: ON — user service enabled and started (starts at login)",
                    "monitor: ON — ユーザーサービスを有効化して起動しました（ログイン時に自動開始）"
                )
            );
        }
    } else {
        let _ = run_cmd(
            "systemctl",
            &["--user", "disable", "--now", "liGhtHUB-monitor.service"],
        );
        println!(
            "{}",
            fmt(
                "monitor: {s} — setting saved{suf}",
                "monitor: {s} — 設定を保存しました{suf}",
                &[
                    ("{s}", "OFF".into()),
                    (
                        "{suf}",
                        t(
                            " (running monitor processes stop at their next check)",
                            "（起動中の monitor は次回チェックで停止します）",
                        )
                        .into()
                    ),
                ]
            )
        );
    }
    Ok(())
}

fn cmd_monitor(args: &[String]) -> Result<(), HidError> {
    // the switch subcommands work without a device attached
    if let Some(sub) = args.first().map(|s| s.as_str()) {
        if matches!(sub, "on" | "off" | "status") {
            return cmd_monitor_toggle(sub);
        }
    }
    if !monitor_enabled() {
        println!(
            "{}",
            t(
                "monitor is OFF (settings): enable with `liGhtHUB monitor on`",
                "monitor は OFF（設定で無効）。有効化: `liGhtHUB monitor on`"
            )
        );
        return Ok(());
    }
    let interval = args
        .first()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(30)
        .clamp(5, 3600);
    let path = status_json_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| HidError::Io(e.to_string()))?;
    }
    eprintln!("state file: {}", path.display());
    let tmp = path.with_extension("json.tmp");
    let hpath = hist_file(&path);
    let mut hist = read_hist(&hpath);
    // Low-battery notice state: the threshold already notified (edge-triggered,
    // one notice per crossing), and whether the missing-tool warning was shown.
    let mut battery_notice: Option<u8> = None;
    let mut notify_warned = false;
    // One persistent device connection: enables push notifications
    // (config change / wake / battery state) instead of polling-only.
    let mut dev: Option<(Hidpp, String)> = None;
    loop {
        if dev.is_none() {
            match open_device() {
                Ok(mut d) => {
                    d.cache_features();
                    let name = d.device_name().unwrap_or_else(|_| "?".into());
                    dev = Some((d, name));
                }
                Err(e) => eprintln!("{e}"),
            }
        }
        let sample = dev.as_mut().map(|(d, name)| match d.battery() {
            Ok((pct, _, st)) => {
                let charging = st.contains("recharg") || st == "charge-in-final";
                // A failed DPI read must not stop the battery display (0 = unknown, hidden by QML)
                let dpi = d.dpi_get().map(|(cur, _)| cur).unwrap_or(0);
                Ok((name.clone(), pct, charging, st, dpi))
            }
            Err(e) => Err(e),
        });
        let failed = matches!(sample, Some(Err(_)) | None);
        let json = match sample {
            Some(Ok((name, pct, charging, st, dpi))) => {
                // history keeps real readings only (pct=0 is "unknown", not data)
                if pct > 0
                    && (hist.last().map(|(_, p)| *p != pct).unwrap_or(true) || hist.is_empty())
                {
                    hist.push((epoch_secs(), pct));
                    if hist.len() > HIST_MAX {
                        hist.drain(..hist.len() - HIST_MAX);
                    }
                    write_hist(&hpath, &hist);
                }
                let hist_json: Vec<String> =
                    hist.iter().map(|(t, p)| format!("[{t},{p}]")).collect();
                let (crossed, new_state) = battery_crossing(pct, charging, battery_notice);
                battery_notice = new_state;
                if let Some((_, critical)) = crossed {
                    let (sum, body) = if critical {
                        (
                            t("battery critically low", "バッテリー残量が危険な水準です"),
                            fmt(
                                "current level: {pct}% — charge now",
                                "現在 {pct}% です。今すぐ充電をおすすめします。",
                                &[("{pct}", pct.to_string())],
                            ),
                        )
                    } else {
                        (
                            t("battery low", "バッテリー残量が少なくなっています"),
                            fmt(
                                "current level: {pct}% — please charge soon",
                                "現在 {pct}% です。そろそろ充電してください。",
                                &[("{pct}", pct.to_string())],
                            ),
                        )
                    };
                    if !notify_desktop(sum, &body, critical) && !notify_warned {
                        notify_warned = true;
                        #[cfg(windows)]
                        eprintln!(
                            "{}",
                            t(
                                "low-battery notice skipped: toast unavailable",
                                "低バッテリー通知をスキップ: トースト表示が利用できません"
                            )
                        );
                        #[cfg(not(windows))]
                        eprintln!(
                            "{}",
                            t(
                                "low-battery notice skipped: notify-send unavailable",
                                "低バッテリー通知をスキップ: notify-send が利用できません"
                            )
                        );
                    }
                }
                format!(
                    "{{\"ok\":true,\"ver\":\"{}\",\"device\":\"{}\",\"battery\":{},\"charging\":{},\"state\":\"{st}\",\"dpi\":{},\"t\":{},\"hist\":[{}]}}",
                    env!("CARGO_PKG_VERSION"),
                    name.replace('\\', "\\\\").replace('"', "\\\""),
                    pct,
                    charging,
                    dpi,
                    epoch_secs(),
                    hist_json.join(",")
                )
            }
            Some(Err(e)) => format!(
                "{{\"ok\":false,\"ver\":\"{}\",\"error\":\"{}\",\"t\":{},\"hist\":[]}}",
                env!("CARGO_PKG_VERSION"),
                e.to_string().replace('\\', "\\\\").replace('"', "'"),
                epoch_secs()
            ),
            None => format!(
                "{{\"ok\":false,\"ver\":\"{}\",\"error\":\"{}\",\"t\":{},\"hist\":[]}}",
                env!("CARGO_PKG_VERSION"),
                t("device unavailable", "デバイス取得不可"),
                epoch_secs()
            ),
        };
        std::fs::write(&tmp, &json).map_err(|e| HidError::Io(e.to_string()))?;
        std::fs::rename(&tmp, &path).map_err(|e| HidError::Io(e.to_string()))?;
        if failed {
            if dev.is_some() {
                // likely asleep or unplugged: drop the handle, re-open next cycle
                dev = None;
            }
            std::thread::sleep(std::time::Duration::from_secs(interval.min(10)));
            continue;
        }
        // Wait out the interval, but wake early when the device pushes a
        // configChange / wireless-status / battery notification: settings
        // changes then show up in the panel within ~1s, not one interval later.
        let end = std::time::Instant::now() + std::time::Duration::from_secs(interval);
        if let Some((d, _)) = dev.as_mut() {
            loop {
                let left = end.saturating_duration_since(std::time::Instant::now());
                if left.is_zero() {
                    break;
                }
                match d.wait_note(left) {
                    Some((0x0020, _)) | Some((0x1D4B, _)) | Some((0x1000, _))
                    | Some((0x1004, _)) | Some((0, _)) => {
                        break; // resample now
                    }
                    Some(_) => continue, // other pushes: consume, keep waiting
                    None => break,       // interval elapsed (or link closed)
                }
            }
        }
    }
}

/// Print this process's peak RSS (for comparing with GUI suites).
#[cfg(unix)]
fn print_peak_rss() {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if line.starts_with("VmHWM:") || line.starts_with("VmSize:") {
                println!("{line}");
            }
        }
    }
}

// ---- self-update (both OSes) ----------------------------------------------

// Windows: counterpart of scripts/self-update.sh; Linux (0.1.14): same flow
// over curl/tar/systemd-user. One-shot, never resident, and
// it reuses the tools Windows 10+ already ships (curl.exe, tar.exe,
// schtasks.exe) as subprocesses instead of embedding a TLS stack, so the
// binary stays small. The 60 s monitor loop never touches the network; only
// this command does.
fn json_str_after<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let i = json.find(key)? + key.len();
    let rest = &json[i..];
    let open = rest.find('"')?;
    let v = &rest[open + 1..];
    let end = v.find('"')?;
    if end == 0 {
        None
    } else {
        Some(&v[..end])
    }
}

fn release_tag_and_url(json: &str, asset_needle: &str) -> Option<(String, String)> {
    let tag = json_str_after(json, "\"tag_name\"")?.to_string();
    let url = json
        .split("\"browser_download_url\"")
        .skip(1)
        .filter_map(|chunk| json_str_after(chunk, ""))
        .find(|u| u.contains(asset_needle))?
        .to_string();
    Some((tag, url))
}

/// Which release asset belongs to this machine. The release ships
/// `liGhtHUB-<tag>-linux-x86_64.tar.gz` and `liGhtHUB-<tag>-linux-aarch64.tar.gz`;
/// anything else keeps the historical x86_64 default.
fn linux_asset_needle() -> String {
    let arch = match std::env::consts::ARCH {
        "aarch64" => "aarch64",
        _ => "x86_64",
    };
    format!("linux-{arch}.tar.gz")
}

fn run_cmd(prog: &str, args: &[&str]) -> Result<std::process::Output, HidError> {
    let mut c = Command::new(prog);
    c.args(args);
    no_window(&mut c);
    c.output().map_err(|e| HidError::Io(format!("{prog}: {e}")))
}

/// Where `monitor on` and `--install-autoupdate` place systemd user units on Linux.
#[cfg(unix)]
fn user_unit_dir() -> Option<std::path::PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let base = std::env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{home}/.config"));
    Some(std::path::PathBuf::from(base).join("systemd/user"))
}

/// The Linux counterpart of the Windows updater (0.1.14), same flow: ask the
/// GitHub API, download the linux-x86_64 asset with curl, unpack with tar,
/// verify the new image BEFORE the swap, then restart the user service only
/// if it is active. External tools are exactly the ones scripts/self-update.sh
/// already required (curl, tar); no new dependencies, no resident process.
#[cfg(unix)]
fn update_entry(args: &[String]) -> Result<(), HidError> {
    let has = |f: &str| args.iter().any(|a| a == f);
    let exe = std::env::current_exe().map_err(|e| HidError::Io(format!("current_exe: {e}")))?;

    // opt-in daily self-update: one systemd user timer, mirroring the Windows
    // schtasks variant (and replacing install-self-update.sh for binary users)
    if has("--install-autoupdate") || has("--uninstall-autoupdate") {
        let dir = user_unit_dir().ok_or_else(|| HidError::Io("HOME is not set".into()))?;
        if has("--uninstall-autoupdate") {
            let _ = run_cmd(
                "systemctl",
                &["--user", "disable", "--now", "liGhtHUB-update.timer"],
            );
            for u in ["liGhtHUB-update.timer", "liGhtHUB-update.service"] {
                let _ = std::fs::remove_file(dir.join(u));
            }
            let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
            println!(
                "{}",
                t(
                    "auto-update check removed (the liGhtHUB binary itself is untouched)",
                    "自動更新チェックを削除しました（liGhtHUB本体には手を付けていません）"
                )
            );
            return Ok(());
        }
        std::fs::create_dir_all(&dir)
            .map_err(|e| HidError::Io(format!("{}: {e}", dir.display())))?;
        let svc = format!(
            "[Unit]\nDescription=liGhtHUB self-update (GitHub Releases)\n\n[Service]\nType=oneshot\nExecStart=\"{}\" update\n",
            exe.display()
        );
        let tmr = "[Unit]\nDescription=Daily liGhtHUB self-update\n\n[Timer]\n\
                   OnCalendar=*-*-* 06:30\nRandomizedDelaySec=900\nPersistent=true\n\n\
                   [Install]\nWantedBy=timers.target\n";
        std::fs::write(dir.join("liGhtHUB-update.service"), svc)
            .map_err(|e| HidError::Io(format!("write unit: {e}")))?;
        std::fs::write(dir.join("liGhtHUB-update.timer"), tmr)
            .map_err(|e| HidError::Io(format!("write timer: {e}")))?;
        let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
        let o = run_cmd(
            "systemctl",
            &["--user", "enable", "--now", "liGhtHUB-update.timer"],
        )?;
        if !o.status.success() {
            return Err(HidError::Io(format!(
                "systemctl enable failed: {}",
                String::from_utf8_lossy(&o.stderr).trim()
            )));
        }
        println!(
            "{}",
            t(
                "enabled: checks the latest GitHub Release daily around 06:30 (one-shot, no resident process)",
                "有効化: 毎日06:30頃に最新GitHubリリースを確認します（都度実行、常駐なし）"
            )
        );
        println!("manual run: \"{}\" update --check", exe.display());
        return Ok(());
    }

    let api = "https://api.github.com/repos/camptunnelsorry/lighthub/releases/latest";
    let o = run_cmd(
        "curl",
        &["-fsSL", "--max-time", "30", "-A", "liGhtHUB", api],
    )?;
    if !o.status.success() {
        println!(
            "{}",
            fmt(
                "note: GitHub API unreachable, keeping {p}",
                "GitHub APIに到達できません。{p} はそのままです",
                &[("{p}", exe.display().to_string())]
            )
        );
        return Ok(());
    }
    let json = String::from_utf8_lossy(&o.stdout).to_string();
    let needle = linux_asset_needle();
    let (tag, url) = release_tag_and_url(&json, &needle).ok_or_else(|| {
        HidError::Io(fmt(
            "no {needle} asset in the latest release — that release ships no package for this platform: keep the current copy or build from source",
            "最新リリースに {needle} がありません。このプラットフォーム向けのパッケージは出ていません。現在の版のまま使うか、ソースからビルドしてください",
            &[("{needle}", needle.clone())],
        ))
    })?;
    let latest = tag.trim_start_matches('v');
    let cur = env!("CARGO_PKG_VERSION");
    if cur == latest {
        println!("up to date ({cur})");
        return Ok(());
    }
    if has("--check") {
        println!("current: {cur} / latest: {latest}");
        return Ok(());
    }

    let dir = std::env::temp_dir().join("liGhtHUB-update");
    std::fs::create_dir_all(&dir).map_err(|e| HidError::Io(format!("{}: {e}", dir.display())))?;
    let tgz = dir.join("pkg.tar.gz");
    let tgz_s = tgz.to_string_lossy().to_string();
    let o = run_cmd("curl", &["-fsSL", "--max-time", "120", "-o", &tgz_s, &url])?;
    if !o.status.success() {
        return Err(HidError::Io(format!(
            "download failed: {}",
            String::from_utf8_lossy(&o.stderr).trim()
        )));
    }
    let o = run_cmd("tar", &["xzf", &tgz_s, "-C", &dir.to_string_lossy()])?;
    if !o.status.success() {
        return Err(HidError::Io(format!(
            "unpack failed: {}",
            String::from_utf8_lossy(&o.stderr).trim()
        )));
    }
    let new_bin = dir.join("liGhtHUB");
    if !new_bin.exists() {
        return Err(HidError::Io("release asset has no liGhtHUB binary".into()));
    }
    // verify the new image reports the expected version BEFORE swapping,
    // so a bad asset never replaces a working binary
    let vo = std::process::Command::new(&new_bin)
        .arg("--version")
        .output()
        .map_err(|e| HidError::Io(format!("new binary: {e}")))?;
    let got = String::from_utf8_lossy(&vo.stdout).trim().to_string();
    if got != format!("liGhtHUB {latest}") {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(HidError::Io(format!(
            "new binary reports '{got}', expected 'liGhtHUB {latest}' — nothing swapped"
        )));
    }

    // swap: a running binary can be renamed on unix; the new one takes its path
    let old = exe.with_extension("old");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old).map_err(|e| {
        HidError::Io(format!(
            "cannot write {}: {e} — if a package manager (e.g. AUR) owns this binary, update through it",
            exe.display()
        ))
    })?;
    if let Err(e) = std::fs::copy(&new_bin, &exe) {
        let _ = std::fs::rename(&old, &exe); // roll back
        let _ = std::fs::remove_dir_all(&dir);
        return Err(HidError::Io(format!("copy new image: {e}")));
    }
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755));
    }

    // keep the monitor on the new image, but only if the service was running
    if let Ok(o) = run_cmd(
        "systemctl",
        &["--user", "is-active", "--quiet", "liGhtHUB-monitor.service"],
    ) {
        if o.status.success() {
            let r = run_cmd(
                "systemctl",
                &["--user", "restart", "liGhtHUB-monitor.service"],
            );
            if !r.map(|o| o.status.success()).unwrap_or(false) {
                println!(
                    "{}",
                    t(
                        "note: monitor service restart failed; log out/in to restart it",
                        "monitorサービスの再起動に失敗しました。ログアウト/ログインで再起動します"
                    )
                );
            }
        }
    }
    let _ = std::fs::remove_file(&old);
    let _ = std::fs::remove_dir_all(&dir);
    println!("updated {cur} -> {latest}");
    println!(
        "{}",
        t(
            "note: the udev rule in the asset is not re-installed (needs root, rarely changes)",
            "なお、アーカイブ内のudevルールは再導入しません（root権限が必要で、まず変わりません）"
        )
    );
    Ok(())
}

fn usage() {
    // One usage text per language; the device-access note differs by OS
    // (Windows reaches the HID interface with normal user rights, no udev).
    let (lang_note_ja, foot_ja) = if cfg!(windows) {
        (
            "LANG環境変数、無ければOSのUI言語",
            "デバイスには通常のユーザー権限でアクセスできます（管理者権限は不要）。",
        )
    } else {
        (
            "LANG環境変数に追従",
            "/dev/hidraw へのアクセスには udev ルールまたは root 権限が必要です。",
        )
    };
    let (lang_note_en, foot_en) = if cfg!(windows) {
        (
            "LANG, else the installed UI language",
            "Devices are reachable with normal user rights (no administrator required).",
        )
    } else {
        (
            "follow LANG",
            "Access to /dev/hidraw needs a udev rule or root privileges.",
        )
    };
    let upd_ja = "  liGhtHUB update [--check]     最新GitHubリリースへ自己更新（--install-autoupdate/--uninstall-autoupdate で日次自動更新の登録/解除）\n";
    let upd_en = "  liGhtHUB update [--check]     self-update from the latest GitHub Release (--install-autoupdate / --uninstall-autoupdate manage the daily update)\n";
    if lang() == Lang::Ja {
        println!(
            "liGhtHUB — Logitech G (HID++ 2.0) コンフィギュレーター\n\
             \n\
             使い方:\n\
             \x20 liGhtHUB status                    接続状況・バッテリー・DPI・ポーリング\n\
             \x20 liGhtHUB watch [秒]                状態を連続監視（デーモン用途）\n\
             \x20 liGhtHUB monitor [秒]             状態をJSONファイルへ書き出し（Widget用。電池履歴も保存。20%/10%で低バッテリー通知）\n\
             \x20 liGhtHUB monitor on|off|status   モニター常駐のON/OFF切替（既定ON。設定ファイルに保存。on はログオン時の自動起動も有効化）\n\
             \x20 liGhtHUB ratemeter [秒]           実際に届いているレポートレートを実測\n\
             \x20 liGhtHUB listen [秒]              デバイスからの通知（設定変更/リンク）を表示\n\
             \x20 liGhtHUB buttons [秒]             ボタンスパイ（0x8110）で押下/離ンを表示\n\
             \x20 liGhtHUB notify-test              デスクトップ通知の経路を確認（低バッテリー通知の動作確認）\n\
             \x20 liGhtHUB dpi [get|list|set <値>]\n\
             \x20 liGhtHUB rate [get|list|set <Hz>]\n\
             \x20 liGhtHUB profile [list|show <番号|active>|show-all]\n\
             \x20 liGhtHUB profile select <n>        オンボードプロファイル切替\n\
             \x20 liGhtHUB profile copy <元> <先>    プロファイルをコピー（検証付き）\n\
             \x20 liGhtHUB profile set-dpi <番号|active> <v1,v2,...>   DPIステージ保存\n\
             \x20 liGhtHUB profile set-button <番号|active> <b> <指定> ボタン割当\n\
             \x20 liGhtHUB profile backup|restore <番号|active> <ファイル>\n\
             \x20 liGhtHUB profile set-default <番号|active> <i>   プロファイル既定のstage番号\n\
             \x20 liGhtHUB profile dpi-index [i]     セクター内の既定stage番号（読み取り/設定）\n\
             \x20 liGhtHUB probe                     HID++機能テーブル\n\
             \x20 liGhtHUB raw <featureID> <fn> [hex...]  HID++機能へ直接フレームを出す（デバッグ）\n\
             \x20 liGhtHUB devices                   接続中のデバイスと、どれが使われるかの一覧\n\
             \x20 liGhtHUB device [<語>|clear]       追従するデバイスの表示・固定\n\
             {upd_ja}\
             \n\
             オプション: --lang en|ja で出力言語（既定は{lang_note_ja}）\n\
             オプション: --device <語> で対象指定（devices に出るノード名・製品ID・製品名の部分一致。設定 file の device = \"語\" が既定値）\n\
             オプション: --peak-rss で終了時に自プロセスのピークRSSを表示\n\
             {foot_ja}"
             );
    } else {
        println!(
            "liGhtHUB — Logitech G (HID++ 2.0) configurator\n\
             \n\
             Usage:\n\
             \x20 liGhtHUB status                    connection, battery, DPI, polling rate\n\
             \x20 liGhtHUB watch [secs]              continuous status monitor (daemon-like)\n\
             \x20 liGhtHUB monitor [secs]            write status JSON (for widgets; keeps battery history, notices at 20%/10%)\n\
             \x20 liGhtHUB monitor on|off|status     resident-monitor switch (default on; saved to config.toml; on also enables logon autostart)\n\
             \x20 liGhtHUB ratemeter [secs]          measure the report rate actually seen on the wire\n\
             \x20 liGhtHUB listen [secs]             print device push events (config change / link)\n\
             \x20 liGhtHUB buttons [secs]            button spy (0x8110): press/release events\n\
             \x20 liGhtHUB notify-test               check the desktop-notification path (for the low-battery notice)\n\
             \x20 liGhtHUB dpi [get|list|set <value>]\n\
             \x20 liGhtHUB rate [get|list|set <Hz>]\n\
             \x20 liGhtHUB profile [list|show <number|active>|show-all]\n\
             \x20 liGhtHUB profile select <n>        switch onboard profile\n\
             \x20 liGhtHUB profile copy <from> <to>  copy a profile (verified)\n\
             \x20 liGhtHUB profile set-dpi <number|active> <v1,v2,...>   save DPI stages\n\
             \x20 liGhtHUB profile set-button <number|active> <b> <binding>   button remap\n\
             \x20 liGhtHUB profile backup|restore <number|active> <file>\n\
             \x20 liGhtHUB profile set-default <number|active> <i>   default stage in the profile\n\
             \x20 liGhtHUB profile dpi-index [i]      default stage index inside the sector\n\
             \x20 liGhtHUB probe                     HID++ feature table\n\
             \x20 liGhtHUB raw <featureID> <fn> [hex...]   send a frame to a feature by hand (debug)\n\
             \x20 liGhtHUB devices                   list what is connected and which one wins\n\
             \x20 liGhtHUB device [<word>|clear]     show or pin the device to follow\n\
             {upd_en}\
             \n\
             Options: --lang en|ja sets the output language (default: {lang_note_en})\n\
             Options: --device <word> picks the device (a part of the node, product id or name shown by `devices`; the settings file's device = \"word\" is the default)\n\
             Options: --peak-rss prints this process's peak RSS at exit\n\
             {foot_en}"
             );
    }
}

/// The device this process was told to talk to (`--device <x>`). The `device`
/// key in the settings file is the persistent form of the same request, so the
/// panel can follow one mouse when two are connected.
static DEVICE_REQUEST: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// What to match nodes against: `--device` wins over the saved setting, and an
/// empty string means "whatever answers first".
fn device_request() -> String {
    match DEVICE_REQUEST.get() {
        Some(d) => d.clone(),
        None => setting("device", ""),
    }
}

fn main() {
    #[cfg(windows)]
    // before anything touches stdout: either the terminal's stdio is adopted,
    // or (no console in sight) writes are diverted to NUL so this process can
    // run silently.
    stdio::bootstrap();
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let inv = cli::parse(&raw);
    let show_rss = inv.show_rss;
    lang::init(inv.lang_arg.as_deref());
    if let Some(d) = inv.device.as_deref() {
        let _ = DEVICE_REQUEST.set(d.to_string());
    }
    let cmd = inv.cmd.as_str();
    let args = inv.args;
    #[cfg(windows)]
    // default ON: on first run (config.toml carries no `monitor` line yet)
    // quietly register the resident task, so the monitor starts without the
    // user ever typing `monitor on`. Skipped once the switch has been
    // touched. Only device commands trigger it: utility paths (--version,
    // help, raw, update, the monitor's own `monitor <sec>`) must not
    // register whatever copy happens to be running.
    if matches!(
        cmd,
        "status"
            | "battery"
            | "dpi"
            | "rate"
            | "profile"
            | "watch"
            | "ratemeter"
            | "listen"
            | "buttons"
    ) && monitor_enabled()
        && (monitor_setting_unset() || monitor_task_missing())
    {
        let _ = register_monitor_task();
        // start now; without this the task waits for its first 5-min tick
        let _ = run_cmd("schtasks.exe", &["/Run", "/TN", MONITOR_TASK]);
        let _ = set_setting("monitor", "on"); // one attempt per install
    }
    if cmd == "--version" || cmd == "-V" {
        // the tag and the binary's self-reported version must agree
        // (this was the whole point of the 0.1.x renumbering)
        println!("liGhtHUB {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if cmd.is_empty() {
        #[cfg(windows)]
        if !stdio::console_attached() {
            // No arguments and no console: double-click, Explorer, shortcut.
            // This is the app's background shape: no window ever appears,
            // nothing is printed. It just makes sure the resident monitor is
            // registered and running (unless the user switched it off),
            // then exits silently.
            if monitor_enabled() {
                if monitor_setting_unset() || monitor_task_missing() {
                    let _ = register_monitor_task();
                    let _ = set_setting("monitor", "on"); // one attempt per install
                }
                let _ = run_cmd("schtasks.exe", &["/Run", "/TN", MONITOR_TASK]);
            }
            return;
        }
        usage();
        return;
    }
    let r = match cmd {
        "probe" => open_device().and_then(cmd_probe),
        "devices" => cmd_devices(),
        "device" => cmd_device(&args[1..]),
        "status" => open_device().and_then(cmd_status),
        "dpi" => open_device().and_then(|d| cmd_dpi(&args[1..], d)),
        "rate" => open_device().and_then(|d| cmd_rate(&args[1..], d)),
        "profile" => open_device().and_then(|d| cmd_profile(&args[1..], d)),
        "watch" => open_device().and_then(|d| cmd_watch(&args[1..], d)),
        "monitor" => cmd_monitor(&args[1..]),
        "ratemeter" => open_device().and_then(|d| cmd_ratemeter(&args[1..], d)),
        "listen" => open_device().and_then(|d| cmd_listen(&args[1..], d)),
        "buttons" => open_device().and_then(|d| cmd_buttons(&args[1..], d)),
        "notify-test" => cmd_notify_test(),
        "update" => update_entry(&args[1..]),
        // debug: raw hex dump of a feature function response
        "raw" => (|| -> Result<(), HidError> {
            match cli::raw_call(&args[1..])? {
                Some(call) => open_device().and_then(|mut d| {
                    if let Some(idx) = call.idx {
                        d.idx = idx;
                    }
                    let r = d.call(call.fid, call.func, &call.params)?;
                    let hex: Vec<String> = r.iter().map(|b| format!("{b:02X}")).collect();
                    println!(
                        "fid {:#06X} fn {} -> {} bytes: {}",
                        call.fid,
                        call.func,
                        r.len(),
                        hex.join(" ")
                    );
                    Ok(())
                }),
                None => {
                    println!("usage: liGhtHUB raw <hexfid> <func> [hexbytes...] [--idx <n>]");
                    Ok(())
                }
            }
        })(),
        _ => {
            usage();
            Ok(())
        }
    };
    let code = match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{}: {e}", t("error", "エラー"));
            1
        }
    };
    let _ = std::io::stdout().flush();
    if show_rss {
        print_peak_rss();
    }
    std::process::exit(code);
}

#[cfg(test)]
mod self_update_tests {
    use super::{json_str_after, release_tag_and_url};

    #[test]
    fn parses_compact_release_json() {
        let json = r#"{"tag_name":"v0.1.11","name":"v0.1.11","assets":[{"name":"liGhtHUB-v0.1.11-linux-x86_64.tar.gz","browser_download_url":"https://example/liGhtHUB-v0.1.11-linux-x86_64.tar.gz"},{"name":"liGhtHUB-v0.1.11-windows-x86_64.zip","browser_download_url":"https://example/liGhtHUB-v0.1.11-windows-x86_64.zip"}]}"#;
        let (tag, url) = release_tag_and_url(json, "windows-x86_64.zip").expect("tag+url");
        assert_eq!(tag, "v0.1.11");
        assert!(url.ends_with("liGhtHUB-v0.1.11-windows-x86_64.zip"));
        // the same JSON resolves to the linux asset when asked for it (0.1.14)
        let (_, url) = release_tag_and_url(json, "linux-x86_64.tar.gz").expect("linux asset");
        assert!(url.ends_with("liGhtHUB-v0.1.11-linux-x86_64.tar.gz"));
    }

    #[test]
    fn missing_windows_asset_is_none() {
        let json = r#"{"tag_name":"v0.1.11","assets":[{"browser_download_url":"https://example/linux.tar.gz"}]}"#;
        assert!(release_tag_and_url(json, "windows-x86_64.zip").is_none());
        assert!(release_tag_and_url(json, "macos-aarch64").is_none());
    }

    #[test]
    fn json_str_after_tolerates_spaces() {
        assert_eq!(
            json_str_after(r#"{ "tag_name" : "v1.2.3" }"#, "\"tag_name\""),
            Some("v1.2.3")
        );
    }
}

#[cfg(test)]
mod device_tests {
    use super::*;

    fn node(path: &str, pid: u32, name: &str) -> Node {
        Node {
            path: path.into(),
            pid,
            hidpp: true,
            name: name.into(),
        }
    }

    #[test]
    fn an_empty_request_matches_everything() {
        let rx = node("/dev/hidraw10", 0xC54D, "Logitech USB Receiver");
        assert!(node_matches(&rx, "", ""));
        assert!(node_matches(&rx, "PRO X2 SUPERSTRIKE", "   "));
    }

    #[test]
    fn a_request_matches_node_product_or_name() {
        // the two receivers and the two direct mouse nodes of the test desk
        let x2_rx = node("/dev/hidraw10", 0xC54D, "Logitech USB Receiver");
        let x2 = node("/dev/hidraw11", 0x40BD, "Logitech X2 SUPERSTRIKE");
        let pro_rx = node("/dev/hidraw3", 0xC547, "Logitech USB Receiver");
        assert!(node_matches(&x2_rx, "PRO X2 SUPERSTRIKE", "hidraw10"));
        assert!(node_matches(&x2_rx, "PRO X2 SUPERSTRIKE", "C54D"));
        assert!(node_matches(&x2_rx, "PRO X2 SUPERSTRIKE", "0xc54d"));
        assert!(node_matches(&x2_rx, "PRO X2 SUPERSTRIKE", "x2 super"));
        assert!(node_matches(&x2, "", "40bd"));
        assert!(node_matches(&x2, "", "superstrike"));
        assert!(node_matches(&pro_rx, "PRO X Wireless", "pro x wireless"));
        assert!(node_matches(&pro_rx, "PRO X Wireless", "hidraw3"));
        // the other mouse stays unmatched
        assert!(!node_matches(&pro_rx, "PRO X Wireless", "c54d"));
        assert!(!node_matches(&pro_rx, "PRO X Wireless", "x2"));
        assert!(!node_matches(&x2_rx, "", "0x"));
    }
}
