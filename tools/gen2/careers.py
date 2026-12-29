"""How careers run in Open development worlds: what a year adds by position,
how far men of one start part, when pros are at their best, who the stars were
as recruits and what became of first-rounders.

Reads whole artifacts of the Draft check's `growth` (the folder that holds
`draft-check.men.csv.gz` and `draft-check.pros`):

    python3 -I tools/gen2/careers.py <first season> <last season> NAME=FOLDER ...

Real numbers beside it, where the repo has them, are named in the lines
(`data/real-world/rates.json`, `undrafted_breakouts.json`, `nfl_ageing.json`).
"""

import json
import pathlib
import sys

import numpy as np
import pandas as pd

ROOT = pathlib.Path(__file__).resolve().parents[2]
REAL = ROOT / "data/real-world"
SPOTS = ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S"]
AGES = [(21, 23), (24, 25), (26, 27), (28, 29), (30, 31), (32, 45)]


def load(folder):
    d = pathlib.Path(folder)
    men = pd.read_csv(d / "draft-check.men.csv.gz")
    men = men[men.date.str[5:] == "01-01"].copy()
    men["year"] = men.date.str[:4].astype(int)
    pros = pd.read_csv(d / "draft-check.pros/pros.csv")
    pros["year"] = pros.date.str[:4].astype(int)
    c = pd.read_csv(d / "draft-check.pros/careers.csv")
    return men, pros, c


def table(title, rows, names, fmt="{:>9.2f}"):
    print(f"\n== {title}\n{'':26}" + "".join(f"{n:>9}" for n in names))
    for k, v in rows:
        print(f"{k:26}" + "".join(fmt.format(x) if x == x else f"{'-':>9}" for x in v))


def college(men, last):
    """From his first January at college to his fourth: what it adds, how far
    apart men come out, and how much the first tells of the fourth."""
    m = men[men.level != "NFL"]
    m = m.assign(yr=m.year - m["class"])
    a, b = m[m.yr == 1].set_index("id"), m[m.yr == 4].set_index("id")
    j = a.join(b, rsuffix="4", how="inner")
    j = j[j.year4 <= last + 1]
    j["up"] = j.overall4 - j.overall
    out = {}
    for lv in ["FBS", "FCS", "Small"]:
        g = j[j.level == lv]
        out[f"{lv} up in 3 years"] = g.up.mean()
        out[f"{lv} spread of that"] = g.up.std()
        out[f"{lv} order kept"] = g.overall.corr(g.overall4)
    for s in SPOTS:
        g = j[(j.level == "FBS") & (j.pos == s) & (j.pos4 == s)]
        out[f"FBS {s} up"], out[f"FBS {s} spread"] = g.up.mean(), g.up.std()
    return out


def year_on(pros, first, last):
    p = pros[(pros.date.str[5:] == "01-01") & pros.status.isin(["roster", "reserve", "squad"])]
    p = p[p.year.between(first, last + 1)]
    n = p.assign(year=p.year - 1)
    j = p.merge(n, on=["id", "year"], suffixes=("", "_n"))
    return j[j.pos == j.pos_n].assign(up=lambda x: x.overall_n - x.overall)


def grown(pros, first, last):
    j, out = year_on(pros, first, last), {}
    reg = j[(j.off_n + j.def_n) >= 300]
    for lo, hi in AGES:
        for tag, g in [("all", j), ("regulars", reg)]:
            g = g[g.age.between(lo, hi)]
            out[f"{tag} {lo}-{hi} a year"] = g.up.mean()
            out[f"{tag} {lo}-{hi} spread"] = g.up.std()
    for s in SPOTS:
        for lo, hi in [(21, 24), (25, 27), (28, 30), (31, 45)]:
            g = reg[(reg.pos == s) & reg.age.between(lo, hi)]
            out[f"{s} regulars {lo}-{hi}"] = g.up.mean() if len(g) > 14 else np.nan
    # Over the first contract: rookies' first January to their fifth.
    p = pros[pros.date.str[5:] == "01-01"].assign(yr=lambda x: x.year - x.entry)
    a, b = p[p.yr == 1].set_index("id"), p[p.yr == 5].set_index("id")
    k = a.join(b, rsuffix="5", how="inner")
    k = k[(k.entry >= 2026)]
    k["up"] = k.overall5 - k.overall
    dr = k[k["pick"] > 0]
    out["first contract: men"] = len(k)
    out["first contract: up"], out["first contract: spread"] = k.up.mean(), k.up.std()
    out["order of year 1 kept"] = k.overall.corr(k.overall5)
    out["pick tells year 1"] = -np.log(dr["pick"]).corr(dr.overall)
    out["pick tells year 5"] = -np.log(dr["pick"]).corr(dr.overall5)
    out["snaps, up, in year 1-5"] = k.up.corr(k[["off5", "def5"]].max(axis=1))
    out["hours tell the gain"] = k.up.corr(k.hours)
    return out


