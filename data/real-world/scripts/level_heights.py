#!/usr/bin/env python3
"""How tall football players are at each level, by position, and whether a
taller drafted man goes earlier (level_heights.json).

Three reads, kept only as counts, means and spreads: no player's name or line
is written anywhere.
  1. High school: listed heights on the same seeded sample of MaxPreps' 2026
     varsity teams as hs_weights.py (run that first with the same cache
     folder; this script asks MaxPreps for nothing itself).
  2. College: listed heights on the 2023-2025 rosters (cfbfastR-data), split
     into the four power conferences, the rest of the FBS and the FCS. Rosters
     hold walk-ons. ESPN writes most linemen as OL or DL and many backs as DB,
     so those stand beside the exact spots.
  3. The draft: nflverse's combine 2005-2025, drafted men, measured heights,
     and the log of the pick on height, an inch, with its 95% band (robust).

A listing runs a little over the tape at college (0.3 in on average, 590 combine
men found on the 2023-2024 rosters by name); the high school one isn't known.

Usage: python3 -I level_heights.py <hs_weights.py cache folder> <download folder> <out.json>
"""
import collections, glob, html, json, os, re, statistics as st, subprocess, sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
ROS = "https://raw.githubusercontent.com/sportsdataverse/cfbfastR-data/main/rosters/csv/cfb_rosters_%d.csv"
NFLVERSE = "https://github.com/nflverse/nflverse-data/releases/download/%s"
SPOT = {"T": "OT", "LT": "OT", "RT": "OT", "OT": "OT", "OG": "IOL", "G": "IOL", "C": "IOL", "OL": "OL", "DT": "DT",
        "NT": "DT", "NG": "DT", "DE": "EDGE", "LB": "LB", "ILB": "LB", "MLB": "LB", "OLB": "LB", "CB": "CB", "S": "S",
        "FS": "S", "SS": "S", "WR": "WR", "RB": "RB", "HB": "RB", "TE": "TE", "QB": "QB"}
COLLEGE = {"DE": "EDGE", "EDGE": "EDGE", "DT": "DT", "NT": "DT", "G": "IOL", "C": "IOL"}
PFF = {"QB": "QB", "HB": "RB", "WR": "WR", "TE": "TE", "T": "OT", "G": "IOL", "C": "IOL", "DI": "DT", "ED": "EDGE",
       "LB": "LB", "CB": "CB", "S": "S"}
ORDER = ["QB", "RB", "WR", "TE", "OT", "IOL", "OL", "EDGE", "DT", "DL", "LB", "CB", "S", "DB"]


def line(v):
    return {"n": len(v), "mean": round(st.mean(v), 2), "sd": round(st.pstdev(v), 2)}


def table(d, least):
    return {p: line(d[p]) for p in ORDER if len(d[p]) >= least}


def fetch(folder, url):
    path = os.path.join(folder, url.rsplit("/", 1)[1])
    if not os.path.exists(path):
        subprocess.run(["curl", "-sSLf", "-o", path, url], check=True)
    return path


def high_school(cache):
    out, teams = {g: collections.defaultdict(list) for g in ("So.", "Jr.", "Sr.")}, 0
    for f in glob.glob(os.path.join(cache, "[0-9a-f]" * 40)):
        page, found = open(f, errors="replace").read(), False
        for row in re.findall(r"<tr.*?</tr>", page[page.find("<tbody"):page.find("</tbody>")], re.S):
            td = [html.unescape(re.sub(r"<[^>]+>", "", c)).strip() for c in re.findall(r"<td[^>]*>(.*?)</td>", row, re.S)]
            h = next((m for m in (re.fullmatch(r"(\d)\s*['’]\s*(\d{1,2})\s*(?:\"|''|”)?", c) for c in td) if m), None)
            grade = next((c for c in td if c in out), None)
            spot = SPOT.get(td[3].split(",")[0].strip()) if len(td) > 3 else None
            if h and grade and spot:
                out[grade][spot].append(int(h[1]) * 12 + int(h[2]))
                found = True
        teams += found
    return teams, out


def college(folder):
    key = lambda s: re.sub("[^a-z]", "", str(s).lower().replace("state", "st"))
    c = pd.concat([pd.read_csv(os.path.join(HERE, "..", f)) for f in ("colleges.csv", "colleges_lower.csv")])
    power = ("SEC", "Big Ten", "ACC", "Big 12")
    level = {key(n): ("power conferences" if k in power else "rest of the FBS") if d == "FBS" else d
             for n, d, k in zip(c.name, c.division, c.conference)}
    r = pd.concat([pd.read_csv(fetch(folder, ROS % y), low_memory=False) for y in (2023, 2024, 2025)])
    r = r[r.height.between(60, 84)]
    out = {}
    for lv in ("power conferences", "rest of the FBS", "FCS"):
        d = collections.defaultdict(list)
        for t, p, h in zip(r.team, r.position, r.height):
            if level.get(key(t)) == lv:
                d[COLLEGE.get(p, p)].append(float(h))
        out[lv] = table(d, 30)
    return out


def draft(folder):
    c = pd.read_csv(fetch(folder, NFLVERSE % "combine/combine.csv"))
    p = pd.read_csv(fetch(folder, NFLVERSE % "players/players.csv"), low_memory=False)
    c = c.merge(p[["pfr_id", "pff_position"]].dropna(subset=["pfr_id"]).drop_duplicates("pfr_id"), on="pfr_id", how="left")
    c["spot"] = c.pff_position.map(PFF).fillna(c.pos.map({**SPOT, "OL": None, "FB": None}))
    c["h"] = [12 * int(x.split("-")[0]) + float(x.split("-")[1]) if isinstance(x, str) and "-" in x else np.nan for x in c.ht]
    c = c[c.draft_ovr.notna() & c.season.between(2005, 2025) & c.h.notna()]
    out = {}
    for g in ORDER:
        d = c[c.spot == g]
        if len(d) < 30:
            continue
        x, y = d.h.to_numpy(), np.log(d.draft_ovr.to_numpy(float))
        X = np.column_stack([np.ones(len(x)), x])
        b = np.linalg.lstsq(X, y, rcond=None)[0]
        q = np.linalg.inv(X.T @ X)
        v = q @ (X.T * (y - X @ b) ** 2) @ X @ q
        out[g] = {**line(list(x)), "log_pick_per_inch": round(b[1], 3), "band": round(1.96 * v[1, 1] ** 0.5, 3)}
    return out


def main():
    cache, folder, path = sys.argv[1:4]
    os.makedirs(folder, exist_ok=True)
    teams, hs = high_school(cache)
    json.dump({
        "source": "MaxPreps 2026 varsity football rosters (www.maxpreps.com, read 2026-12-22), college rosters "
                  "2023-2025 (sportsdataverse cfbfastR-data) and nflverse's combine 2005-2025",
        "note": "Inches. High school and college heights are listed ones, about 0.3 in over the tape at college; "
                "the draft's are measured. log_pick_per_inch: the log of the pick on height among drafted men (minus "
                "means taller men go earlier), band its 95% half width.",
        "hs_teams_with_heights": teams,
        "high_school": {n: table(hs[g], 10) for n, g in (("sophomores", "So."), ("juniors", "Jr."), ("seniors", "Sr."))},
        "college": college(folder),
        "drafted": draft(folder),
    }, open(path, "w"), indent=1)
    open(path, "a").write("\n")


main()
