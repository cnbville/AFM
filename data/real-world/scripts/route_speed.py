"""Real NFL: how fast receivers get down the field and how fast men run, from
player tracking ten times a second.

1. 2022, weeks 1 to 9 (the NFL's Big Data Bowl 2025): every receiver, the men
   on them and the men with the ball.
2. 2023 to 2025 (the NFL's Big Data Bowl 2027), men drafted 2023 to 2025 with
   their tracked combine forty: the speed they run a deep route at beside the
   speed they ran their forty at.

python3 -I route_speed.py <folder> <out.json>
<folder> holds players.csv, plays.csv, player_play.csv and w1.csv.gz ...
w9.csv.gz (the competition's tracking_week_N.csv from the snap on: gameId,
playId, nflId, frameId, frameType, club, playDirection, x, y, s, a, o, dir,
event) and the 2027 files as p_*.parquet. Only the tracking and the league's
own play data are read, except who has whom in man coverage and each man's
part in the coverage, which the competition's files carry from PFF; no number
of PFF's is kept.
"""
import json
import sys

import numpy as np
import pandas as pd

SRC, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2]
K = ["gameId", "playId"]
N = K + ["nflId"]
STEPS = list(range(0, 36, 5))
cols = N + ["frame", "ft", "club", "way", "x", "y", "s", "a", "o", "d", "ev"]
plays = pd.read_csv(SRC + "plays.csv", low_memory=False, usecols=K + ["possessionTeam", "isDropback", "timeToThrow", "passLength", "yardsGained", "playNullifiedByPenalty", "passResult"])
plays = plays[plays.playNullifiedByPenalty != "Y"]
runs = pd.read_csv(SRC + "player_play.csv", low_memory=False, usecols=N + ["wasRunningRoute", "routeRan", "wasTargettedReceiver", "inMotionAtBallSnap", "hadRushAttempt", "hadPassReception", "pff_defensiveCoverageAssignment", "pff_primaryDefensiveCoverageMatchupNflId"]).rename(columns={"pff_defensiveCoverageAssignment": "job", "pff_primaryDefensiveCoverageMatchupNflId": "his"})
pos = pd.read_csv(SRC + "players.csv", usecols=["nflId", "position"])
ROUTES = {"go": "GO", "post": "POST", "corner": "CORNER", "in": "IN", "out": "OUT", "hitch": "HITCH", "cross": "CROSS"}
men, tops, near = [], [], []
for w in range(1, 10):
    t = pd.read_csv(f"{SRC}w{w}.csv.gz", header=None, names=cols).merge(plays, on=K)
    left = t.way == "left"
    t.loc[left, "x"], t.loc[left, "y"] = 120 - t.x[left], 53.3 - t.y[left]
    t = t.merge(t[t.ft == "SNAP"].drop_duplicates(K)[K + ["frame"]].rename(columns={"frame": "f0"}), on=K)
    t["k"] = t.frame - t.f0
    t = t[t.k >= 0]
    ball = t[(t.club == "football") & (t.k == 0)].drop_duplicates(K)[K + ["x"]].rename(columns={"x": "los"})
    t = t[t.club != "football"].merge(ball, on=K).merge(runs, on=N).merge(pos, on="nflId")
    t["depth"] = t.x - t.los
    t["off"] = t.club == t.possessionTeam
    back = t.position.isin(["CB", "FS", "SS"])
    p = t[(t.isDropback == True) & t.timeToThrow.between(1.5, 4.5) & t.k.isin(STEPS) & (t.k / 10 <= t.timeToThrow)]
    r = p[p.off & (p.wasRunningRoute == 1) & (p.position == "WR") & (p.inMotionAtBallSnap != True)]
    keep = N + ["k", "depth", "s"]
    for name, real in ROUTES.items():
        men.append(r[r.routeRan == real][keep].assign(group=name))
    d = p[~p.off]
    men.append(d[(d.job == "MAN") & (d.position == "CB")][keep].assign(group="man corner"))
    men.append(d[d.job.isin(["3L", "3R", "4OL", "4OR"]) & (d.position == "CB")][keep].assign(group="deep corner"))
    men.append(d[d.job.isin(["3M", "2L", "2R", "4IL", "4IR", "DF"]) & d.position.isin(["FS", "SS"])][keep].assign(group="deep safety"))
    # Free or pressed at the snap: how far off the nearest defender stands.
    z = t[t.k == 0]
    m = r[(r.routeRan == "GO") & (r.k == 0)][N + ["x", "y"]].merge(z[~z.off][K + ["x", "y"]], on=K, suffixes=("", "_d"))
    m["far"] = np.hypot(m.x - m.x_d, m.y - m.y_d)
    m = m.sort_values("far").drop_duplicates(N)
    near.append(r[r.routeRan == "GO"][keep].merge(m.assign(off_him=m.x_d - m.x)[N + ["off_him", "far"]], on=N))
    # Top speeds.
    def top(name, q):
        v = q.groupby(N).s.max()
        tops.append(pd.DataFrame({"group": name, "s": v.values}))
    run = (t.hadRushAttempt == 1) & (t.isDropback != True)
    top("runner, 10 to 19 yards", t[run & t.yardsGained.between(10, 19)])
    top("runner, 20 to 39 yards", t[run & t.yardsGained.between(20, 39)])
    top("runner, 40 yards or more", t[run & (t.yardsGained >= 40)])
    top("back chasing a run of 20 or more", t[(t.isDropback != True) & ~t.off & back & (t.yardsGained >= 20)])
    top("catch and run of 25 or more", t[(t.hadPassReception == 1) & (t.yardsGained >= 25) & (t.passLength < 15)])
    deep = t[(t.isDropback == True) & (t.passLength >= 20) & t.passResult.isin(["C", "I", "IN"])]
    end = deep[deep.ev.isin(["pass_arrived", "pass_outcome_caught", "pass_outcome_incomplete", "pass_outcome_interception", "pass_outcome_touchdown"])].groupby(K).k.min().rename("end").reset_index()
    deep = deep.merge(end, on=K)
    deep = deep[deep.k <= deep.end]
    tgt = deep[deep.off & (deep.wasTargettedReceiver == 1) & (deep.position == "WR")]
    top("receiver under a ball of 20 or more", tgt)
    his = deep[(deep.job == "MAN") & (deep.position == "CB")].merge(tgt.drop_duplicates(N)[N].rename(columns={"nflId": "his"}), on=K + ["his"])
    top("corner on him in man", his)
    print(w, flush=True)


