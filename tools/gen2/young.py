"""Who could go in each draft and who does, by years out of high school and by
who he is (`entry.csv`, every junior's choice), and what a year of youth is
worth on draft day: how much better men of one grade become when they are
younger. Trial tool, it reads true ratings.

    python3 -I tools/gen2/young.py <first draft> <last draft> NAME=FOLDER ...

A FOLDER is what a growth run of the Draft check workflow leaves: the men's
file and the pros folder.
"""

import pathlib
import sys

import numpy as np
import pandas as pd

PICKS = {"QB": 12, "RB": 23, "WR": 32, "TE": 15, "OT": 17, "IOL": 28, "EDGE": 27, "DT": 26, "LB": 25, "CB": 31, "S": 21}


def load(folder):
    d = pathlib.Path(folder)
    men = pd.read_csv(d / "draft-check.men.csv.gz", usecols=["date", "id", "level", "age", "class", "pos", "overall", "drafted", "pick"])
    men["year"] = men.date.str[:4].astype(int)
    jan = men[men.date.str[5:] == "01-01"]
    graded = d / "draft-check.pros/draft.csv"
    c = pd.read_csv(d / "draft-check.pros/careers.csv")
    side = c[c.year > 0].groupby("year")[["off", "def"]].sum() / 11 / 32
    c["share"] = np.maximum(c.off / c.year.map(side.off), c["def"] / c.year.map(side["def"])).fillna(0)
    return jan, pd.read_csv(graded) if graded.exists() else None, c


def pool(jan, first, last):
    """The best men a draft could take, by true rating, against who went."""
    rows = {}
    m = jan[(jan.level == "FBS") & jan.year.between(first, last)].copy()
    m["out"] = m.year - m["class"]
    m = m[m.out >= 3]
    went = jan[(jan.level == "NFL")].drop_duplicates("id", keep="last").set_index("id")[["drafted", "pick"]]
    m["went"] = m.id.map(went.drafted) == m.year
    m["taken"] = m.went & (m.id.map(went["pick"]).fillna(0) > 0)
    for pos, n in PICKS.items():
        g = m[m.pos == pos]
        best = g.sort_values("overall", ascending=False).groupby("year").head(n)
        t = g[g.taken]
        three = best[best.out == 3]
        rows[pos] = {"best: 3 out": 100 * (best.out == 3).mean(), "4": 100 * (best.out == 4).mean(), "5+": 100 * (best.out >= 5).mean(),
                     "of the 3 taken": 100 * three.taken.mean(), "of the 4 taken": 100 * best[best.out == 4].taken.mean(),
                     "of the 5+ taken": 100 * best[best.out >= 5].taken.mean(),
                     "picks: 3 out": 100 * (t.out == 3).mean(), "picks 4": 100 * (t.out == 4).mean(), "picks 5+": 100 * (t.out >= 5).mean()}
    return pd.DataFrame(rows).T


def entrants(jan, d, first, last):
    """Who puts his name in, by years out: men a draft and how many of them
    nobody picks. Real: 63 to 100 underclassmen a draft from 2022 to 2026."""
    d = d[d.year.between(first, last)].copy()
    d["out"] = d.year - d.id.map(jan.drop_duplicates("id").set_index("id")["class"])
    went = jan[jan.level == "NFL"].drop_duplicates("id", keep="last").set_index("id")
    d["picked"] = (d.id.map(went.drafted) == d.year) & (d.id.map(went["pick"]).fillna(0) > 0)
    rows = {}
    for name, g in (("3 or fewer", d[d.out <= 3]), ("4", d[d.out == 4]), ("5 or more", d[d.out >= 5])):
        rows[name] = {"men a draft": len(g) / d.year.nunique(), "not picked, in 100": 100 * (1 - g.picked.mean()),
                      "of the picks, in 100": 100 * g.picked.sum() / d.picked.sum()}
    return pd.DataFrame(rows).T


def choices(e, went, first, last):
    """How often a man with a year left goes, by the round he would go in, and
    how far his makeup decides it: the third of them it pulls most toward the
    league (ambition, ego, no loyalty) beside the third it holds back."""
    e = e[e.year.between(first, last) & (e["left"] == 1) & (e.out <= 4)].copy()
    e["went"] = [(y, i) in went for y, i in zip(e.year, e.id)]
    place = e.place if "place" in e else 1 + 7 * (e["rank"] - 1) / 257
    e["round"] = np.where(place >= 8, 8, np.floor((place - 1) / 7 * 257 / 32.2) + 1).clip(max=8).astype(int)
    pull = e.ambition + e.ego - e.loyalty
    e["third"] = np.where(pull <= pull.quantile(1 / 3), 0, np.where(pull >= pull.quantile(2 / 3), 2, 1))
    rows = {}
    for r, g in list(e.groupby("round")) + [("1 to 7", e[e["round"] <= 7])]:
        rows[r] = {"men a draft": len(g) / e.year.nunique(), "go, in 100": 100 * g.went.mean(),
                   "3 years out": 100 * g[g.out == 3].went.mean(), "4 years out": 100 * g[g.out == 4].went.mean(),
                   "held back by makeup": 100 * g[g.third == 0].went.mean(), "pulled by makeup": 100 * g[g.third == 2].went.mean()}
    return pd.DataFrame(rows).T


