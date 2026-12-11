#!/usr/bin/env bash
# Build one release binary the same way the release assets are built.
#   usage: scripts/build-release.sh x86_64-unknown-linux-gnu
#          scripts/build-release.sh aarch64-unknown-linux-musl
#
# Why a nightly toolchain and -Z build-std: the precompiled std carries its panic
# and backtrace machinery, measured as 158,834 bytes (37.9%) of the 0.1.16 .text.
# Rebuilding std with -Z build-std and dropping the unwind tables takes the Linux
# binary from 577,344 to 431,544 bytes (-25.3%) and keeps panic messages intact;
# the `status` output of the resulting binary was byte-identical to 0.1.16 on the
# real device.
#
# A plain `cargo build --release` on stable still works and needs no setup; it
# just produces the larger binary. Nothing in src/ depends on nightly.
set -euo pipefail

TARGET="${1:?usage: build-release.sh <target triple>}"

rustup target add --toolchain nightly "$TARGET" >/dev/null 2>&1 || true

# the host ld rejects the musl errata linker flags, rust-lld ships with rustup
RUSTFLAGS="-C force-unwind-tables=n"
case "$TARGET" in
  *-musl) RUSTFLAGS="$RUSTFLAGS -C linker=rust-lld" ;;
esac
export RUSTFLAGS

cargo +nightly build --release \
  -Z build-std=core,alloc,std,panic_abort \
  --target "$TARGET"

BIN="target/$TARGET/release/liGhtHUB"
printf 'built: %s (%s bytes)\n' "$BIN" "$(stat -c%s "$BIN")"
