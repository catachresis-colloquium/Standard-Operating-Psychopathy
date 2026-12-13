#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
set -euo pipefail
cd "$(dirname "$0")/.."
: "${GOSSAMER_SRC:?Set GOSSAMER_SRC to the pinned Gossamer checkout described in README.md}"
interface="$GOSSAMER_SRC/src/interface"
lib="$interface/ffi/zig-out/lib"
[[ -r "$lib/libgossamer.so" ]] || { echo 'Build the Gossamer shared library first.' >&2; exit 1; }
flags=$(pkg-config --cflags --libs gtk+-3.0 webkit2gtk-4.1)
read -ra gtk <<< "${flags//-pthread/}"
cargo build --release --locked --manifest-path crates/sop-parish/Cargo.toml --target-dir target
cp -L "$lib/libgossamer.so" target/release/
zig build-exe tools/sop_hub.zig -O ReleaseSafe -mcpu=baseline -lc \
    -I "$interface" -L "$lib" -rpath '$ORIGIN' -lgossamer "${gtk[@]}" \
    -femit-bin=target/release/sop-hub
