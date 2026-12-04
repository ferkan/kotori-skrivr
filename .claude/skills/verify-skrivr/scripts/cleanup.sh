#!/usr/bin/env bash
# Stop the instance this run started (by recorded pid only — never by process name),
# delete its data/ and work/ scratch, and keep evidence/ (app.log is moved into it).
# Usage: cleanup.sh <run>
set -uo pipefail
source "$(dirname "$0")/_common.sh"
RUN="${1:-}"; R="$(run_dir "$RUN")"
[ -d "$R" ] || { echo "nothing to clean for '$RUN'"; exit 0; }
PID="$(run_pid "$RUN")"
if [ -n "$PID" ] && kill -0 "$PID" 2>/dev/null; then
  if [[ "$(ps -p "$PID" -o command=)" == "$BIN"* ]]; then
    kill -TERM "$PID"; for _ in $(seq 1 20); do kill -0 "$PID" 2>/dev/null || break; sleep 0.25; done
    kill -0 "$PID" 2>/dev/null && kill -KILL "$PID"
    echo "stopped pid $PID"
  else echo "warning: pid $PID is not our binary; left it alone" >&2; fi
fi
mkdir -p "$R/evidence"; [ -f "$R/app.log" ] && mv "$R/app.log" "$R/evidence/app.log"
rm -rf "$R/data" "$R/work" "$R/app.pid"
echo "evidence kept: $R/evidence"; ls "$R/evidence"
