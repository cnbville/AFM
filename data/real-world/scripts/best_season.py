#!/usr/bin/env python3
"""At what age real NFL men have their best season, by position.

    python3 -I best_season.py DIR [OUT.json]

DIR holds nflverse files (github.com/nflverse/nflverse-data releases):
`players.csv` and `st_<year>.csv.gz` (`stats_player/stats_player_reg_<year>`)
1999-2025. Who counts: men who came in from 1999 on, played four seasons or
more and have three with enough work. The best season is the one furthest over
the league's average that year. Age on 1 September. Development checks only.
"""
import json
import sys

import numpy as np
import pandas as pd

YEARS = range(1999, 2026)
READ = {
    "QB": ("expected points a dropback", lambda d: d.passing_epa / d.w.clip(lower=1), lambda d: d.attempts + d.sacks_suffered, 150),
    "RB": ("yards a carry", lambda d: d.rushing_yards / d.w.clip(lower=1), lambda d: d.carries, 80),
    "WR": ("receiving yards", lambda d: d.receiving_yards, lambda d: d.targets, 30),
    "TE": ("receiving yards", lambda d: d.receiving_yards, lambda d: d.targets, 20),
}


def main():
    folder = sys.argv[1]
    men = pd.read_csv(f"{folder}/players.csv", low_memory=False)[["gsis_id", "birth_date", "rookie_season"]].dropna()
    d = pd.concat([pd.read_csv(f"{folder}/st_{y}.csv.gz", low_memory=False) for y in YEARS])
    d = d.merge(men, left_on="player_id", right_on="gsis_id")
    d = d[d.rookie_season >= YEARS[0]].copy()
    opening = pd.to_datetime(d.season.astype(str) + "-09-01")
    d["age"] = ((opening - pd.to_datetime(d.birth_date)).dt.days / 365.25).astype(int)
    out = {"source": "nflverse player stats and players, 1999-2025, regular season; written by scripts/best_season.py"}
    for pos, (what, play, work, least) in READ.items():
        e = d[d.position == pos].copy()
        e["w"] = work(e)
        e["y"] = play(e)
        seasons = e[e.w >= 1].groupby("player_id").season.nunique()
        q = e[(e.w >= least) & e.player_id.isin(seasons[seasons >= 4].index)].copy()
        usual = e[e.w >= least].groupby("season")[["y", "w"]].apply(lambda x: np.average(x.y, weights=x.w))
        q["y"] -= q.season.map(usual)
        count = q.groupby("player_id").size()
        q = q[q.player_id.isin(count[count >= 3].index)]
        best = q.loc[q.groupby("player_id").y.idxmax()].age
        out[pos] = {
            "read": f"{what}, {least} or more a season",
            "men": int(len(best)),
            "age in the best season, mean": round(float(best.mean()), 1),
            "median": float(best.median()),
            "middle of those seasons": round(float(q.groupby("player_id").age.mean().mean()), 1),
        }
    text = json.dumps(out, indent=1)
    if len(sys.argv) > 2:
        open(sys.argv[2], "w").write(text + "\n")
    print(text)


main()
