# Edmund findings — September 2026

What is worth taking from [Edmund](https://github.com/I7T5/Edmund) (I7T5,
Apache-2.0), a native macOS Markdown editor with the same live-inline premise as
our `livemd` mode. Read at commit `f228c92` of this repo against Edmund's
`main` (their v0.7.0, 2026-09-15).

Edmund is Swift/AppKit/TextKit 2. **Nothing here is a code port** — every item
is a design or an idea, re-derived for egui. Ordered by value per unit of work.
Each item states its own decisions; anything left open is flagged as such.

Prior art note: Edmund is Apache-2.0 and we are MIT. We are taking *ideas*
documented in their prose docs, not copying source. If any item ever turns into
a transcription of their code, it needs an attribution/licence check first.

---

## 0. The architectural fork in the road (context, not a task)

Their invariant #1: **text storage always equals `rawSource`**. Rendering is
attribute-only; delimiters are never removed from the display string, they are
set to a 0.01 pt font with a clear foreground. Display offset == raw offset, so
there is no source↔display mapping layer anywhere in the app.

That is the problem our `livemd` skill calls "the one hard problem" and solves
with `LineMap` (`src/editor/ferrite/livemd/map.rs`), `src_col`/`disp_col`
discipline, and a tested display-side round-trip.

**Decision: we do not adopt this, now or later.** Reasons, so this is not
relitigated:

1. It is an AppKit affordance, not a portable idea. A near-zero-size run has
   ~zero advance in TextKit; an egui galley section still contributes advance
   width, so there is no "present but zero-width" run to hide behind.
2. Their escape hatch costs more than our map does. Because storage must equal
   the source, they cannot use `NSTextAttachment` at all (TextKit 2 only honours
   it on U+FFFC, which Markdown never contains), so *every* non-text visual —
   math, checkboxes, bullets, callout boxes — is a hand-drawn overlay anchored
   to a real character, with `.kern` on the anchor faking the advance width.
3. It has a hard ceiling we do not have: it forbids a line break where the
   source has none. That is why their Edit mode cannot break around an inline
   `$$…$$` and their Read mode deliberately diverges from it. Our per-line model
   has no such constraint.

The one thing that does transfer is the debugging corollary our skill already
records: on a revealed line the map is the identity, so a bug that reproduces
there is not a mapping bug.

---

## 1. Token-granular reveal

**Best UX-per-line-of-code item in this document.**

Ours reveals a whole line: `FerriteEditor::livemd_line_revealed(line_idx)`
(`src/editor/ferrite/editor.rs:3485`), and on a revealed line markers are drawn
dimmed rather than dropped. On a line with five bold runs, all ten asterisks
appear at once and the line reflows around them.

Edmund reveals the active *block*, but threads a `cursorInBlock` offset into the
restyle so **only the token the caret is actually inside** shows its
delimiters. One pair of asterisks, not ten.

Why it is cheap for us: `scan.rs` already emits spans carrying source ranges and
a `SpanRole::Marker`. The change is the predicate at the reveal site — from
"this line is revealed" to "this marker's owning token contains the cursor" —
not new architecture.

Decisions:

- Granularity is the **token**, not the span: both delimiters of a run reveal
  together, or the text jumps as the caret crosses the run.
- The `LineCache` key must hash the *set* of revealed tokens, not a single
  reveal bit. This is the same stale-galley trap the skill already warns about
  for the line-level bit, one level finer.
- Keep the existing dimming for revealed markers. Token reveal reduces how much
  is revealed; it does not change how what is revealed is drawn.

