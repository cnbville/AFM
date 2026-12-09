"""FBS non-conference seasons by kind of game, and the home edge by kind (realism audit item 19).

Reads the sportsdataverse cfb_schedules release (CFBD data), as `college_scores.py` does:
https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfb_schedules

Usage: python3 college_schedule_mix.py DIR 2021 2022 2023 2024 2025

Prints, a team a season, each Power 4 and each Group of 5 school's
non-conference games by opponent (FCS, Power 4, Group of 5) and site, and
the home side's win share and margin in FBS against FBS games by kind
(conference, non-conference by who hosts whom). Power 4: the SEC, Big Ten,
Big 12, ACC and Notre Dame, and the Pac-12 through 2023. 2021-2025 gave a
Power 4 school 0.82 FCS visitors (0.01 at a neutral site), 1.17 Group of 5
visitors, 0.30 games at a Group of 5 school (0.03 neutral), 1.23 Power 4
opponents (0.54 home, 0.54 away, 0.15 neutral); a Group of 5 school 0.97 FCS
visitors (0.01 neutral), 1.19 games at a Power 4 school (0.03 neutral), 0.31
Power 4 visitors and 2.03 Group of 5 opponents (0.09 neutral). FBS against
FBS 2014-2025: the home side won 55.4% of conference games by 2.43 and 66.6%
of non-conference games by 9.54 (a Power 4 host against a Group of 5 school
87.8% by 22.4), 58.5% by 4.38 in all.
"""
import collections, sys
import pandas as pd

D, years = sys.argv[1], [int(y) for y in sys.argv[2:]]
g = pd.concat([pd.read_parquet(f"{D}/cfb_schedules_{y}.parquet") for y in years])
g = g[g.completed & (g.season_type == "regular") & g.home_points.notna()].copy()
g["m"] = g.home_points - g.away_points
P4 = {"SEC", "Big Ten", "Big 12", "ACC"}


def tier(conf, div, team, season):
    if div != "fbs":
        return "FCS" if div == "fcs" else "other"
    if conf in P4 or team == "Notre Dame" or (conf == "Pac-12" and season <= 2023):
        return "P4"
    return "G5"


g["ht"] = [tier(*x) for x in zip(g.home_conference, g.home_division, g.home_team, g.season)]
g["at"] = [tier(*x) for x in zip(g.away_conference, g.away_division, g.away_team, g.season)]
per, teams = collections.Counter(), set()
for s, h, a, ht, at, cf, nu in zip(g.season, g.home_id, g.away_id, g.ht, g["at"], g.conference_game, g.neutral_site):
    for me, mt, ot, where in ((h, ht, at, "home"), (a, at, ht, "away")):
        if mt not in ("P4", "G5"):
            continue
        teams.add((s, me, mt))
        if not cf:
            per[(mt, f"v {ot} {'neutral' if nu else where}")] += 1
for t in ("P4", "G5"):
    n = sum(1 for k in teams if k[2] == t)
    print(t, n, "team seasons:", ", ".join(f"{k[1]} {v / n:.2f}" for k, v in sorted(per.items()) if k[0] == t))
f = g[(g.home_division == "fbs") & (g.away_division == "fbs") & ~g.neutral_site]


def row(label, x):
    print(f"{label:28s} {len(x):5d} games, home won {(x.m > 0).mean():.3f} by {x.m.mean():5.2f}")


row("FBS v FBS", f)
row("conference", f[f.conference_game])
nc = f[~f.conference_game]
row("non-conference", nc)
for ht in ("P4", "G5"):
    for at in ("P4", "G5"):
        row(f"  {ht} host, {at} visitor", nc[(nc.ht == ht) & (nc["at"] == at)])
