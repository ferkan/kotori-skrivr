//! Bounded exhaustive check of the live-markdown column mapping.
//!
//! Runs the real `scan_line` -> `LineMap` -> `char_to_byte`/`byte_to_char`
//! path on **every** line up to a length bound, built from an alphabet that
//! holds one representative of every byte class the scanner branches on, and
//! checks the promises the contract (`.claude/skills/livemd/SKILL.md`, "The
//! mapping rule") makes about it. Driven by the `verify-livemd-map` skill;
//! `#[ignore]`d so the normal `cargo test` run stays fast.
//!
//! Properties, by the letter a counterexample is reported under:
//! - **T** spans tile the line on char boundaries; the hidden display string
//!   is exactly the Text spans concatenated.
//! - **R** `to_display(to_source(d)) == d` for every display boundary `d`.
//! - **M** `to_source` and `to_display` are both non-decreasing.
//! - **B** both functions return char boundaries inside their string.
//! - **S** a hidden line never maps a click strictly inside a marker.
//! - **P** at a hidden run's collapse point, `to_source` returns the start of
//!   the earliest run collapsing there.
//! - **C** the same round trip in char units through `char_to_byte` /
//!   `byte_to_char`, as `mouse.rs` and `editor.rs` call them.
//!
//! Every (line, context) is checked as a hidden line (`from_spans`) and a
//! revealed one (`identity`).
//!
//! Bounds come from env vars so the skill can widen them without a code edit:
//! `LIVEMD_FULL_LEN` (default 4) over [`FULL_ALPHABET`], `LIVEMD_DENSE_LEN`
//! (default 6) over [`DENSE_ALPHABET`].

use super::block::BlockContext;
use super::map::LineMap;
use super::scan::scan_line;
use super::{byte_to_char, char_to_byte, SpanRole};

// ─────────────────────────────────────────────────────────────────────────────
// Input space
// ─────────────────────────────────────────────────────────────────────────────

/// One representative per class `scan.rs` distinguishes: whitespace (space,
/// tab), block prefixes (`>`, `#`, `-`, `+`, `*`, digit, `.`, `)`), inline
/// delimiters (`*`, `_`, `` ` ``, `~`, `[`, `]`, `(`, `)`), escape (`\`) and an
/// escapable that is no delimiter (`!`), a plain letter, and one char of each
/// UTF-8 length (2, 3, 4 bytes) plus a combining mark, so multi-byte text
/// lands next to every delimiter.
const FULL_ALPHABET: &[&str] = &[
    "a", " ", "\t", ">", "#", "-", "+", "*", "1", ".", ")", "_", "`", "~", "[", "]", "(", "\\",
    "!", "é", "漢", "😀", "\u{301}",
];

/// The delimiter-heavy subset, for longer lines: nesting and closing need
/// length, and these are the characters that make spans.
const DENSE_ALPHABET: &[&str] = &["a", " ", "*", "_", "`", "~", "[", "]", "(", ")", "\\", "é"];

const CONTEXTS: [BlockContext; 3] = [
    BlockContext::Normal,
    BlockContext::FenceBody,
    BlockContext::FenceDelimiter,
];

