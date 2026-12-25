"""Builds `roster_flow.json`: who leaves a real college roster between one
fall and the next, and who takes his place, by level (final college pass,
piece 13, 2026-12-24).

    python3 -I scripts/roster_flow.py OUTDIR [CACHE]

Needs pandas, numpy and pyarrow. The same public sources as
`transfer_habits.py`: ESPN rosters in cfbfastR-data and 247Sports commits.

A man on a school's fall roster is found again a year later: back at the
school, on another listed school's roster (Division I nearly all), or on
none. `signees` are the school's high school and junior college commits. A
roster here holds walk-ons and the men the House settlement lets a school keep
over the limit, so it is about 113 men in 2026, not 105.

`by_years_listed` counts a man's years from the first season he is on any of
these rosters (2014 on), not from ESPN's class label: an old season's file
carries labels put on it later. `new_from` is where the transfers in played
the year before, `new_to` each level's men by where they went.
"""
import importlib.util
import json
import os
import sys

import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("transfer_habits", os.path.join(HERE, "transfer_habits.py"))
habits = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(habits)
base = habits.base

# A list shorter than this is a partial one.
WHOLE = 60


def main():
    out = sys.argv[1]
    cache = sys.argv[2] if len(sys.argv) > 2 else os.path.join(out, "cache")
    os.makedirs(cache, exist_ok=True)
    col = pd.read_csv(base.COLLEGES)
    conf = col.set_index("name").conference
    fbs = set(col[col.division == "FBS"].name)
    level = {s: habits.P4 if conf[s] in base.P4 or s == "Notre Dame" else habits.REST for s in fbs}
    level |= {s: habits.FCS for s in col[col.division == "FCS"].name}
    rosters = {}
    for y in range(2014, 2027):
        r = pd.read_csv(base.fetch(base.ROS.format(y), f"{cache}/rosters_{y}.csv"), low_memory=False)
        r["school"] = r.team.map(lambda t: base.ROSTER_NAMES.get(t, t))
        rosters[y] = r.drop_duplicates("athlete_id")
    first = {}
    for y in sorted(rosters):
        for a in rosters[y].athlete_id:
            first.setdefault(a, y)
    read = habits.commit_team(fbs)
    result = {}
    for y in range(2022, 2027):
        commits = pd.read_parquet(base.fetch(base.REL.format(y), f"{cache}/cfb_recruits_{y}.parquet"))
        signed = commits.team.map(read).value_counts()
        old, new = rosters[y - 1], rosters[y]
        old = old.assign(to=old.athlete_id.map(new.set_index("athlete_id").school))
        new = new.assign(was=new.athlete_id.map(old.set_index("athlete_id").school))
        rows, men = [], []
        for s, lv in level.items():
            a, b = old[old.school == s], new[new.school == s]
            back = int((b.was == s).sum())
            # A school whose list is partial in either year, or changed ids.
            if len(a) < WHOLE or len(b) < WHOLE or back < 20:
                continue
            rows.append({
                "school": s, "level": lv, "roster": len(a), "back": back,
                "to_another_school": int((a.to.notna() & (a.to != s)).sum()), "gone": int(a.to.isna().sum()),
                "next_roster": len(b), "transfers_in": int((b.was.notna() & (b.was != s)).sum()),
                "signees": int(signed.get(s, 0)) if s in fbs else None,
                "not_listed_before": int(b.was.isna().sum()),
            })
            men.append(a.assign(level=lv, where=["back" if t == s else "moved" if isinstance(t, str) else "gone" for t in a.to]))
        d, men = pd.DataFrame(rows), pd.concat(men)
        at = {}
        for lv, g in d.groupby("level"):
            if len(g) < 30:
                continue
            m = men[men.level == lv]
            m = m.assign(y=(y - m.athlete_id.map(first)).clip(upper=6))
            by = {str(int(k)): {"men": round(len(x) / len(g), 1)} | {
                w: round(float((x["where"] == w).mean()), 2) for w in ("back", "moved", "gone")} for k, x in m.groupby("y")}
            means = {k: round(float(v), 1) for k, v in g.drop(columns=["level", "school"]).mean(numeric_only=True).items() if v == v}
            went = m[m["where"] == "moved"].to.map(level).fillna("other").value_counts()
            here = {s for s, z in level.items() if z == lv} & set(d.school)
            came = new[new.school.isin(here) & new.was.notna() & (new.was != new.school)].was.map(level).fillna("other")
            at[lv] = {"programs": len(g)} | means | {
                "new_to": {k: round(v / len(g), 1) for k, v in went.items()},
                "new_from": {k: round(v / len(g), 1) for k, v in came.value_counts().items()},
                "by_years_listed": by,
            }
        result[str(y)] = at
    with open(os.path.join(out, "roster_flow.json"), "w") as f:
        json.dump(result, f, indent=1)
        f.write("\n")
    print(json.dumps(result, indent=1))


if __name__ == "__main__":
    main()
