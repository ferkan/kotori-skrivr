# Edit and save

The user types into an open Markdown document, sees the tab marked as having unsaved changes, presses Cmd+S, and the file on disk then holds the edit. The tab returns to clean and a `Saved: <path>` message appears in the status bar.

**Status:** every bullet below was driven in run `proof` on 2026-12-04.

## Sub-features

- `edit-type` typing inserts text at the caret, and the status bar counts update.
- `edit-dirty` the active tab's close `×` becomes a `●` while there are unsaved changes.
- `save-shortcut` Cmd+S writes the buffer to the file.
- `save-feedback` after a save the tab shows `×` again and the status bar shows a green `Saved: <path>`.
- `save-as` Cmd+Shift+S opens the native Save panel (not yet driven).
- `save-toolbar` the toolbar's save button and its dropdown (not yet driven).

## How to get to it (user POV)

- Click into a document and type.
- Press Cmd+S, or Cmd+Shift+S for Save As.
- Click the save icon in the toolbar (the fourth icon from the left, with a dropdown).

## Driving it with verify-skrivr scripts

Preconditions:

- `work/proof.md` contains `# Proof\n\nSome **bold** text.\n\nlast line\n`, created with `printf`.
- `$S/launch.sh <run> proof.md` printed `READY`, and `$S/doctor.sh <run>` passes.

- **Before.** Run `$S/shot.sh <run> 01-before`. The status bar shows `Ln 1, Col 1`, and the `proof.…` tab shows `×`.
- **Type.** Move to line 5 and append text with `$S/keys.sh <run> key:down key:down key:down key:down key:end 'type: edited by verify'`. Line 5 reads `last line edited by verify`, the status bar shows `Ln 5, Col 27`, and the tab shows `●`. Run `cat work/proof.md`: it is **unchanged**.
- **Save.** Run `$S/keys.sh <run> cmd+s` then `$S/shot.sh <run> 03-saved`. The tab shows `×` again, and the status bar shows a green `✓ Saved: …/work/proof.md`.
- **Proof on disk.** Run `cp target/verify-runs/<run>/work/proof.md target/verify-runs/<run>/evidence/proof.after.md`. The last line of the file is `last line edited by verify`.

## Gotchas

- AppleScript's `keystroke "s" using command down` does nothing in this app. Only the held-modifier chord in `keys.sh` saves.
- `cmd+key:down` moves the caret one line, not to the end of the document.
- The window title doesn't change when the buffer is dirty. Use the tab marker.
- A long `Saved: <path>` message is cut off with `…` before the counts. Before 2026-12-04 it was drawn on top of them. If the counts are unreadable while the message shows, that bug is back.
- If the tab marker is the only proof, the save isn't verified. Read the file.
