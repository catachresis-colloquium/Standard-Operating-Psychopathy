#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
cargo build --locked --offline --bin sop-ward --target-dir "$root/target"
cargo build --locked --offline --manifest-path crates/sop-cutaway/Cargo.toml --features desktop --target-dir "${CUTAWAY_TARGET:-$root/crates/sop-cutaway/target}"
exec "${CUTAWAY_TARGET:-$root/crates/sop-cutaway/target}/debug/sop-cutaway" "$root/target/debug/sop-ward" "$@"
