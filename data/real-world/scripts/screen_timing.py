"""Real NFL: how a screen pass unfolds, from the throw to the tackle.

2022, weeks 1 to 9 (the NFL's Big Data Bowl 2025, player tracking ten times a
second), completed screens with FTN's screen, play action and run-pass option
marks. By who it went to (a back, a tight end, a receiver): how long the ball
is in the air and how far it flies, how deep the passer stands, how fast the
catcher runs and how fast he gains ground, where the rush and the line are,
how fast the rushers come back, and who is nearest when he goes down.

python3 -I screen_timing.py <tracking folder> <nflverse folder> <out.json>
<tracking folder> holds plays.csv, player_play.csv, players.csv and w1.csv.gz
... w9.csv.gz (the competition's tracking_week_N.csv from the snap on, no
header: gameId, playId, nflId, frameId, frameType, club, playDirection, x, y,
s, a, o, dir, event); <nflverse folder> play_by_play_2022.parquet and
ftn_charting_2022.parquet. None of PFF's columns are read.
"""
import json
import sys

import numpy as np
import pandas as pd

TRACK, BOOK, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2].rstrip("/") + "/", sys.argv[3]
K = ["gameId", "playId"]
GROUP = {"DE": "rushers", "DT": "rushers", "NT": "rushers", "OLB": "rushers", "ILB": "linebackers", "MLB": "linebackers", "LB": "linebackers",
         "CB": "corners", "DB": "corners", "SS": "safeties", "FS": "safeties", "T": "line", "G": "line", "C": "line", "QB": "passer"}

book = pd.read_parquet(BOOK + "play_by_play_2022.parquet", columns=["old_game_id", "play_id", "season_type", "yards_gained", "complete_pass"])
book = book[(book.season_type == "REG") & (book.complete_pass == 1)].rename(columns={"old_game_id": "gameId", "play_id": "playId"})
ftn = pd.read_parquet(BOOK + "ftn_charting_2022.parquet", columns=["nflverse_game_id", "nflverse_play_id", "is_screen_pass", "is_play_action", "is_rpo"])
ids = pd.read_parquet(BOOK + "play_by_play_2022.parquet", columns=["game_id", "old_game_id"]).drop_duplicates()
ftn = ftn.merge(ids, left_on="nflverse_game_id", right_on="game_id").rename(columns={"old_game_id": "gameId", "nflverse_play_id": "playId"})
for d in (book, ftn):
    d["gameId"], d["playId"] = d.gameId.astype("int64"), d.playId.astype("int64")
plays = pd.read_csv(TRACK + "plays.csv", low_memory=False, usecols=K + ["possessionTeam", "absoluteYardlineNumber", "playNullifiedByPenalty"])
spot = pd.read_csv(TRACK + "players.csv", usecols=["nflId", "position"])
who = pd.read_csv(TRACK + "player_play.csv", low_memory=False, usecols=K + ["nflId", "hadPassReception"])
who = who[who.hadPassReception == 1][K + ["nflId"]].drop_duplicates(K).rename(columns={"nflId": "him"})
s = ftn[ftn.is_screen_pass.astype(bool)].merge(book, on=K).merge(plays, on=K).merge(who, on=K)
s = s[s.playNullifiedByPenalty == "N"].merge(spot.rename(columns={"nflId": "him", "position": "to"}), on="him")
s["to"] = s.to.replace({"FB": "RB"})
s = s[s.to.isin(["RB", "TE", "WR"]) & ~s.is_rpo.astype(bool)]
s["fake"] = s.is_play_action.astype(bool)

names = K + ["nflId", "frame", "ft", "club", "way", "x", "y", "s", "a", "o", "d", "ev"]
parts = []
for week in range(1, 10):
    t = pd.read_csv(f"{TRACK}w{week}.csv.gz", header=None, names=names, usecols=K + ["nflId", "frame", "club", "way", "x", "y", "ev"], low_memory=False)
    parts.append(t.merge(s[K + ["to", "fake", "him", "possessionTeam", "absoluteYardlineNumber", "yards_gained"]], on=K))
