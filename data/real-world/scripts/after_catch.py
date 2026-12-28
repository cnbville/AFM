"""Real NFL: what happens in the moments after a catch.

1. 2022, weeks 1 to 9 (the NFL's Big Data Bowl 2025, player tracking ten times
   a second): how long a receiver stays up after the catch by how near the
   nearest defender is a tenth of a second before he has it, and how near a tackler is when he
   first touches him.
2. 2022 to 2025 (nflverse play-by-play and FTN's charting): how many yards
   after the catch each catch gains, by how deep it was thrown, screens apart.

python3 -I after_catch.py <tracking folder> <nflverse folder> <out.json>
<tracking folder> holds plays.csv, player_play.csv and w1.csv.gz ... w9.csv.gz
(the competition's tracking_week_N.csv from the snap on, no header: gameId,
playId, nflId, frameId, frameType, club, playDirection, x, y, s, a, o, dir,
event); <nflverse folder> play_by_play_YEAR.parquet and
ftn_charting_YEAR.parquet. None of PFF's columns are read.
"""
import json
import sys

import numpy as np
import pandas as pd

TRACK, BOOK, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2].rstrip("/") + "/", sys.argv[3]
K = ["gameId", "playId"]
NEAR = [0, 0.75, 1.25, 1.75, 2.5, 3.5, 5, 7, 40]
AIR = [-99, 0, 5, 10, 15, 20, 30, 99]


def spread(yac):
    v = yac.round()
    cut = lambda lo, hi: round(float(((v >= lo) & (v <= hi)).mean()), 3)
    return {"0 or less": cut(-99, 0), "1": cut(1, 1), "2-4": cut(2, 4), "5-9": cut(5, 9), "10-19": cut(10, 19), "20+": cut(20, 199)}


plays = pd.read_csv(TRACK + "plays.csv", low_memory=False, usecols=K + ["possessionTeam", "passResult", "absoluteYardlineNumber", "playDescription", "playNullifiedByPenalty"])
men = pd.read_csv(TRACK + "player_play.csv", low_memory=False, usecols=K + ["nflId", "hadPassReception", "yardageGainedAfterTheCatch"])
catches = men[men.hadPassReception == 1].merge(plays, on=K)
catches = catches[(catches.passResult == "C") & (catches.playNullifiedByPenalty == "N")]
catches = catches[~catches.playDescription.str.contains("screen", case=False)].drop_duplicates(K)
rows = []
for week in range(1, 10):
    t = pd.read_csv(f"{TRACK}w{week}.csv.gz", header=None, names=K + ["nflId", "frame", "ft", "club", "way", "x", "y", "s", "a", "o", "d", "ev"], usecols=K + ["nflId", "frame", "club", "way", "x", "y", "ev"])
    t = t.merge(catches[K + ["nflId", "possessionTeam", "absoluteYardlineNumber", "yardageGainedAfterTheCatch"]].rename(columns={"nflId": "him"}), on=K)
    first = lambda names, d: d[d.ev.isin(names)].groupby(K).frame.min()
    at = first(["pass_outcome_caught", "pass_outcome_touchdown"], t).rename("caught")
    t = t.merge(at, on=K)
    t = t[t.frame >= t.caught - 1]
    end = first(["tackle", "out_of_bounds", "touchdown", "fumble", "qb_slide"], t).rename("end")
    touch = first(["first_contact"], t).rename("touch")
    t = t.merge(end, on=K).merge(touch, on=K, how="left")
    t = t[t.nflId.notna()]
    him = t[t.nflId == t.him][K + ["frame", "x", "y"]]
    d = t[t.club != t.possessionTeam].merge(him, on=K + ["frame"], suffixes=("", "_him"))
    d["near"] = np.hypot(d.x - d.x_him, d.y - d.y_him)
    near = d.groupby(K + ["frame"]).near.min()
    one = t[(t.nflId == t.him) & (t.frame == t.caught)]
    for r in one.itertuples():
        x, los = (120 - r.x, 120 - r.absoluteYardlineNumber) if r.way == "left" else (r.x, r.absoluteYardlineNumber)
        key = (r.gameId, r.playId)
        rows.append((x - los, near.get(key + (r.caught - 1,)), (r.end - r.caught) / 10, r.yardageGainedAfterTheCatch, near.get(key + (r.touch,)) if r.touch == r.touch else np.nan, (r.touch - r.caught) / 10))
q = pd.DataFrame(rows, columns=["air", "near", "up", "yac", "at_touch", "touch"])
out = {
    "source": "NFL Big Data Bowl 2025 player tracking, 2022 weeks 1-9; nflverse play-by-play and FTN charting 2022-2025 (after_catch.py)",
    "what": "catches that were no screen. up: seconds from the catch until he is down, out or in; near: yards to the nearest defender a tenth of a second before he has it",
    "catches": len(q),
    "by_near": {},
    "first_touch_yards": [round(float(v), 2) for v in q.at_touch.quantile([0.1, 0.25, 0.5, 0.75, 0.9])],
    "after_the_catch": {},
}
past = q[q.air >= 0]
for lo, hi in zip(NEAR, NEAR[1:]):
    z = past[(past.near >= lo) & (past.near < hi)]
    out["by_near"][f"{lo}-{hi}"] = {"catches": len(z), "share": round(len(z) / len(past), 3), "up_median": round(float(z.up.median()), 2), "down_in_0.2": round(float((z.up <= 0.21).mean()), 3), "yac": round(float(z.yac.mean()), 2)}
book = []
for y in range(2022, 2026):
    p = pd.read_parquet(f"{BOOK}play_by_play_{y}.parquet", columns=["game_id", "play_id", "season_type", "complete_pass", "air_yards", "yards_after_catch", "two_point_attempt"])
    f = pd.read_parquet(f"{BOOK}ftn_charting_{y}.parquet", columns=["nflverse_game_id", "nflverse_play_id", "is_screen_pass"]).rename(columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
    book.append(p[(p.season_type == "REG") & (p.complete_pass == 1) & (p.two_point_attempt == 0)].merge(f, on=["game_id", "play_id"], how="left"))
b = pd.concat(book).dropna(subset=["yards_after_catch", "air_yards"])
screen = b.is_screen_pass.astype(str).str.upper().isin(["TRUE", "1", "1.0"])
line = lambda z: {"catches": len(z), "yac": round(float(z.yards_after_catch.mean()), 2), **spread(z.yards_after_catch)}
out["after_the_catch"]["screens"] = line(b[screen])
b = b[~screen]
out["after_the_catch"]["no screen"] = line(b)
for lo, hi in zip(AIR, AIR[1:]):
    out["after_the_catch"][f"{lo} to {hi}"] = line(b[(b.air_yards >= lo) & (b.air_yards < hi)])
json.dump(out, open(OUT, "w"), indent=1)
