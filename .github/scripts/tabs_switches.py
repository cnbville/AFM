#!/usr/bin/env python3
"""Every tab row and switch on the screens is Showtime's (sanity check seed 402, K2).

Tab rows and switches came onto the screens one screen at a time: 161 of them
under 27 class names (`seg` 70, `fm-seg` 22, `tabsline` 16 and more), each
drawn and dressed by its own screen. So a row of tabs or a switch looked and
worked differently from page to page, and a fix to one reached one page only.
Showtime now has one of each: stTabs() for a page's sections, stSwitch() for
one of a few choices and stToggle() for one thing on or off, in
ui/showtime/showtime.js (ui/showtime/README.md, "Tabs and switches"). This
check fails on every way back to the old ones:

- a tab's roles (role="tab", role="tablist") or aria-selected in a page or a
  script: only Showtime's script writes them (stTabs, and the menu's choices);
- a retired class name in a class attribute, a classList call or a selector a
  script hands the page (class="seg", "tabsline", ...);
- a style rule that names a retired class;
- a screen's style rule for one of Showtime's parts (.st-tabs, .st-switch,
  .st-toggle) that sets more than its colours and its place. The screen
  decides the custom properties (--st-tab-mark, --st-mine, the theme's
  colours on a page that stays dark) and where the part sits (margin, flex,
  order, its own alignment, the grid, width, display: none); its look is
  Showtime's.

The World Reader loads no Showtime styles: reader/ui/reader.css draws the
parts in the Reader's colours, so the last rule skips it. Showtime's own
files (its script, styles and examples, which show the parts' markup) are the
parts themselves, so the rules for markup by hand skip them too.

Run from anywhere in the repository: python3 .github/scripts/tabs_switches.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a find.
"""

import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import no_select  # noqa: E402  (the screens' files and their style rules)

HOW = "tabs and switches are Showtime's: stTabs, stSwitch and stToggle, ui/showtime/README.md \"Tabs and switches\""

# Showtime's script and its copies: the parts themselves.
PART_SCRIPTS = {no_select.SCRIPT, *no_select.SCRIPT_COPIES}
# Style sheets that draw the parts: Showtime's own (and the game's copy) and
# the World Reader's, which loads no Showtime styles.
PART_STYLES = {no_select.STYLES, no_select.STYLES_COPY, "reader/ui/reader.css"}

# The class names the old tab rows and switches went by.
RETIRED = sorted({
    "seg", "tabsline", "subtabs", "tabs", "switch", "hseg", "host-tabs",
    "pg-seg", "dp-seg", "sb-seg", "dr-seg", "fr-seg", "bd-seg", "bd-segs", "cv-seg", "cv-segw",
    "cpd-seg", "lgy-seg", "ev-seg", "fm-seg", "tw-seg2", "fo-mini", "fo-owner",
    "sc-switch", "sc-switches", "vw-switch", "vw-speed", "vw-side-tabs", "pp-sidetabs",
    "lgo-tabs", "cb-tab", "cb-tabs", "fc-tabs", "gv-tabs", "sch-tabs", "ev-tabs", "dr-tabs",
}, key=lambda n: (-len(n), n))
RETIRED_SET = set(RETIRED)
RETIRED_CLASS = re.compile(r"\.(" + "|".join(re.escape(n) for n in RETIRED) + r")(?![\w-])")

# A tab's roles and its selected mark.
TAB_ROLE = re.compile(r"""role\s*=\s*\\?["']tab(?:list)?\\?["']|aria-selected""")

QUOTED = no_select.QUOTED
# A class attribute's opening quote: class="...", className = '...', class: `...`.
CLASS_START = re.compile(r"""\bclass(?:Name)?\s*[=:]\s*(\\?["'`])""")
CLASS_LIST = re.compile(r"classList\.(?:add|remove|toggle|contains|replace)\(\s*" + QUOTED)
SELECTOR_CALL = no_select.SELECTOR_CALL

# A part's own class in a selector.
PART = re.compile(r"\.st-(?:tabs|switch|toggle)(?![\w-])")
# What a screen may set on a part: where it sits.
PLACE = {
    "margin", "margin-top", "margin-right", "margin-bottom", "margin-left",
    "margin-block", "margin-block-start", "margin-block-end",
    "margin-inline", "margin-inline-start", "margin-inline-end",
    "flex", "flex-grow", "flex-shrink", "flex-basis", "order",
    "align-self", "justify-self", "place-self",
    "grid-area", "grid-column", "grid-column-start", "grid-column-end",
    "grid-row", "grid-row-start", "grid-row-end",
    "width", "min-width", "max-width",
}


def class_values(line):
    """Each class attribute's text on a line, its ${...} parts left out (they
    may hold quotes of their own: class="${on ? "a" : ""} seg")."""
    for m in CLASS_START.finditer(line):
        quote = m.group(1)
        i, depth, out = m.end(), 0, []
        while i < len(line):
            if line.startswith("${", i):
                depth += 1
                out.append(" ")
                i += 2
                continue
            c = line[i]
            if depth:
                depth += c == "{"
                depth -= c == "}"
            elif line.startswith(quote, i):
                break
            else:
                out.append(c)
            i += 1
        yield "".join(out)


def words(value):
    """A class attribute's names."""
    return [w for w in re.split(r"\s+", value) if w]


def blocks(css):
    """Each plain style rule: its selector, its declarations and the line it
    starts on. At-rules (@media and the like) are read through, not yielded."""
    css = no_select.blank(css, no_select.CSS_COMMENT)
    stack = []
    start = 0
    for i, ch in enumerate(css):
        if ch == "{":
            prelude = css[start:i]
            lead = len(prelude) - len(prelude.lstrip())
            stack.append((prelude.strip(), i + 1, css.count("\n", 0, start + lead) + 1, False))
            start = i + 1
        elif ch == "}":
            if stack:
                sel, body, line, nested = stack.pop()
                if not nested and sel and not sel.startswith("@"):
                    yield sel, css[body:i], line
                if stack:
                    stack[-1] = stack[-1][:3] + (True,)
            start = i + 1
        elif ch == ";":
            start = i + 1


def declarations(body):
    for part in body.split(";"):
        if ":" not in part:
            continue
        prop, value = part.split(":", 1)
        yield prop.strip().lower(), value.strip()


def check_css(rel, css, offset=0):
    finds = []
    parts_free = rel in PART_STYLES or rel.startswith("ui/showtime/")
    for sel, body, line in blocks(css):
        n = line + offset
        m = RETIRED_CLASS.search(sel)
        if m:
            finds.append((rel, n, f"a style rule for the retired class .{m.group(1)}: {sel[:80]}"))
        if parts_free or not PART.search(sel):
            continue
        for prop, value in declarations(body):
            if prop.startswith("--") or prop in PLACE:
                continue
            if prop == "display" and value.replace("!important", "").strip() == "none":
                continue
            finds.append((rel, n, f"a screen dresses Showtime's part ({prop} on {sel[:60]}): set only its colours (--custom properties) and its place"))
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
        if TAB_ROLE.search(line):
            finds.append((rel, n, "a tab's role or aria-selected by hand: build the row with stTabs()"))
        values = list(class_values(line)) + [next(g for g in m.groups() if g is not None) for m in CLASS_LIST.finditer(line)]
        for value in values:
            for w in words(value):
                if w in RETIRED_SET:
                    finds.append((rel, n, f"the retired class \"{w}\": use stTabs, stSwitch or stToggle"))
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
    print("Every tab row and switch is Showtime's.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
