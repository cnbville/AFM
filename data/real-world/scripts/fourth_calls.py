#!/usr/bin/env python3
"""How often real coaches go for it on fourth down, by the exact spot and by
the score and the clock (fourth downs by score and clock, 2026-12-23).

    python3 -I fourth_calls.py NFL_DIR CFB_DIR OUT.csv

NFL_DIR holds nflverse's `play_by_play_YEAR.parquet` (or `pbp_YEAR.parquet`)
and CFB_DIR sportsdataverse's `cfb_YEAR.parquet` (cfbfastR play by play,
release `espn_cfb_pbp`/`cfbfastR_cfb_pbp`), 2021-2025. Needs pandas, pyarrow,
scipy and scikit-learn. Regular-season fourth downs (19,128 NFL, 57,547 FBS
against FBS) that ended in a run, a pass, a punt or a field goal; fakes,
kneels and spikes left out.

One ridge logistic fit over both levels, each level free to differ from the
shared shape, so a rare spot in the NFL (down one score on its own 30 with
1:30 left) borrows from college and from the minutes beside it. Its log odds
split in two, and the file holds both:

- `spot`: a = yards to go (nine steps: 1, 2, 3, 4, 5, 6-7, 8-10, 11-15, 16
  and more), b = yards to the goal (thirteen zones, by their far edge).
- `clock`: a = the offense's lead (ten steps), b = the time (twelve), near =
  1 from 38 yards or closer, long = 1 past five yards to go.
- `timeout`: the log odds a timeout of its own about 1.5, for a side down one
  score in the last 5:00.

The rate is 1 / (1 + e^-(spot + clock)).
"""
import glob
import os
import sys

import numpy as np
import pandas as pd
from scipy import sparse
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import log_loss
from sklearn.model_selection import KFold

LEAD = [-17, -12, -9, -4, -1, 0, 3, 8, 16]
ZONE = [4, 10, 20, 27, 32, 35, 38, 42, 50, 60, 70, 85]
TOGO = [1, 2, 3, 4, 5, 7, 10, 15]
NG, NZ, NS, NT = 9, 13, 10, 12
RIDGE = 0.7
FAKES = "fake|Punt formation|Field Goal formation"
PUNTS = {"Punt", "Blocked Punt", "Punt Return Touchdown", "Blocked Punt Touchdown", "Punt Team Fumble Recovery"}
KICKS = {"Field Goal Good", "Field Goal Missed", "Blocked Field Goal", "Blocked Field Goal Touchdown",
         "Missed Field Goal Return", "Missed Field Goal Return Touchdown"}
PLAYS = {"Rush", "Rushing Touchdown", "Pass Reception", "Pass Incompletion", "Passing Touchdown", "Sack",
         "Interception Return", "Interception Return Touchdown", "Pass Completion", "Pass Interception Return",
         "Fumble Recovery (Own)", "Fumble Recovery (Opponent)", "Fumble Return Touchdown", "Safety", "Interception"}


def one(folder, *names):
    for n in names:
        f = glob.glob(os.path.join(folder, n))
        if f:
            return f[0]
    raise SystemExit(f"{names} not in {folder}")


def nfl(folder):
    out = []
    for y in range(2021, 2026):
        d = pd.read_parquet(one(folder, f"play_by_play_{y}.parquet", f"pbp_{y}.parquet"), columns=[
            "season_type", "qtr", "down", "ydstogo", "yardline_100", "score_differential",
            "quarter_seconds_remaining", "posteam_timeouts_remaining", "play_type", "qb_kneel", "qb_spike", "desc"])
        d = d[(d.season_type == "REG") & (d.down == 4) & d.play_type.isin(["run", "pass", "punt", "field_goal"])
              & (d.qb_kneel != 1) & (d.qb_spike != 1)]
        out.append(pd.DataFrame(dict(
            q=d.qtr, qs=d.quarter_seconds_remaining, togo=d.ydstogo, yl=d.yardline_100, lead=d.score_differential,
            to=d.posteam_timeouts_remaining, kind=d.play_type.map({"punt": "P", "field_goal": "F"}).fillna("G"),
            desc=d.desc)))
    return pd.concat(out)


def fbs(folder):
    out = []
    for y in range(2021, 2026):
        d = pd.read_parquet(one(folder, f"cfb_{y}.parquet", f"play_by_play_{y}.parquet"), columns=[
            "season_type", "home_team_division", "away_team_division", "period", "clock_minutes", "clock_seconds",
            "down", "distance", "yards_to_goal", "pos_score_diff_start", "pos_team_timeouts_rem_before",
            "play_type", "play_text"])
        d = d[(d.season_type == "regular") & (d.home_team_division == "fbs") & (d.away_team_division == "fbs")
              & (d.down == 4)]
        kind = np.where(d.play_type.isin(PUNTS), "P", np.where(d.play_type.isin(KICKS), "F",
                        np.where(d.play_type.isin(PLAYS), "G", "X")))
        text = d.play_text.fillna("").str.lower()
        o = pd.DataFrame(dict(
            q=d.period, qs=d.clock_minutes * 60 + d.clock_seconds, togo=d.distance, yl=d.yards_to_goal,
            lead=d.pos_score_diff_start, to=d.pos_team_timeouts_rem_before, kind=kind, desc=d.play_text))
        bad = (o.kind == "X") | text.str.contains("kneel|spike") | (o.kind == "G") & text.str.contains("punt")
        out.append(o[~bad].dropna(subset=["q", "qs", "togo", "yl", "lead"]))
    return pd.concat(out)


