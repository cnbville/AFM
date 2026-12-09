"""The real FBS two-point habit (realism audit item 19): the share of tries
after an offensive touchdown that go for two, by the score after the
touchdown (the scoring team's lead before the try) and the time, from
cfbfastR play-by-play (sportsdataverse-data release cfbfastR_cfb_pbp,
play_by_play_YEAR.parquet), FBS against FBS, regular seasons 2022-2025,
regulation only. The try is read from the touchdown's play text (a kick, a
two-point try, and whether it was good), so it is close, not exact; a
touchdown whose text names no try is left out. Writes
college_two_point_habit.csv beside the NFL's (`nfl_two_point.py`), in its
format; cells with fewer than 8 tries are left out (the engine falls back
on the earlier time bucket).

    python3 college_two_point.py <folder with play_by_play_2022.parquet ...>
"""
import re, sys
import numpy as np
import pandas as pd

d = sys.argv[1]
cols = ["season_type", "play_type", "play_text", "pos_team_score", "def_pos_team_score", "period", "TimeSecsRem",
        "home_team_division", "away_team_division"]
frames = []
for y in [2022, 2023, 2024, 2025]:
    f = pd.read_parquet(f"{d}/play_by_play_{y}.parquet", columns=cols)
    frames.append(f[(f.season_type == "regular") & (f.home_team_division == "fbs") & (f.away_team_division == "fbs")])
p = pd.concat(frames)
t = p[p.play_type.isin(["Rushing Touchdown", "Passing Touchdown"]) & (p.period <= 4)].copy()
TWO = re.compile(r"two[- ]point|2[- ]?pt\b|2 point|conversion", re.I)
TWO_FAIL = re.compile(r"fail|no good|unsuccessful", re.I)
KICK = re.compile(r"kick\)|\bkick\b|\bpat\b", re.I)
XP_MISS = re.compile(r"(?:kick|pat|extra point)\W+(?:is\W+)?(?:missed|no good|failed|blocked)", re.I)
t["two"] = t.play_text.str.contains(TWO, na=False)
t["kick"] = ~t.two & t.play_text.str.contains(KICK, na=False)
t = t[t.two | t.kick]
made = np.where(t.two, np.where(t.play_text.str.contains(TWO_FAIL, na=False), 0, 2),
                np.where(t.play_text.str.contains(XP_MISS, na=False), 0, 1))
# The score on the touchdown's row already counts the touchdown and the try.
t["diff"] = (t.pos_team_score - t.def_pos_team_score - made).clip(-25, 25).astype(int)
t["time"] = np.where(t.period <= 2, 0, np.where(t.period == 3, 1, np.where(t.TimeSecsRem > 420, 2, 3)))
print(f"{len(t)} tries, {t.two.mean():.4f} for two", file=sys.stderr)
g = t.groupby(["time", "diff"]).two.agg(["mean", "count"]).reset_index()
g = g[g["count"] >= 8]
with open("college_two_point_habit.csv", "w") as out:
    out.write("time,diff,rate,n\n")
    for r in g.itertuples():
        out.write(f"{r[1]},{r[2]},{r[3]:.4f},{r[4]}\n")
