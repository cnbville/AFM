"""Real NFL: how long a throw is in the air, how near the defender is when it
comes down, and where a flat route is caught.

2022, weeks 1 to 9 (the NFL's Big Data Bowl 2025, player tracking ten times a
second) with nflverse's play-by-play and FTN's charting of the same throws.
Throwaways, spikes and passes with nobody targeted are out.

1. Flight: seconds from the ball leaving the hand (`pass_forward`) until it
   gets there (`pass_arrived`), by how far it was thrown along the ground.
2. Near: the nearest defender to the receiver as it gets there, how many
   throws come down with one that near, and how many of them are caught,
   broken up and picked.
3. Flat routes: how deep they are caught.
4. The first moments after a catch that was no screen, by how near he is:
   yards gained in the first half second and how fast he runs while he is up.

python3 -I ball_flight.py <tracking folder> <nflverse folder> <out.json>
<tracking folder> holds plays.csv, player_play.csv and w1.parquet ...
w9.parquet (the competition's tracking_week_N, from the snap on: gameId,
playId, nflId (the ball 0), frameId, club, playDirection, x, y, event);
<nflverse folder> pbp_2022.parquet and ftn_2022.parquet. None of PFF's columns
are read.
"""
import json
import sys

import numpy as np
import pandas as pd

TRACK, BOOK, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2].rstrip("/") + "/", sys.argv[3]
K = ["gameId", "playId"]
DIST = [0, 5, 10, 15, 20, 25, 30, 35, 40, 50, 60]
NEAR = [0, 0.75, 1.5, 2.25, 3, 4, 6, 99]