def worth(jan, d, c, first, last):
    """Points of grade a year of youth is worth: his rating and his snaps
    three and four years on, on his grade and his age that day."""
    d = d[d.year.between(first, last - 3)].copy()
    born = jan.drop_duplicates(["id", "year"]).set_index(["id", "year"])
    d["out"] = d.year - d.id.map(jan.drop_duplicates("id").set_index("id")["class"])
    d["later"] = pd.Series(born.overall.reindex(list(zip(d.id, d.year + 4))).to_numpy(), d.index)
    d["now"] = d.overall
    s = c.set_index(["id", "year"]).share.groupby(level=[0, 1]).max()
    d["snaps"] = sum(s.reindex(list(zip(d.id, d.year + k))).fillna(0).to_numpy() for k in (1, 2, 3)) / 3
    rows = {}
    for pos, n in list(PICKS.items()) + [("all", 0)]:
        g = d if pos == "all" else d[d.pos == pos]
        g = g[g.out.notna()]
        g = g[g.groupby(["year", "pos"]).grade.rank(ascending=False) <= 1.6 * g.pos.map(PICKS)]
        z = lambda v: v - v.groupby([g.year, g.pos]).transform("mean")
        x = np.column_stack([z(g.grade), -z(g.out)])
        r = {"men": len(g), "agree": z(g.grade).corr(z(g.now)), "3 out": 100 * (g.out == 3).mean()}
        for name, y in [("now", g.now), ("snaps 2-4", g.snaps), ("rating 4 on", g.later)]:
            y = y.fillna(y.min())
            b, *_ = np.linalg.lstsq(x, z(y), rcond=None)
            e = z(y) - x @ b
            se = np.sqrt(np.linalg.inv(x.T @ x)[1, 1] * (e**2).mean())
            r[f"a year young, {name}"] = b[1] / b[0]
            r[f"+- {name}"] = se / abs(b[0])
        rows[pos] = r
    return pd.DataFrame(rows).T


def left(jan, d, c, first, last):
    """The undrafted who start by their third year: how they stood on draft
    day beside the picks who do."""
    d = d[d.year.between(first, last - 2)].copy()
    d["rank"] = d.groupby(["year", "pos"]).grade.rank(ascending=False)
    d["true rank"] = d.groupby(["year", "pos"]).overall.rank(ascending=False)
    s = c.set_index(["id", "year"]).share.groupby(level=[0, 1]).max()
    d["best"] = np.max([s.reindex(list(zip(d.id, d.year + k))).fillna(0).to_numpy() for k in (0, 1, 2)], axis=0)
    d["pick"] = d.id.map(c.drop_duplicates("id").set_index("id")["pick"]).fillna(0)
    rows = {}
    for pos, n in PICKS.items():
        g = d[d.pos == pos]
        u, st = g[g["pick"] == 0], g[g.best >= 0.5]
        us = u[u.best >= 0.5]
        years = g.year.nunique()
        rows[pos] = {"start by year 3": len(st) / years, "undrafted": len(us) / years,
                     "their place by grade": us["rank"].median(), "by true rating": us["true rank"].median(),
                     "of true best n, undrafted": 100 * (g[g["true rank"] <= n]["pick"] == 0).mean(),
                     "of true best n/3": 100 * (g[g["true rank"] <= n / 3]["pick"] == 0).mean(),
                     "never on 53, best n/3": 100 * (g[(g["true rank"] <= n / 3) & (g["pick"] == 0)].best < 0.05).mean()}
    return pd.DataFrame(rows).T


if __name__ == "__main__":
    first, last = map(int, sys.argv[1:3])
    pools, worths, lefts = [], [], []
    chosen = []
    for arm in sys.argv[3:]:
        name, folder = arm.split("=", 1)
        jan, d, c = load(folder)
        p = pool(jan, first, last)
        print(f"\n== {name}: the best a draft could take\n{p.round(1).to_string()}", flush=True)
        if d is not None and len(d):
            e = entrants(jan, d, first, last)
            print(f"\n== {name}: who puts his name in, by years out\n{e.round(1).to_string()}", flush=True)
            entry = pathlib.Path(folder) / "draft-check.pros/entry.csv"
            if entry.exists():
                chosen.append(choices(pd.read_csv(entry), set(zip(d.year, d.id)), first, last))
                print(f"\n== {name}: who goes, by the round he would go in\n{chosen[-1].round(1).to_string()}", flush=True)
            for k, f in (("a year of youth", worth), ("the undrafted who start", left)):
                x = f(jan, d, c, first, last)
                (worths if f is worth else lefts).append(x)
                print(f"\n== {name}: {k}\n{x.round(2).to_string()}", flush=True)
    for k, x in (("who goes, by the round he would go in", chosen), ("a year of youth", worths), ("the undrafted who start", lefts)):
        if x:
            print(f"\n== all of them: {k}\n{(sum(x) / len(x)).round(2).to_string()}")
