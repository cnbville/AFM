#!/usr/bin/env python3
"""Every table on the screens is Showtime's <st-table> (sanity check seed 402, K3).

Tables came onto the screens one screen at a time: 151 of them, each drawn and
dressed by its own screen under its own class names (the shared `tbl` and 30
more). So the shared one scrolled sideways and took the names with it, some
were wider than the window, long lists ran 10,000 px down the page or were cut
without a word, and a fix to one reached one table only. Showtime now has one
table, <st-table>, built by stTable() in ui/showtime/showtime.js
(ui/showtime/README.md, "Table"): a pinned name column, a column picker, a
count and a search. This check fails on every way back to the old ones:

- a table's tags (<table>, <thead>, <tbody>, <tfoot>, <caption>, <colgroup>)
  in a page or a script, or a script that makes them (createElement,
  insertRow, createTHead and their kin): a screen hands stTable() its rows;
- an <st-table> written by hand or made with createElement: every table comes
  from stTable(), so one helper decides its markup;
- a retired class name (tbl, grouprow, tsec, pickcol, sorted-2, sorted-asc,
  sorted-desc) in a class attribute, a classList call or a selector a script
  hands the page, or in a style rule;
- a screen's style rule for the table or its cells (a selector whose last part
  is the table, a row, a head or a cell, or one of the part's own pieces) that
  sets more than its colours and its place. The screen decides the custom
  properties (--st-table-* tokens, --st-row, --st-cell, --st-fill, --st-mark),
  a cell's colour and weight, how its words wrap and sit, the cursor, a
  column's width and where the table sits; the look is Showtime's.

The World Reader loads no Showtime styles: reader/ui/reader.css draws the part
in the Reader's colours, so the last rule skips it. Showtime's own files (its
script, styles and examples) are the part itself, so every rule skips them.

Run from anywhere in the repository: python3 .github/scripts/one_table.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a find.
"""

import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import no_select  # noqa: E402  (the screens' files and their style rules)
import tabs_switches  # noqa: E402  (style rules, class attributes)

HOW = "every table is Showtime's: stTable(attrs, head, body, how), ui/showtime/README.md \"Table\""

PART_SCRIPTS = {no_select.SCRIPT, *no_select.SCRIPT_COPIES}
PART_STYLES = {no_select.STYLES, no_select.STYLES_COPY, "reader/ui/reader.css"}

# A table's own tags, and the ways a script makes them.
TAG = re.compile(r"</?(table|thead|tbody|tfoot|caption|colgroup)\b", re.I)
MAKE = re.compile(
    r"""createElement\(\s*['"`](?:table|thead|tbody|tfoot|tr|th|td|caption|colgroup|st-table)['"`]"""
    r"""|\.(?:insertRow|insertCell|createTHead|createTBody|createTFoot|createCaption)\s*\(""",
    re.I,
)
HAND_PART = re.compile(r"<st-table\b")

# The class names the old tables and their rows went by.
RETIRED = sorted({"tbl", "grouprow", "tsec", "pickcol", "sorted-2", "sorted-asc", "sorted-desc"},
                 key=lambda n: (-len(n), n))
RETIRED_SET = set(RETIRED)
RETIRED_CLASS = re.compile(r"\.(" + "|".join(re.escape(n) for n in RETIRED) + r")(?![\w-])")
CLASS_LIST = tabs_switches.CLASS_LIST
SELECTOR_CALL = no_select.SELECTOR_CALL

# The last part of a selector names the table or its cells: a table element,
# the part (st-table, .st-table) or one of its pieces (.st-table-box, ...).
CELL_TYPE = re.compile(r"(?<![\w.#:-])(?:table|thead|tbody|tfoot|tr|th|td|caption|colgroup|col|st-table)(?![\w-])")
PART_CLASS = re.compile(r"\.st-table(?:-[\w-]+)?(?![\w-])")
# What a screen may set there: its colours, its words and its place.
LOOK_FREE = {
    "color", "opacity", "visibility", "cursor",
    "font-weight", "font-style", "font-variant-numeric",
    "text-decoration", "text-decoration-line", "text-decoration-style",
    "text-decoration-color", "text-decoration-thickness", "text-underline-offset",
    "white-space", "vertical-align", "word-break", "overflow-wrap", "hyphens",
    "animation", "animation-name", "animation-duration", "animation-delay",
    "animation-timing-function", "animation-iteration-count", "animation-fill-mode",
}
PLACE = tabs_switches.PLACE


