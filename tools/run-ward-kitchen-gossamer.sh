#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# A private local child pair; no CLI defaults, watcher or Gossamer IPC.
set +x
set -euo pipefail
umask 077
if (( $# < 1 || $# > 2 )) || [[ ${2:-} != '' && ${2:-} != --drawer ]]; then
  echo 'Usage: bash tools/run-ward-kitchen-gossamer.sh /path/to/kitchen-host [--drawer]' >&2
  exit 2
fi
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
host=$(realpath -- "$1")
ward="$root/target/debug/sop-ward"
if [[ ! -x $host || ! -x $ward ]]; then
  echo 'Build the kitchen host and Rust binary before launching.' >&2
  exit 2
fi
scratch=$(mktemp -d)
ward_pid=''
host_pid=''
cleanup() {
  local pid
  for pid in "$ward_pid" "$host_pid"; do
    [[ -z $pid ]] || kill -TERM "$pid" 2>/dev/null || :
  done
  for pid in "$ward_pid" "$host_pid"; do
    [[ -z $pid ]] || wait "$pid" 2>/dev/null || :
  done
  rm -rf -- "$scratch"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP
mkfifo -- "$scratch/ready"
# The parent opens both sides only while launching, so no child inherits it.
exec 3<>"$scratch/ready"
args=(--live-kitchen --launch-link-fd 3)
if [[ ${2:-} == --drawer ]]; then args+=(--drawer); fi
# Stdout is loggable and must never carry the bearer secret. The private
# link travels only on the inherited descriptor into the umask-077 FIFO.
"$ward" "${args[@]}" >"$scratch/ward.out" 3>"$scratch/ready" &
ward_pid=$!
if ! IFS= read -r -t 5 launch_line <&3 ||
  [[ ! $launch_line =~ ^Open\ this\ private\ local\ URL:\ (http://127\.0\.0\.1:[0-9]{1,5}/#[0-9a-f]{48})$ ]]; then
  echo 'The Rust kitchen did not provide a valid private endpoint.' >&2
  exit 1
fi
link=${BASH_REMATCH[1]}
exec 3>&-
mkdir -- "$scratch/data" "$scratch/cache" "$scratch/config"
XDG_DATA_HOME="$scratch/data" XDG_CACHE_HOME="$scratch/cache" XDG_CONFIG_HOME="$scratch/config" \
  "$host" <<<"$link" &
host_pid=$!
unset link launch_line BASH_REMATCH
finished=''
result=0
wait -n -p finished "$ward_pid" "$host_pid" || result=$?
if [[ ${finished:-} == "$host_pid" ]]; then
  host_pid=''
  exit "$result"
fi
if [[ ${finished:-} == "$ward_pid" ]]; then
  ward_pid=''
  echo 'The Rust kitchen stopped. Closing the window without restarting the session.' >&2
  exit 1
fi
echo 'A kitchen process exited before supervision was established.' >&2
exit 1
