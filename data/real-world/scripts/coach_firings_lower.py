"""Head coaches forced out a season below the FBS: the FCS, Division II and
Division III, read as `coach_firings.py` reads the FBS.

Reads each "YEAR NCAA Division I FCS football season", "YEAR NCAA Division
II football season" and "YEAR NCAA Division III football season" Wikipedia
page's "Coaching changes" tables (saved as PAGE_YEAR.txt, the page's
wikitext from `https://en.wikipedia.org/w/index.php?title=PAGE&action=raw`,
one page every few seconds) and counts the division's teams from the
sportsdataverse cfb_schedules release (CFBD data, cfb_schedules_YEAR.parquet:
a team with six or more regular-season games in the division).

Forced out is the FBS script's: Fired, Mutual, parted ways, Contract not
renewed, Reassigned, Bought out, Dismissed, Terminated, dated from 15 August
of the season to 31 January after it. In season is before 12 November (the
regular season's last two weeks and the end-of-season reviews come after).
Interims' rows are left out.

A year is read only where the page lists changes for at least 8% of the
division's teams (a page with fewer is missing its tables or most of its
rows; real head coach turnover is about 15-18% a season) and CFBD has the
division's schedule: the FCS 2012-2025 without 2014 and 2020 (the 2010 and
2011 pages have no table, 2014's lists 6, 2020 was played in the spring),
Divisions II and III 2022-2025 (CFBD's schedules start in 2021 and 2022's
pages are the first whole ones), and the NAIA 2023-2025 against its 96
programs in `colleges_lower.csv` (CFBD has no NAIA schedule; the earlier
pages list too few). Nothing here reads junior colleges.

Usage: python3 -I coach_firings_lower.py WIKI_DIR SCHED_DIR OUT_JSON
"""

import json
import os
import re
import sys

import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coach_firings as cf  # noqa: E402

PAGES = {
    "fcs": "NCAA_Division_I_FCS_football_season",
    "d2": "NCAA_Division_II_football_season",
    "d3": "NCAA_Division_III_football_season",
    "naia": "NAIA_football_season",
}
CFBD = {"fcs": "fcs", "d2": "ii", "d3": "iii"}
# CFBD has no NAIA schedule: the NAIA's programs in the repo's own list
# (`colleges_lower.csv`, 2025), for the years its pages are whole.
NAIA_TEAMS = 96
YEARS = range(2010, 2026)
IN_SEASON_BEFORE = (11, 12)
LISTED_FLOOR = 0.08


def teams(sched, div, y):
    path = os.path.join(sched, f"cfb_schedules_{y}.parquet")
    if not os.path.exists(path):
        return 0
    s = pd.read_parquet(path)
    s = s[s.season_type == "regular"]
    games = {}
    for side in ("home", "away"):
        for t in s[s[f"{side}_division"] == div][f"{side}_team"]:
            games[t] = games.get(t, 0) + 1
    return sum(1 for n in games.values() if n >= 6)


def date_of(cell, y):
    m = re.search(r"dts\s*\|\s*(\d{4})-(\d{1,2})-(\d{1,2})", cell)
    if m:
        return int(m.group(1)), int(m.group(2)), int(m.group(3))
    return cf.date_of(cell, y)


def year_rows(text, y):
    seen = set()
    for cells in cf.changes(text):
        school_cell, coach_cell, date_cell, reason = cells[:4]
        school = cf.norm(cf.shown(school_cell)[0])
        coach = cf.LINK.sub(lambda m: m.group(2) or m.group(1), coach_cell).strip().lower()
        if "interim" in coach or (school, coach) in seen:
            continue
        seen.add((school, coach))
        d = date_of(date_cell, y)
        why = cf.LINK.sub(lambda m: m.group(2) or m.group(1), reason).lower()
        forced = any(k in why for k in cf.FORCED) and d is not None and (y, 8, 15) <= d <= (y + 1, 1, 31)
        yield school, forced, forced and d < (y, *IN_SEASON_BEFORE)


def main():
    wiki, sched, out = sys.argv[1:4]
    res = {
        "source": "Wikipedia's YEAR NCAA Division I FCS / Division II / Division III football season pages, "
        "Coaching changes, against CFBD team counts (sportsdataverse cfb_schedules); built by "
        "scripts/coach_firings_lower.py, read 2026-12-21",
        "note": "Forced out as coach_firings.py reads the FBS (fired, mutual, not renewed, reassigned, bought out; "
        "15 August to 31 January). In season: before 12 November. Only years whose page lists changes for 8% "
        "or more of the division's teams are read.",
        "divisions": {},
    }
    for div, page in PAGES.items():
        years = []
        for y in YEARS:
            f = os.path.join(wiki, f"{page}_{y}.txt")
            text = open(f).read() if os.path.exists(f) else ""
            rows = list(year_rows(text, y))
            n = teams(sched, CFBD[div], y) if div in CFBD else (NAIA_TEAMS if y >= 2022 else 0)
            listed, forced, ins = len(rows), sum(r[1] for r in rows), sum(r[2] for r in rows)
            read = n > 50 and listed >= LISTED_FLOOR * n
            years.append({"year": y, "teams": n, "listed": listed, "forced": forced, "in_season": ins, "read": read})
        use = [r for r in years if r["read"]]
        n = sum(r["teams"] for r in use)
        k = sum(r["forced"] for r in use)
        i = sum(r["in_season"] for r in use)
        res["divisions"][div] = {
            "team_seasons": n,
            "forced": k,
            "in_season": i,
            "forced_share": round(k / n, 4),
            "in_season_share": round(i / n, 4),
            "after_share": round((k - i) / n, 4),
            "listed_share": round(sum(r["listed"] for r in use) / n, 4),
            "years": years,
        }
        print(div, res["divisions"][div]["forced_share"], res["divisions"][div]["in_season_share"], n)
    with open(out, "w") as fh:
        json.dump(res, fh, indent=1)


if __name__ == "__main__":
    main()
