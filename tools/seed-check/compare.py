#!/usr/bin/env python3
"""Compares the store prints of copies of one world, built from one seed.

    python3 -I tools/seed-check/compare.py <folder>

`<folder>` holds one `prints-<copy>.txt` a copy, as `afm_world` writes them
with `AFM_PRINTS` (a season a line: `2003 people=<print>/<loose print> ...`),
and, for a finished copy, `tallies-<copy>.txt` (`sha256sum` of its tallies).
Prints the seasons that match and, on a split, the first season that differs
with its stores, as GitHub notices a run's page and API show. Leaves with 1
when the copies differ, or when there was nothing to compare.

A store whose loose print matches but whose print doesn't holds the same
things in another order. Stores with a `HashSet` always do; `SETS` names them.
Any other is a list built in a random order, which can split the world later.
"""

import sys
from pathlib import Path

SETS = {"moved_cycle", "college", "portal_market", "stats", "marks", "others"}


def read(path):
    seasons = {}
    for line in path.read_text().splitlines():
        year, *stores = line.split()
        # A season printed twice (a leg run again) keeps its last line.
        seasons[int(year)] = {k: tuple(v.split("/")) for k, v in (s.split("=") for s in stores)}
    return seasons


def say(kind, title, text):
    print(f"{title}: {text}")
    print(f"::{kind} title={title}::" + text.replace("%", "%25").replace("\n", "%0A"))


def main():
    folder = Path(sys.argv[1])
    copies = {p.stem.removeprefix("prints-"): read(p) for p in sorted(folder.glob("prints-*.txt"))}
    shared = sorted(y for y in set().union(*copies.values()) if sum(y in c for c in copies.values()) > 1)
    if len(copies) < 2 or not shared:
        say("error", "Nothing to compare", f"copies {list(copies)}, no season two of them share")
        return 1
    ordered = {}
    for year in shared:
        prints = {name: c[year] for name, c in copies.items() if year in c}
        stores = sorted(set().union(*prints.values()))
        missing = (None, None)
        split = [s for s in stores if len({p.get(s, missing)[1] for p in prints.values()}) > 1]
        if split:
            rows = [f"{s}: " + ", ".join(f"{n} {p.get(s, missing)[1]}" for n, p in prints.items()) for s in split]
            last = max((y for y in shared if y < year), default=None)
            say("error", f"The copies split in {year}", f"last season alike {last}, {len(split)} of {len(stores)} stores differ\n" + "\n".join(rows))
            return 1
        for s in stores:
            if s not in SETS and len({p[s][0] for p in prints.values()}) > 1:
                ordered.setdefault(s, year)
    text = f"{len(shared)} seasons, {shared[0]} to {shared[-1]}, {len(stores)} stores each, copies " + ", ".join(
        f"{n} to {max(c)}" for n, c in copies.items()
    )
    say("notice", "Every season matches", text)
    if ordered:
        rows = "\n".join(f"{s}, first in {y}" for s, y in ordered.items())
        say("warning", "Same things in another order", rows)
    tallies = {p.stem.removeprefix("tallies-"): p.read_text() for p in sorted(folder.glob("tallies-*.txt"))}
    if len(tallies) > 1:
        same = len(set(tallies.values())) == 1
        say("notice" if same else "warning", "Tally files", "the same bytes" if same else "not the same bytes")
    return 0


sys.exit(main())