book = pd.read_parquet(BOOK + "pbp_2022.parquet", columns=["game_id", "old_game_id", "play_id", "air_yards", "complete_pass", "interception", "pass_defense_1_player_id", "yards_after_catch", "yardline_100"])
ftn = pd.read_parquet(BOOK + "ftn_2022.parquet").rename(columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
book = book.merge(ftn[["game_id", "play_id", "is_throw_away", "is_screen_pass"]], on=["game_id", "play_id"], how="left")
book["gameId"], book["playId"] = book.old_game_id.astype("int64"), book.play_id.astype(int)
book = book[(book.is_throw_away != True) & book.air_yards.notna()]  # noqa: E712
plays = pd.read_csv(TRACK + "plays.csv", low_memory=False, usecols=K + ["possessionTeam", "qbSpike"])
plays = plays[plays.qbSpike != True]  # noqa: E712
men = pd.read_csv(TRACK + "player_play.csv", low_memory=False, usecols=K + ["nflId", "wasTargettedReceiver", "routeRan"])
him = men[men.wasTargettedReceiver == 1].drop_duplicates(K).rename(columns={"nflId": "him"})[K + ["him", "routeRan"]]
throws = book.merge(plays, on=K).merge(him, on=K)

rows, after = [], []
for week in range(1, 10):
    t = pd.read_parquet(f"{TRACK}w{week}.parquet", columns=K + ["nflId", "frameId", "club", "playDirection", "x", "y", "event"])
    t = t.drop_duplicates(K + ["nflId", "frameId"]).merge(throws[K + ["him", "possessionTeam"]], on=K)
    left = t.playDirection == "left"
    t.loc[left, "x"] = 120 - t.x[left]
    ball = t[t.nflId == 0].dropna(subset=["event"])
    at = lambda names: ball[ball.event.isin(names)].groupby(K).frameId.min()
    z = pd.concat([at(["pass_forward", "autoevent_passforward"]).rename("left_hand"), at(["pass_arrived"]).rename("there"),
                   at(["pass_outcome_caught", "pass_outcome_touchdown"]).rename("caught"),
                   at(["tackle", "out_of_bounds", "touchdown", "qb_slide", "fumble", "pass_outcome_touchdown"]).rename("down")], axis=1)
    z["there"] = z.there.fillna(at(["pass_outcome_caught", "pass_outcome_incomplete", "pass_outcome_interception", "pass_outcome_touchdown", "pass_tipped"]))
    z = z.dropna(subset=["left_hand", "there"]).reset_index()
    t = t.merge(z, on=K)
    r = t[t.nflId == t.him][K + ["frameId", "x", "y"]].rename(columns={"x": "rx", "y": "ry"})
    d = t[(t.club != t.possessionTeam) & (t.nflId != 0)].merge(r, on=K + ["frameId"])
    d["near"] = np.hypot(d.x - d.rx, d.y - d.ry)
    near = d.groupby(K + ["frameId"]).near.min().rename("near").reset_index()
    from_ = t[(t.nflId == 0) & (t.frameId == t.left_hand)][K + ["x", "y"]].rename(columns={"x": "qx", "y": "qy"})
    to = t[(t.nflId == t.him) & (t.frameId == t.there)][K + ["x", "y", "left_hand", "there"]].merge(near.rename(columns={"frameId": "there"}), on=K + ["there"])
    m = to.merge(from_, on=K)
    m["dist"], m["flight"] = np.hypot(m.x - m.qx, m.y - m.qy), (m.there - m.left_hand) / 10
    rows.append(m[K + ["dist", "flight", "near"]])
    c = t[(t.nflId == t.him) & t.caught.notna() & t.down.notna()].copy()
    c["k"] = c.frameId - c.caught
    c = c[(c.k >= 0) & (c.k <= 10) & (c.frameId <= c.down)]
    s = c[c.k == 0][K + ["x", "caught"]].rename(columns={"x": "x0"}).merge(near.rename(columns={"frameId": "caught"}), on=K + ["caught"])
    c = c.merge(s[K + ["x0", "near"]], on=K).sort_values(K + ["k"])
    c["gain"] = c.x - c.x0
    c["pace"] = np.hypot(c.groupby(K).x.diff(), c.groupby(K).y.diff()) * 10
    after.append(c[K + ["k", "near", "gain", "pace"]])
q = pd.concat(rows).merge(throws, on=K)
a = pd.concat(after).merge(throws[K + ["air_yards", "is_screen_pass", "yardline_100"]], on=K)
a = a[(a.is_screen_pass != True) & (a.air_yards >= 0) & (a.air_yards < 20) & (a.yardline_100 > 25)]  # noqa: E712
share = lambda s: round(float(s.astype(float).mean()), 3)
band = lambda lo, hi: f"{lo:g}-{hi:g}" if hi < 90 else f"{lo:g}+"
flat = q[(q.routeRan == "FLAT") & (q.is_screen_pass != True)]  # noqa: E712
out = {
    "source": "NFL Big Data Bowl 2025 player tracking, 2022 weeks 1-9, with nflverse play-by-play and FTN charting (ball_flight.py)",
    "what": "throws at a receiver, throwaways and spikes out. flight: seconds from the hand to the receiver by yards thrown along the ground; near: yards from the receiver to the nearest defender as the ball gets there; after: catches of 0 to 19 air yards that were no screen",
    "throws": len(q),
    "flight": {},
    "near": {},
    "flat": {"throws": len(flat), "air_yards": round(float(flat.air_yards.mean()), 1), "past_5": share(flat.air_yards > 5), "caught": share(flat.complete_pass)},
    "after": {},
}
for lo, hi in zip(DIST, DIST[1:]):
    g = q[(q.dist >= lo) & (q.dist < hi)]
    out["flight"][band(lo, hi)] = {"throws": len(g), "seconds": round(float(g.flight.mean()), 2)}
for lo, hi in zip(NEAR, NEAR[1:]):
    g = q[(q.near >= lo) & (q.near < hi)]
    broken = g.pass_defense_1_player_id.notna() & (g.interception == 0) & (g.complete_pass == 0)
    out["near"][band(lo, hi)] = {"share": round(len(g) / len(q), 3), "caught": share(g.complete_pass), "broken_up": share(broken), "picked": share(g.interception)}
for lo, hi in ((0, 1.5), (1.5, 3), (3, 5), (5, 99)):
    g = a[(a.near >= lo) & (a.near < hi)]
    n = g[g.k == 0].shape[0]
    out["after"][band(lo, hi)] = {
        "catches": n, "up_at_half_a_second": round(g[g.k == 5].shape[0] / n, 2),
        "gain_at_half_a_second": round(float(g[g.k == 5].gain.mean()), 1),
        "pace": [round(float(g[g.k == k].pace.mean()), 1) for k in (1, 3, 5, 10)],
    }
json.dump(out, open(OUT, "w"), indent=1)
print(json.dumps(out, indent=1))
