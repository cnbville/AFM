#!/usr/bin/env python3
"""Every number in the game's own text comes from one helper, crates/afm-engine/src/numbers.rs.

The screens' figures come from app/ui/numbers.js (one_number_helper.py), but
the text the game sends (mail, news, notes, reports, talk cards) kept about
thirty copies of its own in Rust: some wrote "$1.25M" with two decimals,
some stepped to "K" at $1,000 where the screens step at $10,000, and nine
grouped thousands by hand. Now afm_engine::numbers writes them (num,
num_text, money, money_signed, money_full, money_said, count_short) with the
screens' rules, both held to crates/afm-engine/data/number_forms.json
(docs/reference/how-it-works/numbers.md). This check fails on every way back
in the game's code (afm-engine and afm-game):

- money of a lane's own: a "$" put before a format placeholder ("${:.1}M",
  "${}", "{s}${x:.0}") or glued on by hand ("$".to_string(), push('$'));
- a size of a lane's own: a placeholder with K, M or B, or "million" or
  "billion", after it ("{:.1}M", "{} million");
- thousands grouped by hand: the digit loop that puts a comma every third
  digit, or "{},{:03}".

The helper itself, tests (files ending _tests.rs, tests folders and what
follows a #[cfg(test)] module), the debug feature's file and the live talks'
own cost and speed checks (live_talk/checks/) and the game crate's own
measuring programs (src/bin/), read by developers, never by a
player) are left alone. Comment lines are skipped.

Run from anywhere in the repository: python3 .github/scripts/one_number_text.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a find.
"""

import argparse
import os
import re
import sys

FOLDERS = ["crates/afm-engine/src", "crates/afm-game/src"]
HELPER = "crates/afm-engine/src/numbers.rs"
SKIP = {HELPER, "crates/afm-engine/src/debug.rs"}
SKIP_DIRS = ("/tests/", "/live_talk/checks/", "/src/bin/")

HOW = "write a number with afm_engine::numbers (num, num_text, money, money_signed, money_full, money_said, count_short)"

DOLLAR = re.compile(r"""\$\{|"\$"\s*(?:\+|\.to_string\(\)|\.to_owned\(\))|push\('\$'\)|push_str\("\$"\)""")
MARK = re.compile(r"""\{[^{}"]*\}\s?(?:[KkMB]\b|(?:million|billion)\b)""")
GROUP = re.compile(r"""len\(\)\s*-\s*\w+\)\.is_multiple_of\(3\)|\{\},\{:03\}""")
TEST_MOD = re.compile(r"^\s*#\[cfg\(test\)\]")


def files_of(root):
    found = []
    for folder in FOLDERS:
        for dirpath, _, names in os.walk(os.path.join(root, folder)):
            for name in names:
                rel = os.path.relpath(os.path.join(dirpath, name), root).replace(os.sep, "/")
                if not rel.endswith(".rs") or rel in SKIP or rel.endswith("_tests.rs"):
                    continue
                if any(d in "/" + rel for d in SKIP_DIRS):
                    continue
                found.append(rel)
    return sorted(found)


def code_lines(text):
    """Each line with its number, comment lines and test modules left out."""
    lines = text.splitlines()
    k = 0
    while k < len(lines):
        line = lines[k]
        s = line.strip()
        if TEST_MOD.match(line):
            # #[cfg(test)] on a module: skip to its end by braces.
            j = k + 1
            while j < len(lines) and lines[j].strip().startswith("#["):
                j += 1
            if j < len(lines) and re.match(r"\s*(pub(\(\w+\))?\s+)?mod\s+\w+\s*\{", lines[j]):
                depth = 0
                while j < len(lines):
                    depth += lines[j].count("{") - lines[j].count("}")
                    j += 1
                    if depth <= 0:
                        break
                k = j
                continue
        if not (s.startswith("//") or s.startswith("*") or s.startswith("/*")):
            yield k + 1, line
        k += 1


def check_file(rel, text):
    finds = []
    for n, line in code_lines(text):
        if DOLLAR.search(line):
            finds.append((rel, n, "money of the lane's own: money writes \"$450K\", money_full \"$1,250,000\", money_said \"$12.5 million\""))
        elif MARK.search(line):
            finds.append((rel, n, "a size of the lane's own (a figure with K, M, B or million after it): money, money_said or count_short"))
        elif GROUP.search(line):
            finds.append((rel, n, "thousands grouped by hand: num writes \"1,250\""))
    return finds


def check(root):
    finds = []
    if not os.path.isfile(os.path.join(root, HELPER)):
        finds.append((HELPER, 1, "the game's number helper is missing"))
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
    print("Every number in the game's own text comes from afm_engine::numbers.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
