#!/bin/sh
# Compare the executable contract with the fixture consumed by both suites.
set -eu
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp Main.idr "$work/"
(
  cd "$work"
  idris2 --check Main.idr
  idris2 --cg node --exec main Main.idr > actual.tsv
)
test -s "$work/actual.tsv"
diff -u v1.tsv "$work/actual.tsv"