t = pd.concat(parts)
for name, evs in {"sn": ["ball_snap", "snap_direct"], "th": ["pass_forward", "pass_shovel"], "ca": ["pass_outcome_caught", "pass_outcome_touchdown"], "en": ["tackle", "out_of_bounds", "touchdown", "fumble", "qb_slide"]}.items():
    t = t.merge(t[t.ev.isin(evs)].groupby(K).frame.min().rename(name), on=K)
t = t[t.nflId.notna() & (t.frame >= t.sn)].merge(spot, on="nflId")
left = t.way == "left"
t["x"] = np.where(left, t.absoluteYardlineNumber - t.x, t.x - t.absoluteYardlineNumber)
t["y"] = np.where(left, 53.33 - t.y, t.y)
t["g"] = t.position.map(GROUP)
t["defense"] = t.club != t.possessionTeam
t = t.sort_values(K + ["nflId", "frame"])
one = t.groupby(K + ["nflId"])
t["vx"], t["vy"] = (one.x.shift(-1) - one.x.shift(1)) / 0.2, (one.y.shift(-1) - one.y.shift(1)) / 0.2
t["v"] = np.hypot(t.vx, t.vy)
him = t[t.nflId == t.him][K + ["frame", "x", "y"]]
t = t.merge(him, on=K + ["frame"], suffixes=("", "_him"))
t["near"] = np.hypot(t.x - t.x_him, t.y - t.y_him)
num = lambda v: round(float(v), 2)


def read(q):
    m = q.drop_duplicates(K)
    h, d = q[q.nflId == q.him], q[q.defense]
    at = lambda z, ev, dt: z[z.frame == z[ev] + dt]
    rush, line, qb = d[d.g == "rushers"], q[(q.g == "line")], q[q.g == "passer"]
    a, b = at(qb, "th", 0).set_index(K), at(h, "ca", 0).set_index(K)
    end = d[d.frame == d.en].sort_values("near").drop_duplicates(K)
    long = h[h.en - h.ca >= 30]
    return {
        "catches": len(m),
        "yards": num(m.yards_gained.mean()),
        "seconds_in_the_air": num((m.ca - m.th).mean() / 10),
        "yards_in_the_air": num(np.hypot(a.x - b.x, a.y - b.y).mean()),
        "passer_depth_at_the_throw": num(a.x.mean()),
        "seconds_from_catch_to_tackle": num((m.en - m.ca).median() / 10),
        "catcher_speed_after_the_catch": {f"{k / 10}": num(at(h, "ca", k).v.mean()) for k in (0, 5, 10, 15, 20)},
        "catcher_upfield_after_the_catch": {f"{k / 10}": num(at(h, "ca", k).vx.mean()) for k in (0, 5, 10, 15, 20)},
        "catcher_speed_up_three_seconds": {f"{k / 10}": num(at(long, "ca", k).v.mean()) for k in (5, 10, 15, 20, 25)},
        "rushers_depth": {"throw": num(at(rush, "th", 0).x.mean()), "catch": num(at(rush, "ca", 0).x.mean()), "a_second_later": num(at(rush, "ca", 10).x.mean())},
        "rushers_speed": {"catch": num(at(rush, "ca", 0).v.mean()), "a_second_later": num(at(rush, "ca", 10).v.mean())},
        "linemen_past_the_line": {"throw": num((at(line, "th", 0).x > 0).sum() / len(m)), "catch": num((at(line, "ca", 0).x > 0).sum() / len(m))},
        "linemen_speed_at_the_catch": num(at(line, "ca", 0).v.mean()),
        "nearest_at_the_tackle": {g: round(float((end.g == g).mean()), 3) for g in ("rushers", "linebackers", "corners", "safeties")},
    }


out = {"source": "NFL Big Data Bowl 2025 (tracking, 2022 weeks 1-9) with nflverse play-by-play and FTN charting 2022", "screens": {}}
for to in ("RB", "TE", "WR"):
    for fake, name in ((False, "straight"), (True, "play fake")):
        out["screens"][f"{to}, {name}"] = read(t[(t.to == to) & (t.fake == fake)])
    out["screens"][to] = read(t[t.to == to])
json.dump(out, open(OUT, "w"), indent=1)
