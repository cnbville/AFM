"""The box a defense plans for one opponent before kickoff, real NFL and the
match engine on one read (section 12, "set the box for each opponent",
2026-12-23).

Real: the nflverse files `run_answers.py` reads (play-by-play with
participation, regular seasons 2022-2025). Engine: the rows `match_check`
writes with AFM_GASH=file.csv.

Each snap's box, defensive backs and two-high shell is read against its
situation (down by distance by receivers by field by run or pass, and score
by the half's last two minutes), the defense's team season and the offense's
team season. What is left of it, averaged over a team game, is that game's
plan; snap noise is taken out by splitting each game's snaps in two
(alternate snaps) and keeping only what both halves share.

- game: the true spread of a game's plan past both teams, in men (two-high:
  share of dropbacks).
- both: how far the two defenses of one game share it. A charter's own count
  shows here: from 2023 nflverse's participation (and its box) comes from
  FTN's charters, game by game, and both defenses' boxes in a game move
  together (0.5 to 0.7). In 2022 the box came from Next Gen Stats' tracking
  and the two defenses share nothing (0.08), as the backs on the field (a
  head count) don't in any year. So the box's real game plan is 2022's.
- corr: how a game's box, backs and shells move together.
- offense: how far the box an offense faces spreads past the situation and
  the defense, and how it follows the offense's pass rate over the situation
  (points), its EPA a run and its EPA a dropback, all three in one fit.
- so_far: `run_answers.py`'s fit by season.
Real only, beside: the same defense's next game, a rematch in the same
season, and matchup strengths crossed (each team's EPA run and pass for and
against), none of which carries the plan.

Usage: python3 -I box_plan.py real DIR > box_plan.json
       python3 -I box_plan.py rows FILE.csv
Development checks only, never in-game tuning.
"""
import json, os, sys
import numpy as np
import pandas as pd
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import run_answers as ra

code = lambda v: pd.factorize(v)[0]
SCORE = [-16.5, -8.5, -3.5, -0.5, 0.5, 3.5, 8.5, 16.5]


def demean(v, groups, it=15):
    v = v.to_numpy(float).copy()
    for _ in range(it):
        for k in groups:
            v -= (np.bincount(k, v) / np.maximum(np.bincount(k), 1))[k]
    return v


def prep(d):
    d = d[d.wr.notna() & (d.yl > 10)].copy().reset_index(drop=True)
    d["off"], d["de"] = d.off.astype(str), d.de.astype(str)
    late = ((d.hl < 120) & d.q.isin([2, 4])).astype(int)
    d["cell"] = code(d.down.clip(upper=4).astype(int) * 10000 + np.digitize(d.togo, [1.5, 3.5, 6.5, 9.5]) * 1000
                     + d.wr.clip(1, 4).astype(int) * 100 + np.digitize(d.yl, [20.5]) * 10 + d.run)
    d["sc"] = code(np.digitize(d.sd, SCORE) * 10 + late)
    return d


def games(d):
    """Each team game's plan in each answer, split in two halves of its snaps."""
    out = {}
    for y, sub in (("box", d.down <= 2), ("db", d.down <= 2), ("two", d.run == 0)):
        s = d[sub & d[y].notna()].copy()
        s["r"] = demean(s[y], [code(s.cell), code(s.sc), code(s.de), code(s.off)])
        s["h"] = s.groupby(["g", "de"]).cumcount() % 2
        out[y] = s.groupby(["g", "de", "off", "h"]).r.mean().unstack().dropna()
    return out


def cov2(a, b):
    """What two split games share: the true covariance of their plans."""
    return (np.cov(a[0], b[1])[0, 1] + np.cov(a[1], b[0])[0, 1]) / 2


