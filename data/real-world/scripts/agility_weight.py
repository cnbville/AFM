"""How much slower real heavier men run the 3-cone and the short shuttle inside a position (the
bend and balance by size lane, 2026-12-21).

The generator draws a man's Flexibility, Balance and Agility partly from his frame's likeness to
each position's elite shape (crates/afm-engine/src/athlete.rs), so inside a position a heavier man
came out with a heavier spot's bend and feet, as strength did before the strength draw lane. The
3-cone reads his bend (Flexibility), feet and burst, the shuttle his feet and burst
(crates/afm-engine/src/body.rs, Drills), each with his weight on its own. This script measures the
real slopes the generator is set on: each drill regressed on weight inside each position group, raw
and with the draft slot held as bench_weight.py and ab_real.json hold it (log of the overall pick,
undrafted = pick 260 with an undrafted dummy, plus combine-year dummies). Combine classes 2005-2025,
one row a man with the drill, 95% bands robust (HC1).

Position groups as ab_real.json reads them: PFF's position from players.csv, then Next Gen Stats',
then the roster's, then the combine's.

Reads nflverse release files (https://github.com/nflverse/nflverse-data/releases):
combine/combine.csv and players/players.csv, downloaded with curl into DIR when missing.

Usage: python3 agility_weight.py [DIR] [OUT]
  DIR defaults to /tmp/claude-0/abt/nflverse, OUT to ../agility_weight.json next to this script.
"""
import json
import os
import subprocess
import sys

import numpy as np
import pandas as pd

D = sys.argv[1] if len(sys.argv) > 1 else "/tmp/claude-0/abt/nflverse"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.normpath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "agility_weight.json"))
os.makedirs(D, exist_ok=True)
BASE = "https://github.com/nflverse/nflverse-data/releases/download"
FIRST, LAST = 2005, 2025
UNDRAFTED = 260
GROUPS = ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S"]


def fetch(tag, name):
    path = os.path.join(D, name)
    if not os.path.exists(path) or os.path.getsize(path) < 1000:
        subprocess.run(["curl", "-sSL", "-o", path, f"{BASE}/{tag}/{name}"], check=True)
    return path


# The same maps as ab_real.py.
PFF = {"QB": "QB", "HB": "RB", "FB": "FB", "WR": "WR", "TE": "TE", "T": "OT", "G": "IOL", "C": "IOL",
       "DI": "DT", "ED": "EDGE", "LB": "LB", "CB": "CB", "S": "S", "K": "K", "P": "P", "LS": "LS"}
NGSP = {"QB": "QB", "RB": "RB", "FB": "FB", "WR": "WR", "SLOT_WR": "WR", "TE": "TE", "T": "OT", "G": "IOL",
        "C": "IOL", "INTERIOR_LINE": "DT", "EDGE": "EDGE", "MLB": "LB", "OLB": "LB", "ILB": "LB", "CB": "CB",
        "SLOT_CB": "CB", "SAFETY": "S", "HIGH_SAFETY": "S", "K": "K", "P": "P"}
ROSTER = {"QB": "QB", "RB": "RB", "FB": "FB", "WR": "WR", "TE": "TE", "OT": "OT", "T": "OT", "G": "IOL",
          "OG": "IOL", "C": "IOL", "OL": "IOL", "DE": "EDGE", "EDGE": "EDGE", "DT": "DT", "NT": "DT", "DL": "DT",
          "LB": "LB", "ILB": "LB", "MLB": "LB", "OLB": "LB", "CB": "CB", "DB": "CB", "S": "S", "SAF": "S",
          "FS": "S", "SS": "S", "K": "K", "P": "P", "LS": "LS"}

combine = pd.read_csv(fetch("combine", "combine.csv"))
players = pd.read_csv(fetch("players", "players.csv"), low_memory=False)
pl = players[players.pfr_id.notna()].drop_duplicates("pfr_id")[["pfr_id", "pff_position", "ngs_position",
                                                                  "position"]]
c = combine.merge(pl, on="pfr_id", how="left")
c["group"] = (c.pff_position.map(PFF).fillna(c.ngs_position.map(NGSP)).fillna(c.position.map(ROSTER))
              .fillna(c.pos.map(ROSTER)))
c["slot"] = c.draft_ovr.fillna(UNDRAFTED)
c["undrafted"] = c.draft_ovr.isna().astype(float)
c = c[c.wt.notna() & c.season.between(FIRST, LAST)]


def ols(y, cols):
    X = np.column_stack(cols)
    A = np.linalg.pinv(X.T @ X)
    b = A @ (X.T @ y)
    e = y - X @ b
    n, k = X.shape
    cov = A @ ((X * (e ** 2)[:, None]).T @ X) @ A * (n / (n - k))
    se = float(np.sqrt(cov[1, 1]))
    return {"b": round(float(b[1]), 3), "lo": round(float(b[1] - 1.96 * se), 3),
            "hi": round(float(b[1] + 1.96 * se), 3)}


def slot_cols(d):
    cols = [np.log(d.slot.to_numpy(float)), d.undrafted.to_numpy(float)]
    return cols + [(d.season == s).to_numpy(float) for s in sorted(d.season.unique())[1:]]


groups = {}
for g in GROUPS:
    one_group = {}
    for drill in ["cone", "shuttle"]:
        d = c[(c.group == g) & c[drill].notna()]
        one = np.ones(len(d))
        w = d.wt.to_numpy(float) / 10.0
        y = d[drill].to_numpy(float)
        one_group[drill] = {"raw": ols(y, [one, w]), "held": ols(y, [one, w] + slot_cols(d)), "n": int(len(d)),
                            "mean_weight": round(float(d.wt.mean()), 1), "sd_weight": round(float(d.wt.std()), 1),
                            "mean": round(float(d[drill].mean()), 3), "sd": round(float(d[drill].std()), 3)}
    groups[g] = one_group

out = {"source": f"nflverse combine release (combine.csv) and players.csv, combine classes {FIRST}-{LAST}, "
                 "men with each drill",
       "made_by": "scripts/agility_weight.py",
       "use": "how much slower real heavier men run the 3-cone and the 20-yard shuttle inside a position, raw and "
              "at the same draft slot, so the generator's bend and feet by size are set against real "
              "(agility_check)",
       "unit": "seconds per +10 lb",
       "held": "weight plus log(overall pick), undrafted = pick 260 with an undrafted dummy, plus combine-year "
               "dummies, as ab_real.json holds the slot",
       "groups": groups}
with open(OUT, "w") as f:
    json.dump(out, f, indent=1)
    f.write("\n")
for g, v in groups.items():
    for drill, x in v.items():
        print(f"{g:5} {drill:8} n {x['n']:4}  raw {x['raw']['b']:+.3f} ({x['raw']['lo']:+.3f} to {x['raw']['hi']:+.3f})"
              f"  held {x['held']['b']:+.3f} ({x['held']['lo']:+.3f} to {x['held']['hi']:+.3f})  wt {x['mean_weight']}/{x['sd_weight']}  {x['mean']}/{x['sd']}")
