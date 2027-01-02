#!/usr/bin/env python3
"""How much of his team's snaps a full-time man plays at each NFL spot: the
best man of each team at the spot, game by game.

    python3 -I full_time_snaps.py DIR [out.json]

DIR holds nflverse-data's `snap_counts_YEAR.csv`, 2016-2025. Writes
data/real-world/full_time_snaps.json, which sizes `open_learning::FULL_TIME`:
what a pro's whole season is in an Open development career.
"""
import importlib.util
import json
import pathlib
import sys

import pandas as pd

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("playing_time", HERE / "playing_time.py")
pt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pt)
OFFENSE = ["QB", "RB", "WR", "TE", "OT", "IOL"]
YEARS = (2016, 2025)


def main(folder, out):
    years = range(YEARS[0], YEARS[1] + 1)
    s = pd.concat([pd.read_csv(f"{folder}/snap_counts_{y}.csv", low_memory=False) for y in years])
    s = s[s.game_type == "REG"].fillna({"offense_snaps": 0, "defense_snaps": 0})
    s["pos"] = s.position.map(pt.GROUP)
    s = s.dropna(subset=["pos"])
    game = ["season", "team", "week"]
    attack = s.pos.isin(OFFENSE)
    most = s.groupby(game)[["offense_snaps", "defense_snaps"]].transform("max")
    s["part"] = (s.offense_snaps / most.offense_snaps).where(attack, s.defense_snaps / most.defense_snaps)
    best = s.groupby(["pos", *game]).part.max().groupby("pos").mean()
    lead = s.groupby(["pos", "season", "team", "pfr_player_id"]).part.agg(["sum", "mean"]).reset_index()
    lead = lead.sort_values("sum").groupby(["pos", "season", "team"]).tail(1).groupby("pos")["mean"].mean()
    data = {
        "source": f"nflverse snap counts, {YEARS[0]}-{YEARS[1]}, regular season; written by scripts/full_time_snaps.py",
        "the man who plays the most at the spot, of 100 of his side's snaps in a game": {
            p: round(100 * best[p]) for p in pt.ORDER
        },
        "the team's first man at the spot over the season, in the games he played": {
            p: round(100 * lead[p]) for p in pt.ORDER
        },
    }
    pathlib.Path(out).write_text(json.dumps(data, indent=1) + "\n")
    print(json.dumps(data, indent=1))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else HERE.parent / "full_time_snaps.json")
