//! liGhtHUB — lightweight G HUB-style tool for the Logitech PRO X Superlight.
//! Subcommand entry point; protocol handling lives in hidpp.rs.
//! Output language: see lang.rs (--lang en|ja, else follows LANG).

mod hidpp;
mod lang;

use hidpp::{crc_ccitt_false, find_nodes, HidError, Hidpp};
use lang::{fmt, lang, t, Lang};
use std::io::Write;

fn mouse_buttons() -> [&'static str; 5] {
    if lang() == Lang::Ja {
        ["左クリック", "右クリック", "中クリック", "バック", "フォワード"]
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
    (0x8060, "reportRate"),
    (0x8061, "extendedReportRate"),
    (0x8070, "colorLedEffects"),
    (0x8071, "rgbLedEffects"),
    (0x8100, "onboardProfiles"),
    (0x8110, "mouseButtonFilter"),
    (0x8111, "latencyMonitoring"),
];

fn feature_name_static(fid: u16) -> Option<&'static str> {
    FEATURE_NAMES.iter().find(|(f, _)| *f == fid).map(|(_, n)| *n)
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

fn open_device() -> Result<Hidpp, HidError> {
    let nodes: Vec<_> = find_nodes().into_iter().filter(|n| n.hidpp).collect();
    if nodes.is_empty() {
        return Err(HidError::NoNode);
    }
    let mut last = HidError::NoDevice;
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
                eprintln!(
                    "{} {} (product 0x{:04X}) device-index {}",
                    t("# node", "# ノード"),
                    n.path,
                    n.pid,
                    d.idx
                );
                return Ok(d);
            }
            Err(e) => {
                last = e;
                continue;
            }
        }
    }
    Err(last)
}

