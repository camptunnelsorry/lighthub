//! Minimal HID++ 2.0 client. Linux: /dev/hidraw. Windows: SetupAPI + HID API
//! through self-declared FFI. Zero dependencies (std only).
//!
//! Protocol knowledge comes from the public HID++ 2.0 draft specification and
//! community documentation; this is an independent implementation, not derived
//! from any Logitech binary or source.

use crate::lang::t;
use std::collections::BTreeMap;
#[cfg(unix)]
use std::fs::File;
#[cfg(unix)]
use std::io::{self, Read, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
#[cfg(unix)]
use std::thread;
use std::time::{Duration, Instant};

pub const SHORT: u8 = 0x10;
pub const LONG: u8 = 0x11;
pub const SW_ID: u8 = 0x07;

#[derive(Debug)]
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
            HidError::Proto(c) => write!(f, "HID++ error 0x{c:02X}"),
            HidError::NoNode => write!(f, "{}", t("no hidraw node found", "hidrawノードが見つかりません")),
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
                write!(f, "{what}: {}", t("short response from device (just waking up? run again)", "デバイスからの応答が短い（起動直後？もう一度実行）"))
            }
        }
    }
}

pub struct Node {
    pub path: String,
    pub pid: u32,
    pub hidpp: bool,
    #[allow(dead_code)]
    pub name: String,
}

/// Scan for Logitech nodes that expose HID++ report ids 0x10/0x11.
/// Linux: /sys/class/hidraw. Windows: SetupAPI device interfaces.
pub fn find_nodes() -> Vec<Node> {
    let mut out = collect_nodes();
    // Prefer the unified receiver node (we address the mouse by index there).
    out.sort_by_key(|n| !(n.hidpp && n.pid == 0xC547));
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
    let Ok(rd) = std::fs::read_dir("/sys/class/hidraw") else { return out };
    let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let Some(hidraw) = p.file_name().map(|s| s.to_string_lossy().into_owned()) else { continue };
        let Ok(uev) = std::fs::read_to_string(p.join("device/uevent")) else { continue };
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
        out.push(Node { path: format!("/dev/{hidraw}"), pid, hidpp, name });
    }
    out
}

#[cfg(windows)]
mod win {
    //! Windows I/O layer: SetupAPI + HID API through self-declared
    //! `extern "system"` signatures only (no dependency crates).

    use super::{descriptor_is_hidpp, mpsc, parse_vid_pid_path, Node};
    use std::ffi::OsStr;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::thread;

    type HANDLE = *mut u8;
    type DWORD = u32;
    type BOOL = i32;
    const INVALID_HANDLE: HANDLE = -1isize as HANDLE;
    const DIGCF_PRESENT: DWORD = 0x0000_0002;
    const DIGCF_DEVICEINTERFACE: DWORD = 0x0000_0010;
    const GENERIC_READ: DWORD = 0x8000_0000;
    const GENERIC_WRITE: DWORD = 0x4000_0000;
    const SHARE_RW: DWORD = 0x0000_0003; // FILE_SHARE_READ | FILE_SHARE_WRITE
    const OPEN_EXISTING: DWORD = 3;
    const FLAG_OVERLAPPED: DWORD = 0x4000_0000;
    const ERROR_IO_PENDING: DWORD = 997;
    const INFINITE: u32 = 0xFFFF_FFFF;
    // SP_DEVICE_INTERFACE_DETAIL_DATA_W.cbSize as SetupAPI expects it.
    const DIDD_CB: DWORD = if cfg!(target_pointer_width = "64") { 8 } else { 6 };

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct Guid {
        d1: u32,
        d2: u16,
        d3: u16,
        d4: [u8; 8],
    }

    #[repr(C)]
    struct IfaceData {
        cb_size: DWORD,
        class_guid: Guid,
        flags: DWORD,
        reserved: *mut u8,
    }

    #[repr(C)]
    struct HidAttrs {
        size: DWORD,
        vendor_id: u16,
        product_id: u16,
        version: u16,
    }

    #[repr(C)]
    struct Overlapped {
        internal: usize,
        internal_high: usize,
        offset: u32,
        offset_high: u32,
        h_event: HANDLE,
    }

