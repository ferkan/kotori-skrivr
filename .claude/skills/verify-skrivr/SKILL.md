---
name: verify-skrivr
description: Drive the real Kotori Skrivr desktop app (Rust/egui, macOS) the way a user does and capture proof that a change works: launch an isolated instance, send keystrokes, screenshot the window, check files on disk. Use whenever a change to the editor, view modes, live inline Markdown, saving, search or chrome needs to be shown working in the running app rather than only in `cargo test`.
---

# Verify Kotori Skrivr

Kotori Skrivr is a native macOS window. Nothing in it is reachable by selector: the
accessibility tree that System Events sees is **empty** (accesskit does not wake for
System Events). You drive it with **keystrokes**, observe it with **window screenshots**,
and prove side effects by **reading files on disk**. Clicking at coordinates is a last
resort; if you must, take a screenshot first and compute from the window bounds that
`doctor.sh` prints. Never reuse coordinates from another run.

All helpers live in `.claude/skills/verify-skrivr/scripts/` and take a **run name**
(any short slug you choose). Each run owns `target/verify-runs/<run>/`:

| Path | What | Survives cleanup |
|---|---|---|
| `data/` | isolated config, session and single-instance lock (`FERRITE_DATA_DIR`) | no |
| `work/` | the documents you open and edit | no |
| `evidence/` | screenshots, copied files, `app.log` | **yes** |

Run commands from the repo root. `S=.claude/skills/verify-skrivr/scripts` below.

## Launch

1. Build first if `doctor.sh` would call the binary stale. Follow the `ferrite-build`
   skill (`export PATH="$HOME/.cargo/bin:$PATH"; cargo build`). A cold build takes many minutes, so run it in the background.
2. Put the documents into the run's `work/` dir. **Never open a file from `test_md/`
   in place**: saves would change the repo.
   ```bash
   mkdir -p target/verify-runs/demo/work
   printf '# Demo\n\nhello\n' > target/verify-runs/demo/work/demo.md
   # or: cp test_md/test_tables.md target/verify-runs/demo/work/
   ```
3. Launch. Paths are relative to `work/`, or absolute:
   ```bash
   $S/launch.sh demo demo.md
   # → READY pid=12345 win=678 title="demo.md - Kotori Skrivr"
   ```
   The app is ready when that line prints: the window is on screen and the title
   names the open file. A fresh `data/` dir starts with an empty config, so the first
   launch also writes `data/config.json`.

`FERRITE_DATA_DIR` moves the single-instance lock into `data/` too. Several runs
can therefore be live side by side, and none of them forwards its files to the user's own
Kotori Skrivr. **Never launch the binary without it.** Without it, the instance shares
`~/Library/Application Support/kotori-skrivr/` with the user's real app. It would then
either hand its paths over to the user's window, or overwrite the user's session.

## Doctor

Run it first, and again whenever anything looks off. It is read-only:

```bash
$S/doctor.sh demo
```

It checks that:

- the pid is alive and is this repo's `target/debug/skrivr`;
- `data/instance.pid` matches the pid, which proves the instance is isolated;
- the window is on screen, and prints its id, x, y, width, height and title;
- the binary is newer than `src/`, `assets/` and `Cargo.toml`;
- System Events is reachable (Accessibility permission) and `screencapture` works
  (Screen Recording permission).

A `FAIL` line says what to fix. Don't drive an instance that fails the doctor check.

## Drive

```bash
$S/keys.sh demo 'cmd+key:down' 'type:typed by verify' 'cmd+s'
```

Each step brings the window to the front first, then:

- `type:<text>` types literal text. To start a new line, use `key:return`, not `\n`.
- `cmd+s`, `cmd+shift+s`, `cmd+e`, `cmd+,` and so on are chords. **The modifiers are held with
  key down and key up.** AppleScript's single-shot `keystroke "s" using command down`
  is silently dropped by the app: it never saved. Never bypass `keys.sh` with it.
