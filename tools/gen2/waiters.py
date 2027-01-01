"""What becomes of the pros who sit: a career's worlds beside the real NFL.

    python3 -I tools/gen2/waiters.py real DOWNLOADS_DIR
    python3 -I tools/gen2/waiters.py <first season> <last season> NAME=FOLDER ...

`real` reads the nflverse files `data/real-world/scripts/career_order.py`
names and writes `data/real-world/waiters.json`: of the men who played, but
had under half their side's snaps in a season, how many start the next season
or within two, by year of their career, round and position, and in which year
men start first. The second reads the folders of finished `open_check` runs
(`specs.py` names them; arms of several worlds are pooled) for the same, and
for how a man's skills move from one September to the next by his age and how
much he played. NFL games must have been played on the engine.
"""

import importlib.util
import json
import pathlib
import sys

import numpy as np
import pandas as pd

HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parents[1] / "data/real-world/waiters.json"


def module(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


filled, specs = module("filled"), module("specs")
ROUNDS = [("round 1", 1, 32), ("rounds 2-3", 33, 105), ("rounds 4-7", 106, 262), ("undrafted", 0, 0)]
PLAYED = [("under 10", -1, 0.1), ("10 to 50", 0.1, 0.5), ("half or more", 0.5, 9)]
AGES = [("21-23", 0, 23), ("24-26", 24, 26), ("27-29", 27, 29), ("30 and older", 30, 60)]


def figures(m, first, last):
    """`m`: a row a man and season he played: id, season, entry, pick, pos,
    share."""
    m = m[m.pos.isin(list(filled.SLOTS))].assign(k=m.season - m.entry + 1)
    w = m.pivot_table(index="id", columns="season", values="share", aggfunc="max")
    f = {}
    # He sat in a season with two more inside the window.
    j = m[m.season.between(first, last - 2) & (m.share < 0.5) & (m.k >= 1)].copy()
    for ahead in (1, 2):
        nxt = m[["id", "season", "share"]].assign(season=m.season - ahead).rename(columns={"share": f"n{ahead}"})
        j = j.merge(nxt, on=["id", "season"], how="left")
    before = m[m.share >= 0.5].groupby("id").season.min()
    j = j[~(j.id.map(before) < j.season)]
    j["one"], j["two"] = j.n1 >= 0.5, (j.n1 >= 0.5) | (j.n2 >= 0.5)
    young = j[j.k <= 4]
    for k in range(1, 5):
        g = j[j.k == k]
        f[f"never started, sat in year {k}: start in year {k + 1}, in 100"] = 100 * g.one.mean()
        f[f"never started, sat in year {k}: start within two years, in 100"] = 100 * g.two.mean()
    for name, lo, hi in ROUNDS:
        g = young[young["pick"].between(lo, hi)]
        f[f"sat in years 1 to 4, {name}: start within two years, in 100"] = 100 * g.two.mean()
        g = g[g.k == 1]
        f[f"sat as a rookie, {name}: start within two years, in 100"] = 100 * g.two.mean()
    for p, g in young.groupby("pos"):
        f[f"sat in years 1 to 4, {p}: start within two years, in 100"] = 100 * g.two.mean()
    # The year of his first season as a starter, for classes with six inside.
    r = m[m.entry.between(first, last - 5)]
    s = r[(r.share >= 0.5) & (r.k <= 6)].groupby("id").k.min()
    for k in range(1, 7):
        f[f"men who start: first time in year {k}, in 100"] = 100 * (s == k).mean()
    f["men who start for the first time, a class"] = len(s) / (last - 5 - first + 1)
    return {k: round(float(v), 1) for k, v in f.items() if v == v}


def moves(folder, first, last):
    """How the 14 skills his spot has most of move by age and by the part of
    his side's snaps he played in between."""
    d = pd.read_csv(folder / "draft-check.pros/ratings.csv")
    c = filled.world(folder / "draft-check.pros")[["id", "season", "share"]].rename(columns={"season": "year"})
    d = d[(d.level == "NFL") & ~d.pos.isin(["K", "P", "LS", "FB"])]
    skills = list(d.columns[8:])
    j = d.merge(d.assign(year=d.year - 1), on=["id", "year", "pos"], suffixes=("", "_n"))
    j = j[j.year.between(first - 3, last - 1)].merge(c, on=["id", "year"], how="left").fillna({"share": 0})
    parts = []
    body = {"agility", "stamina", "balance", "jumping", "flexibility", "acceleration", "speed", "strength", "lowerBody"}
    for s, g in j.groupby("pos"):
        key = d[d.pos == s][skills].mean().sort_values(ascending=False).index
        key = [k for k in key if k not in body][:10]
        up = np.mean([g[f"{k}_n"] - g[k] for k in key], axis=0)
        parts.append(pd.DataFrame({"pos": s, "age": g.age, "share": g.share, "up": up, "all": g.overall_n - g.overall, "now": g.overall}))
    j = pd.concat(parts)
    f = {}
    for a, lo, hi in AGES:
        for p, x, y in PLAYED:
            g = j[j.age.between(lo, hi) & (j.share > x) & (j.share <= y)]
            f[f"{a}, {p} of the snaps: skills a year"] = g.up.mean()
            f[f"{a}, {p} of the snaps: overall a year"] = g["all"].mean()
            f[f"{a}, {p} of the snaps: men a season"] = len(g) / (last - first + 3)
    for s, g in j.groupby("pos"):
        for p, x, y in PLAYED:
            v = g[(g.age <= 25) & (g.share > x) & (g.share <= y)]
            f[f"{s} to 25, {p} of the snaps: overall a year"] = v["all"].mean()
    return {k: round(float(v), 2) for k, v in f.items() if v == v}


def main(first, last, folders):
    d = {n: pathlib.Path(f) for n, f in folders.items()}
    arms = specs.arms_of(d)
    real = json.loads(OUT.read_text())["seasons 2013 to 2025"]
    world = {}
    for n, f in d.items():
        m = filled.world(f / "draft-check.pros")
        world[n] = figures(m[(m.off + m.de + m.st) > 0], first - 4, last)
    specs.beside("men who sit, and when men start", world, arms, {"real": real})
    specs.beside("a pro's year by his age and his snaps", {n: moves(f, first, last) for n, f in d.items()}, arms)


if __name__ == "__main__":
    if sys.argv[1] == "real":
        m = filled.nfl(pathlib.Path(sys.argv[2]))
        found = {"source": "nflverse snap counts, draft picks and players, regular seasons 2013 to 2025; written by tools/gen2/waiters.py",
                 "seasons 2013 to 2025": figures(m, 2013, 2025)}  # fmt: skip
        OUT.write_text(json.dumps(found, indent=1) + "\n")
        print(OUT.read_text())
    else:
        a, b = map(int, sys.argv[1:3])
        main(a, b, dict(x.split("=", 1) for x in sys.argv[3:]))