    #[link(name = "setupapi")]
    extern "system" {
        fn SetupDiGetClassDevsW(class: *const Guid, enum_: *const u16, hwnd: HANDLE, flags: DWORD) -> HANDLE;
        fn SetupDiEnumDeviceInterfaces(
            hdev: HANDLE,
            devinfo: *mut u8,
            class: *const Guid,
            idx: DWORD,
            out: *mut IfaceData,
        ) -> BOOL;
        fn SetupDiGetDeviceInterfaceDetailW(
            hdev: HANDLE,
            ifd: *const IfaceData,
            detail: *mut u8,
            size: DWORD,
            required: *mut DWORD,
            devinfo: *mut u8,
        ) -> BOOL;
        fn SetupDiDestroyDeviceInfoList(hdev: HANDLE) -> BOOL;
    }

    #[link(name = "hid")]
    extern "system" {
        fn HidD_GetHidGuid(guid: *mut Guid);
        fn HidD_GetAttributes(h: HANDLE, attrs: *mut HidAttrs) -> BOOL;
        fn HidD_GetPhysicalDescriptor(h: HANDLE, buf: *mut u8, len: DWORD) -> BOOL;
    }

    extern "system" {
        fn CreateFileW(
            name: *const u16,
            access: DWORD,
            share: DWORD,
            sa: *mut u8,
            disp: DWORD,
            flags: DWORD,
            tmpl: HANDLE,
        ) -> HANDLE;
        fn ReadFile(h: HANDLE, buf: *mut u8, n: DWORD, got: *mut DWORD, ov: *mut Overlapped) -> BOOL;
        fn WriteFile(h: HANDLE, buf: *const u8, n: DWORD, put: *mut DWORD, ov: *mut Overlapped) -> BOOL;
        fn CancelIoEx(h: HANDLE, ov: *const Overlapped) -> BOOL;
        fn CloseHandle(h: HANDLE) -> BOOL;
        fn GetLastError() -> DWORD;
        fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
        fn CreateEventW(sa: *mut u8, manual: BOOL, initial: BOOL, name: *const u16) -> HANDLE;
        fn GetOverlappedResult(h: HANDLE, ov: *const Overlapped, got: *mut DWORD, wait: BOOL) -> BOOL;
    }

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    struct Raw(HANDLE);
    unsafe impl Send for Raw {}

    impl Raw {
        // Accessor so the reader closure captures the whole wrapper (Send)
        // instead of disjoint-capturing the raw pointer field.
        fn p(&self) -> HANDLE {
            self.0
        }
    }

    /// Open handle. Drop cancels pending I/O first so the reader thread that
    /// blocks in ReadFile is guaranteed to return when the Hidpp is dropped.
    pub struct HidHandle {
        h: HANDLE,
    }

    impl Default for HidHandle {
        fn default() -> Self {
            Self { h: std::ptr::null_mut() }
        }
    }

    unsafe impl Send for HidHandle {}

    fn create(path: &str) -> io::Result<HidHandle> {
        let w = wide(path);
        let h = unsafe {
            CreateFileW(
                w.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                SHARE_RW,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                FLAG_OVERLAPPED,
                std::ptr::null_mut(),
            )
        };
        if h == INVALID_HANDLE {
            Err(io::Error::last_os_error())
        } else {
            Ok(HidHandle { h })
        }
    }

