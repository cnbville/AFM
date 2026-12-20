#!/usr/bin/env python3
"""Every number on the screens comes from one helper, app/ui/numbers.js (UI lane L6).

The screens wrote numbers 35 ways: 24 toLocaleString() calls in the
computer's own format, 11 in "en-US", and eight money helpers of their own
("$450k", "$450K", "$0.45M"), so on a Mac set to a European format one
screen read "1.250" and the next "1,250". Now numText, money, moneyFull and
countShort write them, in the game's one family of forms ("1,250", "$450K",
"$12.5M"; docs/reference/how-it-works/numbers.md). This check fails on
every way back:

- the browser's own number words: toLocaleString (any form) and
  Intl.NumberFormat;
- money of a screen's own: a "$" put before a figure the screen rounded or
  scaled ("$" + ..., $${x.toFixed(1)}, $${Math.round(v / 1e3)});
- a size of a screen's own: a figure scaled by a thousand, a million or a
  billion with a K, M or B put after it ((v / 1e6).toFixed(1) + "M").

The helper itself, Showtime's own file (the design system's, kept the same
as ui/showtime/showtime.js and loaded without the game's helpers; it writes
"en-US" too), the What's new text and the 3D view's library are left alone.
Comment lines are skipped.

Run from anywhere in the repository: python3 .github/scripts/one_number_helper.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a find.
"""

import argparse
import os
import re
import subprocess
import sys

FOLDERS = ["app/ui"]
KINDS = (".js", ".html")
HELPER = "app/ui/numbers.js"
# app/ui/vendor/ (the Rive runtime) is third-party code kept as published.
SKIP = {HELPER, "app/ui/showtime.js", "app/ui/changelog.js", "app/ui/screens/views/three.min.js"}

HOW = "write a number with app/ui/numbers.js (numText, money, moneyFull, countShort) or send it from the game as text"

LOCALE = re.compile(r"\btoLocaleString\s*\(|\bIntl\.NumberFormat\b")
# "$" + v, '$' + Math.round(v): a dollar sign glued on by hand.
DOLLAR_PLUS = re.compile(r"""['"`]\$['"`]\s*\+""")
# `$${...}` whose inside rounds or scales a figure.
DOLLAR_TEMPLATE = re.compile(r"\$\$\{[^}]*(?:toFixed|Math\.round|toPrecision|/\s*1(?:e[369]|000)\b)")
SCALE = r"/\s*(?:1e[369]|1000(?:000)?)\b"
# (v / 1e6).toFixed(1) + "M", `${(v / 1e6).toFixed(1)}M`, Math.round(v / 1e3) + "k".
STEP_MARK = re.compile(SCALE + r"""[^;]*?(?:\+\s*['"`][KkMB]['"`]|\}\s*[KkMB](?![A-Za-z]))""")


def files_of(root):
    """The screens' files, tracked or new (every file when the tree isn't a repository)."""
    try:
        out = subprocess.run(
            ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", *FOLDERS],
            cwd=root, capture_output=True, check=True, text=True,
        ).stdout
        found = sorted({f for f in out.split("\0") if f and os.path.isfile(os.path.join(root, f))})
    except (OSError, subprocess.CalledProcessError):
        found = []
    if not found:
        for folder in FOLDERS:
            for dirpath, _, names in os.walk(os.path.join(root, folder)):
                for name in names:
                    found.append(os.path.relpath(os.path.join(dirpath, name), root).replace(os.sep, "/"))
        found.sort()
    return [f for f in found if f.endswith(KINDS) and f not in SKIP and "/vendor/" not in f]


def code_lines(text):
    """Each line with its number, comment lines left out (// lines and /* */ blocks)."""
    block = False
    for n, line in enumerate(text.splitlines(), 1):
        s = line.strip()
        if block:
            if "*/" in s:
                block = False
            continue
        if s.startswith("/*"):
            block = "*/" not in s
            continue
        if s.startswith("//") or s.startswith("*") or s.startswith("<!--"):
            continue
        yield n, line


def check_file(rel, text):
    finds = []
    for n, line in code_lines(text):
        if LOCALE.search(line):
            finds.append((rel, n, "the browser's own number words (toLocaleString, Intl.NumberFormat): numText writes \"1,250\" on every computer"))
        elif DOLLAR_PLUS.search(line) or DOLLAR_TEMPLATE.search(line):
            finds.append((rel, n, "money of the screen's own: money writes \"$450K\" and \"$12.5M\", moneyFull \"$1,250,000\""))
        elif STEP_MARK.search(line):
            finds.append((rel, n, "a size of the screen's own (a figure scaled with K, M or B after it): money or countShort"))
    return finds


def check(root):
    finds = []
    if not os.path.isfile(os.path.join(root, HELPER)):
        finds.append((HELPER, 1, "the screens' number helper is missing"))
    for rel in files_of(root):
        with open(os.path.join(root, rel), encoding="utf-8", errors="replace") as f:
            finds += check_file(rel, f.read())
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
    print("Every number on the screens comes from app/ui/numbers.js.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
