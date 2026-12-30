"""What a real NFL passer who avoids sacks is worth, and what he pays for it
(the Pocket Presence lane, docs/match-engine.md, "Pocket Presence pays").

nflverse 2023-2025 regular seasons, joined as qb_pressure.py joins them. Every
passer season of 250+ charted dropbacks is split into its odd and its even
weeks. His sacks a pressure in one half set against anything in the other half
share no play, so no luck: the covariance over the two halves' covariance of
sacks a pressure is what the thing really moves when the passer's true sack
rate a pressure moves by one (an instrument's slope), read both ways round and
averaged. Given for one real step (the true spread between passers), with a
bootstrap over passer seasons. "less" is a better sack avoider.

Usage: python3 -I sack_avoiders.py [DIR] [OUT]; DIR defaults to
/tmp/qb-pressure/nflverse, OUT to ../sack_avoiders.json.
A check for the engine, never in-game tuning.
"""
import json
import os
import subprocess
import sys

import numpy as np
import pandas as pd

D = sys.argv[1] if len(sys.argv) > 1 else "/tmp/qb-pressure/nflverse"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.normpath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "sack_avoiders.json"))
os.makedirs(D, exist_ok=True)
BASE = "https://github.com/nflverse/nflverse-data/releases/download"


def fetch(tag, name):
    path = os.path.join(D, name)
    if not os.path.exists(path) or os.path.getsize(path) < 1000:
        subprocess.run(["curl", "-sSL", "--fail", "-o", path, f"{BASE}/{tag}/{name}"], check=True)
    return path


cols = ["game_id", "play_id", "week", "season", "season_type", "qb_dropback", "qb_spike", "sack", "qb_scramble",
        "pass_attempt", "complete_pass", "interception", "epa", "passer_player_id", "rusher_player_id", "air_yards",
        "two_point_attempt"]
fr = []
for y in (2023, 2024, 2025):
    d = pd.read_csv(fetch("pbp", f"play_by_play_{y}.csv.gz"), usecols=cols, low_memory=False)
    d = d[(d.season_type == "REG") & (d.qb_dropback == 1) & (d.qb_spike != 1)
          & (d.two_point_attempt.fillna(0) == 0) & d.epa.notna()]
    p = pd.read_csv(fetch("pbp_participation", f"pbp_participation_{y}.csv"),
                    usecols=["nflverse_game_id", "play_id", "was_pressure", "time_to_throw"], low_memory=False)
    f = pd.read_csv(fetch("ftn_charting", f"ftn_charting_{y}.csv"),
                    usecols=["nflverse_game_id", "nflverse_play_id", "is_qb_out_of_pocket", "is_throw_away"])
    d = d.merge(p, left_on=["game_id", "play_id"], right_on=["nflverse_game_id", "play_id"], how="inner")
    d = d.merge(f, left_on=["game_id", "play_id"], right_on=["nflverse_game_id", "nflverse_play_id"], how="left")
    fr.append(d[d.was_pressure.notna()])
d = pd.concat(fr, ignore_index=True)
tf = lambda s: s.astype(str).str.upper().eq("TRUE")
d["press"] = tf(d.was_pressure) | (d.sack == 1)
d["oop"] = tf(d.is_qb_out_of_pocket).astype(float)
d["ta"] = tf(d.is_throw_away).astype(float)
d["scr"] = (d.qb_scramble == 1).astype(float)
d["sk"] = d.sack.astype(float)
d["throw"] = (d.pass_attempt == 1) & (d.sack == 0)
d["qb"] = d.passer_player_id.fillna(d.rusher_player_id)
n = d.groupby(["season", "qb"]).size()
keep = n[n >= 250].index
d = d.set_index(["season", "qb"]).loc[keep].reset_index()
d["key"] = d.season.astype(str) + d.qb
d["half"] = d.week.astype(int) % 2
P, C, T = d.press, ~d.press, d.throw
reads = {
    "sacked, of pressured dropbacks": (P, "sk"),
    "pressured, of dropbacks": (P | C, "pr"),
    "sacked, of dropbacks": (P | C, "sk"),
    "scrambles, of pressured dropbacks": (P, "scr"),
    "thrown away, of pressured dropbacks": (P, "ta"),
    "out of the pocket, of pressured dropbacks": (P, "oop"),
    "out of the pocket, of clean dropbacks": (C, "oop"),
    "completed under pressure, throws not thrown away": (P & T & (d.ta == 0), "complete_pass"),
    "picked under pressure, of throws": (P & T, "interception"),
    "seconds to throw": (T, "time_to_throw"),
    "seconds to throw under pressure": (P & T, "time_to_throw"),
    "air yards": (T, "air_yards"),
    "expected points a pressured dropback": (P, "epa"),
    "expected points a pressured dropback, not sacked": (P & (d.sk == 0), "epa"),
    "expected points a clean dropback": (C, "epa"),
    "expected points a dropback": (P | C, "epa"),
}
d["pr"] = d.press.astype(float)
H = {}
for k, (z, v) in reads.items():
    H[k] = d[z].groupby(["key", "half"])[v].mean().unstack()
keys = sorted(d.key.unique())
A = {k: h.reindex(keys).to_numpy() for k, h in H.items()}
S = A["sacked, of pressured dropbacks"]
cov = lambda a, b: np.mean((a - a.mean()) * (b - b.mean()))


def slopes(ix):
    s = S[ix]
    base = cov(s[:, 0], s[:, 1])
    out = {}
    for k, y in A.items():
        y = y[ix]
        out[k] = 0.5 * (cov(s[:, 0], y[:, 1]) + cov(s[:, 1], y[:, 0])) / base
    return base, out


base, sl = slopes(np.arange(len(keys)))
step = np.sqrt(base)
rng = np.random.default_rng(1)
bs = []
for _ in range(3000):
    b, x = slopes(rng.integers(0, len(keys), len(keys)))
    if b > 0.25 * base:
        bs.append({k: v * np.sqrt(b) for k, v in x.items()})
bs = pd.DataFrame(bs)
games = d.groupby("key").game_id.nunique()
drop = (d.groupby("key").size() / games).mean()
out = {"source": "nflverse-data releases: play by play, participation (Next Gen Stats), FTN charting",
       "made_by": "data/real-world/scripts/sack_avoiders.py",
       "use": "the Pocket Presence lane: a check, never in-game tuning",
       "seasons": "2023-2025 regular seasons, passer seasons of 250+ charted dropbacks, odd weeks against even",
       "passer_seasons": len(keys), "dropbacks_a_game": round(float(drop), 2),
       "step": round(float(step), 4),
       "a_step_fewer_sacks_a_pressure": {
           k: {"mean": round(float(np.nanmean(A[k])), 4), "moves": round(float(-sl[k] * step), 4),
               "low": round(float(-bs[k].quantile(0.975)), 4), "high": round(float(-bs[k].quantile(0.025)), 4)}
           for k in reads}}
json.dump(out, open(OUT, "w"), indent=1)
print("step", step, "n", len(keys), "dropbacks a game", drop)
for k, v in out["a_step_fewer_sacks_a_pressure"].items():
    print(f"{k:52s} mean {v['mean']:8.3f}  moves {v['moves']:+.4f} [{v['low']:+.4f}, {v['high']:+.4f}]")
