# View modes

A document can be shown four ways. **Raw** is plain Markdown source with syntax colouring. **Split** shows the source on the left and a rendered preview on the right. **Rendered** is block-level click-to-edit. **Live** is a single Typora-style surface. The highlighted pill in the title bar shows the current mode.

**Status:** the Cmd+E cycle and focus after each switch were driven in run `focus-fixed` on 2026-12-04, and so was the `Live` pill. The other pills haven't been clicked, and no screenshot of Rendered mode was taken.

## Sub-features

- `mode-cycle` Cmd+E steps through Raw → Split → Rendered → Live → Raw.
- `mode-pills` clicking `Raw`, `Rendered`, `Split` or `Live` in the title bar selects that mode directly.
- `mode-split-preview` Split shows the source and a rendered preview side by side, with a `Sync` toggle at the bottom of the divider.

## How to get to it (user POV)

- Press Cmd+E.
- Click a pill in the segmented control at the top right of the window.

## Driving it with verify-skrivr scripts

Preconditions:

- A document is open in Raw, and `doctor.sh` passes. Use the `edit-save` fixture.

- **To Split.** Run `$S/keys.sh <run> cmd+e` then `$S/shot.sh <run> split`. The `Split` pill is highlighted. The left half shows `# Proof` in source form, and the right half shows a large rendered `Proof` heading.
- **To Live.** Run `$S/keys.sh <run> cmd+e cmd+e` then `$S/shot.sh <run> live`. The `Live` pill is highlighted, and lines away from the caret show no `#` or `**`.
- **Back to Raw.** Run `$S/keys.sh <run> cmd+e`. The `Raw` pill is highlighted, and the markers are visible on every line.
- **Focus follows the switch.** After each `cmd+e`, run `key:down`: `Ln` in the status bar goes up by one in Raw, Split and Live (run `focus-fixed`, 2026-12-04: Ln 2 → 3 in Split → 4 in Live → 5 in Raw). Rendered has no line caret, so skip it.
- **Pills.** In a 1200×800 window the pills are at window points `Raw` 801,17, `Rendered` 852,17, `Split` 903,17 and `Live` 939,17. That was measured for `Live`. The others come from the same screenshot and haven't been clicked. Run `$S/keys.sh <run> click:939,17 key:down`. The `Live` pill is highlighted and `Ln` goes up by one, so focus followed the pill too.

## Gotchas

- Before 2026-12-04 every view switch dropped keyboard focus. If `key:down` stops moving `Ln` after a switch, that bug is back.
- Cmd+E while the Find panel has focus has not been tested. Close Find (`key:escape`) before switching.
- `app.log` records a `view_mode` for every file it opens. The mode is probably restored from the session, so a reused data dir may not start in Raw. Use a fresh run name.
