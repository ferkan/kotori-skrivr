# Live inline Markdown

Live mode renders Markdown in place: headings at their heading size, bold as bold, and so on, with the syntax markers hidden. Only the line the caret is on shows its raw markers. This is the headline feature. Its architecture contract is in `.claude/skills/livemd/SKILL.md`.

**Status:** reveal-on-caret-line for `**bold**` and `# heading` was driven in run `proof` on 2026-12-04. Typing and saving in Live were driven in run `focus-fixed` on 2026-12-04.

## Sub-features

- `live-render` lines away from the caret render without markers.
- `live-reveal` the caret's line shows its markers (`#`, `**`), and on that line a heading shows `# ` in front of the rendered text.
- `live-edit` typing in Live changes the source and the save is identical to Raw (not yet driven).
- `live-toolbar` when the caret is in a heading, the toolbar's heading button shows the level, for example `H1`.

## How to get to it (user POV)

- Click the `Live` pill, or press Cmd+E until `Live` is highlighted (three presses from Raw).
- Move the caret between lines with the arrow keys or the mouse.

## Driving it with verify-skrivr scripts

Preconditions:

- The `edit-save` fixture is open and saved, with the caret on line 5 (`Ln 5, Col 27`).

- **Enter Live.** Run `$S/keys.sh <run> cmd+e cmd+e cmd+e` then `$S/shot.sh <run> live`. The `Live` pill is highlighted. Line 1 shows a large `Proof` with no `#`, and line 3 shows `Some bold text.` with `bold` in bold and no asterisks.
- **Reveal on line 3.** Run `$S/keys.sh <run> key:up key:up` then `$S/shot.sh <run> reveal-bold`. The status bar shows `Ln 3, Col 1`, line 3 reads `Some **bold** text.` with the markers visible, and line 1 still hides its `#`.
- **Reveal on the heading.** Run `$S/keys.sh <run> key:up key:up` then `$S/shot.sh <run> reveal-h1`. Line 1 shows `# Proof`, line 3 is back to `Some bold text.`, and the toolbar heading button reads `H1`.
- **Edit in Live.** With the caret on an empty line, run `$S/keys.sh <run> type:x cmd+s`. The status bar shows `Ln …, Col 2`, and the file on disk has `x` on that line (run `focus-fixed`, 2026-12-04: `line four\nx\nline six`). `cp` the file into evidence.

## Gotchas

- The caret keeps its position from the previous mode. Read `Ln, Col` before you count `key:` steps.
- If the arrow keys don't move the caret after a switch, the screenshots show an unchanged caret line. That looks like a reveal bug, but it's the view-switch focus regression (see `view-modes.md`).
- Prove a reveal with two shots: the caret on the line (markers visible), then the caret moved off it (markers hidden).
