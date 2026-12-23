"""Who changed FBS conference, 2005-2025, and what they brought (big leagues invite the right schools).

Reads cfb_schedules_YEAR.parquet 2001-2025 from the sportsdataverse-data release
(https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfb_schedules), saved in DIR.
For every FBS school whose conference differs from the season before, its last three seasons
before the move: win share, a rating from the season's FBS margins (least squares, points a game
over an average FBS team) as a percentile of all FBS, its home crowd, and the same for the league
it joined. Moves between two leagues of one season's rename (Pac-10 to Pac-12) are left out.

Usage: python3 -I realign_real.py DIR > realign_real.json
Development checks only, never in-game tuning.
"""
import json, sys
import numpy as np
import pandas as pd

D = sys.argv[1]
POWER = {"SEC", "Big Ten", "Big 12", "ACC", "Pac-12", "Pac-10", "Big East"}
RENAME = {("Pac-10", "Pac-12"), ("Big East", "American Athletic"), ("Western Athletic", "Mountain West")}


def power(c, y):
    if c == "Pac-12":
        return y <= 2023
    if c == "Big East":
        return y <= 2012
    return c in POWER


rows = []
for y in range(2001, 2026):
    s = pd.read_parquet(f"{D}/cfb_schedules_{y}.parquet")
    s = s[s.home_points.notna() & s.away_points.notna()]
    rows.append(s)
s = pd.concat(rows)
fbs = s[(s.home_division == "fbs") & (s.away_division == "fbs")]

season = {}
for y, g in fbs.groupby("season"):
    teams = sorted(set(g.home_team) | set(g.away_team))
    ix = {t: i for i, t in enumerate(teams)}
    A = np.zeros((len(g) + 1, len(teams) + 1))
    b = np.zeros(len(g) + 1)
    for k, r in enumerate(g.itertuples()):
        A[k, ix[r.home_team]] = 1
        A[k, ix[r.away_team]] = -1
        A[k, -1] = 0 if r.neutral_site else 1
        b[k] = r.home_points - r.away_points
    A[-1, :-1] = 1
    rating = np.linalg.lstsq(A, b, rcond=None)[0][:-1]
    pct = pd.Series(rating).rank(pct=True).values
    for t, i in ix.items():
        season[(y, t)] = {"rating": float(rating[i]), "pct": float(pct[i])}

# Conference, record and crowd per team season, from all its games.
recs = {}
for r in s[(s.home_division == "fbs") | (s.away_division == "fbs")].itertuples():
    for t, c, d, pf, pa, home in (
        (r.home_team, r.home_conference, r.home_division, r.home_points, r.away_points, True),
        (r.away_team, r.away_conference, r.away_division, r.away_points, r.home_points, False),
    ):
        if d != "fbs":
            continue
        x = recs.setdefault((r.season, t), {"conf": c, "w": 0, "g": 0, "crowd": []})
        x["g"] += 1
        x["w"] += 1 if pf > pa else 0
        if home and not r.neutral_site and r.attendance and r.attendance > 0:
            x["crowd"].append(r.attendance)
for k, x in recs.items():
    x["share"] = x["w"] / x["g"]
    x["crowd"] = float(np.mean(x["crowd"])) if x["crowd"] else None


def last3(t, y):
    ks = [(z, t) for z in (y - 1, y - 2, y - 3) if (z, t) in recs and (z, t) in season]
    if not ks:
        return None
    cr = [recs[k]["crowd"] for k in ks if recs[k]["crowd"]]
    return {
        "share": float(np.mean([recs[k]["share"] for k in ks])),
        "pct": float(np.mean([season[k]["pct"] for k in ks])),
        "crowd": float(np.mean(cr)) if cr else None,
    }


def share_pct(t, y):
    """Its last three seasons' win share as a percentile of every FBS school's that season."""
    me = last3(t, y)
    if not me:
        return None
    all3 = [last3(u, y) for (z, u) in recs if z == y - 1]
    all3 = [a["share"] for a in all3 if a]
    return float(np.mean([a <= me["share"] for a in all3]))


moves = []
for (y, t), x in sorted(recs.items()):
    if y < 2005 or (y - 1, t) not in recs:
        continue
    was = recs[(y - 1, t)]["conf"]
    now = x["conf"]
    if was == now or (was, now) in RENAME or now is None or was is None:
        continue
    if "Independent" in str(now) and "Independent" in str(was):
        continue
    me = last3(t, y)
    def stayed(u):
        before = recs.get((y - 1, u), {}).get("conf")
        return before == now or (before, now) in RENAME

    mates = [u for (z, u), v in recs.items() if z == y and v["conf"] == now and u != t and stayed(u)]
    them = [last3(u, y) for u in mates]
    them = [m for m in them if m]
    if not me or not them:
        continue
    cr = [m["crowd"] for m in them if m["crowd"]]
    moves.append({
        "season": y, "school": t, "from": was, "to": now,
        "to_power": power(now, y), "from_power": power(was, y - 1),
        "share3": round(me["share"], 3), "share3_pct": round(share_pct(t, y), 3), "pct3": round(me["pct"], 3),
        "crowd3": round(me["crowd"]) if me["crowd"] else None,
        "league_share3": round(float(np.mean([m["share"] for m in them])), 3),
        "league_pct3": round(float(np.mean([m["pct"] for m in them])), 3),
        "league_crowd3": round(float(np.mean(cr))) if cr else None,
        "league_low_pct3": round(float(np.min([m["pct"] for m in them])), 3),
    })


def summary(ms):
    if not ms:
        return None
    f = lambda k: [m[k] for m in ms if m[k] is not None]
    crowd = [m["crowd3"] / m["league_crowd3"] for m in ms if m["crowd3"] and m["league_crowd3"]]
    return {
        "moves": len(ms),
        "share3_mean": round(float(np.mean(f("share3"))), 3),
        "share3_pct_mean": round(float(np.mean(f("share3_pct"))), 3),
        "share3_pct_under_half": round(float(np.mean([p < 0.5 for p in f("share3_pct")])), 3),
        "pct3_mean": round(float(np.mean(f("pct3"))), 3),
        "pct3_under_half": round(float(np.mean([p < 0.5 for p in f("pct3")])), 3),
        "pct3_vs_league": round(float(np.mean([m["pct3"] - m["league_pct3"] for m in ms])), 3),
        "pct3_under_league_low": round(float(np.mean([m["pct3"] < m["league_low_pct3"] for m in ms])), 3),
        "crowd_vs_league": round(float(np.median(crowd)), 3) if crowd else None,
    }


up = [m for m in moves if m["to_power"] and not m["from_power"]]
across = [m for m in moves if m["to_power"] and m["from_power"]]
g5 = [m for m in moves if not m["to_power"] and not m["from_power"]]
years = sorted({m["season"] for m in moves})
print(json.dumps({
    "source": "sportsdataverse cfb_schedules 2001-2025 (CollegeFootballData); FBS games for ratings, every FBS game for records and crowds",
    "note": "A move is a season whose conference differs from the season before. pct3: the mean of its last three seasons' rating percentiles among all FBS. league_*: the same for the members it joined who were there the season before.",
    "seasons": [2005, 2025],
    "moves_a_season": round(len(moves) / 21, 2),
    "into_power_from_below": summary(up),
    "power_to_power": summary(across),
    "below_power": summary(g5),
    "moves": moves,
}, indent=1))
