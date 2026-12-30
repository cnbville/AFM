"""Builds `transfer_stock.json`: how many of a real college roster's men were
on another school's roster before, fall by fall (2026-12-30).

    python3 -I scripts/transfer_stock.py OUTDIR [CACHE]

Needs pandas and pyarrow. The source is ESPN's rosters in cfbfastR-data, the
same as `roster_flow.py`. A man's years count from the first fall he is on any
of these rosters (2014 on). `from` is the highest level he came from.

What it can't see: junior colleges (never listed) and most of Division II and
below, so every share is a floor for all transfers and close to whole for men
from Division I. FCS rosters are thin before 2021 (12 schools in 2020), so
the older falls miss some men who came up. `transfer_stock` (afm-tools) reads
the same numbers off a world as `listed`.
"""
import importlib.util
import json
import os
import sys

import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("transfer_habits", os.path.join(HERE, "transfer_habits.py"))
habits = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(habits)
base = habits.base


def main():
    out = sys.argv[1]
    cache = sys.argv[2] if len(sys.argv) > 2 else os.path.join(out, "cache")
    os.makedirs(cache, exist_ok=True)
    col = pd.read_csv(base.COLLEGES)
    conf = col.set_index("name").conference
    fbs = set(col[col.division == "FBS"].name) - {"Army", "Navy", "Air Force"}
    level = {s: habits.P4 if conf[s] in base.P4 or s == "Notre Dame" else habits.REST for s in fbs}
    level |= {s: habits.FCS for s in col[col.division == "FCS"].name}
    order = {habits.P4: 0, habits.REST: 1, habits.FCS: 2}
    names = [habits.P4, habits.REST, habits.FCS, "below, where listed"]
    seen, first, result = {}, {}, {}
    for y in range(2014, 2027):
        r = pd.read_csv(base.fetch(base.ROS.format(y), f"{cache}/rosters_{y}.csv"), low_memory=False)
        r["school"] = r.team.map(lambda t: base.ROSTER_NAMES.get(t, t))
        r = r.drop_duplicates("athlete_id")
        for a in r.athlete_id:
            first.setdefault(a, y)
        if y >= 2017:
            rows = []
            for a, s in zip(r.athlete_id, r.school):
                if s not in level:
                    continue
                prior = [order.get(level.get(q), 3) for q in seen.get(a, ()) if q != s]
                rows.append((level[s], s, min(6, y - first[a] + 1), min(prior, default=None)))
            d = pd.DataFrame(rows, columns=["level", "school", "year", "high"])
            result[str(y)] = {}
            for lv, g in d.groupby("level"):
                n = g.school.nunique()
                # A thin fall (FCS mostly, half the men unlisted) tells nothing.
                if n < 60 or len(g) / n < 90:
                    continue
                result[str(y)][lv] = {
                    "programs": int(n),
                    "roster": round(len(g) / n, 1),
                    "from_another_school": round(float(g.high.notna().mean()), 3),
                    "from": {names[int(k)]: round(v / n, 1) for k, v in g.high.value_counts().sort_index().items()},
                    "by_years_listed": {str(k): {"men": round(len(x) / n, 1), "moved": round(float(x.high.notna().mean()), 2)}
                                        for k, x in g.groupby("year")},
                }
        for a, s in zip(r.athlete_id, r.school):
            seen.setdefault(a, set()).add(s)
    with open(os.path.join(out, "transfer_stock.json"), "w") as f:
        json.dump(result, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
