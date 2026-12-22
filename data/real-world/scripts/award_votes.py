"""How real award voters weigh a season, for realism audit item 5
(`world/award_vote.rs`). Reads who they chose from `award_votes.json` beside
this folder and every candidate's line, and fits one weight per part of the
case with a conditional logit (the choice among that year's candidates):

1. The Heisman, vote points 2004-2025: points over a typical starter's (the
   mean of his group's starters, 130 passers, 130 backs, 260 receivers), his
   team's final AP rank (first 1, unranked 0) and its losses to the vote.
2. The AP's MVP and players of the year, 1999-2025: points over a typical
   starter's and his team's win share. The MVP reads expected points added
   beside the box score.

Each fit is run without any weight on the position and with one, and against
the old yardstick (a share of the position's ten best).

DIR holds sportsdataverse's `cfb_schedules_YEAR.parquet` as schYEAR.parquet,
ESPN's player boxes `player_box_YEAR.parquet` as boxYEAR.parquet, nflverse's
`stats_player_reg_YEAR.csv` as sYEAR.csv and nfldata's `games.csv`.

Usage: python3 -I award_votes.py DIR. A check for the engine, never in-game
tuning.
"""
import collections
import csv
import json
import os
import re
import sys

import numpy as np
import pandas as pd
from scipy.optimize import minimize

HERE = os.path.dirname(os.path.abspath(__file__))
VOTES = json.load(open(os.path.join(HERE, "..", "award_votes.json")))


def logit(years, features, ridge=0.02):
    """Fits the weights; years = [(rows, votes share)]. Returns the negative
    log likelihood, the weights and who the weights alone would choose."""
    data = [(np.column_stack([np.asarray(f(g), float) for f in features]), v, g) for g, v in years]

    def loss(b):
        t = 0.0
        for x, v, _ in data:
            u = x @ b
            t -= (v * (u - u.max())).sum() - np.log(np.exp(u - u.max()).sum())
        return t + ridge * (b**2).sum()

    b = minimize(loss, np.zeros(len(features)), method="BFGS").x
    won = collections.Counter(g.pos.values[(x @ b).argmax()] for x, _, g in data)
    return round(loss(b), 1), np.round(b, 2), dict(won)


def over_typical(g, col, group, starters):
    """Points over a typical starter's, in hundreds, and the old yardstick."""
    out, old = np.zeros(len(g)), np.zeros(len(g))
    for k, n in starters.items():
        i = (g[group] == k).values
        v = np.sort(g[col][i])[::-1]
        out[i] = (g[col][i] - v[:n].mean()) / 100
        old[i] = g[col][i] / v[:10].mean()
    return out, old


def letters(s):
    return re.sub("[^a-z]", "", re.sub(r"\b(jr|sr|ii|iii|iv)\b\.?", "", str(s).lower()))


# --- The Heisman ---------------------------------------------------------------

# A poll's short name that starts another school's too, by that school's next
# word.
OTHER = ("state", "tech", "southern", "am", "sanantonio", "elpaso", "oh", "monroe", "chattanooga", "martin",
         "central", "christian", "atlantic", "intl", "international", "atmonticello", "pinebluff")


def heisman_year(d, y, polls):
    s = pd.read_parquet(f"{d}/sch{y}.parquet")
    s = s[s.home_score.notna() & s.season_type.astype(str).isin(["2", "regular"])]
    day = pd.to_datetime(s.game_date, utc=True)
    s = s[day < pd.Timestamp(f"{y}-12-21" if y == 2020 else f"{y}-12-10", tz="UTC")]
    rec, name = collections.defaultdict(lambda: [0, 0]), {}
    for r in s.itertuples():
        for t, n, a, b in ((r.home_id, r.home_team, r.home_score, r.away_score),
                           (r.away_id, r.away_team, r.away_score, r.home_score)):
            rec[int(t)][float(a) <= float(b)] += 1
            name[int(t)] = n
    b = pd.read_parquet(f"{d}/box{y}.parquet")
    b = b[b.game_id.astype(int).isin(set(s.game_id.astype(int)))].copy()
    num = ["passingYards", "passingTouchdowns", "interceptions", "rushingAttempts", "rushingYards",
           "rushingTouchdowns", "receptions", "receivingYards", "receivingTouchdowns"]
    for c in num:
        b[c] = pd.to_numeric(b[c], errors="coerce").fillna(0)
    b.loc[b.category != "passing", "interceptions"] = 0
    b["thrown"] = pd.to_numeric(b["completions/passingAttempts"].astype(str).str.split("/").str[1],
                                errors="coerce").fillna(0)
    g = b.groupby(["athlete_id", "team_id"]).agg({**{c: "sum" for c in num + ["thrown"]},
                                                  "athlete_name": "first"}).reset_index()
    g["pos"] = np.where(g.thrown >= np.maximum(60, g.rushingAttempts * 0.4), "QB",
                        np.where(g.rushingAttempts > g.receptions, "RB", "WR"))
    g["points"] = ((g.rushingYards + g.receivingYards) / 10 + 6 * (g.rushingTouchdowns + g.receivingTouchdowns)
                   + g.passingYards / 20 + 4 * g.passingTouchdowns - 3 * g.interceptions)
    g["losses"] = [rec[int(t)][1] for t in g.team_id]
    g = g[[sum(rec[int(t)]) >= (5 if y == 2020 else 10) for t in g.team_id]].reset_index(drop=True)
    g["over"], g["old"] = over_typical(g, "points", "pos", {"QB": 130, "RB": 130, "WR": 260})
    place = {}
    for r in polls[polls.season == y].itertuples():
        k = letters(r.team)
        for t, n in name.items():
            n = letters(n)
            if n.startswith(k) and not n[len(k):].startswith(OTHER):
                place[t] = (26 - r.rank) / 25
    g["place"] = [place.get(int(t), 0.0) for t in g.team_id]
    votes, keys = np.zeros(len(g)), [letters(a) for a in g.athlete_name]
    for who, _, _, points in VOTES["heisman"][str(y)]:
        same = [i for i, k in enumerate(keys) if k == letters(who)]
        if same:
            votes[max(same, key=lambda i: g.points[i])] = points
    keep = ((g.over > 0) | (votes > 0)).values
    return g[keep], votes[keep] / votes.sum()


