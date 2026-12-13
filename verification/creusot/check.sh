#!/usr/bin/env bash
# A control for the two-resident barrier, following the IDApTIK kernel gate.
# Never modify the working tree or reuse a previous translation.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
kernel=$here/../../crates/sop-ward/src/kernel.rs
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# A real counterexample, not just a solver timeout. Even the mutant must
# compile. One ready vote must NOT move the clock.
sed 's/if phase < 3 && margaret && dennis {/if phase < 3 \&\& (margaret || dennis) {/' "$kernel" > "$tmp/mutant.rs"
rustc --edition=2024 --test "$kernel" -o "$tmp/clean-test"
"$tmp/clean-test"
rustc --edition=2024 --test "$tmp/mutant.rs" -o "$tmp/bad-test"
if "$tmp/bad-test" > "$tmp/result" 2>&1; then
    echo 'One-vote mutant survived' >&2; exit 1
fi
grep -F 'tests::every_stock_and_phase_boundary ... FAILED' "$tmp/result"
echo 'Executable control caught the one-vote mutant. This is NOT a proof.'
if [[ ${1:-} == --test-only ]]; then exit 0; fi
if ! command -v cargo-creusot >/dev/null; then
    echo 'OPEN: install Creusot 0.15.0 and its provers to check the contracts.' >&2; exit 3
fi
cargo creusot version | tee "$tmp/versions"
grep -Fx 'cargo-creusot 0.15.0' "$tmp/versions"
grep -Fx 'Rust toolchain nightly-2026-08-03' "$tmp/versions"

translate() {
    local ws=$tmp/$1
    mkdir -p "$ws/verification/creusot" "$ws/crates/sop-ward/src"
    ln -s "$2" "$ws/crates/sop-ward/src/kernel.rs"
    cp "$here/Cargo.toml" "$here/why3find.json" "$ws/verification/creusot/"
    cd "$ws/verification/creusot"
    export CARGO_TARGET_DIR=$ws/target
    cargo creusot --only coma --span-mode relative
    for goal in advance brew sightings visible_board traverse_site_door; do
        cargo creusot --only prove --dry-run-why3find "sop_ward_contracts_rlib::$goal"
    done
}

translate clean "$kernel"
cargo creusot --only prove --no-cache 2>&1 | tee "$tmp/proof"
grep -Eq 'Proved \(([3-9]|[1-9][0-9]+) files\)' "$tmp/proof"
translate bad "$tmp/mutant.rs"
if cargo creusot --only prove --no-cache >"$tmp/refusal" 2>&1; then
    echo 'Unexpected proof of the one-vote mutant' >&2; exit 1
fi
# Translation/setup errors do not count as detecting the intended fault.
sed -E 's/\x1b\[[0-9;]*m//g' "$tmp/refusal" | tee "$tmp/plain"
grep -Eq ': proof failed$' "$tmp/plain"
grep -Eq '^ *Goal Coma\.vc_advance: ✘' "$tmp/plain"
grep -Eq '^Error: [1-9][0-9]* unproved file' "$tmp/plain"
if grep -E '^ *Goal [^ ]+: ✘' "$tmp/plain" | grep -Ev '^ *Goal Coma\.vc_advance: ✘'; then
    echo 'Unrelated proof failure on the mutant' >&2; exit 1
fi
