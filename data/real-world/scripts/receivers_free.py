"""Real NFL 2022, weeks 1-9: how open receivers are when the ball leaves, how
often a throw is caught by how near the nearest defender is, and how deep the
men in coverage stand from the snap on. Player tracking from the NFL's Big Data
Bowl 2025 (every half second and the frame of the throw). Only the tracking and
the league's own play data are read, no charting company's columns.

python3 -I receivers_free.py <folder with players.csv, plays.csv,
player_play.csv and tw1.csv ... tw9.csv> <out.json>
The tw files are the competition's tracking_week_N.csv cut to its frames 0, 5,
10 ... after the snap and the throw's, columns: gameId, playId, nflId, club,
playDirection, tenths since the snap, x, y, s, o, 1 on the throw's frame.
"""
import json
import sys

import numpy as np
import pandas as pd

src, out = sys.argv[1], sys.argv[2]
KEY = ["gameId", "playId"]
cols = KEY + ["nflId", "club", "dir", "k", "x", "y", "s", "o", "ev"]
t = pd.concat(pd.read_csv(f"{src}/tw{w}.csv", header=None, usecols=range(11), names=cols) for w in range(1, 10))
left = t.dir == "left"
t.loc[left, "x"], t.loc[left, "y"] = 120 - t.x[left], 53.3 - t.y[left]
ball = t[(t.club == "football") & (t.k == 0)][KEY + ["x"]].drop_duplicates(KEY).rename(columns={"x": "los"})
plays = pd.read_csv(f"{src}/plays.csv", usecols=KEY + ["possessionTeam", "isDropback", "playAction", "timeToThrow", "passResult", "passLength", "passTippedAtLine", "qbSpike"])
runs = pd.read_csv(f"{src}/player_play.csv", usecols=KEY + ["nflId", "wasRunningRoute", "wasTargettedReceiver", "wasInitialPassRusher"])
pos = pd.read_csv(f"{src}/players.csv", usecols=["nflId", "position"])
t = t[t.club != "football"].merge(ball, on=KEY).merge(plays, on=KEY)
t["nflId"] = t.nflId.astype(int)
t = t.merge(pos, on="nflId").merge(runs, on=KEY + ["nflId"])
t["x"] -= t.los
t["off"] = t.club == t.possessionTeam

# At the throw: each route's nearest defender.
th = t[(t.ev == 1) & t.isDropback].drop_duplicates(KEY + ["nflId"])
th = th[(th.groupby(KEY).nflId.transform("size") == 22)]
o, d = th[th.off & (th.wasRunningRoute == 1)], th[~th.off]
m = o[KEY + ["nflId", "x", "y"]].merge(d[KEY + ["x", "y"]], on=KEY, suffixes=("", "_d"))
m["d"] = np.hypot(m.x - m.x_d, m.y - m.y_d)
o = o.merge(m.groupby(KEY + ["nflId"]).d.min().reset_index(), on=KEY + ["nflId"])
o = o[o.timeToThrow.between(1.5, 4)]
n = o.groupby(KEY).ngroups


def row(q):
    return {"routes": len(q), "median": round(q.d.median(), 2), "mean": round(q.d.mean(), 2), "under_1": round((q.d < 1).mean(), 4), "over_5": round((q.d > 5).mean(), 4), "over_7": round((q.d > 7).mean(), 4), "over_9": round((q.d > 9).mean(), 4), "over_7_per_100_dropbacks": round(100 * (q.d > 7).sum() / n, 2)}


q = o[o.x >= 3]
res = {
    "source": "NFL Big Data Bowl 2025 player tracking, 2022 weeks 1-9 (receivers_free.py)",
    "at_the_throw": {
        "what": "routes 3 or more yards past the line when the ball leaves, 1.5 to 4 seconds after the snap; yards to the nearest defender",
        "dropbacks": n,
        "all": row(q),
        "targets": row(q[q.wasTargettedReceiver == 1]),
        "by_depth": {f"{a}-{b}": row(q[(q.x >= a) & (q.x < b)]) for a, b in ((3, 8), (8, 15), (15, 25), (25, 70))},
        "play_action": row(q[q.playAction == True]),
        "no_play_action": row(q[q.playAction != True]),
    },
}
c = o[(o.wasTargettedReceiver == 1) & o.passResult.isin(["C", "I", "IN"]) & (o.qbSpike != True) & (o.passTippedAtLine != True)]
res["caught_by_room"] = {
    "what": "throws by air yards and yards to the nearest defender when the ball leaves: throws, share caught, share picked",
    "bands": {
        f"{a}-{b}": {
            f"{e}-{f}": [len(g), round((g.passResult == "C").mean(), 3), round((g.passResult == "IN").mean(), 3)]
            for e, f in ((0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 7), (7, 40))
            for g in [c[(c.passLength >= a) & (c.passLength < b) & (c.d >= e) & (c.d < f)]]
        }
        for a, b in ((-20, 0), (0, 5), (5, 10), (10, 15), (15, 20), (20, 70))
    },
}
# From the snap on: the men in coverage, by group.
g = {"ILB": "LB", "MLB": "LB", "OLB": "LB", "CB": "CB", "FS": "S", "SS": "S"}
v = t[t.isDropback & ~t.off & t.timeToThrow.between(2, 4) & (t.wasInitialPassRusher != 1) & (t.ev != 1) & (t.k % 5 == 0) & (t.k / 10 <= t.timeToThrow)]
v = v.assign(g=v.position.map(g), pa=v.playAction == True)
res["depth_from_the_snap"] = {
    "what": "median yards past the line of the men in coverage at 0, 0.5 ... 3.0 seconds, throws 2 to 4 seconds after the snap",
    **{f"{a}{'_play_action' if p else ''}": [round(float(x), 1) for x in s.groupby("k").x.median().reindex(range(0, 31, 5))] for (a, p), s in v[v.g.notna()].groupby(["g", "pa"])},
}
w = t[t.isDropback & t.off & (t.wasRunningRoute == 1) & t.position.isin(["WR", "TE"]) & t.timeToThrow.between(2, 4) & (t.ev != 1) & (t.k % 5 == 0) & (t.k / 10 <= t.timeToThrow)]
res["receivers_from_the_snap"] = {
    "what": "wide receivers and tight ends on routes: median and 90th percentile yards past the line, and median yards a second, at 0, 0.5 ... 3.0 seconds",
    "median": [round(float(x), 1) for x in w.groupby("k").x.median().reindex(range(0, 31, 5))],
    "p90": [round(float(x), 1) for x in w.groupby("k").x.quantile(0.9).reindex(range(0, 31, 5))],
    "speed": [round(float(x), 1) for x in w.groupby("k").s.median().reindex(range(0, 31, 5))],
}
json.dump(res, open(out, "w"), indent=1)
