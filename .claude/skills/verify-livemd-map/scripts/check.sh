#!/usr/bin/env bash
# Run the bounded exhaustive check of the live-markdown column mapping.
# Usage: check.sh            full bounds (~95 s debug): 4 symbols x 23, 6 symbols x 12
#        check.sh quick      inner-loop bounds (~5 s):  3 symbols x 23, 5 symbols x 12
#        LIVEMD_FULL_LEN=5 LIVEMD_DENSE_LEN=7 check.sh   wider, by hand (slow)
# Prints "PASS livemd map: …" or "COUNTEREXAMPLE line … (Context): <property> …". Exit 0 only on PASS.
set -euo pipefail
cd "$(dirname "$0")/../../../.."
export PATH="$HOME/.cargo/bin:$PATH"
if [ "${1:-}" = quick ]; then export LIVEMD_FULL_LEN="${LIVEMD_FULL_LEN:-3}" LIVEMD_DENSE_LEN="${LIVEMD_DENSE_LEN:-5}"; fi
out="$(cargo test --bin skrivr livemd::bounded_check -- --ignored --nocapture 2>&1)" || true
echo "$out" | grep -E '^(PASS|COUNTEREXAMPLE)|^    [A-Z] |^error(\[|:)' || { echo "$out" | tail -30; exit 1; }
echo "$out" | grep -q '^PASS livemd map' 
