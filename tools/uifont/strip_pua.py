#!/usr/bin/env python3
"""Remove Private Use Area code points from the bundled Inter UI fonts.

Inter maps ~760 stylistic alternates into the Private Use Area (U+E000..U+F8FF).
The app draws its icons from Phosphor, which lives in the same range, and Inter
is the primary font of every chrome text family. So any label set in Inter that
contained an icon (the active tab, section headings) drew Inter's alternate
instead: the gear became "ÿ", info became "^". The app never addresses Inter's
alternates, so their cmap entries are dropped; the glyphs stay in the file,
unreachable, and Phosphor gets the range through the normal fallback chain.

Idempotent. Run from the repo root:  python3 tools/uifont/strip_pua.py
Needs fontTools (pip install fonttools).
"""
from pathlib import Path
from fontTools.ttLib import TTFont

FONTS = ["Inter-Regular.ttf", "Inter-Bold.ttf", "Inter-Italic.ttf", "Inter-BoldItalic.ttf"]
PUA = range(0xE000, 0xF8FF + 1)

for name in FONTS:
    path = Path("assets/fonts") / name
    font = TTFont(path)
    removed = 0
    for table in font["cmap"].tables:
        if not hasattr(table, "cmap"):
            continue
        for cp in [cp for cp in table.cmap if cp in PUA]:
            del table.cmap[cp]
            removed += 1
    font.save(path)
    print(f"{name}: removed {removed} PUA cmap entries")
