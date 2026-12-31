"""How the best college men improve year by year, and how many years out of
high school the best of them are, beside real ones. Trial tool, it reads true
ratings.

    python3 -I tools/gen2/juniors.py <first draft> <last draft> NAME=FOLDER ...

A FOLDER is what a growth run of the Draft check workflow leaves. Real:
`data/real-world/best_by_year.json` (first-rounders and All-Americans by years
out of high school).
"""

import json
import pathlib
import sys

import numpy as np
import pandas as pd

REAL = pathlib.Path(__file__).resolve().parents[2] / "data/real-world/best_by_year.json"
SPOTS = ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S"]
# About as many men a season as the real All-America first teams name.
STARS = {"QB": 2, "RB": 3, "WR": 4, "TE": 2, "OT": 5, "IOL": 6, "EDGE": 4, "DT": 4, "LB": 6, "CB": 5, "S": 5}
BEST = 15


def load(folder):
    d = pathlib.Path(folder)
    m = pd.read_csv(next(iter(d.glob("draft-check.men.csv*"))))
    m = m[m.date.str[5:] == "01-01"].copy()
    m["year"] = m.date.str[:4].astype(int)
    m["out"] = m.year - m["class"]
    return m


def split(v):
    n = max(len(v), 1)
    return [100 * (v <= 2).sum() / n, 100 * (v == 3).sum() / n, 100 * (v == 4).sum() / n, 100 * (v >= 5).sum() / n]


def shares(m, first, last):
    """Who the best are, by years out: the season's best by true rating, the
    first round and the whole draft."""
    fbs = m[(m.level == "FBS") & m.year.between(first, last) & m.pos.isin(SPOTS)]
    rows = {}
    stars = fbs[fbs.groupby(["year", "pos"]).overall.rank(ascending=False, method="first") <= fbs.pos.map(STARS)]
    rows["season's best"] = split(stars.out)
    picks = m[(m.level == "NFL") & m.drafted.between(first, last) & (m["pick"] > 0)].drop_duplicates("id")
    left = picks.drafted - picks["class"]
    for name, lo, hi in (("picks 1-16", 1, 16), ("picks 1-32", 1, 32), ("picks 33-64", 33, 64), ("whole draft", 1, 300)):
        rows[name] = split(left[picks["pick"].between(lo, hi)])
    r1 = picks["pick"] <= 32
    for s in SPOTS:
        rows[f"best {s}"] = split(stars[stars.pos == s].out)
        rows[f"round 1 {s}"] = split(left[r1 & (picks.pos == s)])
    age = {n: picks[picks["pick"].between(lo, hi)].age.mean() for n, lo, hi in (("1", 1, 32), ("all", 1, 300))}
    return pd.DataFrame(rows, index=["1-2 out", "3", "4", "5+"]).T, age


def gains(m, first, last):
    """What a college year adds: to every FBS man, to the best of each year
    group as they stood before it, and to the men who are the best at a spot
    after it (with where they stood before)."""
    c = m[(m.level != "NFL") & m.pos.isin(SPOTS)]
    n = c[["id", "year", "overall", "skills", "body", "pos", "level"]].assign(year=lambda x: x.year - 1)
    j = c.merge(n, on=["id", "year"], suffixes=("", "_n"))
    j = j[(j.level_n == "FBS") & (j.pos == j.pos_n) & j.year.between(first - 1, last - 1) & j.out.between(1, 5)]
    j["up"], j["upskill"], j["upbody"] = j.overall_n - j.overall, j.skills_n - j.skills, j.body_n - j.body
    a = j[j.level == "FBS"]
    before = a[a.groupby(["year", "pos", "out"]).overall.rank(ascending=False, method="first") <= BEST]
    after = j[j.groupby(["year", "pos"]).overall_n.rank(ascending=False, method="first") <= BEST]
    out = {}
    for k in range(1, 6):
        r = {}
        for name, g in (("all", a), (f"best {BEST} before", before), (f"best {BEST} after", after)):
            g = g[g.out == k]
            r[f"{name}: men"], r[f"{name}: up"] = len(g), g.up.mean()
            r[f"{name}: skills"], r[f"{name}: body"] = g.upskill.mean(), g.upbody.mean()
        out[f"{k} to {k + 1}"] = r
    by = {}
    for s in SPOTS:
        r = {}
        for k in range(1, 6):
            r[f"all {k}-{k + 1}"] = a[(a.pos == s) & (a.out == k)].up.mean()
        for k in range(1, 6):
            r[f"best {k}-{k + 1}"] = before[(before.pos == s) & (before.out == k)].up.mean()
        by[s] = r
    return pd.DataFrame(out).T, pd.DataFrame(by).T


def stand(m, first, last):
    """How good the best ten of each year group are at a spot, over the third-
    year men's: who is ahead when the board is made."""
    f = m[(m.level == "FBS") & m.year.between(first, last) & m.pos.isin(SPOTS) & m.out.between(1, 6)]
    top = f[f.groupby(["year", "pos", "out"]).overall.rank(ascending=False, method="first") <= 10]
    t = top.groupby(["pos", "out"]).overall.mean().unstack().reindex(SPOTS)
    t.columns = [f"{c} out" for c in t.columns]
    t.loc["mean"] = t.mean()
    e = f.groupby("out").overall.agg(["mean", "std"]).T
    return t, e


def why(m, first, last):
    """What the men who gain most have: their own hours, their skills' level
    and their stars, by years out."""
    f = m[(m.level == "FBS") & m.year.between(first, last) & m.pos.isin(SPOTS)]
    best = f[f.groupby(["year", "pos"]).overall.rank(ascending=False, method="first") <= BEST]
    rows = {}
    for k in range(2, 7):
        g, h = f[f.out == k], best[best.out == k]
        rows[f"{k} out"] = {"hours, all": g.hours.mean(), "hours, best": h.hours.mean(), "stars, best": h.stars.mean(), "skills, best": h.skills.mean(), "body, best": h.body.mean(), "transferred, best": 100 * (h.transfers > 0).mean()}
    return pd.DataFrame(rows).T


def level(m, first, last):
    f = m[m.year.between(first, last)]
    return {lv: g.overall.mean() for lv, g in f.groupby("level")} | {f"{lv} best 1%": g.overall.quantile(0.99) for lv, g in f.groupby("level")}


if __name__ == "__main__":
    first, last = map(int, sys.argv[1:3])
    got = {}
    for arm in sys.argv[3:]:
        name, folder = arm.split("=", 1)
        m = load(folder)
        s, age = shares(m, first, last)
        g, by = gains(m, first, last)
        t, e = stand(m, first, last)
        got.setdefault(name.rstrip("0123456789"), []).append({"by years out, in 100": s, "a year's gain": g, "a year's gain by spot": by, "the best ten of each year group": t, "FBS men": e, "who they are": why(m, first, last), "levels": pd.DataFrame([level(m, first, last)]).T, "age drafted": pd.DataFrame([age])})
    if REAL.exists():
        print(f"real: {json.loads(REAL.read_text())['short']}")
    pd.set_option("display.width", 250, "display.max_columns", 40)
    for key in next(iter(got.values()))[0]:
        for name, v in got.items():
            print(f"\n== {name} ({len(v)} worlds): {key}\n{(sum(x[key] for x in v) / len(v)).round(2).to_string()}")
            if key == "by years out, in 100" and len(v) > 1:
                third = [x[key].loc["picks 1-32", "3"] for x in v]
                print(f"round one, third-year men, world by world: {np.round(third, 1).tolist()}")
