"""Road and home games in a row, home games a season and league weeks at each college level.

Reads the sportsdataverse cfb_schedules release (CFBD data), as `college_scores.py` does:
https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfb_schedules
files cfb_schedules_YEAR.parquet in DIR.

Usage: python3 schedule_runs.py DIR 2014 2025 > schedule_runs.json   (2020 is left out)

Every team's regular season (to the Saturday after Thanksgiving, so no league
title game; nine games or more) is read as a string of home, road and neutral
games. Open weeks don't break a run and a neutral site does. `road_run` and
`home_run` are the share of team seasons whose longest run is at least that
long; `home_games` the share with each number of home games; `league_week`
and `other_week` the games of each kind a team plays in each week (1 is Labor
Day weekend); `open_week` the share with that week open. The game's dates
(`world/season_dates.rs`) are sized on it.

`week_zero` reads every file in DIR from 2001 (2020 left out): the share of
each level's teams (nine games or more) playing on the weekend before Labor
Day's, the games with an FBS side and the ones between FCS schools then, and
games a team. `world/schedule.rs` reads its Week 0 games by year from it.

`opens` counts each level's teams (nine games or more) by the week of their
first game, 2014 on without 2020, as they were played (a cancelled opener
counts as a late one). The leagues that start late as a league, the Ivy League
and the NESCAC, are counted apart (`late_leagues`).
"""
import collections, json, os, sys
import pandas as pd

D, years = sys.argv[1], [y for y in range(int(sys.argv[2]), int(sys.argv[3]) + 1) if y != 2020]
NAMES = {"fcs": "FCS", "ii": "Division II", "iii": "Division III"}


def level(div, conf, y):
    if div != "fbs":
        return NAMES.get(div)
    power = {"SEC", "Big Ten", "Big 12", "ACC"} | ({"Pac-12", "Pac-10"} if y < 2024 else set()) | ({"Big East"} if y < 2013 else set())
    return "Power 4" if conf in power else None if conf and "Indep" in conf else "Group of 5"


def longest(s, site):
    return max(len(x) for x in "".join(c if c == site else " " for c in s).split(" "))


teams = collections.defaultdict(list)
for y in years:
    g = pd.read_parquet(f"{D}/cfb_schedules_{y}.parquet")
    g = g[g.season_type == "regular"]
    # Kickoffs are in UTC; a late game is still that day's.
    day = (pd.to_datetime(g.start_date, utc=True, format="ISO8601").dt.tz_localize(None) - pd.Timedelta(hours=6)).dt.normalize()
    nov = pd.Timestamp(y, 11, 1)
    end = nov + pd.Timedelta(days=(3 - nov.weekday()) % 7 + 21 + 2)
    sep = pd.Timestamp(y, 9, 1)
    first = sep + pd.Timedelta(days=(0 - sep.weekday()) % 7 - 2)
    season = collections.defaultdict(list)
    for r, d in zip(g.itertuples(), day):
        if d > end:
            continue
        for t, div, conf, site in ((r.home_id, r.home_division, r.home_conference, "H"), (r.away_id, r.away_division, r.away_conference, "A")):
            # Tuesday to Monday belongs to the Saturday between.
            season[t, level(div, conf, y)].append((d, "N" if r.neutral_site else site, bool(r.conference_game), ((d - first).days + 4) // 7 + 1))
    for (_, lv), v in season.items():
        if lv and len(v) >= 9:
            teams[lv].append(sorted(v))

out = {"source": "sportsdataverse cfb_schedules (CFBD), regular season; scripts/schedule_runs.py", "seasons": years, "levels": {}}
for lv, all_ in sorted(teams.items()):
    n = len(all_)
    seq = ["".join(x[1] for x in v) for v in all_]
    share = lambda f: round(sum(map(f, seq)) / n, 3)
    weeks = [collections.Counter(), collections.Counter(), collections.Counter()]
    for v in all_:
        on = {x[3] for x in v}
        for x in v:
            weeks[0 if x[2] else 1][x[3]] += 1
        weeks[2].update(k for k in range(min(on), max(on)) if k not in on)
    per = lambda c: {str(k): round(c[k] / n, 2) for k in sorted(c)}
    out["levels"][lv] = {
        "team_seasons": n,
        "road_run": {str(k): share(lambda s: longest(s, "A") >= k) for k in (2, 3, 4, 5)},
        "home_run": {str(k): share(lambda s: longest(s, "H") >= k) for k in (2, 3, 4, 5)},
        "home_games": {str(k): share(lambda s: s.count("H") == k) for k in range(3, 10)},
        "opens_at_home": share(lambda s: s[0] == "H"),
        "first_two_away": share(lambda s: "H" not in s[:2]),
        "last_two_away": share(lambda s: "H" not in s[-2:]),
        "last_two_home": share(lambda s: s[-2:] == "HH"),
        "league_week": per(weeks[0]),
        "other_week": per(weeks[1]),
        "open_week": per(weeks[2]),
    }
zero, starts = {}, {}
for y in range(2001, 2100):
    if y == 2020 or not os.path.exists(f"{D}/cfb_schedules_{y}.parquet"):
        continue
    g = pd.read_parquet(f"{D}/cfb_schedules_{y}.parquet")
    g = g[g.season_type == "regular"]
    day = (pd.to_datetime(g.start_date, utc=True, format="ISO8601").dt.tz_localize(None) - pd.Timedelta(hours=6)).dt.normalize()
    nov, sep = pd.Timestamp(y, 11, 1), pd.Timestamp(y, 9, 1)
    end = nov + pd.Timedelta(days=(3 - nov.weekday()) % 7 + 21 + 2)
    first = sep + pd.Timedelta(days=(0 - sep.weekday()) % 7 - 2)
    count, early, lv = collections.Counter(), set(), {}
    start, league = {}, {}
    games = {"FBS": 0, "FCS": 0}
    for r, d in zip(g.itertuples(), day):
        if d > end:
            continue
        opens = (d - first).days + 4 < 0
        divs = {r.home_division, r.away_division}
        if opens and "fbs" in divs:
            games["FBS"] += 1
        elif opens and divs == {"fcs"}:
            games["FCS"] += 1
        for t, div, conf in ((r.home_id, r.home_division, r.home_conference), (r.away_id, r.away_division, r.away_conference)):
            count[t] += 1
            lv[t] = level(div, conf, y)
            league[t] = (NAMES.get(div) or ("FBS" if div == "fbs" else None), conf)
            week = ((d - first).days + 4) // 7 + 1
            start[t] = min(start.get(t, week), week)
            if opens:
                early.add(t)
    row = {"games": games, "teams": {}, "games_a_team": {}}
    for name in ("Power 4", "Group of 5", "FCS", "Division II", "Division III"):
        mine = [t for t in count if lv[t] == name and count[t] >= 9]
        # The older files hold only some schools below the FBS.
        if len(mine) >= 40:
            row["teams"][name] = round(sum(t in early for t in mine) / len(mine), 3)
            row["games_a_team"][name] = round(sum(count[t] for t in mine) / len(mine), 2)
    zero[str(y)] = row
    if y >= 2014:
        by = collections.defaultdict(collections.Counter)
        for t in count:
            name, conf = league[t]
            if name and count[t] >= 9:
                by["late_leagues" if conf in ("Ivy", "NESCAC") else name][str(start[t])] += 1
        starts[str(y)] = {k: dict(sorted(v.items())) for k, v in sorted(by.items()) if sum(v.values()) >= (8 if k == "late_leagues" else 40)}
out["week_zero"] = zero
out["opens"] = starts
json.dump(out, sys.stdout, indent=1)
print()
