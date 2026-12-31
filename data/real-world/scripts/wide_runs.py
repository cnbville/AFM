"""Real NFL: how jet sweeps and tosses run, tenth by tenth from the snap.

2022, weeks 1 to 9 (the NFL's Big Data Bowl 2025 tracking, ten times a
second). A jet sweep is a wide receiver's or tight end's designed run by a man
moving at 3 yards a second or more at the snap. A toss is a back's designed
run whose ball leaves the quarterback and is more than 1.7 yards from both men
for two tenths or more.

python3 -I wide_runs.py <folder> <out.json>
<folder> as for carry_speed.py. No number of PFF's is read.
"""
import json
import os
import sys

import numpy as np
import pandas as pd

SRC, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2]
K, N = ["gameId", "playId"], ["gameId", "playId", "nflId"]
STEPS = list(range(0, 45, 3))
plays = pd.read_csv(SRC + "plays.csv", low_memory=False, usecols=K + ["isDropback", "playNullifiedByPenalty"])
plays = plays[(plays.playNullifiedByPenalty != "Y") & (plays.isDropback != True)]
men = pd.read_csv(SRC + "player_play.csv", low_memory=False, usecols=N + ["hadRushAttempt", "rushingYards"])
pos = pd.read_csv(SRC + "players.csv", usecols=["nflId", "position"])
runs = men[men.hadRushAttempt == 1].merge(pos, on="nflId").merge(plays[K], on=K)
passers = set(pos[pos.position == "QB"].nflId)
rows, weeks = [], []
for w in range(1, 10):
    if not os.path.exists(f"{SRC}w{w}.parquet"):
        continue
    weeks.append(w)
    t = pd.read_parquet(f"{SRC}w{w}.parquet")
    t["nflId"] = pd.to_numeric(t.nflId, errors="coerce")
    t = t.merge(t[t.frameType == "SNAP"].drop_duplicates(K)[K + ["frameId"]].rename(columns={"frameId": "f0"}), on=K)
    t["k"] = t.frameId - t.f0
    t = t[(t.k >= 0) & (t.k < 45)]
    ball = t[t.club == "football"][K + ["k", "x", "y"]].rename(columns={"x": "bx", "y": "by"})
    qb = t[t.nflId.isin(passers)][K + ["k", "x", "y"]].rename(columns={"x": "qx", "y": "qy"})
    m = t.merge(runs, on=N).merge(ball, on=K + ["k"]).merge(qb, on=K + ["k"])
    m = m.merge(m[m.k == 0][N + ["bx", "by", "s"]].rename(columns={"bx": "lx", "by": "ly", "s": "s0"}), on=N)
    m["behind"] = np.where(m.playDirection == "left", m.x - m.lx, m.lx - m.x)
    m["out"] = (m.y - m.ly).abs()
    m["from_qb"], m["from_him"] = np.hypot(m.bx - m.qx, m.by - m.qy), np.hypot(m.bx - m.x, m.by - m.y)
    rows.append(m)
m = pd.concat(rows)


def read(keys, got):
    """One kind of run: its yards, when and where he got the ball, and his way."""
    a = m.merge(keys, on=N)
    y = a[a.k == 0].rushingYards
    g = got.merge(m, on=N + ["k"])
    way = a[a.k.isin(STEPS)].groupby("k")
    line = lambda c, q: [round(float(v), 2) for v in way[c].quantile(q)]
    return {
        "runs": int(len(y)), "yards": round(float(y.mean()), 2), "middle": float(y.median()),
        "none_or_less": round(float((y <= 0).mean()), 3), "of_20": round(float((y >= 20).mean()), 3),
        "got_it": {"tenths": float(g.k.median()), "speed": round(float(g.s.median()), 2), "behind": round(float(g.behind.median()), 2), "out": round(float(g.out.median()), 2)},
        "speed": line("s", 0.5), "speed_p90": line("s", 0.9), "behind": line("behind", 0.5), "out": line("out", 0.5),
    }


jet = m[(m.k == 0) & (m.s0 > 3) & m.position.isin(["WR", "TE"])][N]
hand = m[m.event == "handoff"].merge(jet, on=N).groupby(N).k.min().reset_index()
back = m[m.position.isin(["RB", "FB"])]
loose = back[(back.k > 5) & (back.k < 22) & (back.from_qb > 1.7) & (back.from_him > 1.7)].groupby(N).agg(n=("k", "size"), k0=("k", "min")).reset_index()
first = back[(back.from_qb < 1) & (back.k < 14)].groupby(N).k.min().rename("held").reset_index()
loose = loose.merge(first, on=N)
loose = loose[(loose.k0 > loose.held) & (loose.n >= 2)]
caught = back.merge(loose[N + ["k0"]], on=N)
caught = caught[(caught.k > caught.k0) & (caught.from_him < 1.2)].groupby(N).k.min().reset_index()
out = {
    "source": f"NFL Big Data Bowl 2025 tracking, 2022 weeks {', '.join(map(str, weeks))}",
    "made_by": "data/real-world/scripts/wide_runs.py",
    "tenths": STEPS,
    "jet sweep": read(jet, hand),
    "toss": read(loose[N], caught),
}
with open(OUT, "w") as f:
    json.dump(out, f, indent=1)
    f.write("\n")
