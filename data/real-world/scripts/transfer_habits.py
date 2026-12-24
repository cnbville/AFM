"""Builds `transfer_habits.json` and `transfer_habits.csv`: how much of a real
staff's new men come from the portal, by level and season, and how far each
program sits from the rest of its level (thread "Hold January places for
transfers", 2026-12-23).

    python3 -I scripts/transfer_habits.py OUTDIR [CACHE]

Needs pandas, numpy and pyarrow. The same two public sources as
`fbs_classes_portal.py` (ESPN rosters in cfbfastR-data, 247Sports commits in
the `cfb_recruits` release), with `coach_firings.json` for the head coaches who
were new. Counts only: no grade of any player is read.

T is the men on a program's fall roster who were on another team's the fall
before; S its high school and junior college commits; the share is T / (T + S).
FCS commits are thinly listed, so an FCS school's S is its new men who were on
no college roster, less FCS_WALK_ONS of them (a guess, marked in the README),
and only the 2026 rosters are full enough to read.
"""
import importlib.util
import json
import os
import re
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("fbs_classes_portal", os.path.join(HERE, "fbs_classes_portal.py"))
base = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(base)

SEASONS = range(2022, 2027)
# The seasons a program's own lean is read from: 2022's rosters are thin.
LEAN_FROM = 2023
# The share of an FCS school's new men out of high school who walk on.
FCS_WALK_ONS = 0.35
# Tenure is read against a head coach in his fourth season, up to his 13th.
TENURE_MID, TENURE_CAP = 3, 12
P4, REST, FCS = "power 4", "rest of FBS", "FCS"


def key(s):
    return re.sub("[^a-z]", "", s.lower())


def commit_team(names):
    longest = sorted(names, key=len, reverse=True)

    def read(t):
        if not isinstance(t, str):
            return None
        if t.startswith("Miami"):
            return "Miami (OH)" if "OH" in t or "RedHawks" in t else "Miami (FL)"
        if t.startswith("Louisiana-Monroe"):
            return "ULM"
        return next((n for n in longest if t == n or t.startswith(n + " ")), None)

    return read


def new_coaches(schools):
    """(school, season) of every head coach's first fall, from the changes."""
    names = {key(s): s for s in schools}
    names.update({"miami": "Miami (FL)", "ulmonroe": "ULM", "appstate": "Appalachian State"})
    events = json.load(open(os.path.join(HERE, "..", "coach_firings.json")))["events"]
    return {(names[key(e["school"])], e["season"] + 1) for e in events if key(e["school"]) in names}


