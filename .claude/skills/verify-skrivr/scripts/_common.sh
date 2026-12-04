# Shared paths for verify-skrivr helpers. Sourced, not run.
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../../.." && pwd)"
SCRIPTS="$REPO/.claude/skills/verify-skrivr/scripts"
BIN="$REPO/target/debug/skrivr"
run_dir() { [ -n "${1:-}" ] || { echo "error: run name required" >&2; exit 2; }; echo "$REPO/target/verify-runs/$1"; }
run_pid() { cat "$(run_dir "$1")/app.pid" 2>/dev/null; }
win_line() { { swift "$SCRIPTS/winid.swift" "$1" 2>/dev/null || true; } | head -1; }  # no window yet is not an error
