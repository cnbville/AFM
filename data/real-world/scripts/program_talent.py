"""Real FBS talent persistence, the like-for-like read for a world's roster strength
(program fortunes, docs/design/program-fortunes.md, "Strength 10 years on, read like for like").

A program's talent in season Y, two ways, each correlated with its own a few seasons on:
- blue chips: its signees' blue-chip points (3 a 5-star, 1 a 4-star) over the four classes
  on the roster (Y-3 to Y), each class as a share of that year's total. sportsdataverse
  cfb_recruits (247Sports composite, signing school), classes 2002-2025, so seasons 2005-2025.
- drafted: NFL draft picks from it (nflverse draft_picks, the player's last college) in the
  four drafts after the season (Y+1 to Y+4), so seasons 2001-2022 (drafts to 2026).
FBS team seasons with 8+ games from sportsdataverse cfb_schedules, as program_persistence.py.

Usage: python3 -I program_talent.py DIR [program_persistence.json]
DIR holds cfb_schedules_YEAR.parquet 2001-2025, cfb_recruits_YEAR.parquet 2002-2025 and
draft_picks.csv. With the JSON path it adds the "talent" block the World Reader's
program_check page reads.
"""
import sys, glob, json, re, numpy as np, pandas as pd

D = sys.argv[1]
s = pd.concat([pd.read_parquet(f) for f in sorted(glob.glob(D + "/cfb_schedules_*.parquet"))])
s = s[(s.completed == True) & s.home_points.notna() & s.away_points.notna()]
g = pd.concat([pd.DataFrame({"season": s.season, "id": s[x + "_id"], "team": s[x + "_team"], "div": s[x + "_division"]})
               for x in ("home", "away")])
g = g[g["div"] == "fbs"]
fbs = g.groupby(["id", "team", "season"]).size().rename("n").reset_index()
fbs = fbs[fbs.n >= 8].copy()
fbs["id"] = fbs.id.astype(int)

# Blue chips by the class's share of the year's points.
r = pd.concat([pd.read_parquet(f) for f in sorted(glob.glob(D + "/cfb_recruits_*.parquet"))])
r = r[r.team_id.notna()].copy()
r["id"] = r.team_id.astype(int)
r["pts"] = np.where(r.stars >= 5, 3, np.where(r.stars == 4, 1, 0))
cls = r.groupby(["id", "season"]).pts.sum()
cls = cls / cls.groupby(level="season").transform("sum")
first_class = int(r.season.min())

# Draft picks by the schedules' team name.
d = pd.read_csv(D + "/draft_picks.csv")
alias = {"Miami (FL)": "Miami", "Southern Cal": "USC", "Mississippi": "Ole Miss", "Louisiana State": "LSU",
         "Central Florida": "UCF", "Pitt": "Pittsburgh", "North Carolina State": "NC State", "Texas Christian": "TCU",
         "Southern Methodist": "SMU", "Brigham Young": "BYU", "Boston Col.": "Boston College",
         "Middle Tennessee State": "Middle Tennessee", "Middle Tenn. State": "Middle Tennessee",
         "Louisiana-Lafayette": "Louisiana", "Louisiana-Monroe": "UL Monroe", "Hawaii": "Hawai'i",
         "Texas-El Paso": "UTEP", "Texas-San Antonio": "UTSA", "Nevada-Las Vegas": "UNLV",
         "Alabama-Birmingham": "UAB", "Ala-Birmingham": "UAB", "Southern Mississippi": "Southern Miss",
         "Connecticut": "UConn", "San Jose State": "San José State", "Appalachian State": "App State"}
def team_of(c):
    c = re.sub(r"\s+", " ", str(c).replace("St.", "State")).strip()
    return alias.get(c, c)
d["team"] = d.college.map(team_of)
picks = d.groupby(["team", "season"]).size()
last_draft = int(d.season.max())

def blue(i, y):
    if y - 3 < first_class:
        return np.nan
    return sum(cls.get((i, c), 0.0) for c in range(y - 3, y + 1))

def drafted(t, y):
    if y + 4 > last_draft:
        return np.nan
    return sum(picks.get((t, k), 0) for k in range(y + 1, y + 5))

fbs["blue"] = [blue(i, y) for i, y in zip(fbs.id, fbs.season)]
fbs["drafted"] = [drafted(t, y) for t, y in zip(fbs.team, fbs.season)]
matched = d[(d.season >= 2002) & (d.season <= last_draft)]
fbs_names = set(fbs.team)
print("draft picks 2002-%d by an FBS name: %.0f%%" % (last_draft, 100 * matched.team.isin(fbs_names).mean()))

def lagc(col, L):
    a = fbs[["id", "season", col]].dropna()
    b = a.copy(); b["season"] -= L
    m = a.merge(b, on=["id", "season"])
    return float(m[col + "_x"].corr(m[col + "_y"])), int(len(m))

lags = {}
for L in (1, 2, 5, 10, 15, 20):
    row = {}
    for k, col in (("blue_chips", "blue"), ("drafted", "drafted")):
        rr, n = lagc(col, L)
        if n >= 50:
            row[k] = round(rr, 3); row[k + "_n"] = n
    lags[str(L)] = row
    print("lag", L, row)

if len(sys.argv) > 2:
    out = json.load(open(sys.argv[2]))
    out["talent"] = {
        "source": "blue chips: sportsdataverse cfb_recruits 2002-2025 (247Sports composite, signing school), the roster's four classes, each a share of its year, seasons 2005-2025; drafted: nflverse draft_picks by last college, the four drafts after the season, seasons 2001-2022; FBS team seasons with 8+ games (scripts/program_talent.py)",
        "lags": lags,
    }
    json.dump(out, open(sys.argv[2], "w"), indent=1)
    print("wrote", sys.argv[2])
