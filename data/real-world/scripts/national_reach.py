"""National reach, real: how far each tier's FBS signees come from, and who signs the
low-rated kids who are drafted later. The real side of the world measure for national
recruiting's NR15 and the developer's loop's DL6 (docs/design/national-recruiting.md, NR15;
docs/design/developer-loop.md, DL6); `tools/national/read.py` sets a world against it.

Signees: rated signees by class and signing school (sportsdataverse cfb_recruits: stars and
grades, high school and junior college, no hometown; the release whose star counts rates.json
reads as ESPN's and the world's star tiers follow), each matched by name to his signing school's
roster in his
class's season or the next (cfbfastR-data rosters/csv: ESPN rosters with each player's
hometown and its latitude and longitude). A campus's place is the world's own: the towns
table (hs_towns.csv) and the engine's campus list (crates/afm-engine/src/world/geo.rs,
CAMPUSES), so world and real miles are read alike.

Draft picks 2014-2025: nflverse draft_picks, each matched by name to a listed recruit of a
class two to six years earlier (his stars and the school he signed with; classes from 2008, so
drafts from 2014) and to his last college's roster in the seasons before the draft (his
hometown).

Tiers: FBS programs ranked by their signing classes 2021-2025 (each class's best 15 grades
averaged, a missing place counted at 70, then averaged over the five classes): top 10, 11-25,
26-65, 66 and on. The world is read on the same programs by name, and on its own prestige
ranks.

Usage: python3 -I national_reach.py RAW_DIR OUT_JSON
RAW_DIR holds cfb_recruits_YEAR.parquet and rosters_YEAR.csv for 2008-2025 and
draft_picks.csv, from
  https://github.com/sportsdataverse/sportsdataverse-data/releases/download/cfb_recruits/cfb_recruits_YEAR.parquet
  https://raw.githubusercontent.com/sportsdataverse/cfbfastR-data/main/rosters/csv/cfb_rosters_YEAR.csv
  https://github.com/nflverse/nflverse-data/releases/download/draft_picks/draft_picks.csv
"""
import glob
import json
import math
import os
import re
import sys

import numpy as np
import pandas as pd

RAW, OUT = sys.argv[1], sys.argv[2]
HERE = os.path.dirname(os.path.abspath(__file__))
REAL = os.path.normpath(os.path.join(HERE, ".."))
ROOT = os.path.normpath(os.path.join(REAL, "..", ".."))
CLASSES = list(range(2021, 2026))
DRAFTS = list(range(2014, 2026))
POWER = {"SEC", "Big Ten", "ACC", "Big 12"}

# The engine's own places: state centers and the campuses the towns table spells otherwise.
geo = open(os.path.join(ROOT, "crates/afm-engine/src/world/geo.rs")).read()
CENTER = {s: (float(a), float(b)) for s, a, b in re.findall(r'\("([A-Z]{2})", (-?[0-9.]+), (-?[0-9.]+)\)', geo)}
CAMPUS = {(s, c): (float(a), float(b)) for s, c, a, b in re.findall(r'\("([A-Z]{2})", "([^"]+)", (-?[0-9.]+), (-?[0-9.]+)\)', geo)}
towns = pd.read_csv(os.path.join(REAL, "hs_towns.csv"))
TOWN = {(r.state, r.town): (r.lat, r.lon) for r in towns.itertuples()}

col = pd.read_csv(os.path.join(REAL, "colleges.csv"))
col = col[col.division.isin(["FBS", "FCS", "D2"])]
# colleges.csv's names against the rosters' spellings.
TO_ROSTER = {"Appalachian State": "App State", "FIU": "Florida International", "Hawaii": "Hawai'i",
             "Miami (FL)": "Miami", "San Jose State": "San José State", "ULM": "UL Monroe", "UMass": "Massachusetts"}
REC_ALIAS = {"Appalachian State Mountaineers": "App State", "FIU Panthers": "Florida International",
             "Hawaii Rainbow Warriors": "Hawai'i", "Louisiana-Monroe Warhawks": "UL Monroe",
             "San Jose State Spartans": "San José State", "UMass Minutemen": "Massachusetts"}
COLLEGE = {}
for r in col.itertuples():
    key = TO_ROSTER.get(r.name, r.name)
    place = CAMPUS.get((r.state, r.city)) or TOWN.get((r.state, r.city)) or CENTER[r.state]
    COLLEGE[key] = dict(name=r.name, division=r.division, conference=r.conference, state=r.state, place=place)


