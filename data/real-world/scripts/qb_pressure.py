"""Real NFL passers under pressure, for the QB under pressure lane (match_check's
AFM_QBPRESS read-out; docs/match-engine.md, "The passer under pressure").

nflverse 2023-2025 regular seasons: play by play, participation (Next Gen
Stats' was_pressure and time_to_throw) and FTN charting (out of the pocket,
thrown away, interception-worthy, catchable). Every sack counts as a pressured
dropback: 2022's participation file flags no sack as pressured (2023-25 flag
99.9% of them), so 2022 is left out.

1. The league: pressured against clean dropbacks.
2. Passer seasons with 250+ charted dropbacks: each part's true spread (the
   season values' spread less the mean sampling noise, as value_real.py's
   sd_true), points a game a step, and the true correlation between a passer's
   clean and pressured play (the observed covariance over the true spreads;
   the two are drawn on different plays, so their noise is independent), with
   a bootstrap band over passer seasons.
3. Throws from the pocket, hit as he throws or not, by air yards.

Usage: python3 -I qb_pressure.py [DIR] [OUT]; DIR defaults to
/tmp/qb-pressure/nflverse, OUT to ../qb_pressure.json next to this script.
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
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "qb_pressure.json"))
os.makedirs(D, exist_ok=True)
BASE = "https://github.com/nflverse/nflverse-data/releases/download"
YEARS = [2023, 2024, 2025]
MIN = 250


def fetch(tag, name):
    path = os.path.join(D, name)
    if not os.path.exists(path) or os.path.getsize(path) < 1000:
        subprocess.run(["curl", "-sSL", "--fail", "-o", path, f"{BASE}/{tag}/{name}"], check=True)
    return path


def r(x, nd=4):
    return None if x is None or not np.isfinite(x) else round(float(x), nd)


cols = ["game_id", "play_id", "season", "season_type", "qb_dropback", "qb_spike", "sack", "qb_scramble",
        "pass_attempt", "complete_pass", "interception", "qb_hit", "epa", "passer_player_id", "rusher_player_id",
        "air_yards", "yards_gained", "two_point_attempt"]
fr = []
for y in YEARS:
    d = pd.read_csv(fetch("pbp", f"play_by_play_{y}.csv.gz"), usecols=cols, low_memory=False)
    d = d[(d.season_type == "REG") & (d.qb_dropback == 1) & (d.qb_spike != 1) & (d.two_point_attempt.fillna(0) == 0)
          & d.epa.notna()]
    p = pd.read_csv(fetch("pbp_participation", f"pbp_participation_{y}.csv"),
                    usecols=["nflverse_game_id", "play_id", "was_pressure"], low_memory=False)
    f = pd.read_csv(fetch("ftn_charting", f"ftn_charting_{y}.csv"),
                    usecols=["nflverse_game_id", "nflverse_play_id", "is_qb_out_of_pocket", "is_screen_pass",
                             "is_throw_away"])
    d = d.merge(p, left_on=["game_id", "play_id"], right_on=["nflverse_game_id", "play_id"], how="inner")
    d = d.merge(f, left_on=["game_id", "play_id"], right_on=["nflverse_game_id", "nflverse_play_id"], how="left")
    fr.append(d[d.was_pressure.notna()])
d = pd.concat(fr, ignore_index=True)
tf = lambda s: s.astype(str).str.upper().eq("TRUE")
d["press"] = tf(d.was_pressure) | (d.sack == 1)
d["oop"] = tf(d.is_qb_out_of_pocket)
d["ta"] = tf(d.is_throw_away)
d["screen"] = tf(d.is_screen_pass)
d["qb"] = d.passer_player_id.fillna(d.rusher_player_id)
d["throw"] = (d.pass_attempt == 1) & (d.sack == 0)
out = {"source": "nflverse-data releases: play by play, participation (Next Gen Stats' was_pressure), FTN charting",
       "made_by": "data/real-world/scripts/qb_pressure.py",
       "use": "the QB under pressure lane: match_check's AFM_QBPRESS read-out; a check, never in-game tuning",
       "seasons": "2023-2025 regular seasons; every sack counts as pressured (2022's file flags none, so it is left out)"}

# 1. The league
lg = {}
for lab, z in (("pressured", d[d.press]), ("clean", d[~d.press])):
    t = z[z.throw]
    lg[lab] = {"share": r(len(z) / len(d)), "sacked": r(z.sack.mean()), "scrambles": r((z.qb_scramble == 1).mean()),
               "complete": r(t.complete_pass.mean()), "picked": r(t.interception.mean()),
               "yards_an_attempt": r(t.yards_gained.mean(), 3), "thrown_away": r(t.ta.mean()),
               "out_of_pocket": r(z.oop.mean()), "epa": r(z.epa.mean())}
out["league"] = lg

# 2. Passer seasons
n = d.groupby(["season", "qb"]).size()
keep = set(n[n >= MIN].index)
s = d[[k in keep for k in zip(d.season, d.qb)]].copy()
games = s.groupby(["season", "qb"]).game_id.nunique()
P, C = s[s.press], s[~s.press]
P = P.assign(sk=P.sack.astype(float))


def agg(df, val):
    g = df.groupby(["season", "qb"])[val].agg(["mean", "var", "size"])
    return g["mean"], g["var"] / g["size"], g["size"]


parts = {"clean_epa": agg(C, "epa"), "pressured_epa": agg(P, "epa"), "sacked_a_pressure": agg(P, "sk"),
         "pressured_epa_no_sacks": agg(P[P.sack == 0], "epa"), "pressured_throw_epa": agg(P[P.throw], "epa"),
         "clean_throw_epa": agg(C[C.throw], "epa")}
idx = sorted(keep)
M = pd.DataFrame({k: v[0].reindex(idx) for k, v in parts.items()})
N = pd.DataFrame({k: v[1].reindex(idx) for k, v in parts.items()})
S = pd.DataFrame({k: v[2].reindex(idx) for k, v in parts.items()})
sack_cost = -(P[P.sack == 1].epa.mean() - P[P.sack == 0].epa.mean())
true, sea = {}, {}
for k in M.columns:
    v = M[k].dropna()
    var = v.var(ddof=0)
    nz = N[k].reindex(v.index).mean()
    true[k] = np.sqrt(max(var - nz, 0.0))
    a_game = (S[k].reindex(v.index) / games.reindex(v.index)).mean()
    worth = sack_cost if k == "sacked_a_pressure" else 1.0
    sea[k] = {"mean": r(v.mean()), "observed_spread": r(np.sqrt(var)), "noise": r(np.sqrt(nz)),
              "true_spread": r(true[k]), "a_game": r(a_game, 2), "worth_each": r(worth, 3),
              "points_a_game_a_step": r(true[k] * a_game * worth, 3)}


def tcorr(a, b):
    m = M[[a, b]].dropna()
    return np.cov(m[a], m[b], ddof=0)[0, 1] / (true[a] * true[b])


corr = {"clean_with_pressured_epa": r(tcorr("clean_epa", "pressured_epa"), 3),
        "clean_epa_with_sacked_a_pressure": r(tcorr("clean_epa", "sacked_a_pressure"), 3),
        "clean_with_pressured_throw_epa": r(tcorr("clean_throw_epa", "pressured_throw_epa"), 3),
        "sacked_a_pressure_with_pressured_epa_no_sacks": r(tcorr("sacked_a_pressure", "pressured_epa_no_sacks"), 3)}
rng = np.random.default_rng(1)
m = pd.concat([M[["clean_epa", "pressured_epa", "sacked_a_pressure"]],
               N[["clean_epa", "pressured_epa", "sacked_a_pressure"]].add_suffix("_n")], axis=1).dropna()
bs = []
for _ in range(2000):
    z = m.iloc[rng.integers(0, len(m), len(m))]
    tc = np.sqrt(max(z.clean_epa.var(ddof=0) - z.clean_epa_n.mean(), 1e-9))
    tp = np.sqrt(max(z.pressured_epa.var(ddof=0) - z.pressured_epa_n.mean(), 1e-9))
    ts = np.sqrt(max(z.sacked_a_pressure.var(ddof=0) - z.sacked_a_pressure_n.mean(), 1e-9))
    bs.append((np.cov(z.clean_epa, z.pressured_epa, ddof=0)[0, 1] / (tc * tp), tp, ts))
bs = np.array(bs)
band = lambda i: [r(np.percentile(bs[:, i], 5), 3), r(np.percentile(bs[:, i], 95), 3)]
out["passer_seasons"] = {"seasons": len(idx), "min_sample": f"QB, {MIN}+ charted dropbacks 2023-2025", "parts": sea,
                         "true_correlation": corr,
                         "bootstrap_90": {"clean_with_pressured_epa": band(0), "pressured_epa_true_spread": band(1),
                                          "sacked_a_pressure_true_spread": band(2)},
                         "note": ("a passer's throws under pressure go with his clean throws (true r about 1); what is "
                                  "his own under pressure is mostly the sack")}

# 3. Hit throws from the pocket (screens and throwaways out)
T = d[d.throw & ~d.screen & ~d.oop & ~d.ta]
hit = {}
for lab, z in (("not_hit", T[T.qb_hit == 0]), ("hit", T[T.qb_hit == 1])):
    hit[lab] = {"throws": int(len(z)), "complete": r(z.complete_pass.mean()), "picked": r(z.interception.mean()),
                "air_yards": r(z.air_yards.mean(), 2)}
hit["hit_share"] = r((T.qb_hit == 1).mean())
B = [-20, 0, 5, 10, 15, 20, 30, 80]
rows = []
Ta = T[T.air_yards.notna()]
for i in range(len(B) - 1):
    z = Ta[(Ta.air_yards >= B[i]) & (Ta.air_yards < B[i + 1])]
    h, c = z[z.qb_hit == 1], z[z.qb_hit == 0]
    rows.append({"air_yards": f"{B[i]} to {B[i + 1]}", "hit_throws": int(len(h)), "hit_complete": r(h.complete_pass.mean()),
                 "hit_picked": r(h.interception.mean()), "not_hit_complete": r(c.complete_pass.mean()),
                 "not_hit_picked": r(c.interception.mean())})
hit["by_air_yards"] = rows
out["pocket_throws_hit_or_not"] = hit
with open(OUT, "w") as fh:
    json.dump(out, fh, indent=1)
    fh.write("\n")
print(json.dumps(out, indent=1))
