#!/usr/bin/env bash
# Scroll inside the run's window like a trackpad: pixel-unit wheel events at a
# point in WINDOW coordinates. Negative dy moves toward the end of the document.
# Usage: scroll.sh <run> <x>,<y> <dy-per-event> <events>
set -euo pipefail
source "$(dirname "$0")/_common.sh"
RUN="${1:-}"; XY="$2"; DY="$3"; N="$4"; PID="$(run_pid "$RUN")"
[ -n "$PID" ] && kill -0 "$PID" 2>/dev/null || { echo "error: no live instance for run '$RUN'" >&2; exit 1; }
read -r _ wx wy _ <<< "$(win_line "$PID")"
swift "$SCRIPTS/scroll.swift" "$((wx + ${XY%,*}))" "$((wy + ${XY#*,}))" "$DY" "$N"
sleep 0.8   # let egui's smoothing settle before a screenshot