def group(q):
    g = q.groupby("k")
    f = lambda c, p: [round(float(x), 2) for x in g[c].quantile(p).reindex(STEPS)]
    return {"men": int((q.k == 0).sum()), "depth": f("depth", 0.5), "depth_p90": f("depth", 0.9), "speed": f("s", 0.5), "speed_p90": f("s", 0.9)}


men, tops, near = pd.concat(men), pd.concat(tops), pd.concat(near)
res = {
    "source": "NFL Big Data Bowl 2025 player tracking, 2022 weeks 1-9, and Big Data Bowl 2027 tracking, 2023-2025 (route_speed.py)",
    "what": "yards past the line and yards a second at 0, 0.5 ... 3.5 seconds after the snap, until the throw (1.5 to 4.5 seconds): the middle man and the top tenth; receivers in motion at the snap left out",
    "from_the_snap": {k: group(q) for k, q in men.groupby("group")},
    "go_by_cushion": {
        "pressed, under 2.5 yards off": group(near[(near.off_him < 2.5) & (near.far < 4)]),
        "2.5 to 5 yards off": group(near[near.off_him.between(2.5, 5)]),
        "5 to 8 yards off": group(near[near.off_him.between(5, 8)]),
        "8 yards off or more": group(near[near.off_him >= 8]),
    },
    "top_speed": {k: [round(float(q.s.median()), 2), round(float(q.s.quantile(0.9)), 2), len(q)] for k, q in tops.groupby("group")},
}

# The drafted men: a forty's own speed curve and what they run in a game.
P = ["game_id", "play_id", "nfl_id"]
comb = pd.read_parquet(SRC + "p_combine_results.parquet")[["nfl_id", "combine_position", "forty"]]
c = pd.read_parquet(SRC + "p_combine_tracking.parquet")
c = c[(c.drill_type == "FORTY_YARD_DASH") & (c.entity_type == "PLAYER")].groupby(["nfl_id", "event_id"]).s.max().groupby("nfl_id").max().rename("best").reset_index().merge(comb, on="nfl_id")
c = c[(c.best > 8) & (c.best < 12.5)]
pp = pd.read_parquet(SRC + "p_player_play.parquet", columns=P + ["route_ran", "in_motion_at_ball_snap"])
pp = pp[pp.route_ran.isin(["GO", "POST", "CORNER"]) & (pp.in_motion_at_ball_snap != True)]
reg = pd.read_parquet(SRC + "p_games.parquet")
reg = set(reg[reg.season_type != "PRE"].game_id)
got = []
for y in (2023, 2024, 2025):
    t = pd.read_parquet(f"{SRC}p_game_tracking_{y}.parquet", columns=P + ["time", "s", "event"])
    t = t[t.game_id.isin(reg)].merge(pp, on=P)
    t["time"] = pd.to_datetime(t.time)
    ev = t.event.astype(object)
    for e, n in (("ball_snap", "t0"), ("pass_forward", "tf")):
        t = t.merge(t[(ev == e).fillna(False).values][P + ["time"]].drop_duplicates(P).rename(columns={"time": n}), on=P)
        ev = t.event.astype(object)
    t["k"] = ((t.time - t.t0).dt.total_seconds() * 10).round().astype(int)
    got.append(t[t.k.isin([20, 25, 30]) & (t.time <= t.tf)][P + ["k", "s"]])
