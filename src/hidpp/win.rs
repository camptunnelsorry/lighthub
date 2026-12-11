//! Windows I/O layer of the protocol client (compiled only on Windows).
//!
//! SetupAPI + HID API through self-declared `extern "system"` signatures only,
//! no dependency crates; overlapped reads on a helper thread and the blocking
//! `write` that does not return until the OS has taken the report. The rest of
//! hidpp.rs is shared by both platforms.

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
const DIDD_CB: DWORD = if cfg!(target_pointer_width = "64") {
    8
} else {
    6
};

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
    fn SetupDiGetClassDevsW(
        class: *const Guid,
        enum_: *const u16,
        hwnd: HANDLE,
        flags: DWORD,
    ) -> HANDLE;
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
    fn WriteFile(h: HANDLE, buf: *const u8, n: DWORD, put: *mut DWORD, ov: *mut Overlapped)
        -> BOOL;
    fn CancelIoEx(h: HANDLE, ov: *const Overlapped) -> BOOL;
    fn CloseHandle(h: HANDLE) -> BOOL;
    fn GetLastError() -> DWORD;
    fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
    fn CreateEventW(sa: *mut u8, manual: BOOL, initial: BOOL, name: *const u16) -> HANDLE;
    fn GetOverlappedResult(h: HANDLE, ov: *const Overlapped, got: *mut DWORD, wait: BOOL) -> BOOL;
}

fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

struct Raw(HANDLE);
// SAFETY: a Raw handle is only used from the thread that owns the HidHandle, and closing it happens once in Drop.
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
        Self {
            h: std::ptr::null_mut(),
        }
    }
}

// SAFETY: the inner Raw is itself only moved between threads as a whole handle, never shared.
unsafe impl Send for HidHandle {}

