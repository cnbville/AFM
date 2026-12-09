"""Real NFL ineligible man downfield on passes, by kind of play and where the
passer was (engine gaps item 24, 2026-12-09).

nflverse play by play joined to FTN's charting, regular seasons 2022-25:
accepted "Ineligible Downfield Pass" a team game by FTN's RPO, screen and
play action flags (in that order of precedence; the rest are dropbacks) and
its out-of-the-pocket flag, with every pass thrown past the line beside it.

Usage: python3 -I ineligible_real.py <folder with play_by_play_YYYY.csv.gz
and ftn_charting_YYYY.csv from the nflverse-data releases "pbp" and
"ftn_charting">
"""

import sys

import pandas as pd

d = sys.argv[1]
cols = ["game_id", "play_id", "season_type", "penalty_type", "pass_attempt", "sack", "play_type", "air_yards"]
keep = ["game_id", "play_id", "is_play_action", "is_screen_pass", "is_rpo", "is_qb_out_of_pocket"]
fr = []
for y in [2022, 2023, 2024, 2025]:
    p = pd.read_csv(f"{d}/play_by_play_{y}.csv.gz", usecols=cols, low_memory=False)
    p = p[p.season_type == "REG"]
    f = pd.read_csv(f"{d}/ftn_charting_{y}.csv", low_memory=False)
    f = f.rename(columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
    fr.append(p.merge(f[keep], on=["game_id", "play_id"], how="left"))
p = pd.concat(fr)
tg = p.game_id.nunique() * 2


def kind(df):
    k = pd.Series("dropback", index=df.index)
    k[df.is_play_action.astype(bool)] = "play action"
    k[df.is_screen_pass.astype(bool)] = "screen"
    k[df.is_rpo.astype(bool)] = "rpo"
    return k


c = p[p.penalty_type == "Ineligible Downfield Pass"].copy()
c["kind"] = kind(c)
c["out"] = c.is_qb_out_of_pocket.astype(bool)
t = p[(p.pass_attempt == 1) & (p.sack != 1) & (p.play_type == "pass") & (p.air_yards > 0)].copy()
t["kind"] = kind(t)
t["out"] = t.is_qb_out_of_pocket.astype(bool)
num = c.groupby(["kind", "out"]).size()
den = t.groupby(["kind", "out"]).size()
print("team games", tg, "accepted a team game", round(len(c) / tg, 4))
print(pd.DataFrame({"a team game": (num / tg).round(4), "per 1000 passes past the line": (1000 * num / den).round(2)}))
