#!/usr/bin/env python3
"""Check the install manifests against the release that is actually published.

Every release needs the same three files moved to a new version and, for two of
them, a new sha256 of an asset that only exists after CI built it. Writing those
hashes by hand once produced the wrong one (a local build instead of the
published asset), so the values are read from the GitHub release API instead.

    python3 scripts/check-manifests.py          report drift, exit 1 if any
    python3 scripts/check-manifests.py --fix    rewrite them from the release
"""
import hashlib
import json
import re
import sys
import urllib.request

REPO = "camptunnelsorry/lighthub"
API = f"https://api.github.com/repos/{REPO}/releases/latest"
UA = {"User-Agent": "lighthub-manifest-check"}

MANIFESTS = [
    "bucket/lighthub.json",
    "packaging/winget/CamptunnelSorry.liGhtHUB.yaml",
    "packaging/aur/PKGBUILD",
]


def get(url: str) -> bytes:
    with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=60) as r:
        return r.read()


def latest_release() -> dict:
    rel = json.loads(get(API).decode())
    out = {"tag": rel["tag_name"], "version": rel["tag_name"].lstrip("v")}
    for asset in rel["assets"]:
        name = asset["name"]
        if name.endswith("-windows-x86_64.zip"):
            out["windows"] = (asset["browser_download_url"], asset["digest"].removeprefix("sha256:"))
        if name.endswith("-linux-x86_64.tar.gz"):
            out["linux_x86_64"] = (asset["browser_download_url"], asset["digest"].removeprefix("sha256:"))
        if name.endswith("-linux-aarch64.tar.gz"):
            out["linux_aarch64"] = (asset["browser_download_url"], asset["digest"].removeprefix("sha256:"))
    # The AUR package builds from the source archive, which is not an asset.
    archive = f"https://github.com/{REPO}/archive/refs/tags/{out['tag']}.tar.gz"
    out["source_url"] = archive
    out["source_hash"] = hashlib.sha256(get(archive)).hexdigest()
    return out


def cargo_version() -> str:
    text = open("Cargo.toml").read()
    return re.search(r'^version = "([^"]+)"', text, re.M).group(1)


def check(path: str, want: dict) -> list:
    """Return (line, have, want) for each value in a manifest that is stale."""
    text = open(path).read()
    bad = []
    if path.endswith("PKGBUILD"):
        # 'SKIP' is a legitimate choice (the AUR build is reproducible from the
        # tag); a filled-in hash has to be the published archive's.
        stated = re.search(r"^sha256sums=\('([0-9a-f]{64})'\)", text, re.M)
        if stated and stated.group(1) != want["source_hash"]:
            bad.append(("source_hash", stated.group(1), want["source_hash"]))
    for key, pattern in PATTERNS[path]:
        found = re.search(pattern, text, re.M)
        if not found:
            bad.append((key, "not found in the file", want[key]))
        elif found.group(1) != want[key]:
            bad.append((key, found.group(1), want[key]))
    return bad


# What each file must say. Regexes capture only the value.
PATTERNS = {
    "bucket/lighthub.json": [
        ("version", r'"version": "([^"]+)"'),
        ("windows_url", r'"url": "(https://[^"]+windows-x86_64\.zip)"'),
        ("windows_hash", r'"hash": "([0-9a-f]{64})"'),
    ],
    "packaging/winget/CamptunnelSorry.liGhtHUB.yaml": [
        ("version", r"^PackageVersion: (\S+)"),
        ("windows_url", r"^    InstallerUrl: (\S+)"),
        ("windows_hash", r"^    InstallerSha256: ([0-9a-f]{64})"),
    ],
    "packaging/aur/PKGBUILD": [
        ("version", r"^pkgver=(\S+)"),
    ],
}

REWRITE = {
    "bucket/lighthub.json": [
        ("version", r'"version": "[^"]+"', lambda v: f'"version": "{v}"'),
        ("windows_url", r'"url": "https://[^"]+windows-x86_64\.zip"', lambda v: f'"url": "{v}"'),
        ("windows_hash", r'"hash": "[0-9a-f]{64}"', lambda v: f'"hash": "{v}"'),
    ],
    "packaging/winget/CamptunnelSorry.liGhtHUB.yaml": [
        ("version", r"^PackageVersion: \S+", lambda v: f"PackageVersion: {v}", re.M),
        ("windows_url", r"^    InstallerUrl: \S+", lambda v: f"    InstallerUrl: {v}", re.M),
        ("windows_hash", r"^    InstallerSha256: [0-9a-f]{64}", lambda v: f"    InstallerSha256: {v}", re.M),
    ],
    "packaging/aur/PKGBUILD": [
        ("version", r"^pkgver=\S+", lambda v: f"pkgver={v}", re.M),
    ],
}


def fix(path: str, want: dict) -> int:
    text = open(path).read()
    changed = 0
    for rule in REWRITE[path]:
        key, pattern, build = rule[0], rule[1], rule[2]
        flags = rule[3] if len(rule) > 3 else 0
        # count=1: the concrete value is the first match. The scoop manifest
        # also carries an "autoupdate" template with a literal $version, which
        # must keep its placeholder.
        new = re.sub(pattern, build(want[key]), text, count=1, flags=flags)
        if new != text:
            changed += 1
            text = new
    if changed:
        open(path, "w").write(text)
    return changed


def main() -> int:
    fix_it = "--fix" in sys.argv
    rel = latest_release()
    want = {
        "version": rel["version"],
        "windows_url": rel["windows"][0],
        "windows_hash": rel["windows"][1],
        "source_hash": rel["source_hash"],
    }
    problems = 0
    print(f"published release: {rel['tag']}")
    for name in ("windows", "linux_x86_64", "linux_aarch64"):
        if name in rel:
            print(f"  {name:14} {rel[name][1]}")
    print(f"  {'source (AUR)':14} {rel['source_hash']}")
    mine = cargo_version()
    if mine != rel["version"]:
        # A newer Cargo.toml than the published release is normal between a
        # version bump and the tag; an older one means the manifests are behind.
        note = "ahead of the published release (normal before tagging)" if mine > rel["version"] else "BEHIND the published release"
        print(f"Cargo.toml {mine}: {note}")
        if mine < rel["version"]:
            problems += 1
    for path in MANIFESTS:
        bad = check(path, want)
        if not bad:
            print(f"{path}: matches")
            continue
        problems += len(bad)
        if fix_it:
            n = fix(path, want)
            print(f"{path}: rewrote {n} value(s)")
            still = check(path, want)
            problems += len(still) - len(bad)
            for key, have, exp in still:
                print(f"  still wrong: {key}: {have} != {exp}")
        else:
            for key, have, exp in bad:
                print(f"{path}: {key} is {have}, release says {exp}")
    if problems and not fix_it:
        print("run with --fix to rewrite the manifests")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
