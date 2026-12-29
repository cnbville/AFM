#!/usr/bin/env python3
"""Who plays quarterback and tackle in a world's NFL, how good the men are and
how they move over a career, beside the real NFL.

    python3 -I tools/nfl/quarterbacks.py ROWS.csv FIRST LAST

ROWS.csv is what `qb_check` writes (crates/afm-tools/src/bin/qb_check.rs); the
seasons FIRST to LAST are read. Real figures: data/real-world/playing_time.json
(snaps) and data/real-world/qb_careers.json (a quarterback's play against
himself). A quarterback's real play is expected points a dropback; a point of
overall is worth EPA_A_POINT of them in the engine (measured on the rows, and
printed), so the real curve is shown in points of overall too.
"""
import json
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
REAL = os.path.join(HERE, "..", "..", "data", "real-world")
sys.path.insert(0, os.path.join(REAL, "scripts"))
from qb_careers import by_round, drafted_again, same_man, springs, who_drafts  # noqa: E402

JOBS = {"QB": 1, "OT": 2}
SLOTS = [(1, 10), (11, 32), (33, 64), (65, 105), (106, 300), (0, 0)]
BANDS = [(1, 32), (33, 64), (65, 105), (106, 176), (177, 300), (0, 0)]
AGES = [(0, 22), (23, 23), (24, 24), (25, 26), (27, 28), (29, 30), (31, 60)]
EPA_A_POINT = 0.0173


def name(a, b):
    return "undrafted" if b == 0 else f"{a}-{b}"


def line(label, values, n=1):
    print(f"  {label:24}" + "".join(f"{'-' if v != v else format(v, f'.{n}f'):>8}" for v in values))


def curve(d, by, keys, sign=1.0):
    print("  " + " " * 24 + "".join(f"{k:>8}" for k in keys))
    line("the world", [d.get(k, [np.nan])[0] * sign for k in keys])


