"""How real voters choose a coach of the year (`world/prizes.rs`). Reads the
winners' teams from `coach_awards.json` beside this folder and every team's
season, and fits one weight per part of the case with a conditional logit
(the choice among that year's teams):

- the share of games won (in league games for a league's own award),
- the rise on last season's share (0 for a team that fell),
- the ranking before the bowls (first 1, unranked 0).

It prints the weights and how often the best case won. A year the pandemic
cut (2020) is left out.

DIR holds sportsdataverse's `cfb_schedules_YEAR.parquet` as YEAR.parquet,
2002-2025.

Usage: python3 -I coach_awards.py DIR. A check for the engine, never in-game
tuning.
"""
import glob
import json
import os
import re
import sys

import numpy as np
import pandas as pd
from scipy.optimize import minimize

HERE = os.path.dirname(os.path.abspath(__file__))
WON = json.load(open(os.path.join(HERE, "..", "coach_awards.json")))
PARTS = ["league share", "share", "rise", "rank"]


def seasons(folder):
    games = pd.concat([pd.read_parquet(f) for f in sorted(glob.glob(os.path.join(folder, "*.parquet")))])
    games = games[games.home_points.notna() & games.away_points.notna()]
    out = {}

    def add(g, side, other):
        r = out.setdefault((int(g.season), getattr(g, side + "_team")), dict(
            div=getattr(g, side + "_division"), league=getattr(g, side + "_conference"),
            w=0, l=0, lw=0, ll=0, aw=0, al=0, rank=None, day=""))
        won = int(getattr(g, side + "_points") > getattr(g, other + "_points"))
        r["aw"] += won
        r["al"] += 1 - won
        if g.season_type != "regular":
            return
        r["w"] += won
        r["l"] += 1 - won
        title = "championship" in str(g.notes).lower() and g.conference_game and g.week >= 13
        if g.conference_game and not title:
            r["lw"] += won
            r["ll"] += 1 - won
        if str(g.start_date) >= r["day"]:
            rank = getattr(g, side + "_rank")
            r["day"], r["rank"] = str(g.start_date), None if pd.isna(rank) else int(rank)

    for g in games.itertuples():
        add(g, "home", "away")
        add(g, "away", "home")
    return out


def case(teams, year, name):
    r = teams[(year, name)]
    share = r["w"] / (r["w"] + r["l"])
    before = teams.get((year - 1, name))
    played = before["aw"] + before["al"] if before else 0
    last = before["aw"] / played if played > 5 else share
    league = r["lw"] / (r["lw"] + r["ll"]) if r["lw"] + r["ll"] else 0.0
    return [league, share, max(0.0, share - last), (26 - r["rank"]) / 25 if r["rank"] else 0.0]


def fit(name, teams, votes, field, parts):
    sets = []
    for year, team, *_ in votes:
        men = [t for (y, t), r in teams.items() if y == year and r["w"] + r["l"] >= 8 and field(r, year, team)]
        if year == 2020 or team not in men or len(men) < 6:
            continue
        sets.append((np.array([case(teams, year, t) for t in men])[:, parts], men.index(team)))

    def loss(b):
        total = 0.02 * float(b @ b)
        for x, k in sets:
            u = x @ b
            total -= u[k] - np.logaddexp.reduce(u)
        return total

    best = minimize(loss, np.zeros(len(parts)))
    first = np.mean([np.argmax(x @ best.x) == k for x, k in sets])
    words = ", ".join(f"{PARTS[p]} {v:.1f}" for p, v in zip(parts, best.x))
    print(f"{name}: {len(sets)} votes; {words}; the best case won {first:.0%}")


def main():
    teams = seasons(sys.argv[1])
    leagues = [v for votes in WON["leagues"].values() for v in votes]
    fit("Leagues", teams, leagues, lambda r, y, t: r["league"] == teams[(y, t)]["league"], [0, 2])
    for key, div in [("ap", "fbs"), ("afca_fbs", "fbs"), ("afca_fcs", "fcs"), ("eddie_robinson", "fcs")]:
        parts = [1, 2, 3] if div == "fbs" else [1, 2]
        fit(key, teams, WON[key], lambda r, y, t, d=div: r["div"] == d, parts)
    done = [(y, t, teams[(y, t)]) for y, t in WON["broyles"] if (y, t) in teams]
    top = sum(r["rank"] is not None and r["rank"] <= 5 for _, _, r in done)
    ten = sum(r["w"] >= 10 for _, _, r in done)
    print(f"Broyles: {len(done)} winners' teams; {top} in the top five before the bowls, {ten} with ten wins or more")


if __name__ == "__main__":
    main()
