"""How a real FBS signee's and transfer's interest falls with the miles from home: the real side
of recruit weights lane RW4 (docs/design/recruit-weights.md); `tools/national/distance.py` sets a
world against it and holds the fit both sides use.

Signees: the rated FBS signees of classes 2021-2025 that `national_reach.py` places by hometown
(the academies left out). Transfers: players on an FBS roster in 2022-2025 who were on another
school's (FBS, FCS or Division II) one or two seasons before, by the hometown their roster lists
(United States only).

Usage: python3 -I distance_pull.py RAW_DIR OUT_JSON
RAW_DIR as for national_reach.py (cfb_recruits and rosters 2018-2025 are enough).
"""
import json
import os
import sys

import pandas as pd

RAW, OUT = sys.argv[1], sys.argv[2]
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.normpath(os.path.join(HERE, "..", "..", "..", "tools", "national")))
import distance  # noqa: E402
from distance import ACADEMIES, EDGES, row  # noqa: E402

# national_reach.py's own read of the raw files, up to its placed signees (`sg`) and `COLLEGE`.
src = open(os.path.join(HERE, "national_reach.py")).read()
src = src[: src.index("# Tiers by the classes")]
src = src.replace('"rosters_*.csv"', '"rosters_202*.csv"').replace('"cfb_recruits_*.parquet"', '"cfb_recruits_202*.parquet"')
src = src.replace("stars=r.stars,", "stars=r.stars, lat=h[1], lon=h[2],")
exec(compile(src, "national_reach.py", "exec"))  # noqa: S102

places = {k: (*v["place"], v["state"]) for k, v in COLLEGE.items()}  # noqa: F821
s = sg[~sg.team.isin(ACADEMIES)]  # noqa: F821
P4 = s.lvl == "Power 4"


def signees(x):
    return row(x.miles, x.out == 0, x[["lat", "lon"]].values, x.home.values, x.team.values, places)


KEEP = ["athlete_id", "team", "season", "home_state", "home_latitude", "home_longitude", "home_country"]
r = pd.concat([pd.read_csv(os.path.join(RAW, f"rosters_{y}.csv"), low_memory=False)[KEEP] for y in range(2018, 2026)])
r = r[r.athlete_id.notna()].drop_duplicates(["athlete_id", "season", "team"]).sort_values(["athlete_id", "season"])
r["old"], r["was"] = r.groupby("athlete_id").team.shift(), r.groupby("athlete_id").season.shift()
t = r[r.old.notna() & (r.old != r.team) & (r.season - r.was <= 2) & r.home_latitude.notna() & (r.season >= 2022)]
t = t[t.home_country.isna() | (t.home_country == "USA")]
t = t[t.team.isin(COLLEGE) & t.old.isin(COLLEGE) & ~t.team.isin(ACADEMIES)]  # noqa: F821
t = t[[COLLEGE[x]["division"] == "FBS" for x in t.team]]  # noqa: F821
home = t[["home_latitude", "home_longitude"]].values
to = [places[x] for x in t.team]
mi = distance.miles(home, [p[:2] for p in to])

json.dump({
    "note": "FBS signees 2021-25 and transfers onto FBS rosters 2022-25 by miles from hometown to campus, the "
            "academies left out. Log odds against a school 500 to 700 miles off, each school's size taken out.",
    "band_starts_miles": EDGES[:-1].tolist(),
    "groups": {
        "signees": signees(s),
        "4 and 5 stars": signees(s[s.stars >= 4]),
        "3 stars": signees(s[s.stars == 3]),
        "2 stars or fewer": signees(s[s.stars <= 2]),
        "to power programs": signees(s[P4]),
        "to other programs": signees(s[~P4]),
        "transfers": row(mi, t.home_state.values == [p[2] for p in to], home, t.home_state.values, t.team.values, places,
                         t.old.values),
    },
}, open(OUT, "w"), indent=1)
