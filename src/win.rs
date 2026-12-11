//! Windows-only implementation, kept out of the Linux-side files.
//!
//! Nothing here is compiled on Linux (`mod win;` in main.rs is cfg-gated), and
//! Windows is currently beta/frozen, so this file is the whole Windows surface
//! that a Linux change can never break. It holds: the console plumbing of the
//! GUI-subsystem build (`stdio`), the Task Scheduler registration, the toast
//! notification, the self-updater, and the peak-RSS report.
//!
//! Call sites use these names unqualified through `use win::*;`.

use crate::hidpp::HidError;
use crate::lang::t;
use crate::{
    monitor_enabled, no_window, parse_settings, release_tag_and_url, run_cmd, set_setting,
    settings_path,
};
use std::process::Command;

/// Console plumbing for the GUI-subsystem Windows build.
///
/// A `windows_subsystem = "windows"` exe is started without a console, which
/// is exactly what a background app should look like. Two cases have to be
/// told apart once, at startup:
///
/// * started from a terminal (cmd, PowerShell, a script, a redirected pipe):
///   the standard handles were inherited and already work — keep them.
/// * started with no console at all (double-click, Explorer, Task Scheduler):
///   attach to the parent's console if it has one and reopen CONOUT$; if even
///   that fails, point stdout/stderr at NUL so a `println!` can never abort a
///   process that is meant to run silently.
///
/// `console_attached()` reports which case happened: with no arguments, a
/// console prints the usage text, no console starts the resident monitor
/// quietly. Zero dependencies: five kernel32 declarations.
pub mod stdio {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};

    extern "system" {
        fn AttachConsole(dwProcessId: u32) -> i32;
        fn GetStdHandle(nStdHandle: i32) -> *mut c_void;
        fn SetStdHandle(nStdHandle: i32, hHandle: *mut c_void) -> i32;
        fn GetFileType(hFile: *mut c_void) -> u32;
        fn CreateFileW(
            lpFileName: *const u16,
            dwDesiredAccess: u32,
            dwShareMode: u32,
            lpSecurityAttributes: *mut u8,
            dwCreationDisposition: u32,
            dwFlagsAndAttributes: u32,
            hTemplateFile: *mut u8,
        ) -> *mut u8;
    }

    const ATTACH_PARENT_PROCESS: u32 = u32::MAX; // (DWORD) -1
    const STD_INPUT_HANDLE: i32 = -10;
    const STD_OUTPUT_HANDLE: i32 = -11;
    const STD_ERROR_HANDLE: i32 = -12;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ_WRITE: u32 = 0x0000_0003;
    const OPEN_EXISTING: u32 = 3;
    const FILE_TYPE_UNKNOWN: u32 = 0;
    const INVALID: *mut c_void = -1isize as *mut c_void; // INVALID_HANDLE_VALUE

    static CONSOLE: AtomicBool = AtomicBool::new(false);

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open(name: &str, access: u32) -> Option<*mut c_void> {
        let w = wide(name);
        // SAFETY: the handle is rejected against INVALID_HANDLE_VALUE/null before it is stored, and every owner closes it.
        let h = unsafe {
            CreateFileW(
                w.as_ptr(),
                access,
                FILE_SHARE_READ_WRITE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            ) as *mut c_void
        };
        if h.is_null() || h == INVALID {
            None
        } else {
            Some(h)
        }
    }

    /// A handle that can actually be written to (console, pipe or file).
    fn usable(h: *mut c_void) -> bool {
        // SAFETY: h is a handle from CreateFileW or GetStdHandle; GetFileType only inspects the value.
        !h.is_null() && h != INVALID && unsafe { GetFileType(h) != FILE_TYPE_UNKNOWN }
    }

    pub fn bootstrap() {
        // SAFETY: GetStdHandle yields a pseudo-handle, INVALID_HANDLE_VALUE or null; usable() rejects the latter two.
        unsafe {
            if usable(GetStdHandle(STD_OUTPUT_HANDLE)) {
                CONSOLE.store(true, Ordering::Relaxed);
                return;
            }
            if AttachConsole(ATTACH_PARENT_PROCESS) != 0 {
                // The console is ours now, but we were started without its
                // handles: reopen the screen buffer and hand it to std.
                if let Some(h) = open("CONOUT$", GENERIC_READ | GENERIC_WRITE) {
                    SetStdHandle(STD_INPUT_HANDLE, h);
                    SetStdHandle(STD_OUTPUT_HANDLE, h);
                    SetStdHandle(STD_ERROR_HANDLE, h);
                    CONSOLE.store(true, Ordering::Relaxed);
                }
                return;
            }
            // No console anywhere in sight: this is the silent background
            // case. NUL keeps writes succeeding instead of aborting.
            if let Some(h) = open("NUL", GENERIC_WRITE) {
                SetStdHandle(STD_OUTPUT_HANDLE, h);
                SetStdHandle(STD_ERROR_HANDLE, h);
            }
        }
    }

    /// true when stdout reaches a terminal (usage text makes sense)
    pub fn console_attached() -> bool {
        CONSOLE.load(Ordering::Relaxed)
    }
}