g = pd.concat(got).merge(comb, on="nfl_id")
g = g[(g.combine_position == "WR") & g.forty.notna()]
res["forty_and_game"] = {
    "what": "wide receivers drafted 2023-2025: their best tracked forty's top speed, and the speed on go, post and corner routes 2.0, 2.5 and 3.0 seconds after the snap",
    "forty_top_speed": [round(float(c[c.combine_position == "WR"].best.median()), 2), int((c.combine_position == "WR").sum())],
}
for k in (20, 25, 30):
    m = g[g.k == k].groupby("nfl_id").agg(s=("s", "mean"), n=("s", "size"), f=("forty", "first"))
    m = m[m.n >= 20]
    b, cov = np.polyfit(m.f, m.s, 1, w=np.sqrt(m.n), cov=True)
    res["forty_and_game"][f"{k / 10}"] = {"men": len(m), "routes": int(m.n.sum()), "mean": round(float(np.average(m.s, weights=m.n)), 2), "a_tenth_of_forty_slower": round(float(b[0]) / 10, 3), "give_or_take": round(float(cov[0, 0] ** 0.5) / 10, 3)}

# Round the catch: the man thrown to and the nearest defender, as the ball
# leaves and as it gets there, by yards in the air (0 and more).
plays = pd.read_csv(SRC + "plays.csv", usecols=["gameId", "playId", "defensiveTeam", "passResult", "passLength", "playNullifiedByPenalty"])
thrown = pd.read_csv(SRC + "player_play.csv", usecols=["gameId", "playId", "nflId", "wasTargettedReceiver", "yardageGainedAfterTheCatch"])
thrown = thrown[thrown.wasTargettedReceiver == 1].merge(plays, on=["gameId", "playId"])
thrown = thrown[thrown.passResult.isin(["C", "I", "IN"]) & (thrown.playNullifiedByPenalty == "N") & (thrown.passLength >= 0)]
E = ["pass_forward", "pass_arrived", "pass_outcome_caught"]
got = []
for w in range(1, 10):
    d = pd.read_csv(f"{SRC}w{w}.csv.gz", header=None, usecols=[0, 1, 2, 3, 5, 7, 8, 9, 13], names=["gameId", "playId", "nflId", "frame", "type", "club", "dir", "x", "y", "s", "a", "o", "d", "ev"])
    d = d[d.ev.isin(E)]
    him = d.merge(thrown, on=["gameId", "playId", "nflId"])
    him = him[~((him.ev == E[2]) & (him.passResult != "C")) & ~((him.ev == E[1]) & (him.passResult == "C"))]
    m = him.merge(d[["gameId", "playId", "ev", "club", "x", "y", "s"]], left_on=["gameId", "playId", "ev", "defensiveTeam"], right_on=["gameId", "playId", "ev", "club"], suffixes=("", "_d"))
    m["near"] = np.hypot(m.x - m.x_d, m.y - m.y_d)
    m = m.sort_values("near").groupby(["gameId", "playId", "ev"]).agg(near=("near", "first"), near_s=("s_d", "first"), within=("near", lambda q: (q < 5).sum()), s=("s", "first"), yac=("yardageGainedAfterTheCatch", "first"), air=("passLength", "first"), res=("passResult", "first"), n=("frame", "first")).reset_index()
    got.append(m)
m = pd.concat(got)
m["band"] = pd.cut(m.air, [-1, 9, 19, 90], labels=["0 to 9", "10 to 19", "20 and more"])
f = lambda q, c: round(float(q[c].mean()), 2)
res["round_the_catch"] = {"what": "means by yards in the air: room to the nearest defender as the ball leaves and as it gets there, all throws; then caught balls: his room, his speed, the nearest defender's, defenders within 5 yards, yards after the catch"}
for b, q in m.groupby("band", observed=True):
    out, there, c = q[q.ev == E[0]], q[q.ev != E[0]], q[q.ev == E[2]]
    res["round_the_catch"][b] = {"throws": len(out), "room_at_throw": f(out, "near"), "room_there": f(there, "near"), "caught_room": f(c, "near"), "his_speed": f(c, "s"), "nearest_speed": f(c, "near_s"), "within_5": f(c, "within"), "yac": f(c, "yac")}
json.dump(res, open(OUT, "w"), indent=1)