fn bound(var: &str, default: usize) -> usize {
    std::env::var(var).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Calls `f` on every string of 0..=max_len symbols drawn from `alphabet`.
fn for_each_line(alphabet: &[&str], max_len: usize, f: &mut impl FnMut(&str)) {
    let mut idx: Vec<usize> = Vec::new();
    loop {
        let line: String = idx.iter().map(|&i| alphabet[i]).collect();
        f(&line);
        // Odometer increment; grow the length when every position wraps.
        let mut k = 0;
        loop {
            if k == idx.len() {
                if idx.len() == max_len {
                    return;
                }
                // Every existing position has just wrapped to 0.
                idx.push(0);
                break;
            }
            idx[k] += 1;
            if idx[k] < alphabet.len() {
                break;
            }
            idx[k] = 0;
            k += 1;
        }
    }
}

fn boundaries(s: &str) -> Vec<usize> {
    let mut v: Vec<usize> = s.char_indices().map(|(b, _)| b).collect();
    v.push(s.len());
    v
}

// ─────────────────────────────────────────────────────────────────────────────
// Properties
// ─────────────────────────────────────────────────────────────────────────────

/// Checks every property for one line in one block context. Returns the
/// first violation, named by property, in the code's terms.
fn check_line(line: &str, ctx: BlockContext) -> Result<(), String> {
    let spans = scan_line(line, ctx);

    // T — tiling. Spans cover [0, len) in order and contiguous, and every
    // edge is a char boundary. (An empty span is allowed: an empty fence line
    // scans to one `0..0` Text span, which adds nothing to either display
    // string.) `LineMap::from_spans` and
    // `FerriteEditor::livemd_styled_segments` both build the display text by
    // concatenating span slices; they only agree when this holds.
    let mut at = 0usize;
    for s in &spans {
        if s.range.start != at || s.range.end < s.range.start {
            return Err(format!("T tiling: span {:?} after offset {at} in {spans:?}", s.range));
        }
        if !line.is_char_boundary(s.range.start) || !line.is_char_boundary(s.range.end) {
            return Err(format!("T tiling: span {:?} splits a UTF-8 char", s.range));
        }
        at = s.range.end;
    }
    if at != line.len() {
        return Err(format!("T tiling: spans end at {at}, line is {} bytes; {spans:?}", line.len()));
    }

    let hidden = LineMap::from_spans(line, &spans);
    let text_concat: String = spans
        .iter()
        .filter(|s| s.role == SpanRole::Text)
        .map(|s| &line[s.range.clone()])
        .collect();
    if hidden.display_string() != text_concat {
        return Err(format!(
            "T display: display_string {:?} != Text spans {:?}",
            hidden.display_string(),
            text_concat
        ));
    }

    // Each Marker span's source range, paired with the display column it
    // collapses to (the byte length of all Text spans before it).
    let mut marker_runs = Vec::new();
    let mut disp_at = 0usize;
    for s in &spans {
        match s.role {
            SpanRole::Text => disp_at += s.range.len(),
            SpanRole::Marker => marker_runs.push((s.range.clone(), disp_at)),
        }
    }
    let mut errs: Vec<String> = Vec::new();

    for (label, map) in [("hidden", &hidden), ("revealed", &LineMap::identity(line))] {
        let disp = map.display_string();
        let d_bounds = boundaries(disp);
        let s_bounds = boundaries(line);

        let mut prev_src = 0usize;
        for &d in &d_bounds {
            let s = map.to_source(d);
            // B — to_source lands on a source char boundary, inside the line.
            if s > line.len() || !line.is_char_boundary(s) {
                errs.push(format!("B {label}: to_source({d}) = {s}, not a char boundary"));
                continue;
            }
            // R — display-side round trip: click at d, caret drawn at d.
            let back = map.to_display(s);
            if back != d {
                errs.push(format!(
                    "R {label}: to_display(to_source({d})) = to_display({s}) = {back}, expected {d}"
                ));
            }
            // M — to_source never goes backwards as the display column grows.
            if s < prev_src {
                errs.push(format!("M {label}: to_source({d}) = {s} < previous {prev_src}"));
            }
            prev_src = s;
            if label == "hidden" {
                // S — a hidden line never puts the caret strictly inside a marker.
                if let Some(r) = marker_runs.iter().find(|(r, _)| r.start < s && s < r.end) {
                    errs.push(format!("S hidden: to_source({d}) = {s} is inside marker {:?}", r.0));
                }
                // P — at a hidden run's collapse point, snap to the start of
                // the earliest run that collapses there (contract: "snap to
                // the start of the hidden run").
                if let Some((r, _)) = marker_runs.iter().find(|(_, at)| *at == d) {
                    if s != r.start {
                        errs.push(format!(
                            "P hidden: to_source({d}) = {s}, expected start {} of marker {r:?}",
                            r.start
                        ));
                    }
                }
            }
        }

        // M — to_display never goes backwards as the source column grows
        // (a right arrow never draws the caret further left).
        let mut prev_disp = 0usize;
        for &s in &s_bounds {
            let d = map.to_display(s);
            if d > disp.len() || !disp.is_char_boundary(d) {
                errs.push(format!("B {label}: to_display({s}) = {d}, not a char boundary"));
                continue;
            }
            if d < prev_disp {
                errs.push(format!("M {label}: to_display({s}) = {d} < previous {prev_disp}"));
            }
            prev_disp = d;
        }

        // C — the editor's char-unit path (mouse.rs click -> editor.rs caret):
        // display char c -> byte -> to_source -> source char -> byte ->
        // to_display -> display char must give back c.
        for c in 0..=disp.chars().count() {
            let src_char = byte_to_char(line, map.to_source(char_to_byte(disp, c)));
            let back = byte_to_char(disp, map.to_display(char_to_byte(line, src_char)));
            if back != c {
                errs.push(format!(
                    "C {label}: display char {c} -> source char {src_char} -> display char {back}"
                ));
            }
        }
    }
    if errs.is_empty() {
        Ok(())
    } else {
        // One line per property letter, first instance each.
        let mut seen = std::collections::BTreeMap::new();
        for e in errs {
            seen.entry(e[..1].to_string()).or_insert(e);
        }
        Err(seen.into_values().collect::<Vec<_>>().join("\n    "))
    }
}

fn run(alphabet: &[&str], max_len: usize) -> usize {
    let mut checked = 0usize;
    let mut first_failure: Option<String> = None;
    for_each_line(alphabet, max_len, &mut |line| {
        if first_failure.is_some() {
            return;
        }
        for ctx in CONTEXTS {
            checked += 1;
            if let Err(e) = check_line(line, ctx) {
                first_failure = Some(format!("line {line:?} ({ctx:?}): {e}"));
                return;
            }
        }
    });
    if let Some(f) = first_failure {
        panic!("COUNTEREXAMPLE {f}");
    }
    checked
}

#[test]
#[ignore = "bounded exhaustive check; run via the verify-livemd-map skill"]
fn livemd_map_bounded_exhaustive() {
    let full = bound("LIVEMD_FULL_LEN", 4);
    let dense = bound("LIVEMD_DENSE_LEN", 6);
    let a = run(FULL_ALPHABET, full);
    let b = run(DENSE_ALPHABET, dense);
    println!(
        "PASS livemd map: {a} (line, context) cases up to {full} symbols over {} symbols, \
         {b} up to {dense} symbols over {} symbols",
        FULL_ALPHABET.len(),
        DENSE_ALPHABET.len()
    );
}
