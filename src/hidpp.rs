//! Minimal HID++ 2.0 client. Linux: /dev/hidraw. Windows: SetupAPI + HID API
//! through self-declared FFI. Zero dependencies (std only).
//!
//! Protocol knowledge comes from the public HID++ 2.0 draft specification and
//! community documentation; this is an independent implementation, not derived
//! from any Logitech binary or source.

use crate::lang::{fmt, t};
use std::collections::BTreeMap;
#[cfg(unix)]
use std::fs::File;
#[cfg(unix)]
use std::io::{self, Read, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
#[cfg(unix)]
use std::thread;
use std::time::{Duration, Instant};

/// HID++ short report id (8-byte frame): the format devices push input reports and notifications in.
pub const SHORT: u8 = 0x10;
/// HID++ long report id (20-byte frame): the format feature requests and their replies use.
pub const LONG: u8 = 0x11;
/// Index 7 is the host side of the link; requests carry it in the low nibble of the function byte.
pub const SW_ID: u8 = 0x07;

#[derive(Debug)]
/// Every failure a command can report. `Display` renders the user-facing sentence through
/// `lang::t`, so the exit path stays in one place.
pub enum HidError {
    Io(String),
    /// HID++ 2.0 error frame: (error code)
    Proto(u8),
    NoNode,
    NoDevice,
    Timeout,
    Unsupported(u16),
    /// Response shorter than the field layout requires. Observed when the
    /// device answers chunked reads (device name) right after waking up.
    Short(&'static str),
}

impl std::fmt::Display for HidError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HidError::Io(s) => write!(f, "I/O: {s}"),
            HidError::Proto(c) => write!(
                f,
                "{}",
                fmt(
                    "HID++ error {code} ({name})",
                    "HID++ error {code}（{name}）",
                    &[
                        ("{code}", format!("0x{c:02X}")),
                        // The names are the public protocol's own; only the brackets differ.
                        ("{name}", error_name(*c).to_string()),
                    ],
                )
            ),
            HidError::NoNode => write!(
                f,
                "{}",
                t("no hidraw node found", "hidrawノードが見つかりません")
            ),
            HidError::NoDevice => write!(
                f,
                "{}",
                t(
                    "no HID++ device response (asleep? nudge the mouse)",
                    "HID++デバイスの応答がありません（スリープ中？マウスを揺すってください）",
                )
            ),
            HidError::Timeout => write!(f, "{}", t("response timeout", "応答タイムアウト")),
            HidError::Unsupported(fid) => {
                write!(f, "feature 0x{fid:04X} {}", t("not supported", "未対応"))
            }
            HidError::Short(what) => {
                write!(
                    f,
                    "{what}: {}",
                    t(
                        "short response from device (just waking up? run again)",
                        "デバイスからの応答が短い（起動直後？もう一度実行）"
                    )
                )
            }
        }
    }
}

/// Name of a HID++ 2.0 protocol error code, as the public specification calls it.
/// The device only answers the number; naming it is what makes a report like
/// "rate set was refused" readable without a protocol manual.
fn error_name(c: u8) -> &'static str {
    match c {
        0x01 => "Unknown",
        0x02 => "InvalidArgument",
        0x03 => "OutOfRange",
        0x04 => "HardwareError",
        0x05 => "LogitechInternal",
        0x06 => "InvalidFeatureIndex",
        0x07 => "InvalidFunctionId",
        0x08 => "Busy",
        0x09 => "Unsupported",
        _ => "UnknownCode",
    }
}

/// A node that exposes Logitech HID reports, as found by `find_nodes`.
pub struct Node {
    /// OS path: `/dev/hidrawN` on Linux, the SetupAPI interface path on Windows.
    pub path: String,
    /// Product id from the node attributes; 0xC547 is the unified receiver that hosts the mice.
    pub pid: u32,
    /// True when the report descriptor declares the HID++ report ids 0x10 and 0x11.
    pub hidpp: bool,
    /// Description as the OS reports it ("Logitech USB Receiver", ...); also
    /// what a `--device` filter may name.
    pub name: String,
}

/// Product ids of the unified receivers, Bolt included. Such a node speaks for
/// one or more mice and addresses them by device index; a direct mouse node
/// only exists while that mouse is talking to the host.
pub fn is_receiver_pid(pid: u32) -> bool {
    matches!(pid, 0xC530..=0xC54F)
}

/// Scan for Logitech nodes that expose HID++ report ids 0x10/0x11.
/// Linux: /sys/class/hidraw. Windows: SetupAPI device interfaces.
pub fn find_nodes() -> Vec<Node> {
    let mut out = collect_nodes();
    // Receiver nodes first: they address their mouse by device index and stay
    // there even while the mouse itself is asleep. Between two receivers the
    // order is the one the OS lists them in, so with two mice on two
    // receivers whichever answers first wins - `device` / --device chooses.
    out.sort_by_key(|n| !(n.hidpp && is_receiver_pid(n.pid)));
    out
}

/// Vendor usage page 0xff00 + report ids 0x10/0x11 present => HID++ capable.
/// Same fingerprint on both OSes (raw report descriptor bytes).
fn descriptor_is_hidpp(desc: &[u8]) -> bool {
    desc.windows(3).any(|w| w == [0x06, 0x00, 0xff])
        && desc.windows(2).any(|w| w == [0x85, 0x10])
        && desc.windows(2).any(|w| w == [0x85, 0x11])
}

