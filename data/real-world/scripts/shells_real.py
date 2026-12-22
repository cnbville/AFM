"""Real NFL dropbacks by shell: one-high (Cover 0, 1, 3) against two-high
(Cover 2, 4, 6, 2-man), for the engine's coverage calls and how each shell
plays (the two-high lane, 2026-12-21).

Reads nflverse release files in DIR (https://github.com/nflverse/nflverse-data/releases):
  pbp/play_by_play_YEAR.parquet and pbp_participation/pbp_participation_YEAR.parquet
for 2022-2025, regular seasons. The coverage is participation's
`defense_coverage_type` (FTN's charting); combo and Cover 9 are left out of
both shells, spikes out.

Usage: python3 -I shells_real.py DIR > shells.json
Development checks only, never in-game tuning.
"""
import json, sys
import numpy as np
import pandas as pd

D = sys.argv[1]
YEARS = [2022, 2023, 2024, 2025]
TWO = {"COVER_2", "COVER_4", "COVER_6", "2_MAN"}
ONE = {"COVER_0", "COVER_1", "COVER_3"}
cols = ["game_id", "play_id", "season_type", "down", "ydstogo", "yards_gained", "epa", "qb_dropback", "qb_spike",
        "sack", "interception", "complete_pass", "pass_attempt", "air_yards", "yards_after_catch", "qb_scramble"]
rows = []
for y in YEARS:
    p = pd.read_parquet(f"{D}/play_by_play_{y}.parquet", columns=cols)
    p = p[p.season_type == "REG"]
    q = pd.read_parquet(f"{D}/pbp_participation_{y}.parquet", columns=["nflverse_game_id", "play_id", "defense_coverage_type"])
    rows.append(p.merge(q.rename(columns={"nflverse_game_id": "game_id"}), on=["game_id", "play_id"]).assign(season=y))
d = pd.concat(rows)
d = d[(d.qb_dropback == 1) & (d.qb_spike == 0) & d.defense_coverage_type.isin(TWO | ONE)].copy()
d["two"] = d.defense_coverage_type.isin(TWO)
d["sit"] = np.where((d.down >= 2) & (d.ydstogo >= 8), "second_on_8_plus", np.where(d.ydstogo <= 2, "two_or_less", "middle"))


def r(x, n=4):
    return round(float(x), n)


def shell(g):
    a = g[(g.pass_attempt == 1) & (g.sack == 0) & g.air_yards.notna()]
    return {"dropbacks": int(len(g)), "epa": r(g.epa.mean()), "yards": r(g.yards_gained.mean(), 3),
            "gains_20_plus": r((g.yards_gained >= 20).mean()), "sacks": r(g.sack.mean()),
            "scrambles": r(g.qb_scramble.mean()), "throws": r(len(a) / len(g)), "catch": r(a.complete_pass.mean()),
            "air_yards": r(a.air_yards.mean(), 3), "throws_20_plus_air": r((a.air_yards >= 20).mean()),
            "after_catch": r(a[a.complete_pass == 1].yards_after_catch.mean(), 3),
            "picks_a_throw": r(a.interception.mean())}


out = {"source": "nflverse play-by-play with participation's FTN coverage, regular seasons 2022-2025",
       "two_high_share": r(d.two.mean()),
       "two_high_share_by_situation": {k: r(g.two.mean()) for k, g in d.groupby("sit")},
       "two_high_share_by_season": {str(k): r(g.two.mean()) for k, g in d.groupby("season")},
       "one_high": shell(d[~d.two]), "two_high": shell(d[d.two]),
       "by_coverage": {k: {"share": r(len(g) / len(d)), **shell(g)} for k, g in d.groupby("defense_coverage_type")}}
print(json.dumps(out, indent=1))
