#!/usr/bin/env bash
# Read-only check: is the instance for <run> worth driving? Exit 0 only if every check passes.
# Usage: doctor.sh <run>
set -uo pipefail
source "$(dirname "$0")/_common.sh"
RUN="${1:-}"; R="$(run_dir "$RUN")"; fail=0
ok() { echo "ok    $*"; }; bad() { echo "FAIL  $*"; fail=1; }
PID="$(run_pid "$RUN")"
if [ -n "$PID" ] && kill -0 "$PID" 2>/dev/null; then ok "process $PID alive"; else bad "no live process for run '$RUN'"; fi
if [ -n "$PID" ]; then
  CMD="$(ps -p "$PID" -o command= 2>/dev/null)"
  [[ "$CMD" == "$BIN"* ]] && ok "pid is this repo's debug binary" || bad "pid $PID is not $BIN ($CMD)"
  [ "$(cat "$R/data/instance.pid" 2>/dev/null)" = "$PID" ] && ok "owns isolated data dir $R/data" || bad "data/instance.pid does not match $PID (instance not isolated, or forwarded to another one)"
  W="$(win_line "$PID")"; [ -n "$W" ] && ok "window: $W" || bad "no on-screen window for $PID"
fi
NEWER="$(find "$REPO/src" "$REPO/Cargo.toml" "$REPO/assets" -newer "$BIN" -type f 2>/dev/null | head -3)"
[ -z "$NEWER" ] && ok "binary is newer than src/, assets/ and Cargo.toml" || bad "binary is stale; rebuild (cargo build). Newer: $NEWER"
osascript -e 'tell application "System Events" to get name of first process whose frontmost is true' >/dev/null 2>&1 \
  && ok "System Events reachable (Accessibility granted)" || bad "System Events refused — grant Accessibility to the terminal/agent host"
T="$(mktemp -t skrivr-doctor).png"; screencapture -x -o -R 0,0,10,10 "$T" 2>/dev/null && [ -s "$T" ] && ok "screencapture works" || bad "screencapture failed — grant Screen Recording"; rm -f "$T"
exit $fail
