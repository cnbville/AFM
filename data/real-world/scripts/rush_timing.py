"""Real NFL: when the pass rush gets there and how long the passer holds on.

2022, weeks 1 to 9 (the NFL's Big Data Bowl 2025, player tracking ten times a
second). Straight dropbacks only: no play action, no screens or designed
rollouts, no spikes, kneels or plays wiped out by a flag.

1. Held: the share of dropbacks with the ball still in his hands each half
   second after the snap.
2. Deep: how deep the passer stands behind the line.
3. Rush: how far past the line the men who rush off it are, and how far the
   nearest rusher is from the passer.
4. Close: once a rusher is within a yard and a half of the passer, how often
   he is sacked and how often he still throws, and how long until he is down.

python3 -I rush_timing.py <tracking folder> <out.json>
<tracking folder> holds plays.csv, player_play.csv, players.csv and
w1.parquet ... w9.parquet (the competition's tracking_week_N, from the snap on:
gameId, playId, nflId (the ball 0), frameId, playDirection, x, y, event). None
of PFF's columns are read.
"""
import json
import sys

import numpy as np
import pandas as pd

TRACK, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2]
K = ["gameId", "playId"]
AT = [5, 10, 15, 20, 25, 30, 35, 40]
NEAR = 1.5
ENDS = ["pass_forward", "autoevent_passforward", "qb_sack", "qb_strip_sack", "pass_shovel", "run", "fumble", "handoff", "lateral", "qb_slide", "out_of_bounds", "tackle"]

p = pd.read_csv(TRACK + "plays.csv", low_memory=False, usecols=K + ["isDropback", "playNullifiedByPenalty", "qbSpike", "qbKneel", "playAction", "passResult", "timeToThrow", "timeToSack", "dropbackType"])
p = p[(p.isDropback == True) & (p.playNullifiedByPenalty != "Y") & (p.qbSpike != True) & (p.qbKneel != True)]  # noqa: E712
p = p[p.dropbackType.isin(["TRADITIONAL", "SCRAMBLE"]) & (p.playAction == False)]  # noqa: E712
men = pd.read_csv(TRACK + "player_play.csv", low_memory=False, usecols=K + ["nflId", "hadDropback", "wasInitialPassRusher"])
men["qb"] = men.nflId.map(pd.read_csv(TRACK + "players.csv").set_index("nflId").position) == "QB"
qb = men[men.qb | (men.hadDropback == 1)].sort_values("hadDropback", ascending=False)[K + ["nflId"]].drop_duplicates(K).assign(role="Q")
who = pd.concat([qb, men[men.wasInitialPassRusher == 1][K + ["nflId"]].assign(role="D")]).drop_duplicates(K + ["nflId"])

parts = []
for week in range(1, 10):
    t = pd.read_parquet(f"{TRACK}w{week}.parquet", columns=K + ["nflId", "frameId", "playDirection", "x", "y", "event"]).merge(p[K], on=K)
    ball = t[t.nflId == 0]
    snap = ball[ball.event.isin(["ball_snap", "autoevent_ballsnap", "snap_direct"])].groupby(K).frameId.min().rename("snap")
    snap = snap.combine_first(ball.groupby(K).frameId.min().rename("snap"))
    ball = ball.merge(snap, on=K)
    ball["k"] = ball.frameId - ball.snap
    end = ball[ball.event.isin(ENDS) & (ball.k > 3)].groupby(K).k.min().rename("end")
    at = ball[ball.k == 0].drop_duplicates(K)[K + ["x", "y"]].rename(columns={"x": "bx", "y": "by"})
    t = t.merge(who, on=K + ["nflId"]).merge(at, on=K).merge(snap, on=K).merge(end, on=K)
    t["k"] = t.frameId - t.snap
    way = np.where(t.playDirection == "left", 1, -1)
    t["deep"], t["wide"] = (t.x - t.bx) * way, (t.y - t.by) * way
    parts.append(t[(t.k >= 0)][K + ["nflId", "role", "k", "deep", "wide", "end"]])
t = pd.concat(parts)
p = p.merge(t[K].drop_duplicates(), on=K)
q = t[t.role == "Q"].drop_duplicates(K + ["k"])
r = t[t.role == "D"].merge(q[K + ["k", "deep", "wide"]].rename(columns={"deep": "qd", "wide": "qw"}), on=K + ["k"])
r["dist"] = np.hypot(r.deep - r.qd, r.wide - r.qw)
line = r[(r.k == 0) & (r.deep > -2.6)][K + ["nflId"]]
live, up = r[r.k < r.end], q[q.k < q.end]
near = live.groupby(K + ["k"]).dist.min().reset_index()
sack = p[p.passResult == "S"]
first = near[(near.k >= 8) & (near.dist < NEAR)].sort_values("k").drop_duplicates(K).merge(p, on=K)
held_on = first.timeToSack - first.k / 10
by = lambda f, r=2: {str(k / 10): round(float(f(k)), r) for k in AT}
out = {
    "source": "NFL Big Data Bowl 2025 player tracking, 2022 weeks 1-9 (rush_timing.py)",
    "what": "straight dropbacks (no play action, screens or designed rollouts), by seconds after the snap",
    "dropbacks": len(p),
    "held": by(lambda k: (up.k == k).sum() / len(p), 3),
    "passer_deep": by(lambda k: up[up.k == k].deep.mean(), 1),
    "line_deep": by(lambda k, z=live.merge(line, on=K + ["nflId"]): z[z.k == k].deep.mean(), 1),
    "nearest_rusher": by(lambda k: near[near.k == k].dist.mean(), 1),
    "sacks": {"share": round(len(sack) / len(p), 3), "median_seconds": round(float(sack.timeToSack.median()), 1), "before_3": round(float((sack.timeToSack < 3).mean()), 2)},
    "within_a_yard_and_a_half": {
        "share": round(len(first) / len(p), 3), "sacked": round(float((first.passResult == "S").mean()), 2),
        "thrown": round(float(first.passResult.isin(["C", "I", "IN"]).mean()), 2), "seconds_until_down": round(float(held_on[first.passResult == "S"].median()), 1),
    },
}
json.dump(out, open(OUT, "w"), indent=1)
print(json.dumps(out, indent=1))
