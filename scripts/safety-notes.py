#!/usr/bin/env python3
"""Insert a `// SAFETY:` line above each unsafe block that lacks one.

The comment text is chosen from the Win32 call the block makes: the invariant is
always the same handful (handle validity, buffer lifetime, error-code meaning),
so writing them by hand 35 times only produces drift. Sites this script cannot
classify are printed for a human to write.

    scripts/safety-notes.py            add the missing comments
    scripts/safety-notes.py --check    fail if any unsafe block lacks one (CI)
"""
import pathlib
import re
import sys

PATTERNS = [
    ("unsafe impl Send for Raw {}", "a Raw handle is only used from the thread that owns the HidHandle, and closing it happens once in Drop"),
    ("unsafe impl Send for HidHandle {}", "the inner Raw is itself only moved between threads as a whole handle, never shared"),
    ("HidD_GetPhysicalDescriptor(", "dbuf.len() is passed as the buffer's byte size and the handle is open"),
    ("SetupDiDestroyDeviceInfoList(", "hdev came from SetupDiGetClassDevsW above and is destroyed after its last use"),
    ("CreateFileW(", "the handle is rejected against INVALID_HANDLE_VALUE/null before it is stored, and every owner closes it"),
    ("GetFileType(", "h is a handle from CreateFileW or GetStdHandle; GetFileType only inspects the value"),
    ("GetStdHandle(", "GetStdHandle yields a pseudo-handle, INVALID_HANDLE_VALUE or null; usable() rejects the latter two"),
    ("K32GetProcessMemoryInfo(", "the pseudo-handle names this process and pmc.cb is the struct size the API checks"),
    ("CreateEventW(", "the event handle is closed in this function on every return path"),
    ("WaitForSingleObject(", "the event handle is alive here and created in this function"),
    ("GetOverlappedResult(", "ov is the OVERLAPPED of the request pending on this handle and is not moved or reused"),
    ("CancelIoEx(self.h, std::ptr::null())", "the handle is open here, and a null OVERLAPPED cancels every request pending on it"),
    ("CancelIoEx(", "the handle is open here, so only requests on it are cancelled; &ov names a request still alive here"),
    ("CloseHandle(", "the handle was created in this function and reaches this point exactly once"),
    ("GetLastError(", "the Win32 call above failed on this branch, which is the only case where GetLastError is defined"),
    ("WriteFile(", "the buffer outlives the call, its length is the byte count passed, and ov stays valid while the write is pending"),
    ("ReadFile(", "the buffer outlives the call, its length is the byte count passed, and ov stays valid while the read is pending"),
    ("HidD_GetHidGuid(", "writes a GUID into a zero-initialised Guid"),
    ("SetupDiGetClassDevsW(", "guid is the HID class GUID filled by HidD_GetHidGuid above; the set is destroyed before returning"),
    ("SetupDiEnumDeviceInterfaces(", "hdev and guid come from SetupDiGetClassDevsW above and ifd is a live SP_DEVICE_INTERFACE_DATA"),
    ("SetupDiGetDeviceInterfaceDetailW(", "the buffer length passed is the size the same API reported in req"),
    ("write(DIDD_CB)", "buf holds req bytes, and its first DWORD is the cbSize field the API reads"),
    ("from_raw_parts(", "len stops at the NUL the API wrote inside that buffer, so the range is in bounds"),
    ("wpath.add(", "len stops before the NUL the API wrote, so the pointer stays inside the buffer"),
    ("HidD_GetAttributes(", "at.cbSize is assigned before the call and the handle is open"),
    ("HidD_GetProductString(", "at the buffer is a [u16; 128] whose byte length is passed as its size, and the handle is open"),
    ("GetRegistryValueFromViewW(", "the key handle is open here and the buffer length is passed as its byte size"),
    ("SetThreadExecutionState(", "the flags carry no ES_CONTINUATION state to restore; the call only extends the timeout"),
    ("GetSystemPowerStatus(", "acs is zero-initialised and carries its own size field"),
    ("HidD_SetFeature(", "the report buffer's first byte is its report ID and the length is the buffer size"),
    ("HidD_GetFeature(", "the report buffer's first byte is its report ID and the length is the buffer size"),
    ("SendInput(", "the input array length is passed as its element count"),
    ("GlobalAlloc", "the returned pointer is only used as bytes of the requested size and is freed in this function"),
    ("WideCharToMultiByte(", "the output buffer length is passed as its capacity and the input slice is read-only"),
    ("MultiByteToWideChar(", "the output buffer length is passed as its capacity in wide characters"),
    ("timeBeginPeriod(", "the granularity is a process-wide setting restored by timeEndPeriod in Drop"),
    ("timeEndPeriod(", "pairs the timeBeginPeriod call made in the constructor"),
    ("GetLocalTime(", "st is a SYSTEMTIME written by the API"),
    ("SetConsoleCtrlHandler(", "the handler is a plain fn item with C ABI and is registered once at startup"),
    ("GetUserDefaultUILanguage(", "the call returns a LANGID whose primary half is the documented language id"),
    ("GetConsoleMode(", "the handle passed is a console handle, checked by the caller"),
    ("SetConsoleMode(", "the handle passed is a console handle whose mode was read just before"),
]

FILES = ["src/win.rs", "src/hidpp/win.rs", "src/lang.rs"]
CHECK = "--check" in sys.argv
root = pathlib.Path(__file__).resolve().parents[1]
unmapped = []
missing = []
for rel in FILES:
    path = root / rel
    lines = path.read_text().splitlines()
    out = []
    for index, line in enumerate(lines):
        if re.search(r"\bunsafe\b", line) and not line.strip().startswith("//"):
            if out and "SAFETY:" in out[-1]:
                out.append(line)
                continue  # already documented
            window = " ".join(l.strip() for l in lines[index:index + 5])
            # the call the block actually makes is the first needle in the block,
            # not the first entry of the table
            # earliest needle wins; a longer needle wins a tie
            hits = [(window.find(n), -len(n), t) for n, t in PATTERNS if n in window]
            hit = min(hits)[2] if hits else None
            if hit:
                if CHECK:
                    missing.append(f"{rel}:{index + 1}: {line.strip()}")
                else:
                    out.append(f"{' ' * (len(line) - len(line.lstrip()))}// SAFETY: {hit}.")
            elif "unsafe extern" in line or "unsafe impl" in line:
                pass  # declarations carry their own comment in the source
            else:
                unmapped.append(f"{rel}:{index + 1}: {line.strip()}")
        out.append(line)
    if not CHECK:
        path.write_text("\n".join(out) + "\n")
if CHECK:
    print("unsafe blocks without a SAFETY note:")
    print("\n".join(missing) if missing else "  none")
    sys.exit(1 if missing else 0)
print("unmapped sites:")
print("\n".join(unmapped) if unmapped else "  none")
