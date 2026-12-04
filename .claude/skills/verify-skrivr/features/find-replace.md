# Find and replace

Cmd+F opens a floating Find panel at the top of the editor. It counts matches (`1 of 1`), highlights them in the document, and offers case (`Aa`), whole-word (`W`) and regex (`.*`) toggles plus previous and next buttons. Cmd+H opens the same panel with a Replace row.

**Status:** opening Find, typing a query, and the match count and highlight were driven in run `proof` on 2026-12-04, in Raw mode. Next and previous, the toggles, and Replace haven't been driven.

## Sub-features

- `find-open` Cmd+F opens the panel with focus in the query box.
- `find-count` the panel shows `n of m` and highlights matches in yellow.
- `find-nav` Enter or F3 goes to the next match, Shift+F3 to the previous one. The panel's hint line says so.
- `find-close` Esc closes the panel.
- `replace` Cmd+H, or the swap icon on the panel, shows the Replace field (not yet driven).

## How to get to it (user POV)

- Press Cmd+F, or Cmd+H for Find & Replace.
- Click the magnifier in the toolbar.

## Driving it with verify-skrivr scripts

Preconditions:

- The `edit-save` fixture is open in Raw (`Some **bold** text.` on line 3).

- **Open and search.** Run `$S/keys.sh <run> cmd+f sleep:0.3 type:bold` then `$S/shot.sh <run> find`. A `Find` panel shows `bold` in the query box and `1 of 1`, and the `bold` on line 3 is highlighted in yellow.
- **Close.** Run `$S/keys.sh <run> key:escape`. The panel is gone.
- **Replace (not yet driven).** Run `$S/keys.sh <run> cmd+h`, type the query, move to the replace field (try `key:tab`), type the replacement, and trigger replace. Prove it by saving and reading the file. The keys that move between fields and run Replace are unconfirmed, so take a screenshot after every step the first time.

## Gotchas

- The proven run used `sleep:0.3` between `cmd+f` and typing. No run has tested whether it works without the sleep, so keep it.
- A match highlight isn't an edit. Replace is proven only by the saved file.