def level(team):
    c = COLLEGE.get(team)
    if c is None:
        return "other"
    if c["division"] == "FBS":
        return "Power 4" if c["conference"] in POWER or c["name"] == "Notre Dame" else "Group of 5"
    return c["division"]


def miles(a, b):
    p1, p2 = math.radians(a[0]), math.radians(b[0])
    dl = math.radians(b[1] - a[1])
    h = math.sin((p2 - p1) / 2) ** 2 + math.cos(p1) * math.cos(p2) * math.sin(dl / 2) ** 2
    return 3959.0 * 2 * math.asin(min(1.0, math.sqrt(h)))


SUF = re.compile(r"\b(jr|sr|ii|iii|iv|v)\b")


def norm(s):
    s = str(s).lower().replace("-", " ")
    s = re.sub(r"[^a-z ]", "", s)
    return " ".join(SUF.sub("", s).split())


ros = pd.concat([pd.read_csv(f, low_memory=False, usecols=["first_name", "last_name", "team", "season", "home_state",
                                                            "home_latitude", "home_longitude", "home_country"])
                 for f in sorted(glob.glob(os.path.join(RAW, "rosters_*.csv")))])
ros = ros[ros.home_latitude.notna() & ros.home_longitude.notna()]
ros = ros[(ros.home_country.isna()) | (ros.home_country == "USA")]
ros["nm"] = (ros.first_name.astype(str) + " " + ros.last_name.astype(str)).map(norm)
ros = ros.drop_duplicates(["team", "season", "nm"])
HOME = {(t, s, n): (st, la, lo) for t, s, n, st, la, lo in
        zip(ros.team, ros.season, ros.nm, ros.home_state, ros.home_latitude, ros.home_longitude)}
ROSTER_TEAMS = sorted(ros.team.dropna().unique(), key=len, reverse=True)


def rec_team(t):
    if t in REC_ALIAS:
        return REC_ALIAS[t]
    for n in ROSTER_TEAMS:
        if t == n or t.startswith(n + " "):
            return n
    return None


rec = pd.concat([pd.read_parquet(f) for f in sorted(glob.glob(os.path.join(RAW, "cfb_recruits_*.parquet")))])
rec = rec[rec.team.notna()].copy()
tmap = {t: rec_team(t) for t in rec.team.unique()}
rec["rteam"] = rec.team.map(tmap)
rec["nm"] = rec.player_name.map(norm)
rec["stars"] = rec.stars.fillna(0).astype(int)


def home_of(team, seasons, nm):
    for s in seasons:
        h = HOME.get((team, s, nm))
        if h is not None:
            return h
    return None


# ---- Signees, classes 2021-2025 --------------------------------------------------------------
rows = []
match = {}
for c in CLASSES:
    k = rec[(rec.season == c) & rec.rteam.isin(COLLEGE.keys())]
    k = k[k.rteam.map(lambda t: COLLEGE[t]["division"] == "FBS")]
    hit = 0
    for r in k.itertuples():
        h = home_of(r.rteam, (c, c + 1), r.nm)
        if h is None:
            continue
        hit += 1
        cc = COLLEGE[r.rteam]
        rows.append(dict(cls=c, team=r.rteam, name=cc["name"], conf=cc["conference"], lvl=level(r.rteam),
                         stars=r.stars, grade=r.grade, home=h[0], miles=miles((h[1], h[2]), cc["place"]),
                         out=int(h[0] != cc["state"])))
    match[str(c)] = round(hit / max(len(k), 1), 3)
sg = pd.DataFrame(rows)

# Tiers by the classes' strength: each class's best 15 grades averaged (a missing place at 70, so a
# small class isn't a weak one and a big one isn't a strong one), averaged over the classes.
fbs_names = [v["name"] for v in COLLEGE.values() if v["division"] == "FBS"]
cls = rec[rec.season.isin(CLASSES) & rec.rteam.isin(COLLEGE.keys())].copy()
cls["name"] = cls.rteam.map(lambda t: COLLEGE[t]["name"])


def best15(g):
    v = sorted(g.dropna().tolist(), reverse=True)[:15]
    return float(np.mean(v + [70.0] * (15 - len(v))))


strength = cls.groupby(["name", "season"]).grade.apply(best15).unstack().reindex(columns=CLASSES)
strength = strength.fillna(70.0).mean(axis=1)
strength = strength.reindex(fbs_names).fillna(70.0).sort_values(ascending=False)
TIERS = [("top 10", 0, 10), ("11-25", 10, 25), ("26-65", 25, 65), ("66+", 65, 999)]
tier_of = {}
for i, n in enumerate(strength.index):
    tier_of[n] = next(t for t, lo, hi in TIERS if lo <= i < hi)
