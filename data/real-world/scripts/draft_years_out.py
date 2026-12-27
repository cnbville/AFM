#!/usr/bin/env python3
"""How long after high school men are drafted: by round, and by the high school
class they come from.

    python3 -I draft_years_out.py RECRUITS NFLVERSE [out.json]

RECRUITS holds 247Sports' signing classes as `r_YEAR.parquet` (sportsdataverse,
2013-2024), NFLVERSE nflverse-data's `draft_picks.csv` and `players.csv`.
A drafted man is found in a class by name and birth date (17 and a half to 20
and a half years old the June he left school); about 90 in 100 are, the later
rounds a little less often. Writes data/real-world/draft_years_out.json:

- `drafts`: men in 100 out of high school 3, 4, 5 and 6 or more years, by
  round, over groups of drafts.
- `classes`: the same men followed as high school classes. The classes of 2018,
  2019 and 2020 had a sixth year or a fifth season for everybody (the COVID
  year) and NIL pay from 2021, the closest real men to five seasons in five
  years: what they did is what the world's early entry is sized on.
- `third_year`: men drafted three years out of high school, by draft.

Development checks only, never in-game tuning.
"""
import json
import re
import sys
import unicodedata

import pandas as pd

ROUNDS = {"1": (1, 1), "2": (2, 2), "3": (3, 3), "4-5": (4, 5), "6-7": (6, 7), "all": (1, 7)}


def norm(name):
    s = unicodedata.normalize("NFKD", str(name)).encode("ascii", "ignore").decode().lower()
    s = re.sub(r"[^a-z ]", "", s.replace("-", " "))
    return "".join(re.sub(r"\b(jr|sr|ii|iii|iv|v)\b", "", s).split())


def years_out(row, classes):
    ok = [
        row.season - c
        for c in classes.get(row.key, [])
        if 3 <= row.season - c <= 7 and 17.4 <= (pd.Timestamp(c, 6, 1) - row.born).days / 365.25 <= 20.5
    ]
    return min(ok, key=lambda k: abs(row.season - k - 18.4 - row.born.year)) if ok else None


def shares(men):
    out = {}
    for name, (lo, hi) in ROUNDS.items():
        m = men[men["round"].between(lo, hi)]
        out[name] = {"men": len(m), "in_100": [round(100 * float((m.years == k).mean()), 1) for k in (3, 4, 5, 6)]}
    return out


def main():
    recruits, nfl = sys.argv[1], sys.argv[2]
    out = sys.argv[3] if len(sys.argv) > 3 else "data/real-world/draft_years_out.json"
    r = pd.concat([pd.read_parquet(f"{recruits}/r_{y}.parquet").assign(cls=y) for y in range(2013, 2025)])
    name = next(c for c in r.columns if "name" in c.lower())
    classes = r.assign(key=r[name].map(norm)).groupby("key").cls.apply(list).to_dict()
    d = pd.read_csv(f"{nfl}/draft_picks.csv")
    d = d[d.season.between(2017, 2026)].copy()
    p = pd.read_csv(f"{nfl}/players.csv", low_memory=False)
    born = pd.concat([p[[k, "birth_date"]].rename(columns={k: "id"}) for k in ("gsis_id", "pfr_id")])
    born = born.dropna().drop_duplicates("id").set_index("id").birth_date
    d["born"] = pd.to_datetime(d.gsis_id.map(born).fillna(d.pfr_player_id.map(born)))
    d["key"] = d.pfr_player_name.map(norm)
    d["years"] = d.apply(lambda x: years_out(x, classes), axis=1)
    found = d.years.notna().groupby(d.season).mean().round(2)
    d = d.dropna(subset=["years"])
    d["left"] = d.season - d.years
    d["years"] = d.years.clip(3, 6)
    res = {
        "found": {str(y): float(x) for y, x in found.items()},
        "drafts": {
            f"{lo}-{hi}": shares(d[d.season.between(lo, hi)]) for lo, hi in ((2017, 2020), (2021, 2022), (2023, 2026))
        },
        "classes": {f"{lo}-{hi}": shares(d[d.left.between(lo, hi)]) for lo, hi in ((2014, 2016), (2018, 2020))},
        "third_year": {str(y): int(n) for y, n in d[d.years == 3].groupby("season").size().items()},
    }
    with open(out, "w") as f:
        json.dump(res, f, indent=1)
        f.write("\n")
    print(json.dumps(res))


if __name__ == "__main__":
    main()
