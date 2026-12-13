#!/usr/bin/env python3
"""Fail when a document states a size in digits a person cannot read.

Sizes in this repository are written the way a person reads them: kilobytes or
megabytes with at most one decimal (445.6 KB, 2.8 MB; 1 KB = 1000 B, the same
scale /proc reports). Raw byte counts stay only where they are below 1000 —
protocol field widths, small diffs — and inside quoted command output, which is
kept exactly as the program printed it. Counters with a different unit
(milliseconds, line counts, syscalls, DPI values) are not size statements and are
not touched here.

usage: check-size-units.py
"""
import pathlib
import re
import sys

SCAN = ["README.md", "README.ja.md", "CHANGELOG.md"]
SCAN_GLOBS = [("docs", "*.md"), ("bench", "*.md"), ("bench", "*.html")]
SKIP_PARTS = ("release-notes",)
# a size number a person cannot read: thousands separators, 5+ raw digits,
# or any kB counter with 4+ digits
BAD = re.compile(r"(?:(?:\d{1,3}(?:,\d{3})+|\d{5,})\s*(?:bytes|バイト|kB|B)"
                 r"|\d{4,}\s*kB)(?![\w])")
CODE = re.compile(r"(?s)(```.*?```|~~~.*?~~~|`[^`\n]*`)")


def files() -> list[pathlib.Path]:
    root = pathlib.Path(".")
    out = [root / name for name in SCAN if (root / name).exists()]
    for folder, pattern in SCAN_GLOBS:
        out += [p for p in sorted(root.glob(f"{folder}/**/{pattern}"))
                if not any(part in SKIP_PARTS for part in p.parts)]
    return out


def main() -> int:
    problems, checked = [], 0
    for path in files():
        checked += 1
        text = CODE.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)),
                       path.read_text(encoding="utf-8"))
        for number, line in enumerate(text.splitlines(), 1):
            if BAD.search(line):
                problems.append(f"{path}:{number}: {line.strip()[:100]}")
    if problems:
        print(f"size values a person cannot read ({len(problems)}):")
        for problem in problems:
            print(problem)
        print("write them as KB/MB with one decimal instead (445.6 KB, 2.8 MB); "
              "quoted command output inside backticks is exempt")
        return 1
    print(f"size units readable: {checked} doc files checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
