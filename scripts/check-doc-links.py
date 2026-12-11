#!/usr/bin/env python3
"""Check that every relative link inside the docs still resolves.

The docs are split by language and OS, so a page is moved or renamed more often
than the links to it are updated. This checks the markdown links in README.md,
README.ja.md and docs/ against the files on disk and exits 1 when one is broken.
Anchor-only links (#section), http(s) URLs and mailto: are skipped: the split
pages link to each other across language and OS folders, and only the local ones
can be verified here.

A line containing only an ellipsis is reported too: it is what a trimmed list
looks like when the item that was cut out was never written back.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)")

def docs_files():
    files = [os.path.join(ROOT, name) for name in ("README.md", "README.ja.md")]
    for dirpath, _dirs, names in os.walk(os.path.join(ROOT, "docs")):
        files += [os.path.join(dirpath, n) for n in sorted(names) if n.endswith(".md")]
    return files

def main():
    broken, checked = [], 0
    for path in docs_files():
        with open(path, encoding="utf-8") as handle:
            for lineno, line in enumerate(handle, 1):
                if line.strip() in ("…", "..."):
                    broken.append((path, lineno, "…", "list item elided"))
                for target in LINK.findall(line):
                    if target.startswith(("http://", "https://", "mailto:", "#")):
                        continue
                    checked += 1
                    if target.startswith("/"):
                        broken.append((path, lineno, target, "absolute path"))
                        continue
                    resolved = os.path.normpath(
                        os.path.join(os.path.dirname(path), target.split("#")[0])
                    )
                    if not os.path.exists(resolved):
                        broken.append((path, lineno, target, "missing"))
    broken += unindexed_pages()
    for path, lineno, target, why in broken:
        print(f"{os.path.relpath(path, ROOT)}:{lineno}: {why}: {target}")
    print(f"local links checked: {checked} broken: {len(broken)}")
    return 1 if broken else 0


def unindexed_pages():
    """The page table in each language index is kept by hand, so a new page can
    exist without ever being listed. Report those as broken."""
    findings = []
    for language in ("en", "ja"):
        index = os.path.join(ROOT, "docs", language, "README.md")
        if not os.path.exists(index):
            continue
        with open(index, encoding="utf-8") as handle:
            text = handle.read()
        for dirpath, _dirs, names in os.walk(os.path.join(ROOT, "docs", language)):
            for name in sorted(names):
                # the language index lists every page of its own tree by design,
                # so a page that is absent from it was forgotten
                if not name.endswith(".md") or name == "README.md":
                    continue
                page = os.path.relpath(os.path.join(dirpath, name), ROOT)
                if page not in text and os.path.basename(dirpath) + "/" + name not in text:
                    findings.append((index, 1, page, "not listed in the index"))
    return findings

if __name__ == "__main__":
    sys.exit(main())
