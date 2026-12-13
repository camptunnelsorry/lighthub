#!/usr/bin/env bash
# Everything that has to pass before a commit: unit tests on the stable
# toolchain, doc links, and the SAFETY notes on every unsafe block. The size
# check is here too: sizes in markdown are written as KB/MB with one decimal,
# because long byte strings are not something a person can read at a glance.
#
# Two things are deliberately not here. The release build lives in
# scripts/build-release.sh (nightly, cross targets), and the install manifests
# are checked on a schedule by scripts/check-manifests.py, because that one
# compares against the release that is already published.
#
# rustfmt is a rustup component, not a crate dependency:
#   rustup component add rustfmt
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --check
cargo test --release
python3 scripts/check-doc-links.py
python3 scripts/check-size-units.py
python3 scripts/safety-notes.py --check

echo "checks passed"
