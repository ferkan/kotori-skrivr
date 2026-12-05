#!/usr/bin/env bash
# Build Kotori Skrivr.app, install it into /Applications, then delete target/.
#
# The install step is `make install-macos`, which quits the running app,
# replaces the installed bundle and unregisters the staging bundles. This
# script adds the cleanup: target/ holds the debug, release and scratch builds
# (often over 10 GB), and none of it is needed once the app is installed. The
# cost is that the next `cargo build`, `cargo test` or verification run starts
# cold and takes many minutes.
#
# Usage: scripts/build-macos-app.sh
set -euo pipefail

cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

[ "$(uname)" = Darwin ] || { echo "error: macOS only" >&2; exit 1; }
command -v cargo-bundle >/dev/null || { echo "error: cargo-bundle missing; run: cargo install cargo-bundle" >&2; exit 1; }

# A live verification instance runs a binary from target/debug. Deleting the
# tree under it would break that run, so stop here instead.
for pidfile in target/verify-runs/*/app.pid; do
  [ -f "$pidfile" ] || continue
  pid="$(cat "$pidfile")"
  if kill -0 "$pid" 2>/dev/null; then
    run="$(basename "$(dirname "$pidfile")")"
    echo "error: verification run '$run' is still live (pid $pid)." >&2
    echo "       Stop it with: .claude/skills/verify-skrivr/scripts/cleanup.sh $run" >&2
    exit 1
  fi
done

make install-macos

app="/Applications/Kotori Skrivr.app"
[ -x "$app/Contents/MacOS/skrivr" ] || { echo "error: $app was not installed; keeping target/" >&2; exit 1; }

before="$(du -sh target 2>/dev/null | cut -f1 | tr -d " " || echo 0)"
cargo clean --quiet
echo "Removed target/ ($before)."
