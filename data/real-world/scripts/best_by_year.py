#!/usr/bin/env python3
"""How many years out of high school the best college men are: first-round
picks by position, and the season's All-Americans.

    python3 -I best_by_year.py RECRUITS NFLVERSE ALL_AMERICA.json [out.json]

RECRUITS holds 247Sports' signing classes as `r_YEAR.parquet` (sportsdataverse,
2012-2025), NFLVERSE nflverse-data's `draft_picks.csv` and `players.csv`,
ALL_AMERICA.json one answer of Wikipedia's API with the ten pages "YEAR
All-America college football team" of 2016-2025 (`prop=revisions`). Picks are
matched as in `draft_years_out.py`; an All-American is found in a class by his
name (94 in 100 are; of two men of one name the higher rated recruit counts).
Everybody any listed selector named to a first team counts once a season.
Writes data/real-world/best_by_year.json: men in 100 out of high school 1-2, 3,
4 and 5 or more years by the January after the season.

Development checks only, never in-game tuning.
"""
import json
import pathlib
import re
import sys

import pandas as pd

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from draft_years_out import norm, years_out  # noqa: E402

SPOTS = {"T": "OT", "OT": "OT", "G": "IOL", "C": "IOL", "OL": "IOL", "DE": "EDGE", "OLB": "EDGE", "EDGE": "EDGE",
         "DT": "DT", "NT": "DT", "DL": "DT", "ILB": "LB", "LB": "LB", "CB": "CB", "DB": "CB", "S": "S", "FS": "S",
         "SS": "S", "SAF": "S", "QB": "QB", "RB": "RB", "WR": "WR", "TE": "TE"}
HEADS = [("defensive tackle", "front"), ("defensive line", "front"), ("defensive end", "front"), ("edge", "front"),
         ("offensive", "line"), ("guard", "line"), ("center", "line"), ("tackle", "line"), ("quarterback", "QB"),
         ("running", "RB"), ("receiver", "WR"), ("tight", "TE"), ("linebacker", "LB"), ("cornerback", "secondary"),
         ("safet", "secondary"), ("defensive back", "secondary")]


def split(v):
    n = len(v)
    parts = [(v <= 2).sum(), (v == 3).sum(), (v == 4).sum(), (v >= 5).sum()]
    return {"men": n, "in_100": [round(100 * float(x) / n, 1) for x in parts]}


def all_americans(pages, classes):
    rows = []
    for p in pages["query"]["pages"]:
        season, spot = int(p["title"][:4]), None
        for line in p["revisions"][0]["slots"]["main"]["content"].split("\n"):
            head = re.match(r"=+\s*([^=]+?)\s*=+\s*$", line)
            if head:
                spot = next((v for k, v in HEADS if k in head[1].lower()), None)
            elif line.startswith("*") and spot:
                text = re.sub(r"'''?|\{\{[^}]*\}\}", "", line[1:]).strip()
                link = re.match(r"\[\[(?:[^\]|]*\|)?([^\]]+)\]\]", text)
                rows.append((season, spot, norm(link[1] if link else text.split(",")[0])))
    d = pd.DataFrame(rows, columns=["season", "spot", "key"]).drop_duplicates(["season", "key"])

    def out(x):
        ok = [(stars, x.season + 1 - c) for c, stars in classes.get(x.key, []) if 1 <= x.season + 1 - c <= 6]
        return max(ok)[1] if ok else None

    return d.assign(out=d.apply(out, axis=1))


def main():
    recruits, nfl, pages = sys.argv[1:4]
    to = sys.argv[4] if len(sys.argv) > 4 else "data/real-world/best_by_year.json"
    r = pd.concat([pd.read_parquet(f"{recruits}/r_{y}.parquet").assign(cls=y) for y in range(2012, 2026)])
    r["key"] = r.player_name.map(norm)
    stars = {}
    for k, c, s in zip(r.key, r.cls, r.stars.fillna(0)):
        stars.setdefault(k, []).append((c, float(s)))
    a = all_americans(json.load(open(pages)), stars).dropna(subset=["out"])

    d = pd.read_csv(f"{nfl}/draft_picks.csv")
    d = d[d.season.between(2018, 2026)].copy()
    p = pd.read_csv(f"{nfl}/players.csv", low_memory=False)
    born = pd.concat([p[[k, "birth_date"]].rename(columns={k: "id"}) for k in ("gsis_id", "pfr_id")])
    born = born.dropna().drop_duplicates("id").set_index("id").birth_date
    d["born"] = pd.to_datetime(d.gsis_id.map(born).fillna(d.pfr_player_id.map(born)))
    d["key"], d["spot"] = d.pfr_player_name.map(norm), d.position.map(SPOTS)
    early = {k: [c for c, _ in v if 2013 <= c <= 2024] for k, v in stars.items()}
    d["out"] = d.apply(lambda x: years_out(x, early), axis=1)
    d = d.dropna(subset=["out"])
    one, two = d[d.pick <= 32], d[d.pick <= 64]
    res = {
        "columns": ["1-2 years out", "3", "4", "5 or more"],
        "all_america": {"2016-2025": split(a.out), "2021-2025": split(a[a.season >= 2021].out)}
        | {s: split(g.out) for s, g in a.groupby("spot")},
        "round_1": {"2018-2026": split(one.out), "2023-2026": split(one[one.season >= 2023].out)}
        | {s: split(g.out) for s, g in one.groupby("spot")},
        "rounds_1_2": {"2018-2026": split(two.out)} | {s: split(g.out) for s, g in two.groupby("spot")},
        "whole_draft": {s: split(g.out) for s, g in d.groupby("spot")},
    }
    res["short"] = "; ".join(f"{k} {res[k][y]['in_100']}" for k, y in
                             (("all_america", "2016-2025"), ("round_1", "2018-2026"), ("round_1", "2023-2026"), ("rounds_1_2", "2018-2026")))
    with open(to, "w") as f:
        json.dump(res, f, indent=1)
        f.write("\n")
    print(json.dumps(res))


if __name__ == "__main__":
    main()