def split_top(text, seps):
    """Split at the given characters where no bracket or quote is open."""
    out, cur, depth, quote = [], [], 0, None
    for ch in text:
        if quote:
            cur.append(ch)
            if ch == quote:
                quote = None
            continue
        if ch in "\"'":
            quote = ch
        elif ch in "([":
            depth += 1
        elif ch in ")]":
            depth -= 1
        elif ch in seps and depth == 0:
            out.append("".join(cur))
            cur = []
            continue
        cur.append(ch)
    out.append("".join(cur))
    return out


def subject(selector):
    """The last compound of one selector, its attribute tests and what its
    :not() and :has() name blanked (.warm:not(st-table) is not the table)."""
    parts = [p for p in split_top(selector.strip(), " >+~\n\t") if p.strip()]
    last = parts[-1] if parts else ""
    last = re.sub(r"\[[^\]]*\]", "[]", last)
    while True:
        m = re.search(r":(?:not|has)\(", last)
        if not m:
            return last
        depth, i = 1, m.end()
        while i < len(last) and depth:
            depth += {"(": 1, ")": -1}.get(last[i], 0)
            i += 1
        last = last[:m.start()] + last[i:]


def names_cells(selector):
    """Whether a selector list's rule lands on a table, its cells or the part."""
    for one in split_top(selector, ","):
        last = subject(one)
        if CELL_TYPE.search(last) or PART_CLASS.search(last):
            return True
    return False


def check_css(rel, css, offset=0):
    finds = []
    part_free = rel in PART_STYLES or rel.startswith("ui/showtime/")
    for sel, body, line in tabs_switches.blocks(css):
        n = line + offset
        m = RETIRED_CLASS.search(sel)
        if m:
            finds.append((rel, n, f"a style rule for the retired class .{m.group(1)}: {sel[:80]}"))
        if part_free or not names_cells(sel):
            continue
        for prop, value in tabs_switches.declarations(body):
            if prop.startswith("--") or prop in LOOK_FREE or prop in PLACE:
                continue
            if prop == "display" and value.replace("!important", "").strip() == "none":
                continue
            finds.append((rel, n, f"a screen dresses Showtime's table ({prop} on {sel[:60]}): set its colours with --st-* tokens, its words and its place only"))
    return finds


def check_file(rel, text):
    finds = []
    if rel.endswith(".css"):
        return check_css(rel, text)
    for m in no_select.STYLE_BLOCK.finditer(text):
        finds += check_css(rel, m.group(1), text.count("\n", 0, m.start(1)))
    if rel in PART_SCRIPTS or rel.startswith("ui/showtime/"):
        return finds
    for n, line in enumerate(text.splitlines(), 1):
        m = TAG.search(line)
        if m:
            finds.append((rel, n, f"a <{m.group(1).lower()}> by hand: build the table with stTable()"))
        if MAKE.search(line):
            finds.append((rel, n, "a script makes a table's parts: build the table with stTable()"))
        if HAND_PART.search(line):
            finds.append((rel, n, "an <st-table> by hand: build it with stTable()"))
        values = list(tabs_switches.class_values(line)) + [next(g for g in m.groups() if g is not None) for m in CLASS_LIST.finditer(line)]
        for value in values:
            for w in tabs_switches.words(value):
                if w in RETIRED_SET:
                    finds.append((rel, n, f"the retired class \"{w}\": Showtime's table names its own rows and cells"))
        for m in SELECTOR_CALL.finditer(line):
            sel = next(g for g in m.groups() if g is not None)
            hit = RETIRED_CLASS.search(sel)
            if hit:
                finds.append((rel, n, f"a selector for the retired class .{hit.group(1)}: {sel[:80]}"))
    return finds


def check(root):
    finds = []
    for rel in no_select.files_of(root):
        finds += check_file(rel, no_select.read(root, rel))
    return finds


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=None, help="the tree to read (default: this repository)")
    args = ap.parse_args()
    root = args.root or os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
    finds = check(root)
    for rel, line, why in finds:
        print(f"{rel}:{line}: {why}")
    if finds:
        print(f"\n{len(finds)} find(s): {HOW}.", file=sys.stderr)
        return 1
    print("Every table is Showtime's.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