fn cmd_probe(mut d: Hidpp) -> Result<(), HidError> {
    let (maj, min) = d.protocol_version()?;
    println!(
        "{}: {maj}.{min}",
        t("HID++ protocol", "HID++ プロトコル")
    );
    let table = d.feature_table()?;
    println!("{}: {}", t("features", "機能数"), table.len());
    println!("{:<6} {:<8} {}", "idx", "id", t("feature", "機能"));
    for (idx, fid, _kind) in &table {
        let name = feature_name_static(*fid).unwrap_or(t("(undocumented/dev feature)", "(非公開/開発機能)"));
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
    match (d.dpi_get(), d.rate_get_ms(), d.rate_list()) {
        (Ok((cur, def)), Ok(ms), Ok(rates)) => {
            println!(
                "DPI: {} {cur} ({} {def})",
                t("current", "現在"),
                t("profile default", "プロファイル既定")
            );
            let hz: Vec<String> = rates.iter().map(|r| r.to_string()).collect();
            println!(
                "{}: {} Hz ({}: {})",
                t("polling", "ポーリング"),
                1000 / ms as u32,
                t("configurable", "設定可能な値"),
                hz.join(", ")
            );
        }
        _ => println!(
            "DPI/{}: {}",
            t("polling", "ポーリング"),
            t("not available", "未取得")
        ),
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
    Ok(())
}

fn cmd_status(d: Hidpp) -> Result<(), HidError> {
    let mut d = d;
    print_status_core(&mut d)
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
            let list = d.dpi_list()?;
            if !list.contains(&(v as u32)) {
                println!(
                    "{}: {v} {}",
                    t("warning", "警告"),
                    t(
                        "is outside the range reported by the device",
                        "はデバイスが報告する値の範囲外です"
                    )
                );
            }
            d.dpi_set(v)?;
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

fn cmd_rate(args: &[String], mut d: Hidpp) -> Result<(), HidError> {
    let sub = args.first().map(|s| s.as_str()).unwrap_or("get");
    match sub {
        "get" => {
            let ms = d.rate_get_ms()?;
            println!(
                "{}: {} Hz ({} ms)",
                t("polling", "ポーリング"),
                1000 / ms as u32,
                ms
            );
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
            let Some(hz) = args.get(1).and_then(|s| s.parse::<u32>().ok()) else {
                println!("usage: liGhtHUB rate set <125|250|500|1000>");
                return Ok(());
            };
            if d.rate_list()?.contains(&(hz as u16)) {
                d.rate_set_ms((1000 / hz) as u8)?;
                let cur = d.rate_get_ms()?;
                println!(
                    "{}",
                    fmt(
                        "polling: {hz} Hz set (current: {cur} Hz)",
                        "ポーリング: {hz} Hz を設定（現在値: {cur} Hz）",
                        &[
                            ("{hz}", (1000 / cur as u32).to_string()),
                            ("{cur}", (1000 / cur as u32).to_string()),
                        ]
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

fn show_profile(d: &mut Hidpp, sector: u16, sector_size: u16, button_count: u8) -> Result<(), HidError> {
    let sec = d.dump_sector(sector, sector_size)?;
    println!(
        "\n=== {} (sector {sector}) ===",
        t("profile", "プロファイル")
    );
    let stored_crc = u16::from_be_bytes([sec[sector_size as usize - 2], sec[sector_size as usize - 1]]);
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
    let default_idx = sec[1];
    let stages: Vec<u16> = (0..5)
        .map(|k| u16::from_le_bytes([sec[3 + 2 * k], sec[4 + 2 * k]]))
        .filter(|v| *v != 0 && *v != 0xFFFF)
        .collect();
    println!(
        "{}: {}",
        t("DPI stages", "DPIステージ"),
        stages.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
    );
    if (default_idx as usize) < stages.len() {
        println!(
            "{}: {} (index {default_idx})",
            t("default stage", "既定ステージ"),
            stages[default_idx as usize]
        );
    }
    let buttons = mouse_buttons();
    for b in 0..button_count as usize {
        let off = 0x20 + 4 * b;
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
        Ok(x) => println!(
            "{}: {}({x})",
            t("mode", "動作モード"),
            t("unknown", "未知")
        ),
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
        "show" => show_profile(&mut d, active, sector_size, button_count)?,
        "show-all" => {
            for (sector, _) in &entries {
                show_profile(&mut d, *sector, sector_size, button_count)?;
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
            for k in 0..5 {
                let v = list.get(k).copied().unwrap_or(0xFFFF);
                sec[3 + 2 * k] = (v & 0xFF) as u8;
                sec[4 + 2 * k] = (v >> 8) as u8;
            }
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
        }
        "set-button" => {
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
            "{}: liGhtHUB profile [list|show|show-all|select <n>|dpi-index [i]|set-dpi <number|active> <values,...>|set-default <number|active> <i>|set-button <number|active> <b> <binding>|enable|disable <n>|backup|restore <number|active> <file>]",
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

fn hex_parse(text: &str) -> Result<Vec<u8>, HidError> {
    let bad = || {
        HidError::Io(
            t(
                "malformed hex dump",
                "16進ダンプの形式が不正です",
            )
            .to_string(),
        )
    };
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() % 2 != 0 {
        return Err(HidError::Io(
            t(
                "hex dump length is invalid",
                "16進ダンプの長さが不正です",
            )
            .to_string(),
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
        let rate = match d.rate_get_ms() {
            Ok(ms) => format!("{} Hz", 1000 / ms as u32),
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
/// Path: $LIGHTHUB_STATUS_FILE, else $XDG_RUNTIME_DIR/liGhtHUB/status.json,
/// else $XDG_DATA_HOME|~/.local/share/liGhtHUB/status.json. Written via a
/// temp file + rename so readers never see partial content.
fn status_json_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("LIGHTHUB_STATUS_FILE") {
        if !p.is_empty() {
            return p.into();
        }
    }
    let dir = match std::env::var("XDG_RUNTIME_DIR").ok().filter(|s| !s.is_empty()) {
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

fn cmd_monitor(args: &[String]) -> Result<(), HidError> {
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
    loop {
        let json = match open_device().and_then(|mut d| {
            let name = d.device_name().unwrap_or_else(|_| "?".into());
            let (pct, _, st) = d.battery()?;
            let charging = st.contains("recharg") || st == "charge-in-final";
            // A failed DPI read must not stop the battery display (0 = unknown, hidden by QML)
            let dpi = d.dpi_get().map(|(cur, _)| cur).unwrap_or(0);
            Ok(format!(
                "{{\"ok\":true,\"device\":\"{}\",\"battery\":{},\"charging\":{},\"state\":\"{st}\",\"dpi\":{},\"t\":{}}}",
                name.replace('\\', "\\\\").replace('"', "\\\""),
                pct,
                charging,
                dpi,
                epoch_secs()
            ))
        }) {
            Ok(j) => j,
            Err(e) => format!(
                "{{\"ok\":false,\"error\":\"{}\",\"t\":{}}}",
                e.to_string().replace('\\', "\\\\").replace('"', "'"),
                epoch_secs()
            ),
        };
        std::fs::write(&tmp, &json).map_err(|e| HidError::Io(e.to_string()))?;
        std::fs::rename(&tmp, &path).map_err(|e| HidError::Io(e.to_string()))?;
        std::thread::sleep(std::time::Duration::from_secs(interval));
    }
}

/// Print this process's peak RSS (for comparing with GUI suites).
fn print_peak_rss() {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if line.starts_with("VmHWM:") || line.starts_with("VmSize:") {
                println!("{line}");
            }
        }
    }
}

fn usage() {
    if lang() == Lang::Ja {
        println!(
            "liGhtHUB — Logitech G (HID++ 2.0) コンフィギュレーター\n\
             \n\
             使い方:\n\
             \x20 liGhtHUB status                    接続状況・バッテリー・DPI・ポーリング\n\
             \x20 liGhtHUB watch [秒]                状態を連続監視（デーモン用途）\n\
             \x20 liGhtHUB monitor [秒]             状態をJSONファイルへ書き出し（デスクトップWidget用）\n\
             \x20 liGhtHUB dpi [get|list|set <値>]\n\
             \x20 liGhtHUB rate [get|list|set <Hz>]\n\
             \x20 liGhtHUB profile list|show|show-all\n\
             \x20 liGhtHUB profile select <n>        オンボードプロファイル切替\n\
             \x20 liGhtHUB profile set-dpi <番号|active> <v1,v2,...>   DPIステージ保存\n\
             \x20 liGhtHUB profile set-button <番号|active> <b> <指定> ボタン割当\n\
             \x20 liGhtHUB profile backup|restore <番号|active> <ファイル>\n\
             \x20 liGhtHUB probe                     HID++機能テーブル\n\
             \n\
             オプション: --lang en|ja で出力言語（既定はLANG環境変数に追従）\n\
             オプション: --peak-rss で終了時に自プロセスのピークRSSを表示\n\
             /dev/hidraw へのアクセスには udev ルールまたは root 権限が必要です。"
        );
    } else {
        println!(
            "liGhtHUB — Logitech G (HID++ 2.0) configurator\n\
             \n\
             Usage:\n\
             \x20 liGhtHUB status                    connection, battery, DPI, polling rate\n\
             \x20 liGhtHUB watch [secs]              continuous status monitor (daemon-like)\n\
             \x20 liGhtHUB monitor [secs]            write status JSON (for desktop widgets)\n\
             \x20 liGhtHUB dpi [get|list|set <value>]\n\
             \x20 liGhtHUB rate [get|list|set <Hz>]\n\
             \x20 liGhtHUB profile list|show|show-all\n\
             \x20 liGhtHUB profile select <n>        switch onboard profile\n\
             \x20 liGhtHUB profile set-dpi <number|active> <v1,v2,...>   save DPI stages\n\
             \x20 liGhtHUB profile set-button <number|active> <b> <binding>   button remap\n\
             \x20 liGhtHUB profile backup|restore <number|active> <file>\n\
             \x20 liGhtHUB probe                     HID++ feature table\n\
             \n\
             Options: --lang en|ja sets the output language (default: follow LANG)\n\
             Options: --peak-rss prints this process's peak RSS at exit\n\
             Access to /dev/hidraw needs a udev rule or root privileges."
        );
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut show_rss = false;
    let mut lang_arg: Option<String> = None;
    let mut args: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < raw.len() {
        let a = raw[i].clone();
        if a == "--peak-rss" {
            show_rss = true;
        } else if let Some(v) = a.strip_prefix("--lang=") {
            lang_arg = Some(v.to_string());
        } else if a == "--lang" {
            lang_arg = raw.get(i + 1).cloned();
            i += 1;
        } else {
            args.push(a);
        }
        i += 1;
    }
    lang::init(lang_arg.as_deref());
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    if cmd.is_empty() {
        usage();
        return;
    }
    let r = match cmd {
        "probe" => open_device().and_then(cmd_probe),
        "status" => open_device().and_then(cmd_status),
        "dpi" => open_device().and_then(|d| cmd_dpi(&args[1..], d)),
        "rate" => open_device().and_then(|d| cmd_rate(&args[1..], d)),
        "profile" => open_device().and_then(|d| cmd_profile(&args[1..], d)),
        "watch" => open_device().and_then(|d| cmd_watch(&args[1..], d)),
        "monitor" => cmd_monitor(&args[1..]),
        _ => {
            usage();
            Ok(())
        }
    };
    let code = match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!(
                "{}: {e}",
                t("error", "エラー")
            );
            1
        }
    };
    let _ = std::io::stdout().flush();
    if show_rss {
        print_peak_rss();
    }
    std::process::exit(code);
}