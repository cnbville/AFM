"""Sacks, pressures, knockdowns and blitzes a team game by PFF's position.

Reads nflverse-data's `pfr_advstats` advstats_season_def.parquet (Pro
Football Reference's advanced defense, a row a player season) and its
`players` players.parquet (each man's `pff_position`: ED edge, DI interior,
LB off-ball linebacker, CB, S), regular seasons 2018-2024, and writes the
`by_pff_position` block of data/real-world/blitz.json. PFF's position goes by
where a man lines up, so a 3-4 end is interior and a 3-4 outside linebacker an
edge, as the engine's EDGE and DT are.

    python3 -I tools/research/blitz_pff.py advstats_season_def.parquet players.parquet data/real-world/blitz.json
"""
import json
import sys

import pandas as pd

adv, players, out = sys.argv[1:4]
a = pd.read_parquet(adv)
pl = pd.read_parquet(players)[["pfr_id", "pff_position"]].dropna()
a = a[a.season.between(2018, 2024)].merge(pl, on="pfr_id", how="left")
team_games = sum((16 if s <= 2020 else 17) * 32 for s in range(2018, 2025))
g = a.groupby(a.pff_position.fillna("?"))[["sk", "prss", "hrry", "qbkd", "bltz"]].sum()
names = {"ED": "edges", "DI": "interior", "LB": "linebackers", "CB": "corners", "S": "safeties"}
block = {
    "note": "PFF's position by alignment (nflverse players.pff_position): edges ED, interior DI, off-ball linebackers LB, corners CB, safeties S; sacks, pressures, knockdowns (hits that aren't sacks) and blitzes a team game, 2018-24.",
    "team_games": team_games,
}
for k, n in names.items():
    r = g.loc[k]
    block[n] = {
        "sacks_a_team_game": round(r.sk / team_games, 3),
        "pressures_a_team_game": round(r.prss / team_games, 3),
        "knockdowns_a_team_game": round(r.qbkd / team_games, 3),
        "blitzes_a_team_game": round(r.bltz / team_games, 3),
        "sacks_a_pressure": round(r.sk / r.prss, 3),
    }
d = json.load(open(out))
d["by_pff_position"] = block
with open(out, "w") as f:
    json.dump(d, f, indent=1)
    f.write("\n")
print(json.dumps(block, indent=1))