sg["tier"] = sg.name.map(tier_of)


def stats(d):
    if len(d) == 0:
        return None
    m = d.miles.to_numpy()
    by = d.groupby("name").out.agg(["mean", "size"])
    by = by[by["size"] >= 20]
    ins = 1 - by["mean"]
    return dict(n=int(len(d)), out_of_state=round(float(d.out.mean()), 3), median_miles=round(float(np.median(m))),
                within_250=round(float((m < 250).mean()), 3), from_250_to_500=round(float(((m >= 250) & (m < 500)).mean()), 3),
                from_500_to_1000=round(float(((m >= 500) & (m < 1000)).mean()), 3), over_1000=round(float((m >= 1000).mean()), 3),
                programs=int(len(by)),
                in_state_median=round(float(ins.median()), 3) if len(ins) else None,
                in_state_p10=round(float(ins.quantile(0.1)), 3) if len(ins) else None,
                in_state_p90=round(float(ins.quantile(0.9)), 3) if len(ins) else None)


def group(r):
    if r.name == "Notre Dame":
        return "Notre Dame"
    return r.conf if r.conf in POWER else "Group of 5"


sg["group"] = [group(r) for r in sg.itertuples()]
out = dict(
    source="sportsdataverse cfb_recruits (stars and grades; the release rates.json counts as ESPN's) matched by name to cfbfastR-data rosters "
           "(hometown latitude and longitude); nflverse draft_picks. Campus places: hs_towns.csv and world/geo.rs.",
    classes="2021-2025", match_rate=match,
    tier_rule="FBS programs by their classes 2021-2025: each class's best 15 grades averaged (a missing place 70), averaged",
    tier_programs={t: [n for n in strength.index if tier_of[n] == t] for t, _, _ in TIERS},
    all_fbs=stats(sg),
    by_tier={t: stats(sg[sg.tier == t]) for t, _, _ in TIERS},
    by_group={g: stats(sg[sg.group == g]) for g in ["SEC", "Big Ten", "ACC", "Big 12", "Notre Dame", "Group of 5"]},
    by_stars={**{str(s): stats(sg[sg.stars == s]) for s in [5, 4, 3, 2]},
              "unrated": stats(sg[sg.stars == 0]), "2 or less": stats(sg[sg.stars <= 2])},
    by_stars_tier={t: {str(s): stats(sg[(sg.tier == t) & (sg.stars == s)]) for s in [5, 4, 3, 2]} for t, _, _ in TIERS},
)
pr = sg.groupby("name").agg(n=("out", "size"), out=("out", "mean"), miles=("miles", "median"))
out["programs"] = {n: dict(n=int(r.n), in_state=round(1 - float(r.out), 3), median_miles=round(float(r.miles)),
                           tier=tier_of.get(n), rank=int(list(strength.index).index(n)) + 1)
                   for n, r in pr.iterrows() if r.n >= 20}

# ---- Draft picks: who signed the low-rated kids who got drafted -----------------------------------
d = pd.read_csv(os.path.join(RAW, "draft_picks.csv"))
d = d[d.season.isin(DRAFTS)].copy()
alias = {"Miami (FL)": "Miami", "Southern Cal": "USC", "Mississippi": "Ole Miss", "Louisiana State": "LSU",
         "Central Florida": "UCF", "Pitt": "Pittsburgh", "North Carolina State": "NC State", "Texas Christian": "TCU",
         "Southern Methodist": "SMU", "Brigham Young": "BYU", "Boston Col.": "Boston College",
         "Middle Tennessee State": "Middle Tennessee", "Middle Tenn. State": "Middle Tennessee",
         "Louisiana-Lafayette": "Louisiana", "Louisiana-Monroe": "UL Monroe", "Hawaii": "Hawai'i",
         "Texas-El Paso": "UTEP", "Texas-San Antonio": "UTSA", "Nevada-Las Vegas": "UNLV",
         "Alabama-Birmingham": "UAB", "Ala-Birmingham": "UAB", "Southern Mississippi": "Southern Miss",
         "Connecticut": "UConn", "San Jose State": "San José State", "Appalachian State": "App State",
         "Florida Intl.": "Florida International", "FIU": "Florida International", "Massachusetts": "Massachusetts",
         "Miami (OH)": "Miami (OH)", "Miami": "Miami"}


def team_of(c):
    c = re.sub(r"\s+", " ", str(c).replace("St.", "State")).strip()
    return alias.get(c, c)


