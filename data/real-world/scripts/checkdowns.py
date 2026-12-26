"""Real NFL checkdowns (FTN charting's `read_thrown`) for the checkdown lane.

Usage: python3 checkdowns.py DIR > checkdowns.json

DIR holds nflverse play-by-play (`play_by_play_YEAR.parquet`, release `pbp`),
participation (`pbp_participation_YEAR.parquet`, release `pbp_participation`,
for NGS time to throw and the coverage), FTN charting
(`ftn_charting_YEAR.parquet`, release `ftn_charting`) and the players table
(`players.parquet`, release `players`), 2022-2024.

A target is a regular-season pass attempt (no sack, spike or two-point try)
with a named receiver that FTN didn't chart as a throwaway. FTN's classes:
1 (first read), 2 (any later read), CHK (the checkdown), SD (the scramble
drill) and DES (a designed throw: screens and the like), left out of the
shares as the engine's count leaves its screens out.
"""
import json
import sys

import pandas as pd

d = sys.argv[1]
rows = []
for y in (2022, 2023, 2024):
    p = pd.read_parquet(
        f"{d}/play_by_play_{y}.parquet",
        columns=["game_id", "play_id", "season_type", "pass_attempt", "sack", "two_point_attempt", "qb_spike",
                 "receiver_player_id", "air_yards", "complete_pass", "yards_gained", "interception", "down", "ydstogo"],
    )
    pa = pd.read_parquet(f"{d}/pbp_participation_{y}.parquet").rename(columns={"nflverse_game_id": "game_id"})
    pa = pa[["game_id", "play_id", "time_to_throw", "defense_man_zone_type"]]
    f = pd.read_parquet(f"{d}/ftn_charting_{y}.parquet").rename(
        columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
    f = f[["game_id", "play_id", "read_thrown", "is_throw_away", "is_qb_out_of_pocket", "n_pass_rushers"]]
    rows.append(p.merge(f, on=["game_id", "play_id"]).merge(pa, on=["game_id", "play_id"], how="left"))
m = pd.concat(rows)
m = m[(m.season_type == "REG") & (m.pass_attempt == 1) & (m.sack == 0) & (m.two_point_attempt == 0)
      & (m.qb_spike == 0) & m.read_thrown.isin(["1", "2", "CHK", "SD", "DES"])
      & m.receiver_player_id.notna() & (m.is_throw_away != True)]
# The roster's position, not the tracking system's: that one files many tight
# ends as slot receivers (first reads 16% to tight ends instead of 23%).
pl = pd.read_parquet(f"{d}/players.parquet", columns=["gsis_id", "position"]).rename(columns={"position": "pos"})
m = m.merge(pl[["gsis_id", "pos"]], left_on="receiver_player_id", right_on="gsis_id", how="left")


def group(pos):
    if pos in ("RB", "FB"):
        return "back"
    if pos == "TE":
        return "TE"
    if pos in ("WR", "SLOT_WR"):
        return "WR"
    return "other"


m["grp"] = m.pos.map(group)
nd = m[m.read_thrown != "DES"]
names = {"1": "first_read", "2": "later_read", "CHK": "checkdown", "SD": "scramble_drill"}
r3 = lambda x: round(float(x), 3)
out = {
    "source": "FTN charting (nflverse ftn_charting) joined to nflverse play-by-play, participation (NGS time to throw) and players, NFL regular seasons 2022-2024",
    "seasons": [2022, 2023, 2024],
    "targets": int(len(m)),
    "targets_designed_out": int(len(nd)),
    "classes": {},
}
for k, name in names.items():
    g = nd[nd.read_thrown == k]
    out["classes"][name] = {
        "share": r3(len(g) / len(nd)),
        "time_to_throw": r3(g.time_to_throw.mean()),
        "time_to_throw_median": r3(g.time_to_throw.median()),
        "air_yards": r3(g.air_yards.mean()),
        "catch": r3(g.complete_pass.mean()),
        "yards_a_target": r3(g.yards_gained.mean()),
        "int": round(float(g.interception.mean()), 4),
        "groups": {x: r3((g.grp == x).mean()) for x in ("WR", "TE", "back")},
    }
backs = m[m.grp == "back"]
out["backs"] = {
    "share_of_targets": r3(len(backs) / len(m)),
    "share_of_targets_designed_out": r3((nd.grp == "back").mean()),
    "by_class_designed_out": {names[k]: r3((backs[backs.read_thrown != "DES"].read_thrown == k).mean()) for k in names},
    "designed_share_of_theirs": r3((backs.read_thrown == "DES").mean()),
}
ck = lambda g: r3((g.read_thrown == "CHK").mean())
out["checkdown_by_down"] = {str(int(x)): ck(g) for x, g in nd.groupby("down")}
t = nd[nd.down == 3].copy()
t["togo"] = pd.cut(t.ydstogo, [0, 3, 6, 10, 99], labels=["1-3", "4-6", "7-10", "11+"])
out["checkdown_third_down_by_distance"] = {str(x): ck(g) for x, g in t.groupby("togo", observed=True)}
out["checkdown_by_coverage"] = {
    "man": ck(nd[nd.defense_man_zone_type == "MAN_COVERAGE"]),
    "zone": ck(nd[nd.defense_man_zone_type == "ZONE_COVERAGE"]),
}
out["classes_by_coverage"] = {
    c: {names[k]: r3((g.read_thrown == k).mean()) for k in names} | {"share_of_throws": r3(len(g) / len(nd))}
    for c, g in (("man", nd[nd.defense_man_zone_type == "MAN_COVERAGE"]),
                 ("zone", nd[nd.defense_man_zone_type == "ZONE_COVERAGE"]))
}
out["checkdown_by_rushers"] = {str(int(x)): ck(g) for x, g in nd.groupby(nd.n_pass_rushers.clip(3, 7)) if len(g) > 200}
q = nd[(nd.is_qb_out_of_pocket != True) & nd.time_to_throw.notna()].copy()
q["tb"] = pd.cut(q.time_to_throw, [0, 2.0, 2.5, 3.0, 3.5, 4.0, 10], labels=["<2.0", "2.0-2.5", "2.5-3.0", "3.0-3.5", "3.5-4.0", "4.0+"])
out["in_pocket_by_time_to_throw"] = {
    str(b): {names[k]: r3((g.read_thrown == k).mean()) for k in names} | {"share_of_throws": r3(len(g) / len(q))}
    for b, g in q.groupby("tb", observed=True)
}
print(json.dumps(out, indent=1))