    impl HidHandle {
        /// Overlapped write with a bounded wait; errors out instead of hanging.
        pub fn write_all(&self, b: &[u8]) -> io::Result<()> {
            if self.h.is_null() || self.h == INVALID_HANDLE {
                return Err(io::Error::from_raw_os_error(6)); // ERROR_INVALID_HANDLE
            }
            let ev = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) };
            if ev.is_null() {
                return Err(io::Error::last_os_error());
            }
            let mut ov = Overlapped { internal: 0, internal_high: 0, offset: 0, offset_high: 0, h_event: ev };
            let mut put: DWORD = 0;
            let ok = unsafe { WriteFile(self.h, b.as_ptr(), b.len() as DWORD, &mut put, &mut ov) };
            let res = if ok != 0 {
                Ok(())
            } else if unsafe { GetLastError() } == ERROR_IO_PENDING {
                unsafe { WaitForSingleObject(ev, 2000) };
                if unsafe { GetOverlappedResult(self.h, &ov, &mut put, 0) } != 0 {
                    Ok(())
                } else {
                    // reap the pending write so it can't outlive this stack frame
                    unsafe {
                        CancelIoEx(self.h, &ov);
                        GetOverlappedResult(self.h, &ov, &mut put, 1);
                    }
                    Err(io::Error::last_os_error())
                }
            } else {
                Err(io::Error::last_os_error())
            };
            unsafe { CloseHandle(ev) };
            res?;
            if (put as usize) < b.len() {
                return Err(io::Error::new(io::ErrorKind::WriteZero, "write short"));
            }
            Ok(())
        }
    }

    impl Drop for HidHandle {
        fn drop(&mut self) {
            if !self.h.is_null() && self.h != INVALID_HANDLE {
                unsafe {
                    CancelIoEx(self.h, std::ptr::null());
                    CloseHandle(self.h);
                }
            }
        }
    }

    /// Walk the HID-class device interfaces. Logitech (0x046D) only; the hidpp
    /// flag comes from the per-collection physical report descriptor, same
    /// fingerprint as Linux. Paths containing "lghubdevice" are the virtual
    /// mouse/keyboard emulated by another application; never talk to those.
    pub fn collect_nodes() -> Vec<Node> {
        let mut out: Vec<Node> = Vec::new();
        let mut guid = Guid::default();
        unsafe { HidD_GetHidGuid(&mut guid) };
        let hdev = unsafe {
            SetupDiGetClassDevsW(
                &guid,
                std::ptr::null(),
                std::ptr::null_mut(),
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            )
        };
        if hdev == INVALID_HANDLE {
            return out;
        }
        let mut idx: DWORD = 0;
        loop {
            let mut ifd = IfaceData {
                cb_size: std::mem::size_of::<IfaceData>() as DWORD,
                class_guid: Guid::default(),
                flags: 0,
                reserved: std::ptr::null_mut(),
            };
            if unsafe { SetupDiEnumDeviceInterfaces(hdev, std::ptr::null_mut(), &guid, idx, &mut ifd) } == 0 {
                break;
            }
            idx += 1;
            let mut req: DWORD = 0;
            unsafe {
                SetupDiGetDeviceInterfaceDetailW(hdev, &ifd, std::ptr::null_mut(), 0, &mut req, std::ptr::null_mut())
            };
            if req < 6 {
                continue;
            }
            let mut buf = vec![0u8; req as usize];
            unsafe { (buf.as_mut_ptr() as *mut DWORD).write(DIDD_CB) };
            if unsafe {
                SetupDiGetDeviceInterfaceDetailW(hdev, &ifd, buf.as_mut_ptr(), req, &mut req, std::ptr::null_mut())
            } == 0
            {
                continue;
            }
            let wpath = buf[4..].as_ptr() as *const u16;
            let cap = (req as usize - 4) / 2;
            let mut len = 0usize;
            while len < cap && unsafe { *wpath.add(len) } != 0 {
                len += 1;
            }
            let units: Vec<u16> = unsafe { std::slice::from_raw_parts(wpath, len) }.to_vec();
            let path = String::from_utf16_lossy(&units);
            // Attributes from an opened handle are authoritative; fall back to
            // the path string when the interface can't be opened.
            let h = create(&path).ok();
            let (vid, pid) = match &h {
                Some(hh) => {
                    let mut at = HidAttrs {
                        size: std::mem::size_of::<HidAttrs>() as DWORD,
                        vendor_id: 0,
                        product_id: 0,
                        version: 0,
                    };
                    if unsafe { HidD_GetAttributes(hh.h, &mut at) } != 0 {
                        (at.vendor_id as u32, at.product_id as u32)
                    } else if let Some(v) = parse_vid_pid_path(&path) {
                        v
                    } else {
                        continue;
                    }
                }
                None => match parse_vid_pid_path(&path) {
                    Some(v) => v,
                    None => continue,
                },
            };
            if vid != 0x046D || path.to_ascii_lowercase().contains("lghubdevice") {
                continue;
            }
            // Same hidpp fingerprint as Linux; if the descriptor can't be read,
            // accept only the PIDs measured on real hardware (this receiver
            // and mouse), never a blanket true.
            let hidpp = match &h {
                Some(hh) => {
                    let mut dbuf = vec![0u8; 4096];
                    if unsafe { HidD_GetPhysicalDescriptor(hh.h, dbuf.as_mut_ptr(), dbuf.len() as DWORD) } != 0 {
                        descriptor_is_hidpp(&dbuf)
                    } else {
                        matches!(pid, 0xC547 | 0xC094)
                    }
                }
                None => matches!(pid, 0xC547 | 0xC094),
            };
            out.push(Node { name: path.clone(), path, pid, hidpp });
        }
        unsafe { SetupDiDestroyDeviceInfoList(hdev) };
        out
    }

    /// Same shape as the Linux reader: a dedicated thread blocks in ReadFile
    /// (INFINITE) while the protocol layer keeps its channel + recv_timeout;
    /// CancelIoEx + CloseHandle on drop unblocks the pending read.
    pub fn open(path: &str) -> io::Result<(HidHandle, mpsc::Receiver<Vec<u8>>)> {
        let h = create(path)?;
        let raw = Raw(h.h);
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut buf = [0u8; 128];
            loop {
                let ev = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) };
                if ev.is_null() {
                    break;
                }
                let mut ov = Overlapped { internal: 0, internal_high: 0, offset: 0, offset_high: 0, h_event: ev };
                let mut got: DWORD = 0;
                let ok = unsafe { ReadFile(raw.p(), buf.as_mut_ptr(), 128, &mut got, &mut ov) };
                let n = if ok != 0 {
                    got
                } else if unsafe { GetLastError() } == ERROR_IO_PENDING {
                    unsafe { WaitForSingleObject(ev, INFINITE) };
                    if unsafe { GetOverlappedResult(raw.p(), &ov, &mut got, 0) } == 0 {
                        // device removed, or handle closed when the Hidpp dropped
                        unsafe { CloseHandle(ev) };
                        break;
                    }
                    got
                } else {
                    unsafe { CloseHandle(ev) };
                    break;
                };
                unsafe { CloseHandle(ev) };
                if n > 0 {
                    if std::env::var_os("LIGHTHUB_DEBUG_FRAMES").is_some() {
                        eprintln!("rx {:02X?}", &buf[..n as usize]);
                    }
                    if tx.send(buf[..n as usize].to_vec()).is_err() {
                        break;
                    }
                }
            }
        });
        Ok((h, rx))
    }
}