def peak(pros):
    """The age (on January 1) at which a man who lasted to 31 was at his best,
    and what he had lost of it two and four years later."""
    out, every = {}, year_on(pros, 0, 9999)
    for s in SPOTS:
        j = every
        j = j[(j.pos == s) & ((j.off + j["def"]) >= 200)]
        g = j.groupby("age").up.agg(["mean", "size"])
        g = g[g["size"] >= 8]["mean"]
        ages = [a for a in range(24, 35) if a in g.index]
        total = np.cumsum([g[a] for a in ages])
        out[f"{s} best at"] = ages[int(np.argmax(total))] + 1 if len(ages) and total.max() > 0 else (ages[0] if ages else np.nan)
        out[f"{s} lost by 32"] = sum(g[a] for a in ages if out[f"{s} best at"] <= a < 32)
    return out


def recruits(men, c, first, last):
    """Who was drafted by stars, and who the stars of the league were."""
    out = {}
    signed = men[(men.level != "NFL")].drop_duplicates("id")
    signed = signed[signed["class"].between(2025, last - 5)]
    picks = c[c["pick"] > 0].drop_duplicates("id").set_index("id")
    signed["pick"] = signed.id.map(picks["pick"]).fillna(0)
    for lo, hi, k in [(5, 5, "five"), (4, 4, "four"), (3, 3, "three"), (0, 2, "two or fewer")]:
        g = signed[signed.stars.between(lo, hi)]
        out[f"drafted of {k}-stars"] = 100 * (g["pick"] > 0).mean()
        out[f"first round of {k}"] = 100 * g["pick"].between(1, 32).mean()
    new = c[(c.entry >= 2028) & c.year.between(first, last)]
    everybody = new.drop_duplicates("id")
    drafted = everybody[everybody["pick"] > 0]
    r1 = drafted[drafted["pick"] <= 32]
    groups = [("picks", drafted), ("first round", r1), ("starters", new[(new.off + new["def"]) >= 500]),
              ("Pro Bowls", new[new.pro_bowl > 0]), ("All-Pros", new[new.all_pro > 0])]
    for k, g in groups:
        for lo, hi, s in [(5, 5, "5"), (4, 4, "4"), (3, 3, "3"), (0, 2, "<=2")]:
            out[f"{k}: {s} stars"] = 100 * g.stars.between(lo, hi).mean() if len(g) else np.nan
        out[f"{k}: undrafted"] = 100 * (g["pick"] == 0).mean() if len(g) else np.nan
    return out


def classes(c, last):
    """A drafted class five years on by round: men who started two seasons or
    more (500 snaps on a side), who never started one, who made a Pro Bowl."""
    m = c[(c.entry.between(2026, last - 4)) & (c.year - c.entry).between(0, 4)]
    m = m.assign(start=(np.maximum(m.off, m["def"]) >= 550))
    g = m.groupby("id").agg(entry=("entry", "first"), round=("round", "first"), pos=("pos", "first"),
                            starts=("start", "sum"), pb=("pro_bowl", "max"), ap=("all_pro", "max"))
    out = {}
    for r in [1, 2, 3, 4, 5, 6, 7, 0]:
        x = g[g["round"] == r]
        out[f"round {r} never started"] = 100 * (x.starts == 0).mean()
        out[f"round {r} started 3 or more"] = 100 * (x.starts >= 3).mean()
        out[f"round {r} Pro Bowl"] = 100 * (x.pb > 0).mean()
    return out


def honours(c, first, last):
    """How old Pro Bowlers are, and how often one is back the next year."""
    b = c[(c.pro_bowl > 0) & c.year.between(first, last)]
    age = b.year - b.born
    out = {f"Pro Bowlers aged {k}": 100 * age.between(lo, hi).mean()
           for lo, hi, k in [(20, 22, "22 or younger"), (23, 24, "23-24"), (25, 26, "25-26"), (27, 28, "27-28"),
                             (29, 30, "29-30"), (31, 50, "31 or older")]}
    out["their mean age"] = age.mean()
    ids = set(zip(b.id, b.year))
    was = b[b.year < last]
    out["back the next year"] = 100 * np.mean([(i, y + 1) in ids for i, y in zip(was.id, was.year)])
    fresh = b.merge(c[["id", "year", "pro_bowl"]], on="id")
    fresh = fresh[(fresh.year_y < fresh.year_x) & (fresh.pro_bowl_y > 0)]
    out["Pro Bowlers for the first time"] = 100 * (1 - len(set(zip(fresh.id, fresh.year_x))) / max(1, len(ids)))
    return out


def main(first, last, arms):
    got = {n: load(d) for n, d in arms.items()}
    names = list(arms)
    parts = [
        ("college: first to fourth January", lambda m, p, c: college(m, last)),
        ("pros: a year's change and a first contract", lambda m, p, c: grown(p, first, last)),
        ("pros: the best age, from those who play", lambda m, p, c: peak(p)),
        ("recruits' stars", lambda m, p, c: recruits(m, c, first, last)),
        ("a drafted class after five years, in 100", lambda m, p, c: classes(c, last)),
        ("Pro Bowlers", lambda m, p, c: honours(c, first, last)),
    ]
    rates = json.loads((REAL / "rates.json").read_text())
    real = [(x["star"], x["any_round"]) for x in rates["draft_rate_by_star"]["on3_2022"]]
    print("real, drafted by star (On3):", real)
    for title, f in parts:
        r = [f(*got[n]) for n in names]
        table(title, [(k, [x.get(k, np.nan) for x in r]) for k in r[0]], names)


if __name__ == "__main__":
    a, b = map(int, sys.argv[1:3])
    main(a, b, dict(x.split("=", 1) for x in sys.argv[3:]))
