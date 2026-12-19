#!/usr/bin/env python3
"""Every date on the screens comes from one helper, app/ui/dates.js (sanity check seed 402, O1).

The screens wrote dates 29 ways: their own month tables, the browser's
toLocaleDateString in four forms, "Saturday, September 5" beside the game's
"Sat 5 Sep", and "Invalid Date" when a screen was handed text where it wanted
a day. Now the game sends a date as text in its own form, or as ISO data
("2026-03-04") that only dates.js turns into text or counts days with
(docs/reference/how-it-works/dates.md, "The screens"). This check fails on
every way back:

- the browser's date words: toLocaleDateString, toLocaleTimeString,
  Intl.DateTimeFormat, or a toLocaleString with a date or hour in its options;
- the browser's Date: new Date(...), Date.UTC, Date.parse and the getters and
  writers that read one (getMonth, getDay, toISOString ...). Date.now() for a
  timer is fine;
- a screen's own table of month or weekday names (three or more in a line);
- a pattern that cuts the game's date text apart: a year at its end
  (/ \\d{4}$/), a weekday or month word ([A-Z][a-z]{2} \\d), a month list;
- a date written month first ("June 1", "Mar 4") or an hour written "4 p.m."
  or "7:30 pm" in a screen's words, or a clock of a screen's own (an "AM" or
  "PM" it adds itself). The league's own term "post-June 1" keeps its name.

The helper itself, the What's new text (written from the patch notes) and the
3D view's library are left alone. Comment lines are skipped.

Run from anywhere in the repository: python3 .github/scripts/one_date_helper.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a find.
"""

import argparse
import os
import re
import subprocess
import sys

FOLDERS = ["app/ui"]
KINDS = (".js", ".html")
HELPER = "app/ui/dates.js"
# app/ui/vendor/ (the Rive runtime) is third-party code kept as published.
SKIP = {HELPER, "app/ui/changelog.js", "app/ui/screens/views/three.min.js"}

HOW = "write a date with app/ui/dates.js (dayText, shortText, dateWords, clockText ...) or send it from the game in its form"

MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"]

LOCALE_WORDS = re.compile(r"\btoLocale(?:Date|Time)String\b|\bIntl\.(?:DateTimeFormat|RelativeTimeFormat)\b")
LOCALE_STRING = re.compile(r"\btoLocaleString\s*\(")
DATE_OPTION = re.compile(r"\b(?:weekday|month|day|year|hour|minute|dateStyle|timeStyle|hour12|timeZone)\s*:")
BROWSER_DATE = re.compile(
    r"\bnew\s+Date\b|\bDate\.(?:UTC|parse)\b"
    r"|\.(?:get|set)(?:UTC)?(?:FullYear|Month|Date|Day|Hours|Minutes)\s*\("
    r"|\.to(?:ISO|Date|Time|UTC|GMT)String\s*\("
)
NAMES = MONTHS + [m[:3] for m in MONTHS] + ["Sept"]
DAY_NAMES = WEEKDAYS + [d[:3] for d in WEEKDAYS]
QUOTED_NAME = re.compile(r"""['"`]([A-Za-z]+)['"`]""")
# A regular expression that reads the game's date text.
CUTS = re.compile(r"""\\d\{4\}\$|\[A-Z\]\[a-z\]\{2\}\s*\\d|\b(?:Jan|Mon|Sun)\|(?:Feb|Tue|Mon)\b""")
MONTH_FIRST = re.compile(
    r"(?<![Pp]ost-)\b(?:" + "|".join(MONTHS) + r"|Jan|Feb|Mar|Apr|Jun|Jul|Aug|Sep|Sept|Oct|Nov|Dec)\.? \d{1,2}(?:st|nd|rd|th)?(?![\d:])"
)
HOUR = re.compile(r"\b\d{1,2}(?::\d{2})? ?(?:[ap]\.m\.|[ap]m\b)")
# A clock's own half of the day: h < 12 ? "am" : "pm" (a class name such as
# " am" for amber is not one).
HALF_DAY = re.compile(r"""['"`]\s?(?:AM|am|a\.m\.)['"`]\s*:\s*['"`]\s?(?:PM|pm|p\.m\.)['"`]""")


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


def names_in(line, names):
    """How many different names from the list are quoted on the line ("Jan", 'MON')."""
    want = {x.lower() for x in names}
    return len({m.group(1).lower() for m in QUOTED_NAME.finditer(line) if m.group(1).lower() in want})


def check_file(rel, text):
    finds = []
    for n, line in code_lines(text):
        def find(why):
            finds.append((rel, n, why))
        if LOCALE_WORDS.search(line):
            find("the browser's own date words (toLocaleDateString and its kin)")
        for m in LOCALE_STRING.finditer(line):
            if DATE_OPTION.search(line[m.end():m.end() + 200]):
                find("a toLocaleString that writes a date or an hour")
                break
        if BROWSER_DATE.search(line):
            find("the browser's Date: count days with isoParts, isoAdd and isoDays")
        if names_in(line, NAMES) >= 3:
            find("a table of month names: monthName and monthShort have them")
        if names_in(line, DAY_NAMES) >= 3:
            find("a table of weekday names: weekdayName, weekdayShort and weekHeads have them")
        if CUTS.search(line):
            find("a pattern that cuts the game's date text: ask the game for the form you need")
        if MONTH_FIRST.search(line):
            find(f"a date written month first ({MONTH_FIRST.search(line).group(0)}): the day comes first, \"1 June\"")
        if HOUR.search(line):
            find(f"an hour in another form ({HOUR.search(line).group(0)}): one form, \"4 PM\", \"7:30 PM\"")
        elif HALF_DAY.search(line):
            find("a clock of its own: clockText writes the one hour form")
    return finds


def check(root):
    finds = []
    if not os.path.isfile(os.path.join(root, HELPER)):
        finds.append((HELPER, 1, "the screens' date helper is missing"))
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
    print("Every date on the screens comes from app/ui/dates.js.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
