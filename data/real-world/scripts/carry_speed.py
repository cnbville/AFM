"""Real NFL: how fast men run with the ball and to the man with it, yard by
yard, and how much of his forty a man reaches in a game.

1. 2022, weeks 1 to 9 (the NFL's Big Data Bowl 2025 tracking, ten times a
   second): backs' runs, catches, and the defense on plays of 20 yards or more.
2. 2023 to 2025 (the NFL's Big Data Bowl 2027): men drafted 2023 to 2025 with
   a tracked combine forty and 300 plays or more.

python3 -I carry_speed.py <folder> <out.json>
<folder> holds players.csv, plays.csv, player_play.csv and w1.parquet ...
w9.parquet (the competition's tracking_week_N.csv from the snap on, with its
own column names; a missing week is left out), and the 2027 files as
p_*.parquet. No number of PFF's is read.
"""
import json
import os
import sys

import numpy as np
import pandas as pd

SRC, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2]
K, N = ["gameId", "playId"], ["gameId", "playId", "nflId"]
YARDS = [0, 2, 5, 7, 10, 15, 20, 30, 40, 50]
plays = pd.read_csv(SRC + "plays.csv", low_memory=False, usecols=K + ["possessionTeam", "isDropback", "yardsGained", "playNullifiedByPenalty"])
plays = plays[plays.playNullifiedByPenalty != "Y"]
had = pd.read_csv(SRC + "player_play.csv", low_memory=False, usecols=N + ["hadRushAttempt", "hadPassReception"])
pos = pd.read_csv(SRC + "players.csv", usecols=["nflId", "position"])
END = ["tackle", "out_of_bounds", "touchdown", "fumble", "qb_slide"]
carry, chase, pick, weeks = [], [], [], []
for w in range(1, 10):
    if not os.path.exists(f"{SRC}w{w}.parquet"):
        continue
    weeks.append(w)
    t = pd.read_parquet(f"{SRC}w{w}.parquet").merge(plays, on=K)
    t["nflId"] = pd.to_numeric(t.nflId, errors="coerce")
    left = t.playDirection == "left"
    t.loc[left, "x"], t.loc[left, "y"] = 120 - t.x[left], 53.3 - t.y[left]
    snap = t[(t.frameType == "SNAP") & (t.club == "football")].drop_duplicates(K)[K + ["frameId", "x"]].rename(columns={"frameId": "f0", "x": "los"})
    t = t.merge(snap, on=K)
    t["k"] = t.frameId - t.f0
    t = t.merge(t[t.event.isin(END)].groupby(K).k.min().rename("end").reset_index(), on=K, how="left")
    t = t[(t.k >= 0) & (t.k <= t.end.fillna(9999))]
    p = t.merge(had, on=N).merge(pos, on="nflId")
    runs = p[(p.hadRushAttempt == 1) & (p.isDropback != True)].assign(kind="run")
    got = t[t.event == "pass_outcome_caught"].groupby(K).k.min().rename("got").reset_index()
    got = p[p.hadPassReception == 1].merge(got, on=K)
    got = got[got.k >= got.got].assign(kind="catch")
    c = pd.concat([runs, got])[N + ["k", "x", "y", "s", "los", "kind", "yardsGained", "position"]]
    c["d"] = c.x - c.los
    carry.append(c)
    d = t[(t.club != t.possessionTeam) & (t.club != "football")][N + ["k", "x", "y", "s"]].merge(pos, on="nflId")
    m = d.merge(c[c.yardsGained >= 20][K + ["k", "x", "y", "d"]], on=K + ["k"], suffixes=("", "_c"))
    m["off"], m["ahead"] = np.hypot(m.x - m.x_c, m.y - m.y_c), m.x - m.x_c
    chase.append(m[m.off < 15][["position", "off", "ahead", "d", "s"]])
    # How much faster he is half a second later, while the play still runs.
    late = t[N + ["k", "s"]].assign(k=t.k - 5)
    both = d.merge(c[K + ["k", "x", "y", "d", "kind"]], on=K + ["k"], suffixes=("", "_c")).merge(late, on=N + ["k"], suffixes=("", "_late"))
    both = both[both.d > 1]
    both["off"], both["ahead"] = np.hypot(both.x - both.x_c, both.y - both.y_c), both.x - both.x_c
    near = both.groupby(K + ["k"]).off.min().rename("near").reset_index()
    own = c[c.d > 1].merge(late, on=N + ["k"], suffixes=("", "_late")).merge(near, on=K + ["k"])
    for who, q in (("carrier", own.assign(off=own.near)), ("in front", both[(both.ahead > 1) & both.off.between(3, 20)]), ("behind", both[(both.ahead < -1) & both.off.between(3, 20)])):
        pick.append(pd.DataFrame({"who": who, "kind": q.kind, "off": q.off, "s": q.s, "gain": q.s_late - q.s}))
c, m = pd.concat(carry, ignore_index=True), pd.concat(chase, ignore_index=True)


def crossing(q, base):
    """His speed the first time he is each of YARDS past `base`."""
    out = [q[q.d - base >= y].groupby(N).s.first() for y in YARDS]
    f = lambda p: [round(float(v.quantile(p)), 2) if len(v) >= 10 else None for v in out]
    return {"men": len(out[0]), "at": [len(v) for v in out], "speed": f(0.5), "speed_p90": f(0.9)}


