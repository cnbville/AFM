"""Rebuilds `fbs_classes_real.csv` and `fbs_transfers_real.csv`: real FBS class
sizes and transfer landings by season (research lane of 2026-12-01, see
`docs/research/fbs-classes-and-portal-real.md`).

    python3 -I scripts/fbs_classes_portal.py OUTDIR [CACHE]

Needs pandas and pyarrow. Reads two public sources on GitHub, nothing else:
- the `cfb_recruits` release of sportsdataverse/sportsdataverse-data (247Sports
  commits by team and class, high school and junior college, rated or not);
- the CFBD-derived rosters `rosters/csv/cfb_rosters_YYYY.csv` of
  sportsdataverse/cfbfastR-data (ESPN's rosters, every division, walk-ons in).

Classes: one row a class and group of programs, over the FBS programs of
`colleges.csv` (all 138, the same list every year, so the new members' earlier
FCS classes are counted; the 131 the audit used is also written).
Transfers: a player on an FBS roster in season Y who was on another team's
roster in season Y-1 (same ESPN athlete id), by the division of the team left.
It counts landings only; it can't see entrants who found no school, and the
earlier rosters of lower divisions are thin, so non-FBS origins are a floor.
"""
import csv
import os
import sys
import urllib.request

import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
COLLEGES = os.path.join(HERE, "..", "colleges.csv")
REL = "https://github.com/sportsdataverse/sportsdataverse-data/releases/download/cfb_recruits/cfb_recruits_{}.parquet"
ROS = "https://raw.githubusercontent.com/sportsdataverse/cfbfastR-data/main/rosters/csv/cfb_rosters_{}.csv"
CLASSES = range(2018, 2027)
P4 = {"SEC", "Big Ten", "Big 12", "ACC"}
ROSTER_NAMES = {
    "Miami": "Miami (FL)", "Hawai'i": "Hawaii", "Massachusetts": "UMass",
    "Florida International": "FIU", "UL Monroe": "ULM",
    "San José State": "San Jose State", "App State": "Appalachian State",
}


def fetch(url, path):
    if not os.path.exists(path):
        req = urllib.request.Request(url, headers={"User-Agent": "AFM-data-research/1.0 (football sim research)"})
        with urllib.request.urlopen(req, timeout=120) as r, open(path, "wb") as f:
            f.write(r.read())
    return path


def main():
    out = sys.argv[1]
    cache = sys.argv[2] if len(sys.argv) > 2 else os.path.join(out, "cache")
    os.makedirs(out, exist_ok=True)
    os.makedirs(cache, exist_ok=True)
    col = pd.read_csv(COLLEGES)
    fbs = list(col[col.division == "FBS"].name)
    conf = col.set_index("name").conference
    old131 = set(pd.read_csv(os.path.join(HERE, "..", "college_recruiting_classes.csv")).query("season == 2026").school) & set(fbs)

    def recruit_team(t):
        for n in sorted(fbs, key=len, reverse=True):
            if t == n or t.startswith(n + " "):
                return n
        if t.startswith("Louisiana-Monroe"):
            return "ULM"
        return None

    rows = []
    for y in CLASSES:
        d = pd.read_parquet(fetch(REL.format(y), os.path.join(cache, f"cfb_recruits_{y}.parquet")))
        d["p"] = d.team.map(recruit_team)
        d = d[d.p.notna()]
        for name, sub in (("FBS 138", d), ("FBS in audit 131", d[d.p.isin(old131)])):
            n = sub.groupby("p").size()
            rows.append({
                "class": y, "programs": name, "teams": len(n), "signees": len(sub),
                "per_program": round(len(sub) / len(n), 1), "median": float(n.median()),
                "p4": int(sub.p.map(conf).isin(P4).sum()), "other": int((~sub.p.map(conf).isin(P4)).sum()),
                "unrated": int(sub.stars.isna().sum()), "two_star_or_less": int((sub.stars <= 2).sum()),
            })
    with open(os.path.join(out, "fbs_classes_real.csv"), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)

    ros = {}
    for y in range(2021, 2027):
        r = pd.read_csv(fetch(ROS.format(y), os.path.join(cache, f"rosters_{y}.csv")), low_memory=False)
        r["p"] = r.team.map(lambda t: ROSTER_NAMES.get(t, t))
        r["p"] = r.p.where(r.p.isin(fbs))
        ros[y] = r
    rows = []
    for y in range(2022, 2027):
        prev = ros[y - 1].drop_duplicates("athlete_id").set_index("athlete_id")
        now = ros[y][ros[y].p.notna()].drop_duplicates("athlete_id")
        m = now.merge(prev[["team", "p"]], left_on="athlete_id", right_index=True, how="left", suffixes=("", "_prev"))
        moved = m[m.team_prev.notna() & (m.team != m.team_prev)]
        g = now.groupby("p").size()
        rows.append({
            "season": y, "fbs_roster_rows": len(now), "mean_roster": round(g.mean(), 1),
            "median_roster": float(g.median()), "over_105": int((g > 105).sum()), "programs": len(g),
            "landed_from_fbs": int(moved.p_prev.notna().sum()), "landed_from_other": int(moved.p_prev.isna().sum()),
        })
    with open(os.path.join(out, "fbs_transfers_real.csv"), "w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=list(rows[0]))
        w.writeheader()
        w.writerows(rows)


if __name__ == "__main__":
    main()