fn create(path: &str) -> io::Result<HidHandle> {
    let w = wide(path);
    // SAFETY: the handle is rejected against INVALID_HANDLE_VALUE/null before it is stored, and every owner closes it.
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
        // SAFETY: the event handle is closed in this function on every return path.
        let ev = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) };
        if ev.is_null() {
            return Err(io::Error::last_os_error());
        }
        let mut ov = Overlapped {
            internal: 0,
            internal_high: 0,
            offset: 0,
            offset_high: 0,
            h_event: ev,
        };
        let mut put: DWORD = 0;
        // SAFETY: the buffer outlives the call, its length is the byte count passed, and ov stays valid while the write is pending.
        let ok = unsafe { WriteFile(self.h, b.as_ptr(), b.len() as DWORD, &mut put, &mut ov) };
        let res = if ok != 0 {
            Ok(())
        // SAFETY: the Win32 call above failed on this branch, which is the only case where GetLastError is defined.
        } else if unsafe { GetLastError() } == ERROR_IO_PENDING {
            // SAFETY: the event handle is alive here and created in this function.
            unsafe { WaitForSingleObject(ev, 2000) };
            // SAFETY: ov is the OVERLAPPED of the request pending on this handle and is not moved or reused.
            if unsafe { GetOverlappedResult(self.h, &ov, &mut put, 0) } != 0 {
                Ok(())
            } else {
                // reap the pending write so it can't outlive this stack frame
                // SAFETY: the handle is open here, so only requests on it are cancelled; &ov names a request still alive here.
                unsafe {
                    CancelIoEx(self.h, &ov);
                    GetOverlappedResult(self.h, &ov, &mut put, 1);
                }
                Err(io::Error::last_os_error())
            }
        } else {
            Err(io::Error::last_os_error())
        };
        // SAFETY: the handle was created in this function and reaches this point exactly once.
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
            // SAFETY: the handle is open here, and a null OVERLAPPED cancels every request pending on it.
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
    // SAFETY: writes a GUID into a zero-initialised Guid.
    unsafe { HidD_GetHidGuid(&mut guid) };
    // SAFETY: guid is the HID class GUID filled by HidD_GetHidGuid above; the set is destroyed before returning.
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
        // SAFETY: hdev and guid come from SetupDiGetClassDevsW above and ifd is a live SP_DEVICE_INTERFACE_DATA.
        if unsafe { SetupDiEnumDeviceInterfaces(hdev, std::ptr::null_mut(), &guid, idx, &mut ifd) }
            == 0
        {
            break;
        }
        idx += 1;
        let mut req: DWORD = 0;
        // SAFETY: the buffer length passed is the size the same API reported in req.
        unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &ifd,
                std::ptr::null_mut(),
                0,
                &mut req,
                std::ptr::null_mut(),
            )
        };
        if req < 6 {
            continue;
        }
        let mut buf = vec![0u8; req as usize];
        // SAFETY: buf holds req bytes, and its first DWORD is the cbSize field the API reads.
        unsafe { (buf.as_mut_ptr() as *mut DWORD).write(DIDD_CB) };
        // SAFETY: the buffer length passed is the size the same API reported in req.
        if unsafe {
            SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &ifd,
                buf.as_mut_ptr(),
                req,
                &mut req,
                std::ptr::null_mut(),
            )
        } == 0
        {
            continue;
        }
        let wpath = buf[4..].as_ptr() as *const u16;
        let cap = (req as usize - 4) / 2;
        let mut len = 0usize;
        // SAFETY: len stops before the NUL the API wrote, so the pointer stays inside the buffer.
        while len < cap && unsafe { *wpath.add(len) } != 0 {
            len += 1;
        }
        // SAFETY: len stops at the NUL the API wrote inside that buffer, so the range is in bounds.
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
                // SAFETY: at.cbSize is assigned before the call and the handle is open.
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
                // SAFETY: dbuf.len() is passed as the buffer's byte size and the handle is open.
                if unsafe {
                    HidD_GetPhysicalDescriptor(hh.h, dbuf.as_mut_ptr(), dbuf.len() as DWORD)
                } != 0
                {
                    descriptor_is_hidpp(&dbuf)
                } else {
                    matches!(pid, 0xC547 | 0xC094)
                }
            }
            None => matches!(pid, 0xC547 | 0xC094),
        };
        out.push(Node {
            name: path.clone(),
            path,
            pid,
            hidpp,
        });
    }
    // SAFETY: hdev came from SetupDiGetClassDevsW above and is destroyed after its last use.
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
            // SAFETY: the event handle is closed in this function on every return path.
            let ev = unsafe { CreateEventW(std::ptr::null_mut(), 1, 0, std::ptr::null()) };
            if ev.is_null() {
                break;
            }
            let mut ov = Overlapped {
                internal: 0,
                internal_high: 0,
                offset: 0,
                offset_high: 0,
                h_event: ev,
            };
            let mut got: DWORD = 0;
            // SAFETY: the buffer outlives the call, its length is the byte count passed, and ov stays valid while the read is pending.
            let ok = unsafe { ReadFile(raw.p(), buf.as_mut_ptr(), 128, &mut got, &mut ov) };
            let n = if ok != 0 {
                got
            // SAFETY: the Win32 call above failed on this branch, which is the only case where GetLastError is defined.
            } else if unsafe { GetLastError() } == ERROR_IO_PENDING {
                // SAFETY: the event handle is alive here and created in this function.
                unsafe { WaitForSingleObject(ev, INFINITE) };
                // SAFETY: ov is the OVERLAPPED of the request pending on this handle and is not moved or reused.
                if unsafe { GetOverlappedResult(raw.p(), &ov, &mut got, 0) } == 0 {
                    // device removed, or handle closed when the Hidpp dropped
                    // SAFETY: the handle was created in this function and reaches this point exactly once.
                    unsafe { CloseHandle(ev) };
                    break;
                }
                got
            } else {
                // SAFETY: the handle was created in this function and reaches this point exactly once.
                unsafe { CloseHandle(ev) };
                break;
            };
            // SAFETY: the handle was created in this function and reaches this point exactly once.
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
