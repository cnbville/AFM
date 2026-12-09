#!/usr/bin/env python3
"""Every empty place on the screens is Showtime's empty part (sanity check seed 402, K4).

A place with nothing in it yet was a line each screen wrote for itself: 413 of
them in 58 files under 22 class names (`empty` 299 times, `gd-empty`,
`pg-empty`, `fr-empty` and the rest). Some said what fills them and when, most
were one bare line, and none had a way to the place that fills them. Showtime
now has one part, `.st-none`, built by stEmpty() in ui/showtime/showtime.js
(ui/showtime/README.md, "Empty places") with three slots: what is empty, when
it fills, and a button to the place that fills it. This check fails on every
way back to the old lines:

- a retired class name (`empty`, any name ending in `-empty`, `ver-none`,
  `fw-none`, `qf-none`, `pl-none`, `so-shelf-none`) in a class attribute, a
  classList call or a selector a script hands the page, or in a style rule.
  `empty` stays on the slots it marks as unfilled (`tr-slot`, `sb-plate`,
  `pl-row`: a depth slot with nobody in it is a state of the slot, not a line
  of words), and `st-empty` is the table's own row;
- `class="st-none"` written by hand: every empty place comes from stEmpty(),
  so one helper decides its markup;
- a screen's style rule for the part that sets more than its colours (the
  --st-none-* tokens) and its place;
- a failed call drawn as an empty place (lane L6): a `catch` that hands its
  error to stEmpty() or a screen's own empty helper (`scEmpty`, `evEmpty`).
  An empty place says there is nothing; a call that didn't answer is
  Showtime's error part, panelFailed(e) for a panel or a tab, the page's own
  error (pageFailed) for a page. A state with nothing to show (not your
  seat, not yet) is the game's answer (`none`, why), not an error. A known
  exception says `failed-as-empty:` and why in the catch, with its GAPS.md
  entry.

The World Reader loads no Showtime styles: reader/ui/reader.css draws the part
in the Reader's colours, so the last rule skips it. Showtime's own files (its
script, styles and examples) are the part itself, so every rule skips them.

Run from anywhere in the repository: python3 .github/scripts/one_empty.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a find.
"""

import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import no_select  # noqa: E402  (the screens' files and their style rules)
import tabs_switches  # noqa: E402  (style rules, class attributes)

HOW = "every empty place is Showtime's: stEmpty(attrs, what, when, go), ui/showtime/README.md \"Empty places\""

PART_SCRIPTS = {no_select.SCRIPT, *no_select.SCRIPT_COPIES}
PART_STYLES = {no_select.STYLES, no_select.STYLES_COPY, "reader/ui/reader.css"}

# Slots that mark themselves unfilled with `empty`: a state, not a line of words.
STATE_OWNERS = ("tr-slot", "sb-plate", "pl-row")
OLD_NAMES = {"ver-none", "fw-none", "qf-none", "pl-none", "so-shelf-none"}
ALLOWED = {"st-empty"}  # the table's own row


def retired(name, owners=()):
    if name in ALLOWED:
        return False
    if name == "empty":
        return not any(o in owners for o in STATE_OWNERS)
    return name.endswith("-empty") or name in OLD_NAMES


NAME = re.compile(r"\.([\w-]*(?:empty|-none)[\w-]*)(?![\w-])")
HAND_PART = re.compile(r"""class=\\?["'][^"']*\bst-none\b""")
CLASS_LIST = tabs_switches.CLASS_LIST
SELECTOR_CALL = no_select.SELECTOR_CALL
PART_CLASS = re.compile(r"\.st-none(?![\w-])")
PLACE = tabs_switches.PLACE
# What a screen may set on the part besides its place: its colours.
LOOK_FREE = {"color", "opacity", "visibility", "cursor"}
OWNED = re.compile(r"\.(?:" + "|".join(STATE_OWNERS) + r")\.empty(?![\w-])")


def selector_finds(selector):
    """The retired names a selector names (a slot's own `.empty` left out)."""
    sel = OWNED.sub("", selector)
    return [m.group(1) for m in NAME.finditer(sel) if retired(m.group(1))]


def check_css(rel, css, offset=0):
    finds = []
    part_free = rel in PART_STYLES or rel.startswith("ui/showtime/")
    for sel, body, line in tabs_switches.blocks(css):
        n = line + offset
        for name in selector_finds(sel):
            finds.append((rel, n, f"a style rule for the retired class .{name}: {sel[:80]}"))
        if part_free or not PART_CLASS.search(sel):
            continue
        for prop, value in tabs_switches.declarations(body):
            if prop.startswith("--") or prop in LOOK_FREE or prop in PLACE:
                continue
            if prop == "display" and value.replace("!important", "").strip() == "none":
                continue
            finds.append((rel, n, f"a screen dresses Showtime's empty part ({prop} on {sel[:60]}): set its colours with --st-none-* tokens and its place only"))
    return finds


# A catch block (`catch (e) {` ... `}`) or a promise's `.catch(` ... `)`.
CATCH_BLOCK = re.compile(r"\bcatch\s*\(\s*\w*\s*\)\s*\{")
CATCH_CALL = re.compile(r"\.catch\(")
EMPTY_CALL = re.compile(r"\b\w*Empty\(")


def closing(text, at, open_ch, close_ch):
    """Where the bracket opened at `at` closes (nested ones balanced)."""
    depth = 0
    for i in range(at, len(text)):
        c = text[i]
        if c == open_ch:
            depth += 1
        elif c == close_ch:
            depth -= 1
            if depth == 0:
                return i
    return len(text)


def failed_as_empty(rel, text):
    """Catches that draw a failed call as an empty place."""
    finds = []
    spans = [(m.end() - 1, "{", "}") for m in CATCH_BLOCK.finditer(text)]
    spans += [(m.end() - 1, "(", ")") for m in CATCH_CALL.finditer(text)]
    for at, o, c in spans:
        body = text[at : closing(text, at, o, c) + 1]
        m = EMPTY_CALL.search(body)
        # A known exception names itself in the catch and in GAPS.md.
        if m and "failed-as-empty:" not in body:
            n = text.count("\n", 0, at + m.start()) + 1
            finds.append((rel, n, f"a failed call drawn as an empty place ({m.group(0)} in a catch): use panelFailed(e), or let the page's own error take it"))
    return finds


def check_file(rel, text):
    finds = []
    if rel.endswith(".css"):
        return check_css(rel, text)
    for m in no_select.STYLE_BLOCK.finditer(text):
        finds += check_css(rel, m.group(1), text.count("\n", 0, m.start(1)))
    if rel in PART_SCRIPTS or rel.startswith("ui/showtime/"):
        return finds
    finds += failed_as_empty(rel, text)
    for n, line in enumerate(text.splitlines(), 1):
        if HAND_PART.search(line):
            finds.append((rel, n, "class=\"st-none\" by hand: build the empty place with stEmpty()"))
        values = list(tabs_switches.class_values(line)) + [next(g for g in m.groups() if g is not None) for m in CLASS_LIST.finditer(line)]
        for value in values:
            ws = tabs_switches.words(value)
            for w in ws:
                if retired(w, ws):
                    finds.append((rel, n, f"the retired class \"{w}\": an empty place is stEmpty(attrs, what, when, go)"))
        for m in SELECTOR_CALL.finditer(line):
            sel = next(g for g in m.groups() if g is not None)
            for name in selector_finds(sel):
                finds.append((rel, n, f"a selector for the retired class .{name}: {sel[:80]}"))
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
    print("Every empty place is Showtime's.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