pub(crate) const MONITOR_TASK: &str = "liGhtHUB-monitor";

/// true while config.toml has no `monitor` line at all (= the user never
/// touched the switch; drives the first-run auto-registration).
pub(crate) fn monitor_setting_unset() -> bool {
    std::fs::read_to_string(settings_path())
        .ok()
        .map_or(true, |text| {
            !parse_settings(&text).iter().any(|(k, _)| k == "monitor")
        })
}

/// Windows: the resident task is not in the Task Scheduler store. This
/// machine's store has been observed to drop registered tasks silently, so
/// the ON state self-heals: a later device command re-registers.
pub(crate) fn monitor_task_missing() -> bool {
    !run_cmd("schtasks.exe", &["/Query", "/TN", MONITOR_TASK])
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Windows toast, same one-shot shape: spawn powershell.exe once, one bool
/// back, no new resident process. Measured on real hardware 2026-12-06: the
/// in-box PowerShell reaches ToastNotificationManager::CreateToastNotifier;
/// ToastCreatorForCurrentApplication is not available there. Windows toasts
/// carry no urgency levels, so `critical` only drives the unix path.
pub(crate) fn notify_desktop(summary: &str, body: &str, _critical: bool) -> bool {
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let xml = format!(
        "<toast><visual><binding template='ToastGeneric'><text>{}</text><text>{}</text></binding></visual></toast>",
        esc(summary),
        esc(body)
    );
    // The script uses only single-quoted literals, so doubling ' is enough to
    // keep the payload inside its string and Command's argv quoting clean.
    let ps = format!(
        "[void][Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime];\
         [void][Windows.Data.Xml.Dom.XmlDocument,Windows.Data.Xml.Dom.XmlDocument,ContentType=WindowsRuntime];\
         $x=[Windows.Data.Xml.Dom.XmlDocument]::new();\
         $x.LoadXml('{}');\
         [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('liGhtHUB').Show($x)",
        xml.replace('\'', "''")
    );
    let mut c = Command::new("powershell.exe");
    c.args([
        "-NoProfile",
        "-NonInteractive",
        "-WindowStyle",
        "Hidden",
        "-Command",
        &ps,
    ]);
    c.stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    no_window(&mut c);
    c.status().map(|s| s.success()).unwrap_or(false)
}

/// `liGhtHUB monitor on|off|status` — the resident-monitor switch inside the
/// exe (default: on). Windows: the logon task is created/enabled here too.
/// off = stop the running monitor and DISABLE the task (definition kept, so
/// `on` brings it back instantly and the 5-min self-heal tick cannot revive
/// a disabled task). on = enable the task — registering it with the same
/// definition the first-run auto-registration uses if it is missing — then start it now.
pub(crate) fn cmd_monitor_toggle(sub: &str) -> Result<(), HidError> {
    if sub == "status" {
        println!(
            "monitor: {}  (setting: {})",
            if monitor_enabled() { "ON" } else { "OFF" },
            settings_path().display()
        );
        // State (Ready/Disabled) is locale-independent, unlike schtasks text
        match run_cmd(
            "powershell.exe",
            &[
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &format!("(Get-ScheduledTask -TaskName '{MONITOR_TASK}').State"),
            ],
        ) {
            Ok(o) if o.status.success() => {
                let st = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if st.is_empty() {
                    println!("task {MONITOR_TASK}: not registered");
                } else {
                    let st = if st.eq_ignore_ascii_case("disabled") {
                        "disabled"
                    } else {
                        "enabled"
                    };
                    println!("task {MONITOR_TASK}: {st}");
                }
            }
            _ => println!("task {MONITOR_TASK}: not registered"),
        }
        return Ok(());
    }
    let on = sub == "on";
    set_setting("monitor", if on { "on" } else { "off" })?;
    if on {
        // always (re-)register: the task may be missing, or point at an old
        // exe location — register deletes and recreates cleanly
        register_monitor_task()?;
        let _ = run_cmd("schtasks.exe", &["/Change", "/TN", MONITOR_TASK, "/ENABLE"]);
        let _ = run_cmd("schtasks.exe", &["/Run", "/TN", MONITOR_TASK]);
        println!(
            "{}",
            t(
                "monitor: ON — resident monitor started; it also starts at every logon",
                "monitor: ON — monitor を開始しました。今後のログオンでも自動的に始まります"
            )
        );
    } else {
        let _ = run_cmd("schtasks.exe", &["/End", "/TN", MONITOR_TASK]);
        let _ = run_cmd(
            "schtasks.exe",
            &["/Change", "/TN", MONITOR_TASK, "/DISABLE"],
        );
        println!(
            "{}",
            t(
                "monitor: OFF — running monitor stopped, logon autostart disabled",
                "monitor: OFF — 起動中の monitor を停止し、ログオン時の自動起動を無効化しました"
            )
        );
    }
    Ok(())
}

/// Windows: register `liGhtHUB-monitor` for the current user (no admin):
/// logon trigger + a 5-min self-heal repetition (a repetition does not
/// schedule inside the running logon session, hence the separate Once
/// trigger; the repetition also re-arms itself after a reboot), hidden
/// window (a visible console gets closed by accident: exit 0xC000013A),
/// single instance, long execution limit ([TimeSpan]::Zero is rejected
/// with 0x80041318 -> 9999 days).
///
/// Some machines/policies reject the AtLogOn trigger outright: the CIM
/// layer answers PermissionDenied (0x80070005) for ANY logon-triggered
/// registration, sometimes even while the task is created anyway. So the
/// PowerShell exit code is never trusted — success is decided by asking
/// schtasks whether the task exists, and a second attempt without the
/// logon trigger keeps persistence through the repetition alone.
pub(crate) fn register_monitor_task() -> Result<(), HidError> {
    let exe = std::env::current_exe().map_err(|e| HidError::Io(format!("current_exe: {e}")))?;
    let dir = exe
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .to_path_buf();
    let q = |s: &str| s.replace('\'', "''");
    let head = format!(
        "$exe='{}';$dir='{}';$t='{}';\
         $a=New-ScheduledTaskAction -Execute $exe -Argument 'monitor 60' -WorkingDirectory $dir;\
         $t2=New-ScheduledTaskTrigger -Once -At (Get-Date) -RepetitionInterval (New-TimeSpan -Minutes 5) -RepetitionDuration (New-TimeSpan -Days 9999);\
         $s=New-ScheduledTaskSettingsSet -Hidden -MultipleInstances IgnoreNew -StartWhenAvailable -ExecutionTimeLimit (New-TimeSpan -Days 9999) -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1);",
        q(&exe.display().to_string()),
        q(&dir.display().to_string()),
        MONITOR_TASK
    );
    // replace an existing registration cleanly: `-Force` overwrite is
    // silently ignored by the flaky Task Scheduler store on this machine
    // (observed: re-register kept the old action), so delete first.
    let del = run_cmd("schtasks.exe", &["/Delete", "/TN", MONITOR_TASK, "/F"]);
    if std::env::var("LIGHTHUB_DEBUG").is_ok() {
        eprintln!(
            "[dbg] delete ok={} err={}",
            del.as_ref().map(|o| o.status.success()).unwrap_or(false),
            String::from_utf8_lossy(&del.as_ref().map(|o| &o.stderr[..]).unwrap_or(&b""[..]))
                .trim()
        );
    }
    let _ = run_cmd(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!(
                "$s = New-Object -ComObject Schedule.Service; $s.Connect(); \
                 try {{ $s.GetFolder('\\').DeleteTask('{}', 0) | Out-Null }} catch {{}}",
                MONITOR_TASK
            ),
        ],
    );
    // attempt 1: logon + repetition, attempt 2: repetition only
    let attempts = [
        format!(
            "{head}$t1=New-ScheduledTaskTrigger -AtLogOn;\
             Register-ScheduledTask -TaskName $t -Action $a -Trigger $t1,$t2 -Settings $s -Description 'liGhtHUB battery monitor (writes status.json, low-battery notices)' -Force | Out-Null"
        ),
        format!(
            "{head}Register-ScheduledTask -TaskName $t -Action $a -Trigger $t2 -Settings $s -Description 'liGhtHUB battery monitor (writes status.json, low-battery notices)' -Force | Out-Null"
        ),
    ];
    let mut last_stderr = String::new();
    for script in attempts {
        let mut c = Command::new("powershell.exe");
        c.args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ]);
        no_window(&mut c);
        let out = c
            .output()
            .map_err(|e| HidError::Io(format!("powershell.exe: {e}")))?;
        last_stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        // existence check is the only reliable success signal (see doc
        // comment: the CIM layer both throws errors on success and stays
        // silent on failure)
        let exists = run_cmd("schtasks.exe", &["/Query", "/TN", MONITOR_TASK])
            .map(|o| o.status.success())
            .unwrap_or(false);
        if std::env::var("LIGHTHUB_DEBUG").is_ok() {
            eprintln!(
                "[dbg] attempt exists={} err={}",
                exists,
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        if exists {
            return Ok(());
        }
    }
    Err(HidError::Io(format!(
        "task registration did not stick: {last_stderr}"
    )))
}

