---
name: verify-livemd-map
description: Bounded exhaustive check that Live-mode (livemd) clicks and caret drawing land on the right column — runs the real scan_line → LineMap → char/byte conversion on every line up to a length bound. Use after any change to src/editor/ferrite/livemd/scan.rs, map.rs, the char_to_byte/byte_to_char helpers in livemd/mod.rs, or the livemd click/caret call sites in editor.rs and mouse.rs, and before claiming such a change is safe.
---

# Verify the Live-mode column mapping

## What is promised, and what breaks if it isn't

**Property.** In Live mode, wherever the user clicks on a line whose Markdown markers are
hidden, the caret lands in the source at a place that draws back at the same screen column.
Moving right through the text never moves the caret left. And a click never lands inside a
hidden `**`, `` ` ``, `[`/`](url)` or `> ` marker.

**Harm if broken.** The caret is drawn somewhere other than where the user clicked, so typing
goes into the wrong place in their document. Arrow keys can jump backwards. In the worst
case an index lands in the middle of a multi-byte character, and the editor panics and loses
unsaved work.

The contract behind this is `.claude/skills/livemd/SKILL.md`, in the sections "The mapping
rule" and "Which round-trip is required".

## Run it

```bash
.claude/skills/verify-livemd-map/scripts/check.sh quick   # ~10 s, use in the inner loop
.claude/skills/verify-livemd-map/scripts/check.sh         # ~95 s, run before calling a change done
```

The script prints exactly one of these:

- `PASS livemd map: <n> (line, context) cases …`, and exits 0.
- `COUNTEREXAMPLE line "<text>" (<BlockContext>): <letter> …`, followed by one line for each
  other property that the same line breaks. It exits 1.

The test lives in `src/editor/ferrite/livemd/bounded_check.rs` and is
`#[ignore]`d, so the normal `cargo test` run skips it. Under the hood the script runs
`cargo test --bin skrivr livemd::bounded_check -- --ignored --nocapture`. The crate has no
lib target, which is why it uses `--bin skrivr`. Follow the `ferrite-build` skill for PATH and
build timing. Building the debug test binary when it's warm takes a few seconds; a cold build takes many minutes.

You can widen the bounds by hand: `LIVEMD_FULL_LEN=5 LIVEMD_DENSE_LEN=7 check.sh`. Each step
up multiplies the run time by roughly 12–23×.

## The properties, by letter

| Letter | Plain meaning | Code it pins |
|---|---|---|
| **T** | The scanner's spans cover the line exactly, in order, on character boundaries, and the hidden display text is just the visible spans joined | `scan_line` (`scan.rs`), `LineMap::from_spans` (`map.rs`) |
| **R** | Click at display column d, and the caret is drawn back at d: `to_display(to_source(d)) == d` | `LineMap::to_source`, `LineMap::to_display` |
| **M** | Neither direction ever goes backwards as the column grows | same |
| **B** | Both directions return a real character boundary inside their string | same |
| **S** | On a hidden line, a click never resolves to a column inside a marker | `to_source` |
| **P** | A click at the point where a hidden marker collapsed resolves to that marker's **start**. When several markers collapse there, the earliest one wins | `to_source`, first loop |
| **C** | The R round trip in character units, through the same helpers the editor calls | `char_to_byte`, `byte_to_char` (`livemd/mod.rs`) |

Not required, on purpose: `to_source(to_display(s)) == s`. A hidden marker's bytes
collapse to one display point, so this can't hold, and the contract says not to "fix" it. If
you find yourself adding it, stop.

## Scope: what a PASS covers

**Checked exhaustively within the bound:**

- every line up to **4 symbols** built from 23 symbols, plus every line up to **6 symbols**
  built from 12 delimiter-heavy symbols (about 10.6 M (line, context) cases at the defaults);
- in each of the three `BlockContext`s (`Normal`, `FenceBody`, `FenceDelimiter`);
- each one as a **hidden** line (`LineMap::from_spans`) and as a **revealed** line
  (`LineMap::identity`).

