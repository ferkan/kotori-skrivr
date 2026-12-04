#!/usr/bin/env bash
# Screenshot the run's window into target/verify-runs/<run>/evidence/<name>.png
# plus <name>.small.png (900px wide) for reading back cheaply.
# Usage: shot.sh <run> <name>
set -euo pipefail
source "$(dirname "$0")/_common.sh"
RUN="${1:-}"; NAME="${2:?name required}"; R="$(run_dir "$RUN")"; PID="$(run_pid "$RUN")"
W="$(win_line "$PID")"; [ -n "$W" ] || { echo "error: no window for run '$RUN'" >&2; exit 1; }
screencapture -x -o -l "${W%% *}" "$R/evidence/$NAME.png"
sips -Z 900 "$R/evidence/$NAME.png" --out "$R/evidence/$NAME.small.png" >/dev/null
echo "$R/evidence/$NAME.small.png"