/// Windows counterpart: PeakWorkingSetSize is the closest in-box measure to
/// VmHWM (both peak resident set), labeled under its own name so the two are
/// never mistaken for one another. Self-declared FFI, GetCurrentProcess is the
/// pseudo-handle -1; a failed call prints nothing rather than aborting exit.
/// Measured on real hardware 2026-12-06: this call only accepts the *extended*
/// struct size (72 bytes on x64); the 64-byte base size fails with
/// ERROR_INSUFFICIENT_BUFFER, hence the private_usage field.
pub(crate) fn print_peak_rss() {
    #[repr(C)]
    struct Pmc {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_pagefile_usage: usize,
        quota_pagefile_usage: usize,
        pagefile_usage: usize,
        private_usage: usize,
    }
    extern "system" {
        fn K32GetProcessMemoryInfo(process: *mut u8, ppsmem_counters: *mut Pmc, cb: u32) -> i32;
    }
    let mut pmc = Pmc {
        cb: std::mem::size_of::<Pmc>() as u32,
        page_fault_count: 0,
        peak_working_set_size: 0,
        working_set_size: 0,
        quota_peak_paged_pool_usage: 0,
        quota_paged_pool_usage: 0,
        quota_peak_pagefile_usage: 0,
        quota_pagefile_usage: 0,
        pagefile_usage: 0,
        private_usage: 0,
    };
    let current_process = -1isize as *mut u8;
    // SAFETY: the pseudo-handle names this process and pmc.cb is the struct size the API checks.
    if unsafe { K32GetProcessMemoryInfo(current_process, &mut pmc, pmc.cb) } != 0 {
        println!(
            "PeakWorkingSetSize: {} kB",
            pmc.peak_working_set_size / 1024
        );
        println!("WorkingSetSize: {} kB", pmc.working_set_size / 1024);
    }
}