- `key:<name>` sends `return tab escape delete fwddelete left right up down home end pageup pagedown space f1`–`f12`.
- `cmd+key:<name>` is a chord with a named key, for example `cmd+key:down`.
- `sleep:<seconds>` waits between steps.
- `click:<x>,<y>` clicks at a point in **window** coordinates (points, measured from the
  window's top-left corner; `doctor.sh` prints the window size). Use it only to give the
  window focus, for example `click:600,500` lands in the editor body. A synthetic click
  focuses the editor but has **not** been seen to move the caret. Place the caret with the keyboard.

The app's shortcuts are written as `Ctrl+…` in its settings, but `Ctrl` means **Cmd** on
macOS. The defaults are in `src/config/settings.rs`; search for `fn default_binding` near
`ShortcutCommand::Save =>`. The ones used by the feature map:

| Action | Keys |
|---|---|
| Save / Save As | `cmd+s` / `cmd+shift+s` |
| Cycle view mode Raw → Split → Rendered → Live → Raw | `cmd+e` |
| Find / Find & Replace | `cmd+f` / `cmd+h` |
| New tab / Close tab | `cmd+t` / `cmd+w` |
| Settings | `cmd+,` |

The user may have rebound a shortcut, but a run's fresh `data/` dir always starts with the defaults.

**Focus after a view switch:** a view-mode change (`cmd+e` or a pill) hands keyboard focus
to the new mode's editor. If the arrow keys do nothing after a switch, that's a regression,
not a harness quirk. It was a real bug, fixed 2026-12-04 in `Tab::set_view_mode`. Report it,
and don't work around it with a click.

**Caret placement:** the macOS conventions hold. `cmd+key:up` / `cmd+key:down` reach the
document start and end, `cmd+key:left` / `cmd+key:right` the line edges, and
`alt+key:left` / `alt+key:right` move by word. To reach a given line, go to the top and
count down (`key:down` ×N), or use Go to Line (`cmd+l`).

## Evidence

```bash
$S/shot.sh demo 01-before      # → evidence/01-before.png and 01-before.small.png
```

Read the `.small.png` (900 px wide) to check what's on screen. It costs far fewer tokens.
The full-size PNG stays as the record.

These are the standards a proof must meet:

- **Exercise the user path.** Use keystrokes the user would press. Don't edit `config.json`
  or session files to fake a state, and don't call internal APIs.
- **Capture before and after**, not only the final screen: a shot before the action, the
  action, then a shot after it.
- **Check side effects on disk.** A save is proven by the file contents, not by the
  tab's dirty dot. Copy the file into evidence:
  `cp target/verify-runs/demo/work/demo.md target/verify-runs/demo/evidence/demo.after.md`.
  The window title does **not** show whether there are unsaved changes; the dot on the tab does.
- **Read the status bar.** It shows the file path, the word, character and line counts, and
  `Ln, Col`. That makes it a cheap check of where the caret is and what the buffer holds.
- `app.log` (info level) logs file opens and settings saves, and it ends up in `evidence/`.

## Cleanup

```bash
$S/cleanup.sh demo
```

The script sends SIGTERM to **the recorded pid only**, after checking that the pid belongs to
this repo's binary. It sends SIGKILL if the process is still alive 5 s later. Then it deletes
`data/`, `work/` and `app.pid`, moves `app.log` into `evidence/`, and lists what it kept. It
never kills by process name. The user may have Kotori Skrivr open for real.

Run cleanup after every run, failed ones included. Each run uses a fresh run name or a
cleaned one: `launch.sh` refuses a run name that still has a live instance.

To delete the evidence too, do it yourself: `rm -rf target/verify-runs/<run>`. `target/` is
gitignored.

## Helpers

| Script | Usage |
|---|---|
| `launch.sh <run> [paths…]` | start an isolated instance and wait for the window |
| `doctor.sh <run>` | read-only health check; exits non-zero on any `FAIL` |
| `keys.sh <run> step…` | focus the window and send keys, text, chords and window-relative clicks |
| `shot.sh <run> <name>` | screenshot the window into `evidence/` |
| `scroll.sh <run> <x>,<y> <dy> <events>` | trackpad-style pixel scroll at a window point; negative `dy` moves toward the end. 10 events of `-20` is 200 pt, which should move a Raw view about 6 lines at the default size |
| `cleanup.sh <run>` | stop our instance and delete scratch files; evidence is kept |
| `winid.swift <pid>` | `swift winid.swift <pid>` prints `id x y w h title` for each window the pid owns |

## Feature map

`features/README.md` indexes one file per user-facing feature. Each file gives the exact
key sequences and the end state that counts as proof. If a feature has several entry points
(a shortcut, a toolbar button, the command palette), a proof through one of them doesn't
cover the others. When the app changes, update the map with `/maintain-verification-skill`.

## Known limits

- **macOS only.** The helpers rely on System Events, `screencapture` and CoreGraphics.
- The native file dialogs (Open, Save As) are system panels. `keys.sh` can type into them,
  for example `cmd+shift+g` and then a path, but no run has proven that yet.
- A run steals keyboard focus for its duration. Don't type into other apps while it runs,
  and don't start two runs' `keys.sh` at once.