def main():
    out = sys.argv[1]
    cache = sys.argv[2] if len(sys.argv) > 2 else os.path.join(out, "cache")
    os.makedirs(cache, exist_ok=True)
    col = pd.read_csv(base.COLLEGES)
    fbs = set(col[col.division == "FBS"].name)
    fcs = set(col[col.division == "FCS"].name)
    conf = col.set_index("name").conference
    level = {s: P4 if conf[s] in base.P4 or s == "Notre Dame" else REST for s in fbs} | {s: FCS for s in fcs}

    rosters = {}
    for y in range(SEASONS[0] - 1, SEASONS[-1] + 1):
        r = pd.read_csv(base.fetch(base.ROS.format(y), f"{cache}/rosters_{y}.csv"), low_memory=False)
        r["school"] = r.team.map(lambda t: base.ROSTER_NAMES.get(t, t))
        rosters[y] = r.drop_duplicates("athlete_id")
    read = commit_team(fbs)
    rows = []
    for y in SEASONS:
        commits = pd.read_parquet(base.fetch(base.REL.format(y), f"{cache}/cfb_recruits_{y}.parquet"))
        signed = commits.team.map(read).value_counts()
        before = rosters[y - 1].set_index("athlete_id").school
        now = rosters[y].copy()
        now["was"] = now.athlete_id.map(before)
        now["came"] = now.was.notna() & (now.was != now.school)
        now["back"] = now.was == now.school
        for s, g in now.groupby("school"):
            if s not in level or (level[s] == FCS and y < 2026):
                continue
            came, back = int(g.came.sum()), int(g.back.sum())
            if back < 20:
                continue
            new = len(g) - came - back
            hs = int(signed.get(s, 0)) if s in fbs else round(new * (1 - FCS_WALK_ONS))
            if hs < 5:
                continue
            rows.append({"school": s, "level": level[s], "season": y, "transfers": came, "signees": hs})
    d = pd.DataFrame(rows)
    d["share"] = d.transfers / (d.transfers + d.signees)
    first = new_coaches(fbs)
    d["new_coach"] = [(s, y) in first for s, y in zip(d.school, d.season)]

    def tenure(s, y):
        hired = [f for (q, f) in first if q == s and f <= y]
        return min(y - max(hired) if hired else TENURE_CAP, TENURE_CAP) - TENURE_MID

    d["tenure"] = [tenure(s, y) for s, y in zip(d.school, d.season)]

    result = {"levels": {}, "effects": {}, "spread": {}, "programs": {}}
    leans = {}
    for lv in (P4, REST):
        x = d[(d.level == lv) & (d.season >= LEAN_FROM)].reset_index(drop=True)
        years = sorted(x.season.unique())
        a = np.c_[*[(x.season == y).astype(float) for y in years], x.new_coach.astype(float), x.tenure.astype(float)]
        b = np.linalg.lstsq(a, x.share.values, rcond=None)[0]
        res = x.share.values - a @ b
        se = np.sqrt(np.diag(np.linalg.inv(a.T @ a)) * res.var())
        n = len(years)
        result["levels"][lv] = {str(y): round(float(v), 3) for y, v in zip(years, b)}
        # 2022's rosters are too thin to fit with the rest: its plain mean,
        # as far from its level as 2023's is.
        raw = d[d.level == lv].groupby("season").share.mean()
        result["levels"][lv]["2022"] = round(float(raw[2022] - raw[2023] + b[0]), 3)
        result["effects"][lv] = {
            "new_coach": round(float(b[n]), 3), "new_coach_se": round(float(se[n]), 3),
            "season_in_the_job": round(float(b[n + 1]), 4), "season_se": round(float(se[n + 1]), 4),
        }
        r = pd.Series(res, index=pd.MultiIndex.from_frame(x[["school", "season"]]))
        same = [(v, r[s, y + 1]) for (s, y), v in r.items() if (s, y + 1) in r.index and (s, y + 1) not in first]
        other = [(v, r[s, y + 1]) for (s, y), v in r.items() if (s, y + 1) in r.index and (s, y + 1) in first]
        stay, change = (float(np.corrcoef(np.array(v).T)[0, 1]) for v in (same, other))
        sd = float(res.std())
        # What carries from one coach to the next is the program's; what a
        # coach keeps on top of it is his.
        program, coach = sd * np.sqrt(change), sd * np.sqrt(max(stay - change, 0.0))
        result["spread"][lv] = {
            "sd": round(sd, 3), "same_coach_r": round(stay, 2), "same_coach_pairs": len(same),
            "new_coach_r": round(change, 2), "new_coach_pairs": len(other),
            "program_sd": round(float(program), 3), "coach_sd": round(float(coach), 3),
        }
        own = pd.Series(res).groupby(x.school).mean()
        for s, v in own.items():
            leans[s] = float(v) * float(program) / float(own.std())
    x = d[d.level == FCS]
    result["levels"][FCS] = {"2026": round(float(x.share.mean()), 3)}
    k = result["spread"][REST]["program_sd"] / float(x.share.std())
    for s, v in zip(x.school, x.share):
        leans[s] = float(v - x.share.mean()) * k
    for (lv, y), g in d.groupby(["level", "season"]):
        q = lambda c: [round(float(v), 2) for v in g[c].quantile([0.1, 0.25, 0.5, 0.75, 0.9])]
        result["programs"].setdefault(lv, {})[str(y)] = {
            "programs": len(g), "transfers": round(float(g.transfers.mean()), 1),
            "signees": round(float(g.signees.mean()), 1), "share": round(float(g.share.mean()), 3),
            "share_10_25_50_75_90": q("share"), "transfers_10_25_50_75_90": q("transfers"),
        }
    x = d[(d.level != FCS) & (d.season >= 2025)]
    result["new_coach_2025_26"] = {
        lv: {k: g[["transfers", "signees", "share"]].mean().round(2).to_dict() for k, g in
             [("first season", x[(x.level == lv) & x.new_coach]), ("staying", x[(x.level == lv) & ~x.new_coach])]}
        for lv in (P4, REST)
    }
    with open(os.path.join(out, "transfer_habits.json"), "w") as f:
        json.dump(result, f, indent=1)
        f.write("\n")
    recent = d[d.season >= LEAN_FROM].groupby("school").agg(
        level=("level", "first"), seasons=("season", "size"), transfers=("transfers", "mean"),
        signees=("signees", "mean"), share=("share", "mean"))
    recent["lean"] = pd.Series(leans)
    recent.round({"transfers": 1, "signees": 1, "share": 3, "lean": 3}).to_csv(os.path.join(out, "transfer_habits.csv"))
    print(json.dumps(result, indent=1))


if __name__ == "__main__":
    main()