backs = c[(c.kind == "run") & c.position.isin(["RB", "FB"])]
got = c[c.kind == "catch"]
spot = got.groupby(N).d.transform("first")
who = {"backs": ["CB", "FS", "SS", "DB"], "backers": ["ILB", "MLB", "OLB", "LB"]}
m["who"] = np.where(m.position.isin(who["backs"]), "backs", np.where(m.position.isin(["ILB", "MLB", "LB"]), "backers", "linemen"))
bands = pd.cut(m.off, [0, 3, 6, 10, 15], right=False)
going = {}
for g in ["backs", "backers", "linemen"]:
    for name, q in (("in front", m.ahead > 1), ("behind", (m.ahead < -1) & (m.d > 10))):
        v = m[q & (m.who == g)].groupby(bands, observed=False).s
        going[f"{g} {name}"] = {"speed": [round(float(x), 2) for x in v.median()], "speed_p90": [round(float(x), 2) for x in v.quantile(0.9)]}
# How fast they pick up speed: the mean gain over the next half second, by the
# speed he has, for the carrier by how far off the nearest defender is.
pick = pd.concat(pick, ignore_index=True)
SPEEDS, OFF = [3, 5, 6, 7, 8, 9], [0, 2, 3, 5, 8, 60]


def gains(q):
    v = q.groupby(pd.cut(q.s, SPEEDS, right=False), observed=False).gain
    return [round(float(a), 2) if n >= 40 else None for a, n in zip(v.mean(), v.size())]


gain = {}
for kind, name in (("run", "runs"), ("catch", "after a catch")):
    q = pick[pick.kind == kind]
    for a, b in zip(OFF, OFF[1:]):
        gain[f"{name}, the carrier, nearest defender {a} to {b} yards off"] = gains(q[(q.who == "carrier") & (q.off >= a) & (q.off < b)])
    for w in ("in front", "behind"):
        gain[f"{name}, defenders {w}"] = gains(q[q.who == w])
    for a, b in ((3, 5), (5, 8), (8, 12), (12, 20)):
        gain[f"{name}, defenders in front, {a} to {b} yards off"] = gains(q[(q.who == "in front") & (q.off >= a) & (q.off < b)])
# The drafted men: the most of his forty's own top speed a man reaches in a
# game, his best play of all and the middle of his five best.
P = ["game_id", "play_id", "nfl_id"]
comb = pd.read_parquet(SRC + "p_combine_results.parquet")[["nfl_id", "combine_position"]]
t = pd.read_parquet(SRC + "p_combine_tracking.parquet", columns=["nfl_id", "event_id", "entity_type", "drill_type", "s"])
t = t[(t.drill_type == "FORTY_YARD_DASH") & (t.entity_type == "PLAYER")].groupby("nfl_id").s.max().rename("forty_top").reset_index()
comb = t[t.forty_top.between(8, 12.5)].merge(comb, on="nfl_id")
reg = pd.read_parquet(SRC + "p_games.parquet")
reg = set(reg[reg.season_type != "PRE"].game_id)
seen = []
for y in (2023, 2024, 2025):
    t = pd.read_parquet(f"{SRC}p_game_tracking_{y}.parquet", columns=P + ["s"])
    seen.append(t[t.game_id.isin(reg) & (t.s < 12.6)].groupby(P).s.max().reset_index())
t = pd.concat(seen).groupby("nfl_id").s.agg(n="size", best="max", five=lambda v: v.nlargest(5).median()).reset_index().merge(comb, on="nfl_id")
t = t[t.n >= 300]
share = {k: {"men": len(q), "forty_top_speed": round(float(q.forty_top.mean()), 2), "best_play": round(float((q.best / q.forty_top).mean()), 3), "five_best": round(float((q.five / q.forty_top).mean()), 3)} for k, q in t.groupby("combine_position") if len(q) >= 5}
res = {
    "source": f"NFL Big Data Bowl 2025 player tracking, 2022 weeks {', '.join(map(str, weeks))}, and Big Data Bowl 2027 tracking, 2023-2025 (carry_speed.py)",
    "what": "yards a second. with_the_ball: the first time a back on a designed run is each of `yards` past the line, and everybody who caught a ball past his catch, the middle man and the fastest tenth. going_to_him: defenders within 15 yards of the man with the ball on plays of 20 yards or more, under 3, 6, 10 and 15 yards off, in front of him, or behind him once he is 10 yards past the line",
    "yards": YARDS,
    "with_the_ball": {"a back's run": crossing(backs, 0), "a back's run of 20 or more": crossing(backs[backs.yardsGained >= 20], 0), "after a catch": crossing(got, spot)},
    "going_to_him": going,
    "gain_in_half_a_second": {"what": "the mean gain in speed over the next half second, with the ball a yard past the line or more, by the speed he has now, from each of `speeds` to the next; defenders 3 to 20 yards off", "speeds": SPEEDS, **gain},
    "forty_and_game": {"what": "men drafted 2023-2025 with 300 plays or more: the top speed in his tracked forty, and the share of it he reaches on his fastest play and on the middle of his five fastest", **share},
}
json.dump(res, open(OUT, "w"), indent=1)