def main():
    d = pd.read_csv(sys.argv[1])
    lo, hi = int(sys.argv[2]), int(sys.argv[3])
    every = d[(d.pos == "QB") & (d["round"] > 0)].drop_duplicates("id").rename(columns={"entry": "season"})
    passers = d[(d.pos == "QB") & (d.team >= 0)].assign(age=d.year - d.born).fillna({"epa": 0})
    passers = passers.rename(columns={"year": "season", "id": "player_id", "team": "recent_team"})
    d = d[d.year.between(lo, hi)].copy()
    d["nfl"] = d.year - d.entry + 1
    d["age"] = d.year - d.born
    d["slot"] = d.pick.where(d.pick > 0, 0)
    who = json.load(open(os.path.join(REAL, "playing_time.json")))["seasons 2013 to 2025"]
    career = json.load(open(os.path.join(REAL, "qb_careers.json")))
    for pos, jobs in JOBS.items():
        x = d[d.pos == pos].copy()
        years = x.year.nunique()
        spot = x.snaps.sum() / years / 32 / jobs
        x["share"] = 100 * x.snaps / spot
        rated = x[x.start_ovr > 0].copy()
        rated["place"] = rated.groupby(["year", "team"]).snaps.rank(ascending=False, method="first")
        starters = rated[(rated.place <= jobs) & (rated.snaps > 300)]
        usual = starters.start_ovr.median()
        print(f"\n== {pos}, {lo} to {hi}: the usual starter {usual:.1f}, sd {starters.start_ovr.std():.1f}, {len(starters)} seasons")
        print("Snaps in 100 by age, the world and real")
        real = who[pos]
        labels = list(real["snaps by age"])
        print("  " + " " * 24 + "".join(f"{k.replace(' or ', ' ')[:8]:>9}" for k in labels))
        got = [100 * x.snaps[x.age.between(a, b)].sum() / x.snaps.sum() for a, b in AGES]
        print("  the world" + " " * 15 + "".join(f"{v:9.1f}" for v in got))
        print("  real" + " " * 20 + "".join(f"{v:9.1f}" for v in real["snaps by age"].values()))
        print("A man's share of the spot in NFL years 1 to 4, by pick: the world | real")
        # Every man of the class counts, off a club too.
        classes = x[x.nfl.between(1, 12)].drop_duplicates("id")[["id", "entry", "slot"]]
        shares = {}
        for (a, b), r in zip(BANDS, real["a man's share of a side's spot in his NFL years 1 to 4, in 100, by pick"].values()):
            men = classes[classes.slot.between(a, b)]
            row = []
            for n in range(1, 5):
                of = men[men.entry.between(lo - n + 1, hi - n + 1)]
                s = x[(x.nfl == n) & x.id.isin(of.id)].share.sum()
                row.append(s / max(len(of), 1))
            shares[(a, b)] = row
            print(f"  {name(a, b):12}" + "".join(f"{v:7.1f}" for v in row) + "   |" + "".join(f"{v:7.1f}" for v in r))
        drafted = classes[(classes.slot > 0) & classes.entry.between(lo, hi)]
        print(f"Drafted a class {len(drafted) / years:.1f}, real {real['drafted men a class']}")
        if pos == "QB":
            men = every[every.season.between(lo - 5, hi)]
            by, again = [v for k, v in career.items() if k.startswith(("quarterbacks a draft", "clubs with a first"))]
            print("Drafted in round 1, rounds 2-3 and 4-7 by draft, the world then real")
            for y, g in men.groupby("season"):
                line(str(y), by_round(g))
            line("  real", by)
            print("Clubs with a first-round quarterback that took another in rounds 1-3 one, two and three drafts later")
            print("  the world    " + "  ".join(f"{a} of {b}" for a, b in drafted_again(men.assign(team=men.club), last=hi)))
            print("  real         " + "  ".join(f"{a} of {b}" for a, b in again))
            print("Clubs that took a quarterback in round one, by the man they had: his place among the clubs' passers on")
            print("his last three seasons, and his age; the world | real")
            world = springs(passers[passers.season.between(lo - 3, hi - 1)], men.assign(team=men.club))
            took = next(v for k, v in career.items() if k.startswith("clubs that took"))
            for (k, (a, b)), (c, e) in zip(who_drafts(world[world.season >= lo]).items(), took.values()):
                print(f"  {k:46}{a:5.0f} of {b:3}{100 * a / max(b, 1):6.1f}   |{c:5.0f} of {e:3}{100 * c / max(e, 1):6.1f}")
        print("Overall beside the usual starter's, by pick and NFL year, on 5 September")
        for a, b in SLOTS:
            g = rated[rated.slot.between(a, b)]
            line(name(a, b), [(g.start_ovr[g.nfl == n] - usual).mean() for n in range(1, 11)])
        print("Best of his club's men by overall, first-rounders, NFL years 1 to 4, in 100")
        top = rated[rated.start_ovr >= rated.groupby(["year", "team"]).start_ovr.transform("max") - 1e-9]
        g = rated[rated.slot.between(1, 32)]
        line("", [100 * g[g.nfl == n].id.isin(top[top.nfl == n].id).mean() for n in range(1, 5)])
        print("The same man against himself, overall beside that year's starters")
        men = rated[(rated.snaps >= (230 if pos == "QB" else 400)) & rated.age.between(20, 42)].copy()
        men["v"] = men.start_ovr - men.year.map(starters.groupby("year").start_ovr.mean())
        for by, a, b, base, key in [("nfl", 1, 15, 4, "same man by NFL year against year 4"), ("age", 22, 39, 27, "same man by age against 27")]:
            m = same_man(men, by, a, b, base, "v", "snaps")
            print("  " + ("NFL year" if by == "nfl" else "age") + " " * 8 + "".join(f"{k:>6}" for k in m))
            print("  the world       "[:18] + "".join(f"{v[0]:6.1f}" for v in m.values()))
            if pos == "QB":
                r = career[key]
                print("  real, in points "[:18] + "".join(f"{r[k][0] / EPA_A_POINT if k in r else float('nan'):6.1f}" for k in m))
        if pos == "QB":
            q = rated[(rated.dropbacks >= 200) & (rated.end_ovr > 0)].copy()
            q["epa_db"] = q.epa / q.dropbacks
            q["epa_db"] -= q.year.map(q.groupby("year").epa_db.mean())
            q["mid"] = (q.start_ovr + q.end_ovr) / 2
            print(f"A point of overall is worth {np.polyfit(q.mid, q.epa_db, 1, w=np.sqrt(q.dropbacks))[0]:.4f} expected points a dropback")
            all_q = rated[rated.dropbacks > 0]
            league = all_q.groupby("year")[["epa", "dropbacks"]].sum()
            over = all_q.epa - all_q.dropbacks * all_q.year.map(league.epa / league.dropbacks)
            print("Expected points a dropback beside the league's, by pick, NFL years 1 to 8, the world then real")
            for (a, b), key in zip(SLOTS, career["by draft slot, NFL years 1 to 8"].values()):
                s = all_q.slot.between(a, b)
                line(name(a, b), [over[s & (all_q.nfl == n)].sum() / max(all_q.dropbacks[s & (all_q.nfl == n)].sum(), 1) for n in range(1, 9)], 3)
                line("  real", key, 3)


if __name__ == "__main__":
    main()