/// VID:PID out of a Windows device-interface path (`vid_046d&pid_c547`, any case).
#[cfg(windows)]
fn parse_vid_pid_path(p: &str) -> Option<(u32, u32)> {
    let l = p.to_ascii_lowercase();
    let vi = l.find("vid_")? + 4;
    let pi = l.find("pid_")? + 4;
    Some((
        u32::from_str_radix(l.get(vi..vi + 4)?, 16).ok()?,
        u32::from_str_radix(l.get(pi..pi + 4)?, 16).ok()?,
    ))
}

#[cfg(unix)]
fn collect_nodes() -> Vec<Node> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir("/sys/class/hidraw") else {
        return out;
    };
    let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let Some(hidraw) = p.file_name().map(|s| s.to_string_lossy().into_owned()) else {
            continue;
        };
        let Ok(uev) = std::fs::read_to_string(p.join("device/uevent")) else {
            continue;
        };
        let mut vid = 0u32;
        let mut pid = 0u32;
        let mut name = String::new();
        for line in uev.lines() {
            if let Some(hid_id) = line.strip_prefix("HID_ID=") {
                let parts: Vec<&str> = hid_id.split(':').collect();
                if parts.len() == 3 {
                    vid = u32::from_str_radix(parts[1], 16).unwrap_or(0);
                    pid = u32::from_str_radix(parts[2], 16).unwrap_or(0);
                }
            } else if let Some(n) = line.strip_prefix("HID_NAME=") {
                name = n.to_string();
            }
        }
        if vid != 0x046D {
            continue;
        }
        let desc = std::fs::read(p.join("device/report_descriptor")).unwrap_or_default();
        let hidpp = descriptor_is_hidpp(&desc);
        out.push(Node {
            path: format!("/dev/{hidraw}"),
            pid,
            hidpp,
            name,
        });
    }
    out
}

#[cfg(windows)]
mod win;

#[cfg(windows)]
fn collect_nodes() -> Vec<Node> {
    win::collect_nodes()
}

/// One open HID++ link. A reply is matched to its request by (device index, feature index,
/// function byte); frames that arrive on their own stay in `pending` and are read out as
/// notifications. One device in one process, so nothing here is thread-safe by design.
pub struct Hidpp {
    #[cfg(unix)]
    w: File,
    #[cfg(windows)]
    w: win::HidHandle,
    rx: Receiver<Vec<u8>>,
    /// Device index inside the receiver (0 means a direct connection); `probe_index` resolves it.
    pub idx: u8,
    fcache: BTreeMap<u16, Option<u8>>,
    pending: Vec<Vec<u8>>,
    notes: BTreeMap<u8, u16>,
}

/// Normalize a frame from hidraw so position 0 is the report id.
/// Some kernels strip the id byte; payload-only frames get one prepended.
fn normalize(mut f: Vec<u8>) -> Vec<u8> {
    if f.is_empty() {
        return f;
    }
    if f[0] != SHORT && f[0] != LONG {
        f.insert(0, LONG);
    }
    f
}

impl Hidpp {
    /// Open a node. Nothing is addressed until `probe_index` has picked a device index.
    pub fn open(path: &str) -> Result<Hidpp, HidError> {
        let (w, rx) = platform_open(path)?;
        Ok(Hidpp {
            w,
            rx,
            idx: 0,
            fcache: BTreeMap::new(),
            pending: Vec::new(),
            notes: BTreeMap::new(),
        })
    }

    fn keep(&mut self, f: Vec<u8>) {
        self.pending.push(f);
        if self.pending.len() > 256 {
            self.pending.remove(0);
        }
    }