Worth noting their own roadmap still lists the sharper version of this ("retain
block delimiters when jumping between tokens within block") as unfixed, so this
would ship past them rather than catch up to them.

---

## 2. The incremental-parse DEBUG oracle

Their `verifyIncrementalParse` (`#if DEBUG`) cross-checks **every** incremental
parse result against a from-scratch parse of the same text, and trips an
assertion on any divergence.

Two supporting pieces of their design make it work, and both are worth copying:

- Every mutation funnels into **one** coalesced `PendingEdit` (old range + length
  delta), so several mutations in one event turn collapse into their
  conservative hull. One funnel, one place to verify.
- Whole-document replacements explicitly `clearPendingEdit()`, so the
  incremental path is never asked to reconcile a change it did not observe.

Applicability: `block.rs` derives per-line block context (fence state,
blockquote depth) and currently has no incremental cache. The moment we add one
— and we will, it is the obvious next perf step — this is the cheapest
correctness net available, because the bug class it catches otherwise presents
as unreproducible cursor drift days later.

Decision: build the oracle **in the same change** that introduces incremental
block-context caching, not afterwards.

---

## 3. The three draw-only affordances we lack

We have none of these (verified against `src/config/settings.rs`: no
`focus_mode`, no invisibles, no indent guides; `show_line_numbers` exists).

All three are *easier* for us than for them. Their `refreshOverdraw()` — poking
the text storage with an attributes-only edit to force AppKit to re-offer its
paragraphs — exists purely to defeat a layout-fragment cache we do not have. We
draw our own text; we just draw the extra marks.

Two of their mechanisms are genuinely instructive:

**Focus mode as one transparency layer**, not a colour lerp. They wrap the whole
fragment draw in a single transparency layer at 0.35 opacity, so text, code
boxes, quote bars, table borders and overlays fade as one composite. The
reasoning ports exactly: fading via colour attributes means recomputing
decorations and regenerating cached overlays on every caret move, whereas fading
a pixel toward an opaque background is the same result anyway (they measured
it — ink 230 → 107.7 against a predicted 107.2). In egui: multiply alpha over
the line's shapes, do not restyle. Their negative result is worth keeping too —
a scrim painted in `draw(_:)` lands *under* the glyphs, because AppKit
composites fragments afterwards.

**Indent guide depth from an ancestor-column stack**, not `indent ÷ tab_size`.
Their `ListDepthMap` keeps the indent columns of the lines above an item, so a
guide's column depends only on its own list and cannot be thrown off by a
document that mixes indent widths.

For invisibles, the only decision worth pre-making: they are an **edit
affordance, not content** (CotEditor's rule), so Read mode and export never
show them.

---

## 4. Adaptive line-number placement

We already draw line numbers; this is refinement material. Their version draws
numbers in the reading column's **own margin, reserving no width**, and
automatically promotes them to a window-edge gutter when the margin cannot hold
them — placement is *derived*, never a setting.

The details that make it work, each of which is a bug avoided:

- **It cannot oscillate**: the gutter only ever shrinks the margin, so a
  document that did not fit still does not, and one that fits without the gutter
  fits all the more once it is gone.
- **All numbers step aside together**, never just the ones that fit, so the
  sequence cannot go ragged with `9` drawn and `100` missing.
- Labels are right-aligned from **one measured digit advance**, which requires
  *tabular figures* — not a monospaced face. They pin this in a test, because a
  proportional-figure face breaks the alignment silently.
- Vertical placement centres the digit's **cap band** on the text's cap band.
  Centring the drawn box rides ~2.5 pt high; baselining sits ~0.8 pt low.
- The margin is recomputed from the width cap, **not** read back off the live
  inset, which is only correct after a layout pass has run once.

Their reserve-the-space-instead variant was tried and reverted: it stopped the
reading column reaching its width cap, and the cap winning is the point.

---

## 5. Hard wrap — the most complete design in their repo

We have no hard-wrap support at all. Theirs is worth taking close to whole.

**Wrapping is a property of the file, not the buffer.** Opening a hard-wrapped
file joins each paragraph's soft-broken lines so editing works on one long
logical line; saving re-wraps. Only files that *arrived* wrapped are wrapped —
the signal being that the join on open actually changed the text.

**Deriving the column is the clever part.** The longest line undershoots the real
width by however much the next word overhung, so existing breaks are read as
*constraints* instead: every line had to fit (`column >= len(line)`) and every
break had to be forced (`column < len(line) + 1 + len(next_word)`). That yields
a *range* of columns which all reproduce the file's breaks exactly. Since the
pick only affects text typed later, prefer a conventional width (80, 100, 120,
72, 60) from that range, with the widest consistent column as fallback. Taking
the low end shaves characters off on every save and creeps the document
narrower.

**Two GFM rules the fill must respect:**

1. A two-space or unescaped-backslash line ending is a hard break — content, not
   formatting — and bounds a segment in both directions.
2. A break is **refused in front of a block-opening token** (`#`, `>`, `-`,
   `1.`, `|`, fences). Otherwise a greedy fill turns "…costs 1. 50 per unit…"
   into an ordered list on the next parse. The line overflows instead.

Only paragraph blocks are rewritten; everything else is copied through, so
fences, tables, headings and front matter are safe by construction.

Ordering constraint: the unwrap must run *after* line-ending detection and
normalisation, or every CRLF file is silently converted to LF.

Cost, measured on their side (release): the transforms are single-digit ms and
**parsing is ~95% of the time**, so open should get the join and the column
detection off *one* parse, not two. +2 ms on a 5 KB note, +74 ms on a
1300-line doc, +0.6 s on 1.3 MB. Nothing is paid with the setting off, which is
the default.

Open question for us: whether this is worth it at all given our audience. It is
the most self-contained item here, and also the most skippable.

---

## 6. Editing ergonomics, cheap and mostly absent here

Harvested from their changelog. Grepped: we have none of the first four.

- Quick-wrap selection with `~$%*=` and the backtick.
- **Strip list markers (`-`, `- [ ]`, `1.`) from pasted content when pasting
  into a list.** The best of this batch.
- Auto-detect the required indent when tabbing in nested lists, rather than
  trusting the tab-size setting.
- Deleting an opening paren/quote removes the adjacent closer.
- Increment/decrement heading level as a command.
- Click to toggle a checkbox in read mode.
- Copy button on code blocks.
- Autopair should **not** pair backticks (a taste call, and the right one).

---

## 7. Their engineering-docs practice

`docs/investigations/`, one file per hard bug: symptom, how it was diagnosed,
root cause, and — the part usually missing — **rejected mechanisms**. Their
`docs/ARCHITECTURE.md` carries a same-PR update rule, and the per-subsystem docs
split "the one-line statement" (in ARCHITECTURE) from "the mechanism" (in the
subsystem doc), which keeps the index from rotting.

The transferable lesson is stated bluntly in their caret-flash file: many rounds
of "fix by reasoning" each made the flash *fainter* and none removed it. It
closed only once frames could be captured per-repaint, from a stream filtered to
their own window id. For a rendering bug, get the frames.

Two of their root causes are cautionary tales for us specifically:

- **Delete drift** was a stranded IME composition leaving a `hasMarkedText()`
  guard permanently true. Storage kept mutating while the parsed block model
  froze, so every offset computation ran against stale state; switching apps
  cleared it, which is what cracked the diagnosis. Their fix was two defences,
  prevention *and* recovery. **Worth auditing our own IME/marked-text guards for
  the same shape**: any deferred work that re-checks one guard but not the
  composition guard.
- **Viewport glitches** trace to TextKit 2 height *estimates* being corrected as
  layout catches up. A tax we simply do not pay.

---

## Deliberately not taking

- WKWebView Read mode, and everything TextKit-specific.
- Their extensions system — too early to learn from.
- Sparkle-based auto-update; we have our own path (`src/update.rs`).

One principle from their Read-mode half does travel, and is worth checking our
export against: **one parser, two back-ends.** Their editor attributes and their
HTML both walk the same parsed document, so the two renderings cannot drift.

Competitive context rather than borrowings: their live mode covers tables, math,
callouts, wikilinks and footnotes, all of which our `livemd` scope explicitly
defers as needing block-level layout. Their table *editing* (row/column pills,
paste-incomplete-table repair, copy as spreadsheet) is where most of their
recent releases went.

Checked and already fine on our side: the `notes.md.pdf` export-filename bug
they fixed — we use `file_stem()` at `src/app/export.rs:199`.
