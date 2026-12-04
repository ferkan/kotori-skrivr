#!/usr/bin/env bash
# Bring the run's window to front and send input. Each argument is one step:
#   type:<text>          type literal text
#   cmd+s, cmd+shift+s, ctrl+tab, alt+x ...  chord: modifiers are HELD with key down/up
#                        (single-shot `using command down` is dropped by the app — see SKILL.md)
#   key:<name>           return tab escape delete fwddelete left right up down home end pageup pagedown f1..f12 space
#   cmd+key:<name>       chord with a named key, e.g. cmd+key:down
#   sleep:<seconds>
#   click:<x>,<y>        click at a point in WINDOW coordinates (points, origin top-left of the window)
# Usage: keys.sh <run> step [step ...]
set -euo pipefail
source "$(dirname "$0")/_common.sh"
RUN="${1:-}"; shift || true; PID="$(run_pid "$RUN")"
[ -n "$PID" ] && kill -0 "$PID" 2>/dev/null || { echo "error: no live instance for run '$RUN'" >&2; exit 1; }
code() { case "$1" in
  return) echo 36;; tab) echo 48;; space) echo 49;; delete) echo 51;; escape) echo 53;; fwddelete) echo 117;;
  left) echo 123;; right) echo 124;; down) echo 125;; up) echo 126;; home) echo 115;; end) echo 119;;
  pageup) echo 116;; pagedown) echo 121;; f1) echo 122;; f2) echo 120;; f3) echo 99;; f4) echo 118;;
  f5) echo 96;; f6) echo 97;; f7) echo 98;; f8) echo 100;; f9) echo 101;; f10) echo 109;; f11) echo 103;; f12) echo 111;;
  *) echo "error: unknown key '$1'" >&2; exit 2;; esac; }
esc() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g'; }
# System Events lists a freshly launched process only after a delay; wait for it
# instead of failing with "Can't get process … Invalid index (-1719)".
for _ in $(seq 1 20); do
  [ "$(osascript -e "tell application \"System Events\" to exists (first process whose unix id is $PID)" 2>/dev/null)" = true ] && break
  sleep 0.5
done
S=("tell application \"System Events\" to set frontmost of (first process whose unix id is $PID) to true" "delay 0.4")
for step in "$@"; do
  case "$step" in
    type:*) S+=("tell application \"System Events\" to keystroke \"$(esc "${step#type:}")\"" "delay 0.2");;
    sleep:*) S+=("delay ${step#sleep:}");;
    click:*)
      xy="${step#click:}"; W="$(win_line "$PID")"; read -r _ wx wy _ <<< "$W"
      S+=("tell application \"System Events\" to click at {$((wx + ${xy%,*})), $((wy + ${xy#*,}))}" "delay 0.4");;
    key:*) S+=("tell application \"System Events\" to key code $(code "${step#key:}")" "delay 0.15");;
    *+*)
      mods="${step%+*}"; k="${step##*+}"; IFS='+' read -ra M <<< "$mods"
      if [[ "$step" == *"+key:"* ]]; then mods="${step%%+key:*}"; k="key:${step##*+key:}"; IFS='+' read -ra M <<< "$mods"; fi
      for m in "${M[@]}"; do case "$m" in cmd) m=command;; ctrl) m=control;; alt|opt) m=option;; shift) ;; *) echo "error: bad modifier '$m'" >&2; exit 2;; esac
        S+=("tell application \"System Events\" to key down $m" "delay 0.08"); done
      if [[ "$k" == key:* ]]; then S+=("tell application \"System Events\" to key code $(code "${k#key:}")")
      else S+=("tell application \"System Events\" to keystroke \"$(esc "$k")\""); fi
      S+=("delay 0.08")
      for m in "${M[@]}"; do case "$m" in cmd) m=command;; ctrl) m=control;; alt|opt) m=option;; esac
        S+=("tell application \"System Events\" to key up $m"); done
      S+=("delay 0.3");;
    *) echo "error: unknown step '$step'" >&2; exit 2;;
  esac
done
S+=("delay 0.5")
A=(); for s in "${S[@]}"; do A+=(-e "$s"); done
osascript "${A[@]}"
