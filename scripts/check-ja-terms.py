#!/usr/bin/env python3
"""Check the Japanese wording: no Chinese-style wording in docs or output strings.

The project's Japanese must read as ordinary Japanese. Gamer shorthand and
Chinese-style compounds (機体 for the mouse, 机器, 设备, 设置 ...) are what a
Japanese reader notices first, so they are kept out of README, docs, release
notes and the strings the CLI prints.

Words live in terms.txt (one per line). The scan covers the Japanese files only:
*.md written for the ja docs plus README.ja.md / CHANGELOG.md, and the Rust
source (which holds both languages side by side).

Usage: python3 scripts/check-ja-terms.py
"""
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
TERMS = HERE / "ja-terms.list"

# files that are English only; ja strings cannot appear in them anyway
SKIP_DIRS = {"target", ".git", "docs/en", "bench/wintarget", "bench/x16"}


def scan_roots():
    roots = [
        pathlib.Path("docs"),
        pathlib.Path("src"),
        pathlib.Path("tray"),
        pathlib.Path("bench"),
        pathlib.Path("scripts"),
        pathlib.Path("."),
    ]
    for root in roots:
        if not root.exists():
            continue
        if root == pathlib.Path("."):
            yield from sorted(p for p in root.iterdir() if p.is_file())
            continue
        for p in sorted(root.rglob("*")):
            if not p.is_file():
                continue
            parts = set(p.parts)
            if parts & SKIP_DIRS:
                continue
            yield p


def main():
    if not TERMS.exists():
        print(f"missing {TERMS}", file=sys.stderr)
        return 1
    terms = [t.strip() for t in TERMS.read_text(encoding="utf-8").splitlines() if t.strip()]
    if not terms:
        print("ja-terms.list is empty", file=sys.stderr)
        return 1

    hits = []
    checked = 0
    for p in scan_roots():
        if p.suffix not in {".md", ".rs", ".qml", ".sh", ".py", ".json", ".toml", ".service", ".rules"}:
            continue
        if p.name in {"check-ja-terms.py", "ja-terms.list"}:
            continue  # this check names the words it looks for
        try:
            text = p.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        checked += 1
        for lineno, line in enumerate(text.splitlines(), 1):
            # a word inside `backticks` is named, not used: that is how a changelog
            # or a comment quotes the wording it says to avoid
            line = re.sub(r"`[^`]*`", "", line)
            for term in terms:
                if term in line:
                    hits.append((str(p), lineno, term, line.strip()[:100]))

    for path, lineno, term, line in hits:
        print(f"{path}:{lineno}: 「{term}」 {line}")
    if hits:
        print(f"japanese wording: {len(hits)} hit(s) in {checked} files "
              f"(replace with ordinary Japanese; see scripts/ja-terms.list)")
        return 1
    print(f"japanese wording ok: {len(terms)} terms, {checked} files checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