#[cfg(windows)]
fn collect_nodes() -> Vec<Node> {
    win::collect_nodes()
}

pub struct Hidpp {
    #[cfg(unix)]
    w: File,
    #[cfg(windows)]
    w: win::HidHandle,
    rx: Receiver<Vec<u8>>,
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
    pub fn open(path: &str) -> Result<Hidpp, HidError> {
        let (w, rx) = platform_open(path)?;
        Ok(Hidpp { w, rx, idx: 0, fcache: BTreeMap::new(), pending: Vec::new(), notes: BTreeMap::new() })
    }

    fn keep(&mut self, f: Vec<u8>) {
        self.pending.push(f);
        if self.pending.len() > 256 {
            self.pending.remove(0);
        }
    }

    /// Long-report request; returns the raw 16-byte results area.
    pub fn request(&mut self, fidx: u8, func: u8, params: &[u8], timeout: Duration) -> Result<Vec<u8>, HidError> {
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
        self.w.write_all(&msg).map_err(|e| HidError::Io(e.to_string()))?;
        let end = Instant::now() + timeout;
        loop {
            // error frame for this exact request?
            if let Some(pos) = self.pending.iter().position(|f| {
                f.len() >= 6 && f[1] == self.idx && f[2] == 0xFF && f[4] == fb
            }) {
                let f = self.pending.remove(pos);
                return Err(HidError::Proto(f[5]));
            }
            // matching response?
            if let Some(pos) = self.pending.iter().position(|f| {
                f.len() >= 4 && f[1] == self.idx && f[2] == fidx && f[3] == fb
            }) {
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
                Err(RecvTimeoutError::Disconnected) => return Err(HidError::Io(t("device connection dropped", "デバイスとの接続が切れました").into())),
            }
        }
    }

