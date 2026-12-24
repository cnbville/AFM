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

It also prints the same by the league games a school plays, with its home
games. A Power 4 school (Notre Dame apart) 2021-2026 with eight: 0.95 FCS
visitors, 1.40 Power 4 opponents, 1.29 Group of 5 visitors, 0.35 other games
with them; with nine: 0.79, 0.90, 1.04 and 0.26 (0.58, 0.90, 1.09 and 0.43
in 2014-2019, when the Big Ten barred FCS visitors). Eight home games: 3.4%
of Power 4 seasons 2014-2025, 3.0% in 2026. The seasons played are read from
the schedule there, so a season still going counts.
"""
import collections, sys
import pandas as pd

D, years = sys.argv[1], [int(y) for y in sys.argv[2:]]
g = pd.concat([pd.read_parquet(f"{D}/cfb_schedules_{y}.parquet") for y in years])
everyone = g[g.season_type == "regular"]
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

# By league games: a title game (the week after Thanksgiving's) left out.
seasons = collections.defaultdict(list)
for s, x in everyone.groupby("season"):
    nov = pd.Timestamp(s, 11, 1)
    end = nov + pd.Timedelta(days=(3 - nov.weekday()) % 7 + 23)
    day = pd.to_datetime(x.start_date, utc=True, format="ISO8601").dt.tz_localize(None) - pd.Timedelta(hours=6)
    x = x[day.dt.normalize() <= end]
    for h, a, hc, ac, hd, ad, cf, nu in zip(
        x.home_team, x.away_team, x.home_conference, x.away_conference, x.home_division, x.away_division, x.conference_game, x.neutral_site
    ):
        ht, at = tier(hc, hd, h, s), tier(ac, ad, a, s)
        for me, mt, ot, where in ((h, ht, at, "home"), (a, at, ht, "away")):
            if mt in ("P4", "G5") and me != "Notre Dame":
                seasons[s, me, mt].append((ot, "neutral" if nu else where, bool(cf)))
for t in ("P4", "G5"):
    groups = collections.defaultdict(list)
    for (s, me, mt), v in seasons.items():
        if mt == t and len(v) >= 10:
            groups[sum(x[2] for x in v)].append(v)
    for n, v in sorted(groups.items()):
        if len(v) < 20:
            continue
        c = collections.Counter(f"v {o} {w}" for x in v for o, w, cf in x if not cf)
        homes = collections.Counter(sum(w == "home" for _, w, _ in x) for x in v)
        print(t, n, "league games,", len(v), "team seasons:", ", ".join(f"{k} {x / len(v):.2f}" for k, x in sorted(c.items())),
              "; home games", ", ".join(f"{k}: {x / len(v):.3f}" for k, x in sorted(homes.items())))
