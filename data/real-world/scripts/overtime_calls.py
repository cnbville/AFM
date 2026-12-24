"""Real fourth downs in overtime, with a field goal in range.

What coaches do when the possession has to do something. The buckets are the
engine's (`calling::OvertimeBall`): the first series of a college round,
level with any score winning (the other side has had its chance), and behind
by a field goal at most on the last possession; behind by more is counted
apart, since only a touchdown helps. Each bucket gives fourth downs gone for
over all fourth downs, on short yardage and past it.

FBS: cfbfastR play-by-play 2018-2025 (sportsdataverse-data release
"cfbfastR_cfb_pbp", saved as cfb_YEAR.parquet), series counted by the change
of offense. NFL: nflverse play-by-play 2012-2025 (release "pbp", saved as
nfl_YEAR.parquet), from the opponent's 35 in; "level" counts every
possession after the period's first.

Usage: python3 -I overtime_calls.py DATA_DIR OUT_DIR (needs pandas and pyarrow)
"""

import json
import sys
from pathlib import Path

import pandas as pd

SRC, OUT = Path(sys.argv[1]), Path(sys.argv[2])


def count(d, short):
    """[gone for, all] on up to `short` yards to go and past it."""
    s = d.togo <= short
    return {
        f"to {short}": [int(d[s].go.sum()), int(s.sum())],
        "longer": [int(d[~s].go.sum()), int((~s).sum())],
    }


cfb = []
for y in range(2018, 2026):
    d = pd.read_parquet(
        SRC / f"cfb_{y}.parquet",
        columns=["game_id", "game_play_number", "period", "play_type", "down", "distance",
                 "home_team_division", "offense_play", "pos_score_diff_start"],
    )
    cfb.append(d[(d.period >= 5) & (d.home_team_division == "fbs")])
c = pd.concat(cfb).sort_values(["game_id", "game_play_number"])
c["series"] = c.groupby("game_id").offense_play.transform(lambda s: (s != s.shift()).cumsum())
f = c[(c.down == 4) & c.play_type.notna()
      & ~c.play_type.str.contains("Timeout|Penalty|End|Kickoff", na=False)].copy()
f["go"], f["togo"], f["d"] = ~f.play_type.str.contains("Field Goal|Punt"), f.distance, f.pos_score_diff_start
answers = f.series % 2 == 0
fbs = {
    "games": int(c.game_id.nunique()),
    "first series": count(f[~answers & (f.d == 0)], 1),
    "any score wins": count(f[answers & (f.d == 0)], 1),
    "behind 1-3": count(f[f.d.between(-3, -1)], 2),
    "behind 4 or more": count(f[f.d < -3], 2),
}

nfl = []
for y in range(2012, 2026):
    d = pd.read_parquet(
        SRC / f"nfl_{y}.parquet",
        columns=["game_id", "qtr", "down", "ydstogo", "yardline_100", "play_type",
                 "score_differential", "fixed_drive"],
    )
    nfl.append(d[d.qtr >= 5])
n = pd.concat(nfl)
first = n.groupby("game_id").fixed_drive.min()
f = n[(n.down == 4) & n.play_type.isin(["run", "pass", "field_goal", "punt"])].copy()
f["go"], f["togo"], f["d"] = f.play_type.isin(["run", "pass"]), f.ydstogo, f.score_differential
near, later = f.yardline_100 <= 35, f.fixed_drive > f.game_id.map(first)
pro = {
    "games": int(n.game_id.nunique()),
    "any score wins": count(f[near & later & (f.d == 0)], 1),
    "behind 1-3": count(f[near & f.d.between(-3, -1)], 2),
    "behind, any spot: punts": [int(((f.d < 0) & (f.play_type == "punt")).sum()), int((f.d < 0).sum())],
}
(OUT / "overtime_calls.json").write_text(json.dumps({"fbs": fbs, "nfl": pro}, indent=1) + "\n")
