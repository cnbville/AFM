"""How real offenses and defenses play a one-score game's last five minutes
by what a field goal does and where the ball is, for the late-game calls
(`last_drive.csv`, read by `game/tables.rs`).

A side tied or down one or two wins with a field goal, down three ties with
one, down four to eight needs a touchdown. The pass rate tables hold the
down, the distance, the score and the clock, never the spot, so near midfield
and at the 15 they said the same. Three things are counted here:

- `pass`: the lean on the odds of a dropback (sacks and scrambles in,
  kneels and spikes out, first to third down) over the pass rate table's
  own rate for the snap, by level, need, time left and spot. NFL and FBS.
- `defense`: how often a defense with a timeout calls one after a play that
  leaves the clock running, by the offense's need, the time left and the
  spot of the next snap. NFL.
- `kneel`: the share of all snaps on first to third down that are kneels
  when a field goal wins (it centers the ball and keeps the clock), by
  whether the defense has a timeout left, the time left and the spot. NFL.

Each table is one fit: the log odds at the spots in KNOTS, straight lines
between them, with a penalty that pulls each cell to its neighbors in spot,
time, need and level by how few snaps it has.

NFL: nflverse play-by-play 2016-2025 (release "pbp", saved as
nfl_YEAR.csv.gz). FBS against FBS: cfbfastR 2018-2025 (sportsdataverse-data
release "cfbfastR_cfb_pbp", saved as cfb_YEAR.parquet).

Usage: python3 -I last_drive.py DATA_DIR REAL_WORLD_DIR (needs pandas,
numpy and pyarrow; writes REAL_WORLD_DIR/last_drive.csv)
"""

import sys
from pathlib import Path

import numpy as np
import pandas as pd

SRC, OUT = Path(sys.argv[1]), Path(sys.argv[2])
KNOTS = np.array([5.0, 15.0, 25.0, 34.0, 42.0, 53.0, 75.0])
# The time bands' lower bounds in seconds; the last starts at 0.
PASS_TIMES = [180, 120, 80, 40, 0]
CLOCK_TIMES = [120, 80, 45, 20, 0]


def nfl():
    cols = ["game_id", "play_id", "qtr", "quarter_seconds_remaining", "posteam", "down", "ydstogo", "yardline_100",
            "score_differential", "play_type", "sack", "qb_scramble", "qb_kneel", "qb_spike", "out_of_bounds",
            "touchdown", "penalty", "timeout", "timeout_team", "fumble_lost", "interception", "incomplete_pass",
            "two_point_attempt", "defteam_timeouts_remaining"]
    out = []
    for y in range(2016, 2026):
        d = pd.read_csv(SRC / f"nfl_{y}.csv.gz", usecols=cols, low_memory=False)
        out.append(d[(d.qtr == 4) & (d.quarter_seconds_remaining <= 300)])
    d = pd.concat(out).sort_values(["game_id", "play_id"]).reset_index(drop=True)
    d = d.rename(columns={"quarter_seconds_remaining": "clock", "ydstogo": "togo", "yardline_100": "yl",
                          "score_differential": "lead"})
    return d[d.two_point_attempt != 1]


def fbs():
    out = []
    for y in range(2018, 2026):
        d = pd.read_parquet(SRC / f"cfb_{y}.parquet", columns=[
            "game_id", "period", "clock_minutes", "clock_seconds", "play_type", "down", "distance", "yards_to_goal",
            "pos_score_diff_start", "home_team_division", "away_team_division", "play_text"])
        d["clock"] = d.clock_minutes * 60 + d.clock_seconds
        out.append(d[(d.home_team_division == "fbs") & (d.away_team_division == "fbs") & (d.period == 4)
                     & (d.clock <= 300)])
    d = pd.concat(out, ignore_index=True)
    p = d.play_type.fillna("")
    run, dropback = p.str.contains("Rush"), p.str.contains("Pass|Sack|Interception")
    knee = d.play_text.str.contains("kneel|knee", case=False, na=False)
    d = d[(run | dropback) & ~knee]
    return pd.DataFrame({"clock": d.clock, "down": d.down, "togo": d.distance, "yl": d.yards_to_goal,
                         "lead": d.pos_score_diff_start, "y": dropback[d.index].astype(float)})


def table_rate(name):
    """The engine's own reading of a pass rate table (`tables::cell_pass_rate`)."""
    t = pd.read_csv(OUT / name)
    cells = {(r.down, r.togo, r.score, r.time): r.rate for r in t.itertuples()}

    def rate(down, togo, lead, clock):
        togo = max(round(togo), 1)
        b = next((k for k in (1, 3, 6, 10) if togo <= k), 15)
        s = 0 if lead == 0 else (-1 if lead >= -7 else -8)
        first = ["two_minute"] if clock <= 120 else ["late", "q4"]
        for ss in (s, 0):
            for tm in first + ["normal"]:
                if (int(down), b, ss, tm) in cells:
                    return cells[(int(down), b, ss, tm)]
        return 0.58
    return rate


def need(lead):
    """0 tied, 1 down one or two, 2 down three, 3 down four to eight."""
    return np.select([lead == 0, lead >= -2, lead == -3], [0, 1, 2], 3)


def band(clock, times):
    return np.select([clock > t for t in times[:-1]], list(range(len(times) - 1)), len(times) - 1)