    /// Long-report request; returns the raw 16-byte results area.
    pub fn request(
        &mut self,
        fidx: u8,
        func: u8,
        params: &[u8],
        timeout: Duration,
    ) -> Result<Vec<u8>, HidError> {
        let fb = (func << 4) | SW_ID;
        // The wire format has no request id, so a response-shaped frame that
        // arrived *before* this request went out is stale (left over from a
        // timed-out earlier request). Drop those first; otherwise matching
        // (idx,fidx,fb) alone chains one-frame drift through every later
        // call, which is what corrupted `status` output on Windows.
        self.pending.retain(|f| {
            let same = f.len() >= 4 && f[1] == self.idx && f[2] == fidx && f[3] == fb;
            let err = f.len() >= 6 && f[1] == self.idx && f[2] == 0xFF && f[4] == fb;
            !(same || err)
        });
        let mut msg = [0u8; 20];
        msg[0] = LONG;
        msg[1] = self.idx;
        msg[2] = fidx;
        msg[3] = fb;
        msg[4..4 + params.len().min(16)].copy_from_slice(&params[..params.len().min(16)]);
        self.w
            .write_all(&msg)
            .map_err(|e| HidError::Io(e.to_string()))?;
        let end = Instant::now() + timeout;
        loop {
            // error frame for this exact request?
            if let Some(pos) = self
                .pending
                .iter()
                .position(|f| f.len() >= 6 && f[1] == self.idx && f[2] == 0xFF && f[4] == fb)
            {
                let f = self.pending.remove(pos);
                return Err(HidError::Proto(f[5]));
            }
            // matching response?
            if let Some(pos) = self
                .pending
                .iter()
                .position(|f| f.len() >= 4 && f[1] == self.idx && f[2] == fidx && f[3] == fb)
            {
                let f = self.pending.remove(pos);
                return Ok(f[4..].to_vec());
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(HidError::Timeout);
            }
            match self.rx.recv_timeout(left) {
                Ok(f) => self.keep(normalize(f)),
                Err(RecvTimeoutError::Timeout) => return Err(HidError::Timeout),
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(HidError::Io(
                        t("device connection dropped", "デバイスとの接続が切れました").into(),
                    ))
                }
            }
        }
    }

    /// Find the device index that answers a ping (receiver slots are 1..=6; direct = 0/0xFF).
    /// An idle unit only answers once it has woken (~1s over 2.4G, measured), so
    /// slot 1 gets one generous budget; every other slot either answers at once or
    /// is empty, so a short budget is enough. The retry of slot 1 right after
    /// catches a wake reply that lands just past the first deadline. Flat 400ms+
    /// budgets on all eight slots used to spend 3.4s in timeouts before a cold
    /// `status` did any work.
    pub fn probe_index(&mut self) -> Result<(), HidError> {
        for pass in 0..2u32 {
            for (k, idx) in [1u8, 2, 3, 4, 5, 6, 0xFF, 0].into_iter().enumerate() {
                self.idx = idx;
                let mut budgets = vec![if pass == 1 {
                    600
                } else if k == 0 {
                    1500
                } else {
                    150
                }];
                if pass == 0 && k == 0 {
                    budgets.push(300);
                }
                for ms in budgets {
                    if let Ok(r) =
                        self.request(0x00, 1, &[0x00, 0x00, 0x5A], Duration::from_millis(ms))
                    {
                        if r[2] == 0x5A {
                            return Ok(());
                        }
                    }
                }
            }
        }
        Err(HidError::NoDevice)
    }

    /// Resolve a feature id to its runtime index (cached). None = unsupported.
    pub fn feature_index(&mut self, fid: u16) -> Result<Option<u8>, HidError> {
        if let Some(v) = self.fcache.get(&fid) {
            return Ok(*v);
        }
        let r = self.request(0x00, 0, &fid.to_be_bytes(), Duration::from_millis(600))?;
        let v = if r[0] == 0 { None } else { Some(r[0]) };
        self.fcache.insert(fid, v);
        if let Some(i) = v {
            self.notes.insert(i, fid);
        }
        Ok(v)
    }

    /// True when the device implements `fid`. Lookups are cached, so this costs nothing after
    /// `cache_features`.
    pub fn has(&mut self, fid: u16) -> bool {
        matches!(self.feature_index(fid), Ok(Some(_)))
    }

    /// Fill the index caches from the device feature table in one pass.
    pub fn cache_features(&mut self) {
        if let Ok(rows) = self.feature_table() {
            for (idx, fid, _kind) in rows {
                self.fcache.insert(fid, Some(idx));
                self.notes.insert(idx, fid);
            }
        }
    }

    /// True for HID++ notification frames (not responses, not input reports).
    fn is_note(f: &[u8]) -> bool {
        f.len() >= 5 && f[3] == 0x00 && f[2] != 0
    }

    fn decode_note(&self, f: &[u8]) -> (u16, Vec<u8>) {
        let fid = *self.notes.get(&f[2]).unwrap_or(&0);
        (fid, f[4..].to_vec())
    }

    /// Wait for the next device PUSH notification (configChange,
    /// wirelessDeviceStatus, battery state...). None = timeout, no event.
    pub fn wait_note(&mut self, timeout: Duration) -> Option<(u16, Vec<u8>)> {
        if let Some(i) = (0..self.pending.len()).find(|i| Self::is_note(&self.pending[*i])) {
            let f = self.pending.remove(i);
            return Some(self.decode_note(&f));
        }
        let end = Instant::now() + timeout;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return None;
            }
            match self.rx.recv_timeout(left) {
                Ok(f) => {
                    if Self::is_note(&f) {
                        return Some(self.decode_note(&f));
                    }
                    if f.len() >= 4 && f[2] == self.idx && (f[3] & 0x0F) != 0 {
                        self.keep(f);
                    }
                }
                Err(_) => return None,
            }
        }
    }

    /// Count the motion (input) reports received from the device in `dur`.
    pub fn count_reports(&mut self, dur: Duration) -> u64 {
        let end = Instant::now() + dur;
        let mut n = 0u64;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return n;
            }
            match self.rx.recv_timeout(left) {
                Ok(f) => {
                    if f.len() >= 4 && f[1] == self.idx && f[2] == 0 && f[3] == 0 {
                        n += 1;
                    }
                }
                Err(_) => return n,
            }
        }
    }

    /// Wireless link status (0x1D4B GetConnectionStatus). Many units only PUSH
    /// this feature and reject direct queries; Err means "not queryable here",
    /// not a fault. Link changes are still caught via wait_note().
    pub fn link_status(&mut self) -> Result<&'static str, HidError> {
        let r = self.call(0x1D4B, 0, &[])?;
        if r.is_empty() {
            return Err(HidError::Unsupported(0x1D4B));
        }
        Ok(match r[0] {
            0 => "disconnected",
            1 => "connecting",
            2 => "connected",
            _ => "unknown",
        })
    }

    /// Color LED effects (0x8070): (zone count, capability flags).
    /// Err = firmware does not expose the query interface (firmware-driven LED).
    pub fn led_info(&mut self) -> Result<(u8, u16), HidError> {
        let r = self.call(0x8070, 0, &[])?;
        if r.len() < 5 {
            return Err(HidError::Unsupported(0x8070));
        }
        Ok((r[0], u16::from_be_bytes([r[3], r[4]])))
    }

    /// Resolve a feature id and call it: the entry point every command uses, with `request` as
    /// the wire call underneath. `Unsupported` when the device has no such feature.
    pub fn call(&mut self, fid: u16, func: u8, params: &[u8]) -> Result<Vec<u8>, HidError> {
        let i = self.feature_index(fid)?;
        match i {
            Some(i) => self.request(i, func, params, Duration::from_millis(900)),
            None => Err(HidError::Unsupported(fid)),
        }
    }

    /// Protocol version (major, minor) from Root GetProtocolInfo (feature index 0, function 1).
    pub fn protocol_version(&mut self) -> Result<(u8, u8), HidError> {
        let r = self.request(0x00, 1, &[0x00, 0x00, 0x11], Duration::from_millis(900))?;
        Ok((r[0], r[1]))
    }

    /// Enumerate the feature table: (runtime index, feature id, kind flags).
    pub fn feature_table(&mut self) -> Result<Vec<(u8, u16, u8)>, HidError> {
        let fs = self
            .feature_index(0x0001)?
            .ok_or(HidError::Unsupported(0x0001))?;
        let n = self.request(fs, 0, &[], Duration::from_millis(900))?[0] as usize;
        let mut rows = Vec::new();
        for i in 1..=n {
            let r = self.request(fs, 1, &[i as u8], Duration::from_millis(900))?;
            rows.push((i as u8, ((r[0] as u16) << 8) | r[1] as u16, r[2]));
        }
        Ok(rows)
    }

    /// Best-effort feature name via IFeatureInfo (0x0002) GetName.
    #[allow(dead_code)]
    pub fn feature_name(&mut self, feat_index: u8) -> Option<String> {
        let fi = self.feature_index(0x0002).ok()??;
        let mut s = Vec::new();
        for k in 0..8u8 {
            let r = self
                .request(fi, 1, &[feat_index, k], Duration::from_millis(600))
                .ok()?;
            for b in &r[..r.len().min(4)] {
                if *b == 0 {
                    return Some(String::from_utf8_lossy(&s).into_owned());
                }
                s.push(*b);
            }
        }
        Some(String::from_utf8_lossy(&s).into_owned())
    }

    /// DeviceName (0x0005), read a few bytes at a time until the announced length is covered.
    pub fn device_name(&mut self) -> Result<String, HidError> {
        let n = self.call(0x0005, 0, &[])?[0] as usize;
        let mut s = Vec::new();
        while s.len() < n {
            let r = self.call(0x0005, 1, &[s.len() as u8])?;
            let take = (n - s.len()).min(r.len());
            if take == 0 {
                return Err(HidError::Short("DeviceName"));
            }
            s.extend_from_slice(&r[..take]);
        }
        while matches!(s.last(), Some(0)) {
            s.pop();
        }
        Ok(String::from_utf8_lossy(&s).into_owned())
    }

    /// Firmware entries (unit kind, name, version, build id) from DeviceInfo (0x0003).
    pub fn firmware(&mut self) -> Result<Vec<(u8, String, String, u16)>, HidError> {
        let n = self.call(0x0003, 0, &[])?[0] as usize;
        let mut out = Vec::new();
        for i in 0..n {
            let r = self.call(0x0003, 1, &[i as u8])?;
            let kind = r[0] & 0x0F;
            let name = String::from_utf8_lossy(&r[1..4])
                .trim_matches('\0')
                .to_string();
            let ver = format!("{:02X}.{:02X}", r[4], r[5]);
            let build = u16::from_be_bytes([r[6], r[7]]);
            out.push((kind, name, ver, build));
        }
        Ok(out)
    }

    /// (percentage, wear/level byte, status word). BatteryStatusUnified (0x1004) when present,
    /// otherwise the older BatteryStatus (0x1000). The status word names what the device says,
    /// not a translation of it.
    pub fn battery(&mut self) -> Result<(u8, u8, String), HidError> {
        if self.has(0x1004) {
            let r = self.call(0x1004, 1, &[])?;
            let st = match r[2] {
                0 => "discharging",
                1 => "recharging",
                2 => "charge-in-final",
                3 => "charge-complete",
                4 => "recharging-below-optimal",
                5 => "too-hot",
                6 => "error",
                x => return Ok((r[0], r[1], format!("unknown({x})"))),
            };
            return Ok((r[0], r[1], st.to_string()));
        }
        if self.has(0x1000) {
            let r = self.call(0x1000, 0, &[])?;
            let st = match r[2] {
                0x00 => "battery-good",
                0x01 => "battery-low",
                0x02 => "battery-critical",
                0x03 => "battery-finish",
                0x04 => "battery-terminating",
                0x05 => "rechargeable-battery",
                0x06 => "rechargeable-battery-low",
                0x07 => "thermal-error",
                0x08 => "charging",
                0x09 => "slow-recharge",
                0x0A => "fast-recharge",
                0x0B => "slow-recharge-almost-full",
                0x0C => "fast-recharge-almost-full",
                0x0D => "slow-recharge-complete",
                0x0E => "fast-recharge-complete",
                0x0F => "rechargeable-pair",
                x => return Ok((r[0], r[1], format!("unknown({x})"))),
            };
            return Ok((r[0], r[1], st.to_string()));
        }
        Err(HidError::Unsupported(0x1000))
    }

    // ---- DPI (0x2201 AdjustableDpi; 0x2202 extendedAdjustableDpi on 2025 devices) ----
    //
    // The PRO X2 SUPERSTRIKE dropped 0x2201 and answers 0x2202 instead, where X and Y are
    // separate numbers and the settable values arrive as a paged big-endian stream. Both
    // paths live here so `dpi get|list|set` means the same thing on either generation.

    /// 0x2202 GetSensorDpiParameters (function 5): reply byte 0 echoes the sensor index, then
    /// big-endian u16 pairs - current X, default X, current Y, default Y - and LOD at byte 9.
    /// A short reply is an error: half a parameter set must not be reported as a DPI.
    fn ext_dpi_params(&mut self) -> Result<Vec<u8>, HidError> {
        let r = self.call(0x2202, 5, &[0, 0, 0])?;
        if r.len() < 10 {
            return Err(HidError::Short("GetSensorDpiParameters"));
        }
        Ok(r)
    }

    /// 0x2202 GetSensorCapabilities (function 1): reply byte 1 counts per-profile DPI levels,
    /// byte 2 holds the capability bits - 0 = a separate Y value, 1 = LOD, 2 = calibration,
    /// 3 = a per-profile DPI list.
    fn ext_dpi_caps(&mut self) -> Result<u8, HidError> {
        Ok(self
            .call(0x2202, 1, &[0, 0, 0])?
            .get(2)
            .copied()
            .unwrap_or(0))
    }

    /// Returns (current, profile-default) DPI values; the default is 0 when the device does
    /// not name one.
    pub fn dpi_get(&mut self) -> Result<(u16, u16), HidError> {
        if self.has(0x2201) {
            // GetDPI (0x2201 function 2) for shift index 0: current at 1..2, default at 3..4.
            let r = self.call(0x2201, 2, &[0])?;
            return Ok((
                u16::from_be_bytes([r[1], r[2]]),
                u16::from_be_bytes([r[3], r[4]]),
            ));
        }
        let r = self.ext_dpi_params()?;
        Ok((
            u16::from_be_bytes([r[1], r[2]]),
            u16::from_be_bytes([r[3], r[4]]),
        ))
    }

    pub fn dpi_set(&mut self, dpi: u16) -> Result<(), HidError> {
        if self.has(0x2201) {
            // SetDPI (0x2201 function 3) for shift index 0. Not every value is accepted;
            // `dpi_list` lists what the device offers.
            self.call(
                0x2201,
                3,
                &[0u8]
                    .iter()
                    .cloned()
                    .chain(dpi.to_be_bytes().into_iter())
                    .collect::<Vec<u8>>(),
            )?;
            return Ok(());
        }
        // SetSensorDpiParameters (0x2202 function 6). Y is written only when the sensor has a
        // separate Y capability and LOD is written back unchanged, so a DPI change cannot
        // silently move the lift-off distance.
        let caps = self.ext_dpi_caps()?;
        let y = if caps & 0x01 != 0 { dpi } else { 0 };
        let lod = if caps & 0x02 != 0 {
            self.ext_dpi_params()?.get(9).copied().unwrap_or(0)
        } else {
            0
        };
        let mut p = vec![0u8];
        p.extend_from_slice(&dpi.to_be_bytes());
        p.extend_from_slice(&y.to_be_bytes());
        p.push(lod);
        p.extend_from_slice(&[0, 0, 0]);
        self.call(0x2202, 6, &p)?;
        Ok(())
    }

    /// Full set of settable DPI values (expands range/step markers).
    pub fn dpi_list(&mut self) -> Result<Vec<u32>, HidError> {
        if self.has(0x2201) {
            let r = self.call(0x2201, 1, &[0])?;
            let vals: Vec<u16> = (0..7)
                .map(|i| u16::from_be_bytes([r[1 + 2 * i], r[2 + 2 * i]]))
                .collect();
            return Ok(expand_dpi_words(&vals));
        }
        if self.has(0x2202) {
            let vals = self.ext_dpi_range_words()?;
            return Ok(expand_dpi_words(&vals));
        }
        Err(HidError::Unsupported(0x2201))
    }

    /// 0x2202 GetSensorDpiRanges (function 2): the stream is 13 payload bytes per page and a
    /// u16 may straddle a page boundary, so the pages are concatenated before they are read
    /// as words. 0x0000 ends the stream.
    fn ext_dpi_range_words(&mut self) -> Result<Vec<u16>, HidError> {
        let mut bytes: Vec<u8> = Vec::new();
        for page in 0..16u8 {
            let r = self.call(0x2202, 2, &[0, 0, page])?;
            if r.len() < 16 {
                return Err(HidError::Short("GetSensorDpiRanges"));
            }
            bytes.extend_from_slice(&r[3..16]);
            if (0..bytes.len() / 2).any(|i| bytes[2 * i] == 0 && bytes[2 * i + 1] == 0) {
                break;
            }
        }
        Ok(bytes
            .chunks_exact(2)
            .map(|w| u16::from_be_bytes([w[0], w[1]]))
            .collect())
    }

    // ---- Report rate (0x8060; 0x8061 extendedAdjustableReportRate on 2025 devices) ----

    /// 0x8061 answers per connection: 0 = wired over USB, 1 = 2.4G gaming wireless. A device
    /// that answered in a receiver slot (`probe_index` picked 1..=6) is on the wireless link.
    fn ext_conn(&self) -> u8 {
        if (1..=6).contains(&self.idx) {
            1
        } else {
            0
        }
    }

    pub fn rate_list(&mut self) -> Result<Vec<u16>, HidError> {
        if self.has(0x8060) {
            let mask = self.call(0x8060, 0, &[])?[0];
            return Ok((1..=8u16)
                .filter(|ms| mask & (1 << (ms - 1)) != 0)
                .map(|ms| 1000 / ms)
                .collect());
        }
        if self.has(0x8061) {
            // function 1 = the list in use right now, function 0 = what the current
            // connection is capable of. The rate value sits in reply byte 1.
            let mut mask = 0u8;
            for (func, p0) in [(1u8, 0u8), (0, self.ext_conn())] {
                if let Ok(r) = self.call(0x8061, func, &[p0, 0, 0]) {
                    mask = r.get(1).copied().unwrap_or(0);
                    if mask != 0 {
                        break;
                    }
                }
            }
            if mask == 0 {
                return Err(HidError::Short("GetReportRateList"));
            }
            return Ok(extended_rates(mask));
        }
        Err(HidError::Unsupported(0x8060))
    }

    /// Current report rate in Hz (0x8060 function 1 answers milliseconds, 0x8061 function 2
    /// answers an index into `EXT_RATES`).
    pub fn rate_hz(&mut self) -> Result<u16, HidError> {
        if self.has(0x8060) {
            let ms = self.call(0x8060, 1, &[])?[0];
            if ms == 0 {
                return Err(HidError::Short("GetReportRate"));
            }
            return Ok(1000 / ms as u16);
        }
        let r = self.call(0x8061, 2, &[self.ext_conn(), 0, 0])?;
        extended_rate_by_index(r.first().copied().unwrap_or(0xFF))
            .ok_or(HidError::Short("GetReportRate"))
    }

    pub fn rate_set_hz(&mut self, hz: u16) -> Result<(), HidError> {
        if self.has(0x8060) {
            if hz == 0 || 1000 % hz != 0 {
                return Err(HidError::Unsupported(0x8060));
            }
            self.call(0x8060, 2, &[(1000 / hz) as u8])?;
            return Ok(());
        }
        let index = extended_index_of(hz).ok_or(HidError::Unsupported(0x8061))?;
        self.call(0x8061, 3, &[index, 0, 0])?;
        Ok(())
    }

    // ---- Onboard profiles (0x8100), read side ----
    /// Onboard Profiles (0x8100) GetInfo: memory model, profile format, macro format, profile
    /// count, out-of-band count, button count, sector count, sector size.
    pub fn profiles_info(&mut self) -> Result<(u8, u8, u8, u8, u8, u8, u8, u16), HidError> {
        let r = self.call(0x8100, 0, &[])?;
        Ok((
            r[0],
            r[1],
            r[2],
            r[3],
            r[4],
            r[5],
            r[6],
            u16::from_be_bytes([r[7], r[8]]),
        ))
    }

    /// Which side decides the active profile: 1 = on-board, 2 = software (0x8100 GetMode).
    pub fn profiles_mode(&mut self) -> Result<u8, HidError> {
        Ok(self.call(0x8100, 2, &[])?[0])
    }

    /// Sector of the profile the device is using right now (0x8100 GetCurrentProfile).
    pub fn active_sector(&mut self) -> Result<u16, HidError> {
        let r = self.call(0x8100, 4, &[])?;
        Ok(u16::from_be_bytes([r[0], r[1]]))
    }

    /// Read 16 bytes of profile memory (0x8100 MemoryRead). A short reply is an error, not a
    /// zero-padded read: a silently truncated sector would corrupt a later write.
    pub fn mem_read(&mut self, sector: u16, offset: u16) -> Result<Vec<u8>, HidError> {
        let r = self.call(
            0x8100,
            5,
            &[sector.to_be_bytes().to_vec(), offset.to_be_bytes().to_vec()].concat(),
        )?;
        if r.len() < 16 {
            return Err(HidError::Short("MemoryRead"));
        }
        Ok(r[..16].to_vec())
    }

    /// Read a whole sector 16 bytes at a time; the last request re-reads an aligned chunk so the
    /// tail lands on an exact boundary.
    pub fn dump_sector(&mut self, sector: u16, size: u16) -> Result<Vec<u8>, HidError> {
        let size = size as usize;
        let mut buf = Vec::new();
        let mut off = 0usize;
        while off < size {
            let o = off.min(size.saturating_sub(16)) as u16;
            let chunk = self.mem_read(sector, o)?;
            buf.extend_from_slice(&chunk[off - o as usize..]);
            off += 16;
        }
        buf.truncate(size);
        Ok(buf)
    }

    // ---- Onboard profiles (0x8100), write side ----
    //
    // Wire formats follow the published protocol notes used by community
    // implementations: a sector write is BeginWrite(fn6: sector/offset/length
    // as u16 BE) -> WriteData(fn7: 16-byte chunks, position implied) ->
    // EndWrite(fn8, short request).

    /// Short (7-byte) request for functions proven to be sent short.
    pub fn request_short(
        &mut self,
        fidx: u8,
        func: u8,
        params: [u8; 3],
    ) -> Result<[u8; 3], HidError> {
        let fb = (func << 4) | SW_ID;
        let frame = [SHORT, self.idx, fidx, fb, params[0], params[1], params[2]];
        self.w
            .write_all(&frame)
            .map_err(|e| HidError::Io(e.to_string()))?;
        let end = Instant::now() + Duration::from_millis(900);
        loop {
            if let Some(pos) = self
                .pending
                .iter()
                .position(|f| f.len() >= 6 && f[1] == self.idx && f[2] == 0xFF && f[4] == fb)
            {
                let f = self.pending.remove(pos);
                return Err(HidError::Proto(f[5]));
            }
            if let Some(pos) = self
                .pending
                .iter()
                .position(|f| f.len() >= 4 && f[1] == self.idx && f[2] == fidx && f[3] == fb)
            {
                let f = self.pending.remove(pos);
                let out = [f[4], f[5], f[6]];
                return Ok(out);
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(HidError::Timeout);
            }
            match self.rx.recv_timeout(left) {
                Ok(f) => self.keep(normalize(f)),
                Err(RecvTimeoutError::Timeout) => return Err(HidError::Timeout),
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(HidError::Io(
                        t("device connection dropped", "デバイスとの接続が切れました").into(),
                    ))
                }
            }
        }
    }

    /// Switch the active profile with MemoryChange (0x8100 function 3, short report).
    pub fn set_active_profile(&mut self, index: u8) -> Result<(), HidError> {
        let i = self
            .feature_index(0x8100)?
            .ok_or(HidError::Unsupported(0x8100))?;
        self.request_short(i, 3, [0, index + 1, 0])?;
        Ok(())
    }

    /// Live DPI shift index (0-based) — fn 0x0B read / 0x0C write.
    pub fn get_dpi_index(&mut self) -> Result<u8, HidError> {
        let i = self
            .feature_index(0x8100)?
            .ok_or(HidError::Unsupported(0x8100))?;
        Ok(self.request_short(i, 11, [0, 0, 0])?[0])
    }

    /// Switch the live DPI shift index (0x8100 function 12, short report).
    pub fn set_dpi_index(&mut self, idx: u8) -> Result<(), HidError> {
        let i = self
            .feature_index(0x8100)?
            .ok_or(HidError::Unsupported(0x8100))?;
        self.request_short(i, 12, [idx, 0, 0])?;
        Ok(())
    }

    /// Write a complete profile sector (CRC must already be correct in data).
    pub fn mem_write_sector(&mut self, sector: u16, data: &[u8]) -> Result<(), HidError> {
        let i = self
            .feature_index(0x8100)?
            .ok_or(HidError::Unsupported(0x8100))?;
        let len = data.len() as u16;
        let mut p = Vec::with_capacity(6);
        p.extend_from_slice(&sector.to_be_bytes());
        p.extend_from_slice(&0u16.to_be_bytes());
        p.extend_from_slice(&len.to_be_bytes());
        self.request(i, 6, &p, Duration::from_millis(1500))?;
        let mut off = 0usize;
        while off < data.len() {
            let mut chunk = [0u8; 16];
            let n = 16.min(data.len() - off);
            chunk[..n].copy_from_slice(&data[off..off + n]);
            // last partial block is padded with 0xFF by callers when needed
            self.request(i, 7, &chunk, Duration::from_millis(1500))?;
            off += 16;
        }
        let i = self
            .feature_index(0x8100)?
            .ok_or(HidError::Unsupported(0x8100))?;
        self.request_short(i, 8, [0, 0, 0])?;
        Ok(())
    }
}