# --- The NFL's awards ----------------------------------------------------------

GROUP = {"QB": "QB", "RB": "RB", "WR": "R", "TE": "R", "EDGE": "L", "DT": "L", "LB": "LB", "CB": "DB", "S": "DB"}
SPOT = {"DE": "EDGE", "OLB": "LB", "ILB": "LB", "MLB": "LB", "NT": "DT", "DL": "DT", "DB": "CB", "FS": "S",
        "SS": "S", "SAF": "S", "FB": "RB", "HB": "RB"}
MOVED = {"STL": "LA", "SD": "LAC", "OAK": "LV", "LAR": "LA", "JAC": "JAX"}


def win_shares(d):
    w = collections.defaultdict(lambda: [0.0, 0])
    for g in csv.DictReader(open(f"{d}/games.csv")):
        if g["game_type"] == "REG" and g["home_score"]:
            m = float(g["home_score"]) - float(g["away_score"])
            for t, x in ((g["home_team"], m), (g["away_team"], -m)):
                w[int(g["season"]), MOVED.get(t, t)][0] += 0.5 * (np.sign(x) + 1)
                w[int(g["season"]), MOVED.get(t, t)][1] += 1
    return {k: a / n for k, (a, n) in w.items()}


def nfl_year(d, y, wins):
    r = pd.read_csv(f"{d}/s{y}.csv", low_memory=False)
    r = r[r.games >= 8].copy()
    r["pos"] = r.position.replace(SPOT)
    # A linebacker with seven sacks or more rushes for a living.
    r.loc[r.position.isin(["OLB", "LB"]) & (r.def_sacks >= 7), "pos"] = "EDGE"
    r = r[r.pos.isin(GROUP)].fillna(0).reset_index(drop=True)
    run = (r.rushing_yards + r.receiving_yards) / 10 + 6 * (r.rushing_tds + r.receiving_tds) + 0.5 * r.receptions
    throw = r.passing_yards / 20 + 4 * r.passing_tds - 3 * r.passing_interceptions
    tackles = r.def_tackles_solo + r.def_tackles_with_assist + 0.5 * r.def_tackle_assists
    stops = 6 * r.def_sacks + 4 * r.def_tackles_for_loss + 10 * r.def_interceptions + 4 * r.def_fumbles_forced
    r["points"] = np.select(
        [r.pos == "QB", r.pos.isin(["RB", "WR", "TE"]), r.pos == "LB", r.pos.isin(["CB", "S"])],
        [run + throw, run, tackles + stops + 3 * r.def_pass_defended, 0.5 * tackles + stops + 4 * r.def_pass_defended],
        0.6 * tackles + stops + 1.5 * r.def_qb_hits + 3 * r.def_pass_defended)
    # A catch's expected points are shared with the passer; a catch alone
    # counts nothing.
    r["worth"] = r.points - 0.5 * r.receptions + r.passing_epa + r.rushing_epa + 0.5 * r.receiving_epa
    r["group"] = r.pos.map(GROUP)
    n = {"QB": 32, "RB": 32, "R": 64, "L": 96, "LB": 64, "DB": 96}
    r["over"], r["old"] = over_typical(r, "points", "group", n)
    r["over_worth"], _ = over_typical(r, "worth", "group", n)
    r["win"] = [wins.get((y, MOVED.get(t, t)), 0.5) for t in r.recent_team]
    return r


def main():
    d = sys.argv[1]
    polls = pd.read_csv(os.path.join(HERE, "..", "college_ap_polls.csv"))
    polls = polls[polls.poll == "final"]
    years = [heisman_year(d, int(y), polls) for y in VOTES["heisman"]]
    place, losses = (lambda g: g.place), (lambda g: g.losses)
    spots = [lambda g: g.pos == "RB", lambda g: g.pos == "WR"]
    print("Heisman: points over typical (100), rank, losses", logit(years, [lambda g: g.over, place, losses]))
    print("  with a weight on the position", logit(years, [lambda g: g.over, place, losses, *spots]))
    print("  against his position's ten best", logit(years, [lambda g: g.old, place, losses]))

    wins = win_shares(d)
    lines = {y: nfl_year(d, int(y), wins) for y in VOTES["mvp"]}
    offense, defense = ["QB", "RB", "WR", "TE"], ["EDGE", "DT", "LB", "CB", "S"]
    for award, kinds, col in (("mvp", offense, "over_worth"), ("opoy", offense, "over"), ("dpoy", defense, "over")):
        years = []
        for y, who in VOTES[award].items():
            g = lines[y][lines[y].pos.isin(kinds)].reset_index(drop=True)
            same = [i for i, n in enumerate(g.player_display_name) if letters(n) == letters(who)]
            if not same:
                print("  no line for", y, who)
                continue
            v = np.zeros(len(g))
            v[max(same, key=lambda i: g.points[i])] = 1
            years.append((g, v))
        win = lambda g: g.win
        print(f"{award}: points over typical (100), win share", logit(years, [lambda g: g[col], win]))
        print("  against his position's ten best", logit(years, [lambda g: g.old, win]))


if __name__ == "__main__":
    main()