def bins(d):
    d = d[(d.q <= 4) & d.yl.between(1, 99)]
    d = d[~((d.kind == "G") & d.desc.fillna("").str.contains(FAKES, case=False))].copy()
    s = d.qs
    d["g"] = np.digitize(d.togo.clip(1, 99), TOGO, right=True)
    d["z"] = np.digitize(d.yl, ZONE, right=True)
    d["s"] = np.digitize(d.lead, LEAD, right=True)
    d["t"] = np.select([d.q == 1, (d.q == 2) & (s > 120), (d.q == 2) & (s > 40), d.q == 2, d.q == 3,
                        s > 600, s > 420, s > 300, s > 210, s > 120, s > 60], range(11), 11)
    d["near"] = (d.yl <= 38).astype(int)
    d["long"] = (d.togo > 5).astype(int)
    d["to"] = d.to.clip(0, 3).fillna(2)
    d["go"] = (d.kind == "G").astype(int)
    return d


def hot(cols, sizes, w=1.0):
    k = np.ravel_multi_index([np.asarray(c) for c in cols], sizes)
    return sparse.csr_matrix((np.full(len(k), w), (np.arange(len(k)), k)), shape=(len(k), int(np.prod(sizes))))


def spot_part(lev, g, z):
    return sparse.hstack([hot([g], [NG]), hot([lev, g], [2, NG]), hot([z], [NZ]), hot([lev, z], [2, NZ]),
                          hot([lev, g, z], [2, NG, NZ], 0.7), hot([g, z], [NG, NZ], 0.7)]).tocsr()


def clock_part(lev, s, t, near, long):
    f = [hot([t], [NT]), hot([s, t], [NS, NT]), hot([lev, s, t], [2, NS, NT], 0.45),
         hot([near, s, t], [2, NS, NT], 0.8), hot([long, s, t], [2, NS, NT], 0.8),
         hot([long, near, s, t], [2, 2, NS, NT], 0.5), hot([lev, near, s, t], [2, 2, NS, NT], 0.35),
         hot([lev, long, s, t], [2, 2, NS, NT], 0.35)]
    # The fourth quarter's minutes share their neighbours' steps.
    for on in (np.ones(len(t)), np.asarray(long) == 1):
        for c in range(6, NT):
            step = ((np.asarray(t) >= c) & (on == 1)).astype(float)
            f.append(sparse.csr_matrix(step[:, None]).multiply(hot([near, s], [2, NS])))
    return sparse.hstack([sparse.csr_matrix(x) for x in f]).tocsr()


def main():
    levels = [bins(nfl(sys.argv[1])), bins(fbs(sys.argv[2]))]
    d = pd.concat(levels)
    lev = np.r_[np.zeros(len(levels[0]), int), np.ones(len(levels[1]), int)]
    own = np.where((d.t >= 8) & d.s.isin([3, 4]), d.to - 1.5, 0.0)
    a, b = spot_part(lev, d.g, d.z), clock_part(lev, d.s, d.t, d.near, d.long)
    x = sparse.hstack([a, b, sparse.csr_matrix(own[:, None])]).tocsr()
    y = d.go.values
    fit = lambda x, y: LogisticRegression(C=RIDGE, max_iter=2000, solver="liblinear").fit(x, y)
    if "check" in sys.argv:
        p = np.zeros(len(y))
        for tr, te in KFold(5, shuffle=True, random_state=1).split(x):
            p[te] = fit(x[tr], y[tr]).predict_proba(x[te])[:, 1]
        print("held out log loss", [round(float(log_loss(y[lev == k], p[lev == k])), 4) for k in (0, 1)])
    m = fit(x, y)
    w = m.coef_[0]
    na, nb = a.shape[1], b.shape[1]
    out = []
    for k, name in enumerate(["nfl", "fbs"]):
        g, z = (v.ravel() for v in np.meshgrid(range(NG), range(NZ), indexing="ij"))
        lo = m.intercept_[0] + spot_part(np.full(len(g), k), g, z) @ w[:na]
        out += [(name, "spot", i, j, 0, 0, v) for i, j, v in zip(g, z, lo)]
        s, t, n, l = (v.ravel() for v in np.meshgrid(range(NS), range(NT), [0, 1], [0, 1], indexing="ij"))
        lo = clock_part(np.full(len(s), k), s, t, n, l) @ w[na:na + nb]
        out += [(name, "clock", *r) for r in zip(s, t, n, l, lo)]
        out.append((name, "timeout", 0, 0, 0, 0, w[-1]))
        print(name, "fourth downs", int((lev == k).sum()), "go", round(float(y[lev == k].mean()), 4),
              "fitted", round(float(m.predict_proba(x[lev == k])[:, 1].mean()), 4))
    pd.DataFrame(out, columns=["level", "part", "a", "b", "near", "long", "logit"]).round(3).to_csv(
        sys.argv[3], index=False)


if __name__ == "__main__":
    main()
