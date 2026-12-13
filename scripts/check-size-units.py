#!/usr/bin/env python3
"""Fail when a markdown file states a size with long digit strings.

Sizes in this repository are written the way a person reads them: kilobytes or
megabytes with at most one decimal (445.6 KB, 2.8 MB). Raw byte counts stay
only where they are below 1000 (frame layouts, protocol fields, small diffs) or
inside a code block quoting command output.

Scanned: README.md, README.ja.md, CHANGELOG.md, docs/**/*.md
Ignored: fenced code blocks, release notes (their convention is no numbers).

usage: python3 scripts/check-size-units.py
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SCAN = ["README.md", "README.ja.md", "CHANGELOG.md"]
FENCE = re.compile(r"^\s*(```|~~~)")
# 1,234 / 445,600 followed by a size unit, or a bare run of 5+ digits in front
# of one. A thousands separator or a run this long is what makes the number hard
# to read; counts under 1000 stay written in bytes on purpose.
BAD = re.compile(r"(?:\d{1,3}(?:,\d{3})+|\d{5,})\s*(?:bytes|バイト|kB|B)(?![\w])")


def main() -> int:
    files = [ROOT / name for name in SCAN]
    files += sorted((ROOT / "docs").rglob("*.md"))
    bad = []
    for path in files:
        if not path.is_file() or "release-notes" in path.parts:
            continue
        inside_fence = False
        for lineno, line in enumerate(
                path.read_text(encoding="utf-8").splitlines(), 1):
            if FENCE.match(line):
                inside_fence = not inside_fence
                continue
            if inside_fence:
                continue
            m = BAD.search(line)
            if m:
                bad.append(f"{path.relative_to(ROOT)}:{lineno}: {m.group(0)}")
    if bad:
        print(f"size values a person cannot read ({len(bad)}):")
        for line in bad:
            print(f"  {line}")
        print("write them as KB/MB with one decimal instead (445.6 KB, 2.8 MB)")
        return 1
    print(f"size units readable: {len(files)} markdown files checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
