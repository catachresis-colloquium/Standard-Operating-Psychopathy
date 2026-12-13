#!/bin/sh
# SPDX-License-Identifier: MPL-2.0
set -eu
cd "$(dirname "$0")/.."
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
cp sop sop-playtest "$scratch/"
cd "$scratch"
mkdir -p target/release
cat >target/release/sop-parish <<'GAME'
#!/bin/sh
test "$#" -eq 1 && test "$1" = --first-shift || exit 8
echo play >>trace
exit "${GAME_STATUS:-0}"
GAME
chmod +x target/release/sop-parish
./sop --playtest
./sop-playtest
test "$(cat trace)" = "$(printf 'play\nplay')"
cat >target/release/sop-hub <<'HUB'
#!/bin/sh
echo menu >>trace
if test -e started; then exit 0; fi
touch started
exit "${HUB_STATUS:-42}"
HUB
chmod +x target/release/sop-hub
: >trace
./sop
test "$(cat trace)" = "$(printf 'menu\nplay\nmenu')"
: >trace
./sop
test "$(cat trace)" = menu
rm started
: >trace
HUB_STATUS=7 ./sop 2>/dev/null && exit 1 || test "$?" = 7
test "$(cat trace)" = menu
rm started
: >trace
GAME_STATUS=9 ./sop && exit 1 || test "$?" = 9
test "$(cat trace)" = "$(printf 'menu\nplay')"
if ./sop --bogus 2>/dev/null; then exit 1; fi
echo 'Direct, handoff, return, close and error paths passed.'