    /// Find the device index that answers a ping (receiver slots are 1..=6; direct = 0/0xFF).
    pub fn probe_index(&mut self) -> Result<(), HidError> {
        for attempt in 0..3u64 {
            for idx in [1, 2, 3, 4, 5, 6, 0xFF, 0] {
                self.idx = idx;
                match self.request(0x00, 1, &[0x00, 0x00, 0x5A], Duration::from_millis(400 + 400 * attempt)) {
                    Ok(r) if r[2] == 0x5A => return Ok(()),
                    _ => continue,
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

    pub fn call(&mut self, fid: u16, func: u8, params: &[u8]) -> Result<Vec<u8>, HidError> {
        let i = self.feature_index(fid)?;
        match i {
            Some(i) => self.request(i, func, params, Duration::from_millis(900)),
            None => Err(HidError::Unsupported(fid)),
        }
    }

    pub fn protocol_version(&mut self) -> Result<(u8, u8), HidError> {
        let r = self.request(0x00, 1, &[0x00, 0x00, 0x11], Duration::from_millis(900))?;
        Ok((r[0], r[1]))
    }

    /// Enumerate the feature table: (runtime index, feature id, kind flags).
    pub fn feature_table(&mut self) -> Result<Vec<(u8, u16, u8)>, HidError> {
        let fs = self.feature_index(0x0001)?.ok_or(HidError::Unsupported(0x0001))?;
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
            let r = self.request(fi, 1, &[feat_index, k], Duration::from_millis(600)).ok()?;
            for b in &r[..r.len().min(4)] {
                if *b == 0 {
                    return Some(String::from_utf8_lossy(&s).into_owned());
                }
                s.push(*b);
            }
        }
        Some(String::from_utf8_lossy(&s).into_owned())
    }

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

    pub fn firmware(&mut self) -> Result<Vec<(u8, String, String, u16)>, HidError> {
        let n = self.call(0x0003, 0, &[])?[0] as usize;
        let mut out = Vec::new();
        for i in 0..n {
            let r = self.call(0x0003, 1, &[i as u8])?;
            let kind = r[0] & 0x0F;
            let name = String::from_utf8_lossy(&r[1..4]).trim_matches('\0').to_string();
            let ver = format!("{:02X}.{:02X}", r[4], r[5]);
            let build = u16::from_be_bytes([r[6], r[7]]);
            out.push((kind, name, ver, build));
        }
        Ok(out)
    }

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

    // ---- DPI (0x2201 AdjustableDpi) ----
    pub fn dpi_get(&mut self) -> Result<(u16, u16), HidError> {
        let r = self.call(0x2201, 2, &[0])?;
        Ok((u16::from_be_bytes([r[1], r[2]]), u16::from_be_bytes([r[3], r[4]])))
    }

    pub fn dpi_set(&mut self, dpi: u16) -> Result<(), HidError> {
        self.call(0x2201, 3, &[0u8].iter().cloned().chain(dpi.to_be_bytes().into_iter()).collect::<Vec<u8>>())?;
        Ok(())
    }

    /// Full set of settable DPI values (expands range/step markers).
    pub fn dpi_list(&mut self) -> Result<Vec<u32>, HidError> {
        let r = self.call(0x2201, 1, &[0])?;
        let vals: Vec<u16> = (0..7).map(|i| u16::from_be_bytes([r[1 + 2 * i], r[2 + 2 * i]])).collect();
        let mut out: Vec<u32> = Vec::new();
        let mut i = 0usize;
        while i < vals.len() && vals[i] != 0 {
            let v = vals[i];
            if v >> 13 == 0b111 {
                let step = (v & 0x1FFF) as u32;
                let lo = *out.last().ok_or(HidError::Unsupported(0x2201))? as u32;
                let hi = vals[i + 1] as u32;
                let mut x = lo + step;
                while x <= hi {
                    out.push(x);
                    x += step;
                }
                i += 2;
                continue;
            }
            out.push(v as u32);
            i += 1;
        }
        Ok(out)
    }

    // ---- Report rate (0x8060) ----
    pub fn rate_list(&mut self) -> Result<Vec<u16>, HidError> {
        let mask = self.call(0x8060, 0, &[])?[0];
        Ok((1..=8u16).filter(|ms| mask & (1 << (ms - 1)) != 0).map(|ms| 1000 / ms).collect())
    }

    pub fn rate_get_ms(&mut self) -> Result<u8, HidError> {
        Ok(self.call(0x8060, 1, &[])?[0])
    }

    pub fn rate_set_ms(&mut self, ms: u8) -> Result<(), HidError> {
        self.call(0x8060, 2, &[ms])?;
        Ok(())
    }

    // ---- Onboard profiles (0x8100), read side ----
    pub fn profiles_info(&mut self) -> Result<(u8, u8, u8, u8, u8, u8, u8, u16), HidError> {
        let r = self.call(0x8100, 0, &[])?;
        Ok((r[0], r[1], r[2], r[3], r[4], r[5], r[6], u16::from_be_bytes([r[7], r[8]])))
    }

    pub fn profiles_mode(&mut self) -> Result<u8, HidError> {
        Ok(self.call(0x8100, 2, &[])?[0])
    }

    pub fn active_sector(&mut self) -> Result<u16, HidError> {
        let r = self.call(0x8100, 4, &[])?;
        Ok(u16::from_be_bytes([r[0], r[1]]))
    }

    pub fn mem_read(&mut self, sector: u16, offset: u16) -> Result<Vec<u8>, HidError> {
        let r = self.call(0x8100, 5, &[sector.to_be_bytes().to_vec(), offset.to_be_bytes().to_vec()].concat())?;
        if r.len() < 16 {
            return Err(HidError::Short("MemoryRead"));
        }
        Ok(r[..16].to_vec())
    }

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
        self.w.write_all(&frame).map_err(|e| HidError::Io(e.to_string()))?;
        let end = Instant::now() + Duration::from_millis(900);
        loop {
            if let Some(pos) = self.pending.iter().position(|f| {
                f.len() >= 6 && f[1] == self.idx && f[2] == 0xFF && f[4] == fb
            }) {
                let f = self.pending.remove(pos);
                return Err(HidError::Proto(f[5]));
            }
            if let Some(pos) = self.pending.iter().position(|f| {
                f.len() >= 4 && f[1] == self.idx && f[2] == fidx && f[3] == fb
            }) {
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
                    return Err(HidError::Io(t("device connection dropped", "デバイスとの接続が切れました").into()))
                }
            }
        }
    }

    pub fn set_active_profile(&mut self, index: u8) -> Result<(), HidError> {
        let i = self.feature_index(0x8100)?.ok_or(HidError::Unsupported(0x8100))?;
        self.request_short(i, 3, [0, index + 1, 0])?;
        Ok(())
    }

    /// Live DPI shift index (0-based) — fn 0x0B read / 0x0C write.
    pub fn get_dpi_index(&mut self) -> Result<u8, HidError> {
        let i = self.feature_index(0x8100)?.ok_or(HidError::Unsupported(0x8100))?;
        Ok(self.request_short(i, 11, [0, 0, 0])?[0])
    }

    pub fn set_dpi_index(&mut self, idx: u8) -> Result<(), HidError> {
        let i = self.feature_index(0x8100)?.ok_or(HidError::Unsupported(0x8100))?;
        self.request_short(i, 12, [idx, 0, 0])?;
        Ok(())
    }

    /// Write a complete profile sector (CRC must already be correct in data).
    pub fn mem_write_sector(&mut self, sector: u16, data: &[u8]) -> Result<(), HidError> {
        let i = self.feature_index(0x8100)?.ok_or(HidError::Unsupported(0x8100))?;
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
        let i = self.feature_index(0x8100)?.ok_or(HidError::Unsupported(0x8100))?;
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
        let r = h.request(0x00, 0, &[0x00, 0x00, 0x00], Duration::from_millis(2000)).unwrap();
        println!("devname body {:02X?} len={}", r, r.len());
    }

    #[cfg(windows)]
    #[test]
    fn vid_pid_from_interface_path() {
        let p = r"\\?\hid#vid_046d&pid_c547&mi_02&col01#7&1a2b3c4d&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        assert_eq!(parse_vid_pid_path(p), Some((0x046D, 0xC547)));
        let up = r"\\?\HID#VID_046D&PID_C094#8&8f2e1d&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        assert_eq!(parse_vid_pid_path(up), Some((0x046D, 0xC094)));
        assert_eq!(parse_vid_pid_path(r"\\?\hid#windows-hyperv"), None);
        assert_eq!(parse_vid_pid_path(r"\\?\hid#vid_046d&pid_zzzz#1"), None);
    }
}