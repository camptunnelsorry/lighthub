#!/usr/bin/env python3
"""Build a GitHub Release body from CHANGELOG.md for one tag.

Usage: python3 scripts/release-notes.py <tag> [outfile]
  e.g. python3 scripts/release-notes.py v0.1.13 release-notes.md

Rules (no git needed, works on CI runners):
  1. Override file docs/release-notes/<tag>.md wins if it exists.
     PREFERRED for every release: keep the body to simple bilingual bullet
     lists (English block, then 日本語 block) of what was added / fixed /
     changed. No verification notes, no measurements, no numbers.
  2. Otherwise every CHANGELOG "## " section whose heading contains the
     version number is concatenated (so v0.1.10 also picks up the
     "0.1.10維持の修正" follow-up section). Lines that look like
     measurements or numeric results are dropped from this fallback.
  3. If nothing matches, emit a short pointer instead of the old boilerplate.
A footer linking the full CHANGELOG is always appended.
"""
import os
import re
import sys

# fallback filter: drop measurement / verification lines from CHANGELOG text
MEASURE_RE = re.compile(
    r"実測|実機|再測|計測|検証機|bench|VmRSS|VmHWM|WorkingSet|RSS\b"
    r"|bytes|kB\b|MB\b|GB\b|\bms\b|\d[\d,.]*\s*(秒|Hz|%)|PID\b|RC=|run\s*#"
)
HEADING_RE = re.compile(r"^#{2,4}\s*(数値|Numbers)")


def keep_line(line):
    return not (MEASURE_RE.search(line) or HEADING_RE.match(line))


def filter_lines(text):
    return "\n".join(l for l in text.splitlines() if keep_line(l)).strip()


def section_of(headings, text, ver):
    """Return CHANGELOG sections whose heading mentions version `ver`."""
    parts = []
    starts = [m.start() for m in re.finditer(r"(?m)^## ", text)]
    for i, h in enumerate(starts):
        end = starts[i + 1] if i + 1 < len(starts) else len(text)
        section = text[h:end]
        heading = section.split("\n", 1)[0]
        if re.search(r"(?<![\d.])" + re.escape(ver) + r"(?!\d)", heading):
            body = section.strip()
            body = re.sub(r"^#+\s*", "", body)          # drop the "## " marker
            body = re.sub(r"\n---\s*$", "", body)       # drop separator line
            parts.append(body.strip())
    return parts


def main():
    if len(sys.argv) < 2:
        sys.exit("usage: release-notes.py <tag> [outfile]")
    tag = sys.argv[1].strip()
    ver = tag[1:] if tag.startswith("v") else tag
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

    override = os.path.join(root, "docs", "release-notes", tag + ".md")
    if os.path.exists(override):
        with open(override, encoding="utf-8") as f:
            body = f.read().strip()
    else:
        with open(os.path.join(root, "CHANGELOG.md"), encoding="utf-8") as f:
            text = f.read()
        parts = [filter_lines(p) for p in section_of(None, text, ver)]
        parts = [p for p in parts if p]
        if parts:
            body = "\n\n---\n\n".join(parts)
        else:
            body = (
                f"No changelog entry found for {tag}.\n"
                "See CHANGELOG.md in the repository."
            )
        sys.stderr.write(
            "warning: no override docs/release-notes/%s.md — prefer writing a "
            "short bilingual bullet list there\n" % tag
        )

    body += (
        "\n\n---\n\nFull changelog: "
        "https://github.com/camptunnelsorry/lighthub/blob/master/CHANGELOG.md"
    )

    if len(sys.argv) > 2:
        with open(sys.argv[2], "w", encoding="utf-8", newline="\n") as f:
            f.write(body + "\n")
    else:
        sys.stdout.write(body + "\n")


if __name__ == "__main__":
    main()
