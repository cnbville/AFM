"""When real NFL sides kneel out a half they aren't winning (match rules gap 1).

Before halftime at any score, and tied at the end of regulation: how often a
side in its own half kneels by the down, the time left and whether the kneels
run the half out against the downs left and the defense's timeouts; how early
a side starts (the line behind `Game::kneel_time` in `game/flow.rs`); and
whether a kneel ever handed the ball over.

Source: nflverse play-by-play, play_by_play_YYYY.parquet
(https://github.com/nflverse/nflverse-data/releases/tag/pbp).
Usage: python3 -I kneel_half.py <folder with the parquet files> (prints only)
"""

import glob
import sys

import numpy as np
import pandas as pd

COLS = [
    "game_id", "qtr", "down", "yardline_100", "half_seconds_remaining", "score_differential",
    "posteam", "defteam_timeouts_remaining", "play_type", "desc",
]


def runs_out(left, downs, stops, last=6.0):
    """`Game::kneels_out` for a side that isn't ahead: a second a kneel, 38 s
    to the next snap unless a timeout stops it, the last down a deep ball."""
    for k in range(1, downs + 1):
        left -= last if k == downs else 1.0
        if left <= 0:
            return True
        if k == downs:
            return False
        if stops > 0:
            stops -= 1
        else:
            left -= 38.0
        if left <= 0:
            return True
    return False


def logit(x, y):
    b = np.zeros(x.shape[1])
    for _ in range(50):
        p = 1 / (1 + np.exp(-x @ b))
        w = p * (1 - p) + 1e-9
        b += np.linalg.solve((x.T * w) @ x, x.T @ (y - p))
    return b


d = pd.concat([pd.read_parquet(f, columns=COLS) for f in sorted(glob.glob(sys.argv[1] + "/*.parquet"))])
d = d.reset_index(drop=True)
d["next_row"] = d.groupby("game_id").desc.shift(-1)
s = d[d.play_type.isin(["run", "pass", "qb_kneel", "qb_spike", "punt", "field_goal"]) & d.down.notna()].copy()
for c in ("posteam", "qtr"):
    s["next_" + c] = s.groupby("game_id")[c].shift(-1)
s["t"] = s.half_seconds_remaining
s["kneel"] = s.play_type == "qb_kneel"
s = s[(s.t <= 45) & ((s.qtr == 2) | (s.qtr == 4) & (s.score_differential == 0))]
s["out"] = [runs_out(t, 5 - int(k), int(o)) for t, k, o in zip(s.t, s.down, s.defteam_timeouts_remaining.fillna(0))]
k = s[s.kneel]
back = k[(k.next_qtr == k.qtr) & (k.next_posteam != k.posteam)]
print(f"{d.game_id.nunique()} games; kneels with 45 s or less {len(k)}, that handed the ball over {len(back)}")
q2 = k[(k.qtr == 2) & (k.t > 3) & (k.defteam_timeouts_remaining > 0)]
stopped = q2.next_row.str.contains("Timeout", na=False).sum()
print(f"second-quarter kneels over 3 s with a timeout in hand {len(q2)}, the defense stopped the clock after {stopped}")
own = s[s.yardline_100 >= 50]
for name, x in (("second quarter", own[own.qtr == 2]), ("tied at the end", own[own.qtr == 4])):
    print(f"\n{name}, own half: the share that knelt")
    b = pd.cut(x.t, [-1, 6, 10, 20, 30, 45])
    print(x.groupby(["out", "down", b], observed=True).kneel.agg(["mean", "size"]).round(2).unstack().to_string())
first = own[(own.down == 1) & own.out]


def design(x):
    return np.c_[np.ones(len(x)), x.t, x.yardline_100 - 75]


a, tied = first[first.qtr == 2], first[first.qtr == 4]
b = logit(design(a), a.kneel.to_numpy(float))
print(f"\nfirst down before halftime, {len(a)} snaps: half kneel with {-b[0] / b[1]:.1f} s left at their own 25,")
print(f"{-b[2] / b[1]:.2f} s sooner a yard farther back, spread {1.7 / -b[1]:.1f} s")
p = 1 / (1 + np.exp(-design(tied) @ b))
print(f"tied at the end of regulation: {tied.kneel.sum()} of {len(tied)} knelt, {p.sum():.0f} by that line")