**Why that alphabet:** `scan.rs` branches only on these byte classes. They are space and tab;
the block prefixes `>`, `#`, `-`, `+`, `*`, digit, `.`, `)`; the inline delimiters `*`, `_`,
`` ` ``, `~`, `[`, `]`, `(`, `)`; the escape `\` followed by an escapable character (`!`
stands for the non-delimiter ones); and everything else. The 23 symbols also include a letter
and characters of 2, 3 and 4 UTF-8 bytes plus a combining mark, so multi-byte text lands
next to every delimiter. If `scan.rs` starts treating a **new** character specially, add it
to `FULL_ALPHABET` (and to `DENSE_ALPHABET` if it opens or closes spans). Until then the
check can't see the new branch.

**Not covered:**

- **Lines longer than the bound.** A bug that needs, say, three nested delimiters plus text
  (7 or more symbols) is out of reach at the default bounds. The small-scope bet is that such
  bugs already show up in short lines. It is a bet, not a proof.
- **`compute_block_contexts` (`block.rs`).** The check enumerates every context directly
  instead of computing it from a document, so fence detection itself is unverified (its
  unit tests cover it).
- **egui geometry.** `galley.cursor_from_pos` and the pixel-to-display-column step in
  `mouse.rs` aren't modelled. The check starts from a display column.
- **The call sites themselves.** The check runs the functions the editor calls. It does not
  run the editor. The anchors below are what a reviewer has to keep in step by hand.

## Coverage record

**Last confirmed in sync at commit `f228c92`** (2026-12-04). At that commit `editor.rs` had
uncommitted, unrelated work in the tree. The livemd call sites listed below were read as they
were in that tree, and `scan.rs`, `map.rs` and `mod.rs` were clean apart from this check's
registration line.

| Covered code | What the check relies on |
|---|---|
| `src/editor/ferrite/livemd/scan.rs` — `scan_line`, `inline_scan` and the prefix recognizers | executed directly (T, plus everything downstream) |
| `src/editor/ferrite/livemd/map.rs` — `LineMap::{from_spans, identity, display_string, to_display, to_source}` | executed directly (all letters) |
| `src/editor/ferrite/livemd/mod.rs` — `char_to_byte`, `byte_to_char` | executed directly (C) |
| `src/editor/ferrite/editor.rs` — `livemd_line_map` | **read, not run**: it picks `identity` when the line is revealed and otherwise `scan_line` + `from_spans`, which are the two maps the check covers |
| `src/editor/ferrite/editor.rs` — `livemd_styled_segments` | **read, not run**: it builds the click path's display text by joining the Text spans' `source_line.get(range)`, the same text T checks `display_string()` against. If it ever stops skipping hidden markers in exactly the way `from_spans` does, the mouse path and the map disagree, and this check won't notice |
| `src/editor/ferrite/editor.rs` — the caret-position code that calls `char_to_byte` → `to_display` → `byte_to_char` (search for `map.to_display(src_byte)`) | **read, not run**: the call order matches C |
| `src/editor/ferrite/mouse.rs` — `calculate_column_from_pos_livemd` | **read, not run**: it takes the display char, then `char_to_byte(display_text)`, then `to_source`, then `byte_to_char(source_line)`, which matches C |

To see whether the code has moved since the last confirmation:

```bash
git diff --stat f228c92 -- src/editor/ferrite/livemd/ src/editor/ferrite/editor.rs src/editor/ferrite/mouse.rs
git diff f228c92 -- src/editor/ferrite/editor.rs | grep -nE 'livemd_|to_display|to_source|char_to_byte|byte_to_char'
```

Move the sync commit forward **only** after two things: `check.sh` passes at full bounds at
the new commit, **and** you've re-read every "read, not run" row against that commit and it
still holds. A green run alone doesn't cover those rows.

## Does my change touch this?

It does if the diff touches any file in the coverage record. In `editor.rs` and `mouse.rs`,
that means a change to a function named in the record or a line that calls
`to_display`/`to_source`/`char_to_byte`/`byte_to_char`/`scan_line`/`LineMap`. It also does if
the change alters the reveal policy (`livemd_line_revealed`). If so, run `check.sh quick`
while working and `check.sh` before calling the change done.

## Reading a counterexample: real bug or modelling error?

Take the reported line and work through it by hand:

1. Print the spans and the map:
   `scan_line("<line>", BlockContext::Normal)` and `LineMap::from_spans`. A throwaway
   `#[test]` in `map.rs` that prints them is quickest.
2. Ask what a user would see. Type the line into the app in Live mode, move the caret off it,
   and click at the reported display column; the `verify-skrivr` skill drives this. If the
   caret is drawn in the wrong place or jumps, it is a **real bug**. Report it with the line,
   the column and the letter, and don't touch the check.
3. It is a **modelling error** only if the property doesn't hold in the contract either. For
   example, you added the source-side round trip, or the contract was deliberately changed
   (a different snap rule, say). Then change the check **and** the contract in
   `.claude/skills/livemd/SKILL.md` in the same change, and say why.

**Never** narrow the alphabet, lower the bounds, or skip a context to turn a failure green.
Only one relaxation has ever been made, and it is documented in the code: empty spans are
allowed, because an empty fence line scans to a single `0..0` Text span, which is harmless
and isn't something the contract rules out.

## Proving the check still bites

The check was shown to fail on each of these scratch breaks of the real code, and was then
restored:

| Break | First report |
|---|---|
| `to_source` snaps to the **end** of a hidden run | `P` on `">"` |
| `inline_scan` drops `flush!(i)` before an inline-code marker | `T` on ``"a`a`"`` |
| `from_spans` counts display width in chars, not bytes | `C`, `R` on `"漢a"` |
| `to_display` puts a hidden marker one column left | `M` on `"*a*"` |
| `to_source` snaps into the middle of a hidden run | `P`, `S` on `"> "` |
| `byte_to_char` counts the char at the offset (`<=`) | `C` on `"a"` |
| `to_display` returns the source column unmapped for text | `B`, `R` on `">a"` |

If you change the check itself, re-run at least one of these breaks to show it still fails.
Then restore the code with `git checkout -- <file>`, which is only safe if the file had no
uncommitted work, or from a copy you saved first.

No TLA+ or Lean model is involved, so `/statechart` doesn't apply to this check.