def fit(y, offset, cells, shape, spot, links):
    """Log odds by cell and knot: penalized maximum likelihood (Newton).
    `cells` are integer arrays for each dimension of `shape`; `links` the
    pull between neighbors along each of them, and along the knots last."""
    k = len(KNOTS)
    n = int(np.prod(shape)) * k
    at = np.ravel_multi_index(cells, shape) * k
    pos = np.interp(spot, KNOTS, np.arange(k))
    lo = np.minimum(pos.astype(int), k - 2)
    f = pos - lo
    x = np.zeros((len(y), n))
    x[np.arange(len(y)), at + lo] = 1 - f
    x[np.arange(len(y)), at + lo + 1] = f
    full = tuple(shape) + (k,)
    idx = np.arange(n).reshape(full)
    pen = np.eye(n) * 0.05
    for axis, pull in enumerate(links):
        a = np.take(idx, range(full[axis] - 1), axis).ravel()
        b = np.take(idx, range(1, full[axis]), axis).ravel()
        for i, j in zip(a, b):
            pen[i, i] += pull
            pen[j, j] += pull
            pen[i, j] -= pull
            pen[j, i] -= pull
    w = np.zeros(n)
    for _ in range(100):
        p = 1 / (1 + np.exp(-(offset + x @ w)))
        g = x.T @ (y - p) - pen @ w
        h = (x * (p * (1 - p))[:, None]).T @ x + pen
        step = np.linalg.solve(h, g).clip(-1, 1)
        w += step
        if np.abs(step).max() < 1e-6:
            break
    return w.reshape(full), (x.sum(0)).reshape(full)


rows = []
N, C = nfl(), fbs()

# The pass lean.
n = N[N.play_type.isin(["run", "pass"]) & (N.qb_kneel != 1) & (N.qb_spike != 1)]
n = pd.DataFrame({"clock": n.clock, "down": n.down, "togo": n.togo, "yl": n.yl, "lead": n["lead"],
                  "y": ((n.play_type == "pass") | (n.qb_scramble == 1) | (n.sack == 1)).astype(float)})
parts = []
for lv, (d, name) in enumerate([(n, "nfl_pass_rate.csv"), (C, "college_pass_rate.csv")]):
    d = d[d.down.between(1, 3) & d["lead"].between(-8, 0) & d.yl.between(1, 99)].dropna().copy()
    r = table_rate(name)
    p = np.clip([r(*t) for t in zip(d.down, d.togo, d["lead"], d.clock)], 0.01, 0.99)
    d["off"], d["lv"] = np.log(p / (1 - p)), lv
    parts.append(d)
d = pd.concat(parts)
w, m = fit(d.y.values, d.off.values, (d.lv.values, need(d["lead"].values), band(d.clock.values, PASS_TIMES)),
           (2, 4, len(PASS_TIMES)), d.yl.values, (1.0, 0.5, 1.0, 1.0))
for (lv, nd, t, k), v in np.ndenumerate(w):
    rows.append(("pass", ["nfl", "fbs"][lv], nd, t, k, v, m[lv, nd, t, k]))

# The defense's timeouts: after a play in bounds, to the same side's next snap.
a = N.reset_index(drop=True)
snaps = {"run", "pass", "punt", "field_goal", "qb_kneel", "qb_spike"}
live = (a.play_type.isin(["run", "pass", "qb_kneel"]) & (a.qb_spike != 1) & (a.out_of_bounds != 1) & (a.touchdown != 1)
        & (a.penalty != 1) & (a.fumble_lost != 1) & (a.interception != 1) & (a.incomplete_pass != 1)
        & (a.defteam_timeouts_remaining > 0) & a["lead"].between(-3, 0)).values
got = []
for i in np.flatnonzero(live):
    called, j = False, i + 1
    while j < len(a) and a.game_id[j] == a.game_id[i] and a.play_type[j] not in snaps:
        called |= a.timeout[j] == 1 and a.timeout_team[j] != a.posteam[i]
        j += 1
    if j < len(a) and a.game_id[j] == a.game_id[i] and a.posteam[j] == a.posteam[i] and a.clock[i] <= 180:
        got.append((a["lead"][i], a.clock[i], a.yl[j], float(called)))
t = pd.DataFrame(got, columns=["lead", "clock", "yl", "y"])
w, m = fit(t.y.values, np.zeros(len(t)), (need(t["lead"].values), band(t.clock.values, CLOCK_TIMES)),
           (3, len(CLOCK_TIMES)), t.yl.values, (0.3, 0.5, 0.3))
for (nd, tm, k), v in np.ndenumerate(w):
    rows.append(("defense", "nfl", nd, tm, k, v, m[nd, tm, k]))

# The kneel that centers the ball, when a field goal wins.
s = N[N.play_type.isin(["run", "pass", "qb_kneel"]) & (N.qb_spike != 1) & N.down.between(1, 3)
      & N["lead"].between(-2, 0) & (N.clock <= 120) & (N.yl <= 40)]
w, m = fit((s.play_type == "qb_kneel").astype(float).values, np.full(len(s), -3.0),
           ((s.defteam_timeouts_remaining > 0).astype(int).values, band(s.clock.values, CLOCK_TIMES)),
           (2, len(CLOCK_TIMES)), s.yl.values, (0.2, 0.5, 0.2))
for (h, tm, k), v in np.ndenumerate(w):
    rows.append(("kneel", "nfl", h, tm, k, v - 3.0, m[h, tm, k]))

with open(OUT / "last_drive.csv", "w") as f:
    f.write("table,level,need,time,spot,logit,n\n")
    for r in rows:
        f.write(f"{r[0]},{r[1]},{r[2]},{r[3]},{r[4]},{r[5]:.3f},{r[6]:.0f}\n")
print("snaps", len(d), "clock plays", len(t), "kneel snaps", len(s), "rows", len(rows))
