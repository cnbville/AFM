"""How interest falls with the miles from home, for signees and transfers: a world's rows from
`distance_check` (crates/afm-tools/src/bin/distance_check.rs) beside real
(data/real-world/distance_pull.json, data/real-world/scripts/distance_pull.py, which fits the
real side with this file's `fit`). Recruit weights lane RW4 (docs/design/recruit-weights.md).

Usage: python3 -I tools/national/distance.py ROWS_DIR [CLASS ...]
ROWS_DIR holds programs.csv, signees.csv and moves.csv. The classes default to the last one with
1,000 FBS signees.

A share alone (34% stay in their state) mixes the pull of home with where the boys and the
schools are, so `fit` takes that out: each player chooses among all the schools at once, each
school with a size of its own (it signs as many as it signed), a weight for each band of miles
and one for his own state. The weights are log odds against a school 500 to 700 miles off:
-0.64 at 950 to 1,300 means 0.53 times as likely. The academies are left out on both sides: a
boy applies to them from anywhere.
"""
import json
import os
import sys

import numpy as np
import pandas as pd

EDGES = np.array([0, 50, 100, 175, 250, 350, 500, 700, 950, 1300, 1800, 99999])
BANDS = len(EDGES) - 1
ZERO = 6
ACADEMIES = ["Army", "Navy", "Air Force"]


def miles(a, b):
    a, b = np.radians(np.asarray(a, float)), np.radians(np.asarray(b, float))
    h = np.sin((a[:, 0] - b[:, 0]) / 2) ** 2 + np.cos(a[:, 0]) * np.cos(b[:, 0]) * np.sin((a[:, 1] - b[:, 1]) / 2) ** 2
    return 7918 * np.arcsin(np.sqrt(h))


def fit(home, state, team, places, old=None, rounds=250):
    """`places` {school: (lat, lon, state)}; `old` the school a transfer left. Returns the state's
    log odds and one per band of miles."""
    names = sorted(set(team))
    at = {t: i for i, t in enumerate(names)}
    n, k = len(team), len(names)
    home = np.asarray(home, float)
    band = np.stack([np.digitize(miles(home, np.tile(places[t][:2], (n, 1))), EDGES) - 1 for t in names], 1)
    own = np.asarray(state)[:, None] == np.array([places[t][2] for t in names])[None]
    y, row = np.array([at[t] for t in team]), np.arange(n)
    shut = np.zeros((n, k))
    if old is not None:
        there = np.array([o in at for o in old])
        shut[row[there], [at[o] for o in np.asarray(old)[there]]] = -50
    f, d = np.zeros(BANDS), 0.0
    size = np.bincount(y, minlength=k)
    a = np.log(size)
    seen, seen_own = np.bincount(band[row, y], minlength=BANDS) + 0.5, own[row, y].sum() + 0.5
    for _ in range(rounds):
        u = a[None] + f[band] + d * own + shut
        q = np.exp(u - u.max(1, keepdims=True))
        q /= q.sum(1, keepdims=True)
        f += 0.7 * np.log(seen / (np.bincount(band.ravel(), q.ravel(), BANDS) + 0.5))
        d += 0.7 * np.log(seen_own / ((q * own).sum() + 0.5))
        a += 0.7 * np.log(size / q.sum(0))
        f -= f[ZERO]
    return d, f


def row(mi, own, home, state, team, places, old=None):
    """One group's shares and weights, as distance_pull.json keeps them."""
    mi, own = np.asarray(mi, float), np.asarray(own, bool)
    d, f = fit(home, state, team, places, old)
    return {
        "n": int(len(mi)),
        "in_state": round(float(own.mean()), 3),
        "under_250": round(float((mi < 250).mean()), 3),
        "over_1000": round(float((mi > 1000).mean()), 3),
        "median_miles": int(np.median(mi)),
        "own_state_log_odds": round(float(d), 2),
        "miles_log_odds": [round(float(x), 2) for x in f],
    }


def show(name, r):
    print(f"  {name:22s} n {r['n']:5d}  own state {100 * r['in_state']:4.1f}%  under 250 {100 * r['under_250']:4.1f}%"
          f"  over 1,000 {100 * r['over_1000']:4.1f}%  median {r['median_miles']:4d} | state {r['own_state_log_odds']:5.2f} |"
          + " ".join(f"{x:5.2f}" for x in r["miles_log_odds"]))


def main():
    rows = sys.argv[1]
    here = os.path.dirname(os.path.abspath(__file__))
    real = json.load(open(os.path.join(here, "..", "..", "data", "real-world", "distance_pull.json")))["groups"]
    pr = pd.read_csv(os.path.join(rows, "programs.csv"), keep_default_na=False).set_index("id")
    places = {i: (r.lat, r.lon, r.state) for i, r in pr.iterrows()}
    fbs = pr[(pr.division == "FBS") & ~pr.name.isin(ACADEMIES)].index
    s = pd.read_csv(os.path.join(rows, "signees.csv"), keep_default_na=False)
    s = s[(s.walk_on == 0) & (s.juco == 0) & s.program.isin(fbs)]
    classes = [int(x) for x in sys.argv[2:]]
    if not classes:
        n = s["class"].value_counts()
        classes = [int(n[n >= 1000].index.max())]
    s = s[s["class"].isin(classes)]
    m = pd.read_csv(os.path.join(rows, "moves.csv"), keep_default_na=False)
    m = m[(m.walk_on == 0) & m.to.isin(fbs) & m.year.isin([classes[-1] - 1, classes[-1]])]

    def of(x, to, old=None):
        k = pr.loc[x[to]]
        mi = miles(x[["lat", "lon"]], k[["lat", "lon"]])
        return row(mi, x.home.values == k.state.values, x[["lat", "lon"]].values, x.home.values, x[to].values, places, old)

    power = s.program.map(pr.power) == 1
    print(f"classes {classes}; bands from {EDGES[:-1].tolist()} miles")
    for name, x in (("signees", s), ("4 and 5 stars", s[s.stars >= 4]), ("3 stars", s[s.stars == 3]),
                    ("to power programs", s[power]), ("to other programs", s[~power])):
        if len(x) >= 50:
            print(name)
            show("world", of(x, "program"))
            show("real", real[name])
    if len(m) >= 50:
        print("transfers")
        show("world", of(m, "to", m["from"].values))
        show("real", real["transfers"])


if __name__ == "__main__":
    main()