def read(raw):
    d = prep(raw)
    G = games(d)
    out = {}
    for y, m in G.items():
        sd = np.sqrt(max(cov2(m, m), 0.0))
        both = m.mean(axis=1).groupby(level="g").apply(list)
        both = np.array([x for x in both if len(x) == 2])
        out[y] = {"game": round(float(sd), 3), "both": round(float(np.corrcoef(both[:, 0], both[:, 1])[0, 1]), 3),
                  "games": int(len(m))}
    def cc(a, b):
        j = G[a].join(G[b], lsuffix="a", rsuffix="b", how="inner")
        x, y = j[["0a", "1a"]].set_axis([0, 1], axis=1), j[["0b", "1b"]].set_axis([0, 1], axis=1)
        return round(float(cov2(x, y) / np.sqrt(cov2(x, x) * cov2(y, y))), 2)
    out["corr"] = {"box_backs": cc("box", "db"), "box_two_high": cc("box", "two"), "backs_two_high": cc("db", "two")}
    # The offense's own spread and what it follows.
    d["pass"] = 1 - d.run
    d["sit"] = code(d.down.clip(upper=4).astype(int) * 1000 + np.digitize(d.togo, [1.5, 3.5, 6.5, 9.5]) * 100
                    + np.digitize(d.yl, [20.5]) * 10 + d.sc * 10000)
    d["poe"] = d["pass"] - d.groupby("sit")["pass"].transform("mean")
    e = d[(d.down <= 2) & d.box.notna()].copy()
    e["r"] = demean(e.box, [code(e.cell), code(e.sc), code(e.de)])
    o = e.groupby("off").agg(r=("r", "mean"), n=("r", "size"))
    o["poe"] = d.groupby("off").poe.mean() * 100
    o["run_epa"] = d[d.run == 1].groupby("off").epa.mean()
    o["pass_epa"] = d[d.run == 0].groupby("off").epa.mean()
    cs = ["poe", "run_epa", "pass_epa"]
    X = np.column_stack([np.ones(len(o))] + [o[c] - o[c].mean() for c in cs])
    w, *_ = np.linalg.lstsq(X, o.r.to_numpy(), rcond=None)
    res = o.r - X @ w
    se = np.sqrt(np.diag(np.linalg.inv(X.T @ X)) * res.var() * len(o) / (len(o) - 4))
    out["offense"] = {"offenses": int(len(o)),
                      "spread": round(float(np.sqrt(max(o.r.var() - e.r.var() / o.n.mean(), 0.0))), 3),
                      **{c: [round(float(a), 4), round(float(b), 4), round(float(o[c].std()), 3)]
                         for c, a, b in zip(cs, w[1:], se[1:])}}
    x = ra.so_far(raw.sort_values(["g"], kind="stable").reset_index(drop=True))
    early = x[x.down <= 2]
    out["so_far"] = {"box": ra.fit(early, "box")["so_far"], "backs": ra.fit(early, "db")["so_far"],
                     "two_high": ra.fit(x[x.run == 0], "two")["so_far"]}
    return out, G


def beside(d, G):
    """Real only: what the plan is not."""
    box = G["box"].mean(axis=1).rename("r").reset_index()
    wk = d.drop_duplicates("g").set_index("g")[["season"]]
    box = box.join(wk, on="g")
    week = d.groupby("g").play_id.min().rank()  # game order within the files
    box["order"] = box.g.map(week)
    box = box.sort_values("order")
    nxt = box.groupby("de").r.shift(-1)
    pair = box.groupby(["de", "off", "season"]).r.apply(list)
    pair = np.array([x[:2] for x in pair if len(x) >= 2])
    full = prep(d)
    st = lambda key, run: full[full.run == run].groupby(key).epa.mean()
    for c, k, run in (("o_run", "off", 1), ("o_pass", "off", 0), ("d_run", "de", 1), ("d_pass", "de", 0)):
        v = box[k[0:3] if k == "off" else "de"].map(st(k, run))
        box[c] = (v - v.mean()) / v.std()
    X = np.column_stack([np.ones(len(box)), box.o_run * box.d_run, box.o_pass * box.d_pass,
                         box.o_run * box.d_pass, box.o_pass * box.d_run])
    w, *_ = np.linalg.lstsq(X, box.r.to_numpy(), rcond=None)
    res = box.r.to_numpy() - X @ w
    return {"next_game_same_defense": round(float(box.r.corr(nxt)), 3),
            "rematch_same_season": [round(float(np.corrcoef(pair[:, 0], pair[:, 1])[0, 1]), 3), int(len(pair))],
            "matchup_strengths_crossed_r2": round(float(1 - res.var() / box.r.var()), 4)}


if __name__ == "__main__":
    mode, path = sys.argv[1], sys.argv[2]
    if mode == "real":
        d = ra.real(path)
        res = {"source": "nflverse play-by-play and participation, regular seasons 2022-2025 (designed runs and dropbacks)",
               "note": "how each number is made is in scripts/box_plan.py; the box's real game plan is 2022's (tracking)"}
        for ys in ((2022,), (2023,), (2024,), (2025,)):
            r, G = read(d[d.season.isin(ys)])
            if ys == (2022,):
                r["beside"] = beside(d[d.season == 2022].reset_index(drop=True), G)
            res[str(ys[0])] = r
        r, _ = read(d)
        res["2022-2025"] = {"offense": r["offense"]}
        print(json.dumps(res, indent=1))
    else:
        r, _ = read(pd.read_csv(path))
        print(json.dumps(r, indent=1))
