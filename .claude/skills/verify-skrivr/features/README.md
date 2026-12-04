# Kotori Skrivr verification map

This directory is the maintained source for verifying Kotori Skrivr's user-facing behavior. Read this index before you drive the app, then follow the matching feature file as the recipe. `S=.claude/skills/verify-skrivr/scripts` in every recipe.

## Baseline preconditions

- `target/debug/skrivr` is current. `$S/doctor.sh <run>` reports `binary is newer than src/…`.
- Each run uses its own run name and is started with `$S/launch.sh <run> <file>`. That gives it its own `FERRITE_DATA_DIR`, so its config, session and single-instance lock are isolated.
- Documents are written into or copied to `target/verify-runs/<run>/work/` before launch. Never open `test_md/` files in place.
- A fresh data dir opens an `Untitled` tab next to the file you launched with. The launched file is the active tab.
- The view mode starts at **Raw** and every shortcut is at its default (`Ctrl` in the app's terms means Cmd).
- Never drive an instance that this run didn't start. `doctor.sh` must pass first.

## Driving conventions

- All input goes through `$S/keys.sh`. Chords such as `cmd+s` hold the modifier; never use AppleScript's single-shot `using command down`.
- Place the caret with `key:` steps counted from the top (Ln 1, Col 1 after launch). Synthetic clicks focus but do not place the caret.
- Read the status bar (`N words | N chars | N lines`, `Ln, Col`) and the highlighted view-mode pill (top right) for state. The accessibility tree is empty.

## Proof and skip reporting

- Capture shots before and after the action with `$S/shot.sh`, named in order (`01-before`, `02-…`).
- A change to the document is proven by the file on disk: `cp` it into `evidence/`. A dirty dot or a toast doesn't prove it.
- Record which entry point you used (shortcut, toolbar, pill). One entry point proves only that one.
- If you couldn't reach a path, report the step you tried and the precondition that wasn't met. Don't report it as verified through a different path.
- `$S/cleanup.sh <run>` keeps `evidence/` and moves `app.log` into it.

## Feature entry contract

Each feature file starts with an H1 title and one paragraph describing the user-visible behavior, then exactly four H2 sections: `Sub-features`, `How to get to it (user POV)`, `Driving it with verify-skrivr scripts`, and `Gotchas`. Driving bullets pair the user action with the exact `keys.sh` steps and the result you can see. The **Status** line says which bullets a run has actually driven.

## Features

- [Edit and save](./edit-save.md) covers typing into a document, the dirty marker, Cmd+S and the saved file on disk. **Driven end to end.**
- [View modes](./view-modes.md) covers Raw, Split, Rendered and Live via Cmd+E and the mode pills, and checks that focus follows the switch. The Cmd+E cycle and the `Live` pill have been driven.
- [Live inline Markdown](./live-markdown.md) covers rendered lines that reveal their Markdown markers when the caret is on them, and editing in Live. Both have been driven.
- [Find and replace](./find-replace.md) covers the Find panel, match count, next and previous, and Replace. Find has been driven; Replace hasn't.
