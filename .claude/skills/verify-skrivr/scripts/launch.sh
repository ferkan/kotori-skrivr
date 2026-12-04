#!/usr/bin/env bash
# Launch an isolated Kotori Skrivr instance for verification.
# Usage: launch.sh <run> [file-or-dir ...]   (paths relative to the run's work/ dir, or absolute)
# Creates target/verify-runs/<run>/{data,work,evidence}. Prints "READY pid=<pid> win=<id>" when the window is up.
set -euo pipefail
source "$(dirname "$0")/_common.sh"
RUN="${1:-}"; R="$(run_dir "$RUN")"; shift || true
[ -x "$BIN" ] || { echo "error: $BIN missing — run: cargo build (see ferrite-build skill)" >&2; exit 1; }
if [ -f "$R/app.pid" ] && kill -0 "$(cat "$R/app.pid")" 2>/dev/null; then
  echo "error: run '$RUN' already has a live instance (pid $(cat "$R/app.pid")). Clean it up first." >&2; exit 1
fi
mkdir -p "$R/data" "$R/work" "$R/evidence"
ARGS=()
for p in "$@"; do case "$p" in /*) ARGS+=("$p");; *) ARGS+=("$R/work/$p");; esac; done
cd "$REPO"   # fonts resolve from assets/ relative to cwd
FERRITE_DATA_DIR="$R/data" nohup "$BIN" --log-level "${SKRIVR_LOG_LEVEL:-info}" ${ARGS[@]+"${ARGS[@]}"} > "$R/app.log" 2>&1 &
PID=$!; echo "$PID" > "$R/app.pid"
for _ in $(seq 1 60); do
  kill -0 "$PID" 2>/dev/null || { echo "error: app exited during startup; tail of log:" >&2; tail -20 "$R/app.log" >&2; exit 1; }
  W="$(win_line "$PID")"
  if [ -n "$W" ]; then sleep 1; echo "READY pid=$PID win=${W%% *} title=\"$(echo "$W" | cut -d' ' -f6-)\""; exit 0; fi
  sleep 0.5
done
echo "error: no window after 30s (pid $PID still running). Run cleanup.sh $RUN." >&2; exit 1
