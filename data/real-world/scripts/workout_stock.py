"""What a prospect's workout is worth on draft day, by position, for the public's reaction to it.

For each position group and drill: the combine's mean at the group's mean
weight, what a pound does to it, the spread left, and what one spread is
worth in places (log of the overall pick, undrafted = pick 260): a ridge of
the slot on weight and the six drills together, a drill a man skipped read as
average, drills that pay nothing dropped. Then what a man taken at a pick
tests, as a line in the log of the pick, pooled over the groups by drill.

nflverse combine release, classes 2005-2025. Also prints the check against
Grinding the Mocks' published post-combine risers and fallers of 2025 and
2026 (`movers` below).

Usage: python3 workout_stock.py [combine.csv]  (downloaded when missing)
Writes ../workout_stock.csv and ../workout_stock.json next to this script.
"""
import csv
import json
import math
import os
import subprocess
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = sys.argv[1] if len(sys.argv) > 1 else "/tmp/combine.csv"
URL = "https://github.com/nflverse/nflverse-data/releases/download/combine/combine.csv"
if not os.path.exists(SRC):
    subprocess.run(["curl", "-sSL", "-o", SRC, URL], check=True)
FIRST, LAST, UNDRAFTED, RIDGE = 2005, 2025, 260, 40.0
GROUPS = ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S"]
POS = {"QB": "QB", "RB": "RB", "WR": "WR", "TE": "TE", "OT": "OT", "OG": "IOL", "G": "IOL", "C": "IOL",
       "OL": "IOL", "DE": "EDGE", "EDGE": "EDGE", "DT": "DT", "DL": "DT", "ILB": "LB", "LB": "LB",
       "CB": "CB", "DB": "CB", "S": "S", "SAF": "S"}
DRILLS = ["forty", "bench", "vertical", "broad_jump", "cone", "shuttle"]
BETTER = np.array([-1.0, 1.0, 1.0, 1.0, -1.0, -1.0])

# Grinding the Mocks' "Post-Combine Risers and Fallers" (Benjamin Robinson),
# 2025 and 2026: the three biggest each way by expected draft position from
# before the combine to after it, read through web search on 2026-12-25 (the
# site is blocked from the build machine). Sonny Styles is Alex in nflverse.
MOVERS = {
    2025: [("Armand Membou", 15, 5), ("Nick Emmanwori", 29, 16), ("Shemar Stewart", 18, 10),
           ("Will Johnson", 7, 12), ("Tyler Booker", 19, 32), ("Mike Green", 14, 22)],
    2026: [("Dillon Thieneman", 40, 13), ("Alex Styles", 11, 4), ("Monroe Freeling", 36, 14),
           ("Rueben Bain", 3, 8), ("Spencer Fano", 6, 11), ("Cashius Howell", 20, 31)],
}
# The same men two weeks before the 2026 draft (the "Two-Weeks Out Edition").
SETTLED = [("Dillon Thieneman", 40, 13, 21), ("Alex Styles", 11, 4, 8)]


def num(x):
    try:
        return float(x)
    except ValueError:
        return math.nan


rows = []
for r in csv.DictReader(open(SRC)):
    wt = num(r["wt"])
    g = POS.get(r["pos"])
    if r["pos"] == "OLB":
        g = "EDGE" if wt >= 240 else "LB"
    if g:
        pick = num(r["draft_ovr"])
        rows.append((g, int(r["season"]), r["player_name"], wt, UNDRAFTED if math.isnan(pick) else pick,
                     [num(r[d]) for d in DRILLS]))

table, expect, n_all = {}, np.zeros(2), 0
for g in GROUPS:
    q = [r for r in rows if r[0] == g and FIRST <= r[1] <= LAST and not math.isnan(r[3])]
    wt = np.array([r[3] for r in q])
    lp = np.log([r[4] for r in q])
    t = np.array([r[5] for r in q])
    m = wt.mean()
    z = np.full_like(t, np.nan)
    base = []
    for k in range(6):
        ok = ~np.isnan(t[:, k])
        a = np.c_[np.ones(ok.sum()), wt[ok] - m]
        b = np.linalg.lstsq(a, t[ok, k], rcond=None)[0]
        sd = (t[ok, k] - a @ b).std()
        base.append((b[0], b[1], sd))
        z[ok, k] = BETTER[k] * (t[ok, k] - a @ b) / sd
    use = list(range(6))
    while True:
        a = np.c_[np.ones(len(q)), (wt - m) / wt.std(), np.nan_to_num(z[:, use])]
        p = np.eye(a.shape[1]) * RIDGE
        p[0, 0] = p[1, 1] = 0.0
        b = np.linalg.solve(a.T @ a + p, a.T @ -lp)[2:]
        if (b >= 0).all():
            break
        use = [u for u, v in zip(use, b) if v >= 0]
    w = np.zeros(6)
    w[use] = b
    table[g] = (m, base, w, len(q))
    line = np.zeros(2)
    for k in range(6):
        ok = ~np.isnan(z[:, k])
        if w[k] > 0 and ok.sum() >= 60:
            line += w[k] * np.polyfit(lp[ok], z[ok, k], 1)
    expect += len(q) * line
    n_all += len(q)
expect /= n_all


def worth(g, wt, t):
    m, base, w, _ = table[g]
    return sum(w[k] * BETTER[k] * (t[k] - base[k][0] - base[k][1] * (wt - m)) / base[k][2]
               for k in range(6) if not math.isnan(t[k]))


by_name = {(r[1], r[2]): r for r in rows}
checks = []
for year, men in MOVERS.items():
    for name, a, b in men:
        r = by_name.get((year, name))
        out = {"year": year, "name": name, "before": a, "after": b, "moved": round(math.log(a / b), 2)}
        if r and not math.isnan(r[5][0]):
            exp = expect[0] * math.log(a) + expect[1]
            out["over_his_place"] = round(float(worth(r[0], table[r[0]][0] if math.isnan(r[3]) else r[3], r[5]) - exp), 2)
        checks.append(out)
tested = [c for c in checks if "over_his_place" in c]
slope = sum(c["over_his_place"] * c["moved"] for c in tested) / sum(c["over_his_place"] ** 2 for c in tested)

with open(os.path.join(HERE, "..", "workout_stock.csv"), "w") as f:
    f.write("position,weight,drill,mean,per_lb,sd,worth\n")
    for g in GROUPS:
        m, base, w, _ = table[g]
        for k, d in enumerate(DRILLS):
            f.write(f"{g},{m:.1f},{d},{base[k][0]:.3f},{base[k][1]:.5f},{base[k][2]:.3f},{w[k]:.3f}\n")
json.dump({
    "source": f"nflverse combine release, classes {FIRST}-{LAST}; movers from Grinding the Mocks' published lists",
    "made_by": "scripts/workout_stock.py",
    "unit": "log of the overall pick: 0.69 is a man whose place halves",
    "men": {g: table[g][3] for g in GROUPS},
    "expected_at_pick": {"per_log_pick": round(expect[0], 3), "at_pick_1": round(expect[1], 3)},
    "movers": checks,
    "moved_per_unit_over_his_place": round(slope, 2),
    "settled": [{"name": n, "before": a, "after": b, "two_weeks_out": c,
                 "kept": round(math.log(a / c) / math.log(a / b), 2)} for n, a, b, c in SETTLED],
}, open(os.path.join(HERE, "..", "workout_stock.json"), "w"), indent=1)
print(f"expected {expect}, slope {slope:.2f}")
for c in checks:
    print(c)
