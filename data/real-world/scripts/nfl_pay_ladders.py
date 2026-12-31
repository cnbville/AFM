#!/usr/bin/env python3
"""What NFL veterans at each position earn by rank, and where clubs' money sits.

Writes `nfl_pay_ladders.json`: each position's veteran deals (no first deals)
in a season, best paid first, their yearly average over the mean of the five
best paid, read at ranks over the league's starting places (0.5 is the 48th
receiver, three a club, or the 16th tight end), for 2016-2019 and 2022-2025;
and the men a club and their pay by the size of the deal, veterans and first
deals apart.

  python3 -I nfl_pay_ladders.py <historical_contracts.parquet>

Needs pandas and pyarrow. The file is nflverse's copy of OverTheCap's records.
"""
import json
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CAP = {2016: 155.27, 2017: 167, 2018: 177.2, 2019: 188.2, 2022: 208.2, 2023: 224.8, 2024: 255.4, 2025: 279.2}
POS = {"QB": "QB", "RB": "RB", "WR": "WR", "TE": "TE", "LT": "OT", "RT": "OT", "LG": "IOL", "RG": "IOL", "C": "IOL",
       "ED": "EDGE", "IDL": "DT", "LB": "LB", "CB": "CB", "S": "S"}
STARTERS = {"QB": 1, "RB": 1, "WR": 3, "TE": 1, "OT": 2, "IOL": 3, "EDGE": 2, "DT": 2, "LB": 2, "CB": 2, "S": 2}
RANKS = [0.02, 0.06, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 1.0, 1.25, 1.5, 2.0]
SIZES = [0, 0.0045, 0.01, 0.02, 0.04, 0.08, 1]


def deals(path):
    """One row a man, club and season: the deal he played on."""
    rows = []
    for r in pd.read_parquet(path).drop_duplicates("otc_id").itertuples():
        if r.season_history is None or r.contract_history is None:
            continue
        signed = [h for h in r.contract_history if h["year_signed"] and h["apy"]]
        for s in r.season_history:
            year = int(s["year"]) if str(s["year"]).isdigit() else 0
            if year not in CAP or not s["cap_number"] or not s["base_salary"]:
                continue
            on = [h for h in signed if h["year_signed"] <= year <= h["year_signed"] + (h["yrs"] or 1)]
            if on:
                h = max(on, key=lambda h: h["year_signed"])
                first = h["contract_type"] in ("Drafted", "UDFA")
                rows.append((year, POS.get(r.position), first, h["apy"] / CAP[year], s["cap_number"] / CAP[year]))
    return pd.DataFrame(rows, columns=["year", "pos", "first", "apy", "hit"])


def main():
    d = deals(sys.argv[1])
    out = {"ranks": RANKS, "ladders": {}, "clubs": {}}
    for a, b in ((2016, 2019), (2022, 2025)):
        x = d[d.year.between(a, b)]
        clubs = 32 * (b - a + 1)
        span = f"{a}-{b}"
        out["ladders"][span] = {}
        for pos, jobs in STARTERS.items():
            years = []
            for _, y in x[(x.pos == pos) & ~x["first"]].groupby("year"):
                v = np.sort(y.apy.values)[::-1]
                years.append(np.interp(RANKS, (np.arange(len(v)) + 0.5) / (32 * jobs), v / v[:5].mean()))
            out["ladders"][span][pos] = [round(float(v), 2) for v in np.mean(years, 0)]
        out["clubs"][span] = {}
        for name, first in (("veterans", False), ("first deals", True)):
            y = x[x["first"] == first]
            size = pd.cut(y.apy, SIZES, right=False, labels=[f"{v * 100:g}%+" for v in SIZES[:-1]])
            g = y.groupby(size, observed=False).agg(men=("apy", "size"), apy=("apy", "sum"), hit=("hit", "sum")) / clubs
            out["clubs"][span][name] = {k: {c: round(float(v), 3) for c, v in r.items()} for k, r in g.iterrows()}
    with open(os.path.join(HERE, "nfl_pay_ladders.json"), "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")


main()