pub(crate) fn cmd_update(args: &[String]) -> Result<(), HidError> {
    let has = |f: &str| args.iter().any(|a| a == f);
    let exe = std::env::current_exe().map_err(|e| HidError::Io(format!("current_exe: {e}")))?;

    // opt-in daily check (mirrors install-self-update.sh + the systemd timer)
    if has("--uninstall-autoupdate") {
        let _ = run_cmd("schtasks.exe", &["/Delete", "/F", "/TN", "liGhtHUB-update"]);
        println!("auto-update check removed (the liGhtHUB binary itself is untouched)");
        return Ok(());
    }
    if has("--install-autoupdate") {
        let tr = format!("\"{}\" update", exe.display());
        let o = run_cmd(
            "schtasks.exe",
            &[
                "/Create",
                "/F",
                "/SC",
                "DAILY",
                "/ST",
                "06:30",
                "/TN",
                "liGhtHUB-update",
                "/TR",
                &tr,
            ],
        )?;
        if !o.status.success() {
            return Err(HidError::Io(format!(
                "schtasks /Create failed: {}",
                String::from_utf8_lossy(&o.stderr).trim()
            )));
        }
        println!("enabled: checks the latest GitHub Release daily around 06:30 (one-shot, no resident process)");
        println!("manual run: \"{}\" update --check", exe.display());
        return Ok(());
    }

    let api = "https://api.github.com/repos/camptunnelsorry/lighthub/releases/latest";
    let o = run_cmd(
        "curl.exe",
        &["-fsSL", "--max-time", "30", "-A", "liGhtHUB", api],
    )?;
    if !o.status.success() {
        println!("note: GitHub API unreachable, keeping {}", exe.display());
        return Ok(());
    }
    let json = String::from_utf8_lossy(&o.stdout).to_string();
    let (tag, url) = release_tag_and_url(&json, "windows-x86_64.zip")
        .ok_or_else(|| HidError::Io("no windows-x86_64 asset in the latest release".into()))?;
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
    let zip = dir.join("pkg.zip");
    let zip_s = zip.to_string_lossy().to_string();
    let o = run_cmd(
        "curl.exe",
        &["-fsSL", "--max-time", "120", "-o", &zip_s, &url],
    )?;
    if !o.status.success() {
        return Err(HidError::Io(format!(
            "download failed: {}",
            String::from_utf8_lossy(&o.stderr).trim()
        )));
    }
    // Windows' built-in tar (bsdtar) unpacks zips; the git-bash tar does not,
    // so call it by full path.
    let o = run_cmd(
        r"C:\Windows\System32\tar.exe",
        &["-xf", &zip_s, "-C", &dir.to_string_lossy()],
    )?;
    if !o.status.success() {
        return Err(HidError::Io(format!(
            "unpack failed: {}",
            String::from_utf8_lossy(&o.stderr).trim()
        )));
    }
    let new_exe = dir.join("liGhtHUB.exe");
    if !new_exe.exists() {
        return Err(HidError::Io("release asset has no liGhtHUB.exe".into()));
    }
    // verify the new image reports the expected version BEFORE swapping,
    // so a bad asset never replaces a working binary (stronger than the
    // Linux script's post-swap rollback)
    let vo = std::process::Command::new(&new_exe)
        .arg("--version")
        .output()
        .map_err(|e| HidError::Io(format!("new binary: {e}")))?;
    let got = String::from_utf8_lossy(&vo.stdout).trim().to_string();
    if got != format!("liGhtHUB {latest}") {
        return Err(HidError::Io(format!(
            "new binary reports '{got}', expected 'liGhtHUB {latest}' — nothing swapped"
        )));
    }

    // Swap: Windows allows renaming a running exe, so move the old image aside
    // and put the new one at the same path (task shortcuts stay valid).
    let old = exe.with_file_name(format!(
        "{}.old",
        exe.file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    ));
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old)
        .map_err(|e| HidError::Io(format!("rename {}: {e}", exe.display())))?;
    if let Err(e) = std::fs::copy(&new_exe, &exe) {
        let _ = std::fs::rename(&old, &exe); // roll back
        return Err(HidError::Io(format!("copy new image: {e}")));
    }

    // Restart the monitor so it runs the new image. /End is a deliberate stop,
    // so the RestartOnFailure settings do not fight it.
    let q = run_cmd("schtasks.exe", &["/Query", "/TN", "liGhtHUB-monitor"]);
    if q.is_ok() && q.as_ref().unwrap().status.success() {
        let _ = run_cmd("schtasks.exe", &["/End", "/TN", "liGhtHUB-monitor"]);
        std::thread::sleep(std::time::Duration::from_secs(2));
        let r = run_cmd("schtasks.exe", &["/Run", "/TN", "liGhtHUB-monitor"]);
        if !r.as_ref().map(|o| o.status.success()).unwrap_or(false) {
            println!("note: monitor restart via schtasks failed; sign out/in to restart it");
        }
    } else {
        println!("note: no liGhtHUB-monitor task (skipped)");
    }
    let _ = std::fs::remove_file(&old);
    let _ = std::fs::remove_dir_all(&dir);
    println!("updated {cur} -> {latest}");
    Ok(())
}

pub(crate) fn update_entry(args: &[String]) -> Result<(), HidError> {
    cmd_update(args)
}
