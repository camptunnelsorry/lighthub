#!/usr/bin/env python3
"""Move the standalone #[cfg(windows)] items of main.rs into src/win.rs.

Mechanical only: text is moved, never edited. Items keep their names, so
main.rs gets `#[cfg(windows)] mod win; use win::*;` and call sites are
untouched. Inline cfg statements inside shared functions stay where they are.
"""
import re
import sys

TARGETS = {
    "mod stdio {",
    'const MONITOR_TASK: &str = "liGhtHUB-monitor";',
    "fn monitor_setting_unset() -> bool {",
    "fn monitor_task_missing() -> bool {",
    "fn notify_desktop(summary: &str, body: &str, _critical: bool) -> bool {",
    "fn cmd_monitor_toggle(sub: &str) -> Result<(), HidError> {",
    "fn register_monitor_task() -> Result<(), HidError> {",
    "fn print_peak_rss() {",
    "fn cmd_update(args: &[String]) -> Result<(), HidError> {",
    "fn update_entry(args: &[String]) -> Result<(), HidError> {",
}

# Imports are computed, not guessed: the crate-root names the moved code
# actually mentions, plus the std/local-module imports main.rs used to provide.
def gen_imports(body, lines, moved_names):
    out = []
    for l in lines:
        if not l.startswith("use "):  # top-level only; inner `use` moves with its body
            continue
        s = l.strip()
        inner = s[4:].rstrip(";").strip()
        if inner.startswith(("super::", "self::", "crate::")):
            continue
        if "{" in inner:
            path, names = inner.split("::{", 1)
            names = [n.strip() for n in names.rstrip("}").split(",") if n.strip()]
            names = [n for n in names if re.search(rf"\b{n}\b", body)]
            if not names:
                continue
            path = f"crate::{path}" if path in ("hidpp", "lang") else path
            out.append(f"use {path}::{{{', '.join(names)}}};")
        else:
            last = inner.split("::")[-1]
            if not re.fullmatch(r"[A-Za-z_]\w*", last):
                continue
            if not re.search(rf"\b{last}\b", body):
                continue
            prefix = "" if inner.startswith(("std::", "core::")) else "crate::"
            out.append(f"use {prefix}{inner};")
    defined = set(
        re.findall(r"^(?:pub(?:\([^)]*\))? )?(?:const|static|fn|struct|enum) ([A-Za-z_]\w*)", "\n".join(lines), re.M)
    )
    defined -= set(moved_names)
    root = sorted(n for n in defined if re.search(rf"\b{n}\b", body))
    if root:
        out.append("use crate::{" + ", ".join(root) + "};")
    return "\n".join(out)


HEAD = '''//! Windows-only implementation, kept out of the Linux-side files.
//!
//! Nothing here is compiled on Linux (`mod win;` in main.rs is cfg-gated), and
//! Windows is currently beta/frozen, so this file is the whole Windows surface
//! that a Linux change can never break. It holds: the console plumbing of the
//! GUI-subsystem build (`stdio`), the Task Scheduler registration, the toast
//! notification, the self-updater, and the peak-RSS report.
//!
//! Call sites use these names unqualified through `use win::*;`.
'''


def blocks(lines):
    """Yield (attr_idx, decl_idx, end_idx) for each top-level #[cfg(windows)] item."""
    out = []
    i = 0
    while i < len(lines):
        if lines[i].strip() == "#[cfg(windows)]":
            decl = None
            for j in range(i + 1, min(i + 6, len(lines))):
                if lines[j].strip():
                    decl = j
                    break
            if decl is None:
                i += 1
                continue
            if "{" not in lines[decl] and lines[decl].rstrip().endswith(";"):
                # brace-less item (const/static): it ends on its own line, and the
                # scan below would otherwise swallow the next item too.
                out.append((i, decl, decl))
                i = decl
                continue
            depth, started, end = 0, False, decl
            j = decl
            while j < len(lines):
                depth += lines[j].count("{") - lines[j].count("}")
                if "{" in lines[j]:
                    started = True
                if started and depth <= 0:
                    end = j
                    break
                j += 1
            out.append((i, decl, end))
            i = end
        i += 1
    return out


def head_comment_start(lines, attr_idx):
    """Include the /// doc block and attributes directly above the cfg attribute."""
    k = attr_idx - 1
    while k >= 0:
        s = lines[k].strip()
        if s.startswith("///") or s.startswith("#[") or s.startswith("#!["):
            k -= 1
        else:
            break
    return k + 1


def main():
    path = "src/main.rs"
    lines = open(path).read().split("\n")
    moved = []
    keep = [True] * len(lines)
    for attr, decl, end in blocks(lines):
        if lines[decl].strip() not in TARGETS:
            continue
        start = head_comment_start(lines, attr)
        chunk = lines[start : end + 1]
        # drop the cfg attribute: the whole file is windows-only
        chunk = [c for c in chunk if c.strip() != "#[cfg(windows)]"]
        # crate-visible so main.rs can call them through `use win::*;`
        for n, c in enumerate(chunk):
            s = c.strip()
            if s in TARGETS:
                indent = c[: len(c) - len(c.lstrip())]
                if s.startswith("mod "):
                    chunk[n] = f"{indent}pub mod {s[4:]}"
                elif not s.startswith("pub "):
                    chunk[n] = f"{indent}pub(crate) {s}"
                break
        moved.append((decl, "\n".join(chunk)))
        for n in range(start, end + 1):
            keep[n] = False
    moved.sort(key=lambda x: x[0])
    body = "\n\n".join(t for _, t in moved)
    names = []
    for _, chunk in moved:
        for l in chunk.split("\n"):
            m = re.search(r"^\s*pub(?:\([^)]*\))? (?:const|static|fn|struct|enum|mod) ([A-Za-z_]\w*)", l)
            if m:
                names.append(m.group(1))
    imports = gen_imports(body, lines, names)
    open("src/win.rs", "w").write(HEAD + "\n" + imports + "\n\n" + body + "\n")

    out = [l for l, k in zip(lines, keep) if k]
    # collapse the blank runs the removals leave behind
    cleaned, blank = [], 0
    for l in out:
        if l.strip() == "":
            blank += 1
            if blank > 1:
                continue
        else:
            blank = 0
        cleaned.append(l)
    src = "\n".join(cleaned).split("\n")
    for i, l in enumerate(src):
        if l.strip() == "mod lang;":
            src[i : i + 1] = [
                "mod lang;",
                "",
                "// The whole Windows-only surface lives in one file; on Linux this is",
                "// not compiled at all. `use win::*;` keeps the call sites plain.",
                "#[cfg(windows)]",
                "mod win;",
                "#[cfg(windows)]",
                "use win::*;",
            ]
            break
    open(path, "w").write("\n".join(src))
    print(f"moved {len(moved)} items, {sum(len(t.split(chr(10))) for _, t in moved)} lines -> src/win.rs")


if __name__ == "__main__":
    sys.exit(main())