/// CRC-16/CCITT-FALSE (poly 0x1021, init 0xFFFF, no reflection), as used in
/// the trailing two bytes of an onboard profile sector.
pub fn crc_ccitt_false(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// The order 0x8061 uses for both its capability bits and its rate values.
const EXT_RATES: [u16; 7] = [125, 250, 500, 1000, 2000, 4000, 8000];

/// Rates named by a 0x8061 capability bitmap (reply byte 1, bits 0-6), ascending.
fn extended_rates(mask: u8) -> Vec<u16> {
    EXT_RATES
        .iter()
        .cloned()
        .enumerate()
        .filter(|(i, _)| mask & (1 << *i) != 0)
        .map(|(_, hz)| hz)
        .collect()
}

/// Rate behind a 0x8061 value byte.
fn extended_rate_by_index(i: u8) -> Option<u16> {
    EXT_RATES.get(i as usize).copied()
}

/// The 0x8061 value byte for a rate, if that feature can name it at all.
fn extended_index_of(hz: u16) -> Option<u8> {
    EXT_RATES.iter().position(|r| *r == hz).map(|i| i as u8)
}

/// Expand a DPI word stream the way both features describe it: plain values as they come,
/// a word with its top three bits set is a step for the range that follows it (lower
/// eleven bits = step), and 0x0000 ends the stream.
fn expand_dpi_words(words: &[u16]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    let mut i = 0usize;
    while i < words.len() && words[i] != 0 {
        let v = words[i];
        if v >> 13 == 0b111 {
            let step = (v & 0x1FFF) as u32;
            let lo = match out.last() {
                Some(v) => *v,
                None => break,
            };
            let hi = *words.get(i + 1).unwrap_or(&0) as u32;
            if step > 0 {
                let mut x = lo + step;
                while x <= hi {
                    out.push(x);
                    x += step;
                }
            }
            i += 2;
            continue;
        }
        out.push(v as u32);
        i += 1;
    }
    out
}

/// Open one node + spawn the reader thread (channel form shared by the
/// protocol layer on both OSes).
#[cfg(unix)]
fn platform_open(path: &str) -> Result<(File, Receiver<Vec<u8>>), HidError> {
    let w = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| HidError::Io(format!("{path}: {e}")))?;
    let mut r = w.try_clone().map_err(|e| HidError::Io(e.to_string()))?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut buf = [0u8; 128];
        loop {
            match r.read(&mut buf) {
                Ok(n) if n > 0 => {
                    if tx.send(buf[..n].to_vec()).is_err() {
                        break;
                    }
                }
                Ok(_) => break,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
    });
    Ok((w, rx))
}

