"""How much slower real heavier men run at the same draft slot, by position (docs/value-vs-real.md, section 5).

The value tables' weight row (crates/afm-engine/data/value/, lane VM1) moves a
man's weight and keeps his ratings, so the engine's forty slows him by 0.033 s
every 10 lb at every position (body.rs, forty_weight). The real weight slopes
it is set against (ab_real.json, "held") keep the draft slot, not the speed:
a real heavier corner at the same pick keeps more of his speed than that. To
compare like for like, the engine's row needs the forty real heavier men at
his position run at the same slot. This script measures it. The generator's
speed for size inside a position (athlete.rs, SPEED_FOR_SIZE) is sized on the
same numbers, every group from quarterbacks to safeties (the forty by weight
lane, 2026-12-20, added QB, OT and IOL).

For each position group: the combine's forty regressed on its weight, with the
draft slot held as ab_real.json holds it (log of the overall pick, undrafted =
pick 260 with an undrafted dummy) and a dummy for each combine year.
Combine classes 2005-2025, combine runs only (no pro days), one row a man, 95%
bands robust (HC1). "raw" is weight alone.

Position groups as ab_real.json reads them: PFF's position from players.csv,
then Next Gen Stats', then the roster's, then the combine's.

Reads nflverse release files (https://github.com/nflverse/nflverse-data/releases):
combine/combine.csv and players/players.csv, downloaded with curl into DIR when
missing.

Usage: python3 forty_weight.py [DIR] [OUT]
  DIR defaults to /tmp/claude-0/abt/nflverse (ab_real.py's), OUT to
  ../forty_weight.json next to this script.
"""
import json
import os
import subprocess
import sys

import numpy as np
import pandas as pd

D = sys.argv[1] if len(sys.argv) > 1 else "/tmp/claude-0/abt/nflverse"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.normpath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "forty_weight.json"))
os.makedirs(D, exist_ok=True)
BASE = "https://github.com/nflverse/nflverse-data/releases/download"
FIRST, LAST = 2005, 2025
UNDRAFTED = 260
GROUPS = ["QB", "RB", "WR", "TE", "OT", "IOL", "CB", "S", "LB", "EDGE", "DT"]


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
c = c[c.forty.notna() & c.wt.notna() & c.season.between(FIRST, LAST)]


def fit(d, held):
    cols = [np.ones(len(d)), d.wt.to_numpy(float) / 10.0]
    if held:
        cols += [np.log(d.slot.to_numpy(float)), d.undrafted.to_numpy(float)]
        cols += [(d.season == s).to_numpy(float) for s in sorted(d.season.unique())[1:]]
    X = np.column_stack(cols)
    y = d.forty.to_numpy(float)
    A = np.linalg.pinv(X.T @ X)
    b = A @ (X.T @ y)
    e = y - X @ b
    n, k = X.shape
    cov = A @ ((X * (e ** 2)[:, None]).T @ X) @ A * (n / (n - k))
    se = float(np.sqrt(cov[1, 1]))
    return {"b": round(float(b[1]), 4), "lo": round(float(b[1] - 1.96 * se), 4),
            "hi": round(float(b[1] + 1.96 * se), 4)}


groups = {}
for g in GROUPS:
    d = c[c.group == g]
    groups[g] = {"held": fit(d, True), "raw": fit(d, False), "n": int(len(d)),
                 "drafted": int((d.undrafted == 0).sum()), "mean_weight": round(float(d.wt.mean()), 1),
                 "mean_forty": round(float(d.forty.mean()), 3)}

out = {"source": f"nflverse combine release (combine.csv) and players.csv, combine classes {FIRST}-{LAST}, "
                 "combine forties only",
       "made_by": "scripts/forty_weight.py",
       "use": "the forty real heavier men run at the same draft slot, by position, so the value tables' weight "
              "row (ratings held) is set against real like for like (tools/value/vs_real.py, "
              "docs/value-vs-real.md section 5), and the generator's speed for size inside a position is sized "
              "on it (crates/afm-engine/src/athlete.rs, SPEED_FOR_SIZE, read by bench_check)",
       "unit": "seconds of forty per +10 lb",
       "held": "weight plus log(overall pick), undrafted = pick 260 with an undrafted dummy, plus combine-year "
               "dummies, as ab_real.json holds the slot",
       "engine": "0.033 s per 10 lb at every position from 175 lb, ratings held (crates/afm-engine/src/body.rs, "
                 "forty_weight)",
       "groups": groups}
with open(OUT, "w") as f:
    json.dump(out, f, indent=1)
    f.write("\n")
for g, v in groups.items():
    print(f"{g:5} n {v['n']:4}  held {v['held']['b']:+.4f} ({v['held']['lo']:+.4f} to {v['held']['hi']:+.4f})"
          f"  raw {v['raw']['b']:+.4f}  mean {v['mean_weight']} lb")