d["team"] = d.college.map(team_of)
d["nm"] = d.pfr_player_name.map(norm)
by_name = {k: g for k, g in rec.groupby("nm")}
ros_by_name = {k: g for k, g in ros.groupby("nm")}
picks = []
for r in d.itertuples():
    cand = by_name.get(r.nm)
    star, signed = None, None
    if cand is not None:
        cand = cand[(cand.season >= r.season - 6) & (cand.season <= r.season - 2)]
        if len(cand):
            # His own college's listing, or another school's where the rosters show he played (a
            # transfer); a lone name elsewhere is too often another man.
            same = cand[cand.rteam == r.team]
            moved = cand[[any((t, y, r.nm) in HOME for y in range(int(c), int(r.season)))
                          for t, c in zip(cand.rteam, cand.season)]]
            pick = same if len(same) else (moved if len(moved) else None)
            if pick is not None and len(pick):
                p0 = pick.sort_values("season").iloc[0]
                star, signed = int(p0.stars), p0.rteam
    h = home_of(r.team, (r.season - 1, r.season - 2, r.season - 3), r.nm)
    if h is None:
        g = ros_by_name.get(r.nm)
        if g is not None:
            g = g[(g.season >= r.season - 3) & (g.season <= r.season - 1)]
            if g.team.nunique() == 1:
                x = g.iloc[0]
                h = (x.home_state, x.home_latitude, x.home_longitude)
    first = signed or r.team
    place = COLLEGE.get(first, {}).get("place")
    picks.append(dict(draft=r.season, rnd=r.round, stars=star, signed=signed, college=r.team,
                      lvl=(level(signed) if signed else None), draft_lvl=level(r.team),
                      moved=(int(signed != r.team) if signed else None),
                      home=h[0] if h else None,
                      out=(int(h[0] != COLLEGE[first]["state"]) if h and first in COLLEGE else None),
                      miles=(miles((h[1], h[2]), place) if h and place else None)))
pk = pd.DataFrame(picks)


def band(s):
    if s is None or (isinstance(s, float) and math.isnan(s)):
        return "not listed"
    return {5: "5", 4: "4", 3: "3", 2: "2"}.get(int(s), "listed, no stars")


pk["band"] = pk.stars.map(band)


def share(v, k):
    v = v.dropna()
    return round(float((v == k).mean()), 3) if len(v) else None


def pstats(x):
    o = x.out.dropna()
    m = x.miles.dropna()
    sl = x.lvl.dropna()
    return dict(picks=int(len(x)), share=round(len(x) / len(pk), 3),
                first_round=round(float((x.rnd == 1).mean()), 3),
                with_signing=int(len(sl)),
                signed_power4=share(x.lvl, "Power 4"), signed_group_of_5=share(x.lvl, "Group of 5"),
                signed_fcs=share(x.lvl, "FCS"),
                signed_other=(round(float((~sl.isin(["Power 4", "Group of 5", "FCS"])).mean()), 3) if len(sl) else None),
                drafted_from_power4=share(x.draft_lvl, "Power 4"),
                drafted_from_group_of_5=share(x.draft_lvl, "Group of 5"),
                drafted_from_fcs=share(x.draft_lvl, "FCS"),
                drafted_from_other=round(float((~x.draft_lvl.isin(["Power 4", "Group of 5", "FCS"])).mean()), 3),
                moved_school=(round(float(x.moved.dropna().mean()), 3) if x.moved.notna().any() else None),
                out_of_state=round(float(o.mean()), 3) if len(o) else None, with_home=int(len(o)),
                median_miles=round(float(m.median())) if len(m) else None,
                over_500=round(float((m >= 500).mean()), 3) if len(m) else None)


out["draft"] = dict(drafts=f"{DRAFTS[0]}-{DRAFTS[-1]}", picks=int(len(pk)),
                    matched_recruit=round(float(pk.stars.notna().mean()), 3),
                    with_home=round(float(pk.out.notna().mean()), 3),
                    by_band={b: pstats(pk[pk.band == b]) for b in ["5", "4", "3", "2", "listed, no stars", "not listed"]},
                    low=pstats(pk[pk.band.isin(["2", "listed, no stars", "not listed"])]),
                    high=pstats(pk[pk.band.isin(["5", "4"])]))
with open(OUT, "w") as f:
    json.dump(out, f, indent=1)
print(json.dumps({k: out[k] for k in ["match_rate", "all_fbs", "by_tier"]}, indent=1))
print(json.dumps(out["draft"], indent=1)[:4000])