#[cfg(windows)]
fn platform_open(path: &str) -> Result<(win::HidHandle, Receiver<Vec<u8>>), HidError> {
    win::open(path).map_err(|e| HidError::Io(format!("{path}: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_errors_are_named() {
        // The names come from the public protocol's error table; a code outside
        // it still has to render without panicking.
        for (code, name) in [
            (0x02u8, "InvalidArgument"),
            (0x05, "LogitechInternal"),
            (0x07, "InvalidFunctionId"),
            (0x09, "Unsupported"),
        ] {
            assert_eq!(error_name(code), name);
            let shown = HidError::Proto(code).to_string();
            assert!(shown.contains(name));
            // the number has to stay readable next to the name
            assert!(shown.contains(&format!("0x{code:02X}")));
        }
        assert_eq!(error_name(0xFE), "UnknownCode");
    }

    #[test]
    fn receivers_are_recognised() {
        // both receivers on the test desk, plus older ones
        for pid in [0xC531u32, 0xC539, 0xC547, 0xC548, 0xC54D] {
            assert!(is_receiver_pid(pid), "{pid:04X}");
        }
        // mice are not receivers
        for pid in [0x4093u32, 0x40BD, 0xC094, 0xC08B] {
            assert!(!is_receiver_pid(pid), "{pid:04X}");
        }
    }

    #[test]
    fn hidpp_descriptor_fingerprint() {
        // plain mouse collection: no vendor page, no 0x10/0x11
        let plain = [0x05u8, 0x01, 0x09, 0x02, 0x85, 0x01, 0x15, 0x00, 0x25, 0x03];
        assert!(!descriptor_is_hidpp(&plain));
        // vendor usage page 0xff00 + both report ids
        let mut v = plain.to_vec();
        v.extend_from_slice(&[0x06, 0x00, 0xff, 0x85, 0x10, 0x85, 0x11]);
        assert!(descriptor_is_hidpp(&v));
        // page present but only one report id: not enough
        let mut half = plain.to_vec();
        half.extend_from_slice(&[0x06, 0x00, 0xff, 0x85, 0x10]);
        assert!(!descriptor_is_hidpp(&half));
    }

    #[test]
    fn normalize_prepends_long_id_when_stripped() {
        assert_eq!(normalize(vec![0x11, 1, 2]), vec![0x11, 1, 2]);
        assert_eq!(normalize(vec![1, 2]), vec![0x11, 1, 2]);
        assert_eq!(normalize(vec![]), Vec::<u8>::new());
    }

    #[test]
    fn extended_report_rates_follow_the_documented_order() {
        assert_eq!(extended_rates(0b0000_0001), vec![125]);
        assert_eq!(
            extended_rates(0b0111_1111),
            vec![125, 250, 500, 1000, 2000, 4000, 8000]
        );
        // bit 7 is unassigned and must not turn into a rate
        assert_eq!(extended_rates(0b1000_0001), vec![125]);
        assert_eq!(extended_rate_by_index(6), Some(8000));
        assert_eq!(extended_rate_by_index(7), None);
        assert_eq!(extended_index_of(4000), Some(5));
        assert_eq!(extended_index_of(600), None);
    }

    #[test]
    fn dpi_word_lists_expand_steps_and_stop_at_zero() {
        // plain values, then a range written as low, step marker, high
        let words = [50u16, 100, 0xE00A, 150, 0x0000, 400];
        assert_eq!(
            expand_dpi_words(&words),
            vec![50, 100, 110, 120, 130, 140, 150]
        );
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "needs the real device awake; run: cargo test dump_raw -- --ignored --nocapture"]
    fn dump_raw_frames_debug() {
        // manual probe: print exact frame bytes for ping + GetDeviceName
        let nodes = find_nodes();
        let mut opened = None;
        for n in &nodes {
            let mut h = match Hidpp::open(&n.path) {
                Ok(h) => h,
                Err(e) => {
                    println!("skip open {}: {}", n.path, e);
                    continue;
                }
            };
            h.idx = 1;
            match h.request(0x00, 1, &[0x00, 0x00, 0x5A], Duration::from_millis(1500)) {
                Ok(r) => {
                    println!("using {} ping body {:02X?} len={}", n.path, r, r.len());
                    opened = Some(h);
                    break;
                }
                Err(e) => println!("skip ping {}: {}", n.path, e),
            }
        }
        let mut h = opened.expect("no answering node");
        let r = h
            .request(0x00, 0, &[0x00, 0x00, 0x00], Duration::from_millis(2000))
            .unwrap();
        println!("devname body {:02X?} len={}", r, r.len());
    }

    #[cfg(windows)]
    #[test]
    fn vid_pid_from_interface_path() {
        let p = r"\\?\hid#vid_046d&pid_c547&mi_02&col01#7&1a2b3c4d&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        assert_eq!(parse_vid_pid_path(p), Some((0x046D, 0xC547)));
        let up =
            r"\\?\HID#VID_046D&PID_C094#8&8f2e1d&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        assert_eq!(parse_vid_pid_path(up), Some((0x046D, 0xC094)));
        assert_eq!(parse_vid_pid_path(r"\\?\hid#windows-hyperv"), None);
        assert_eq!(parse_vid_pid_path(r"\\?\hid#vid_046d&pid_zzzz#1"), None);
    }
}
