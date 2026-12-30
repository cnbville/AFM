"""Real season lines in one shape for college and the NFL, and what they say
about growth: who plays at which year, what a year adds to the same man, how
far apart men are, how steady a man is, and how long the best stay the best.

    python3 -I season_lines.py DOWNLOADS_DIR > data/real-world/season_lines.json

`tools/gen2/specs.py` works the same `figures` out for the game's own worlds
(`open_check`'s `lines.csv`), so both sides are counted the same way.

DOWNLOADS_DIR holds nflverse-data releases (`players.csv`, `draft_picks.csv`,
`st_YEAR.csv.gz` = stats_player_reg 2006-2025, `snap_counts_YEAR.csv`
2013-2025, `roster_weekly_YEAR.csv` 2002-2025, `ap.json` and `pb.json` as
`undrafted_breakouts.py` says) and, for college, sportsdataverse's
`player_box_YEAR.parquet` and `cfb_team_info_YEAR.parquet` 2014-2025 and
cfbfastR-data's `cfb_rosters_YEAR.csv` 2009-2025.

A college man's year is counted from the first college roster he is on, a
pro's from his entry. The 2020 season gave every college man a free year, so
college is read apart for 2015 to 2019 and for 2025. College boxes hold no
sacks taken and no targets, and tackles and sacks only in 2024 and 2025.
Development checks only, never in-game tuning.
"""

import importlib.util
import json
import pathlib
import sys

import numpy as np
import pandas as pd

HERE = pathlib.Path(__file__).resolve().parent
SPOT = {
    "QB": "QB", "RB": "RB", "FB": "RB", "HB": "RB", "WR": "WR", "TE": "TE", "OT": "OL", "IOL": "OL", "OL": "OL",
    "T": "OL", "G": "OL", "C": "OL", "OG": "OL", "EDGE": "DL", "DT": "DL", "DE": "DL", "NT": "DL", "DL": "DL",
    "LB": "LB", "OLB": "LB", "ILB": "LB", "MLB": "LB", "CB": "DB", "S": "DB", "DB": "DB", "FS": "DB", "SS": "DB",
    "SAF": "DB", "K": "K", "PK": "K", "P": "P",
}  # fmt: skip
VOLUME = ["Att", "Rush", "RecYds", "Tackles", "Sacks", "Ints", "FgAtt", "Punts"]
# What a man does a try: the number, over what, the spots it counts at, the
# tries a regular has in the NFL and at college.
RATES = {
    "yards a throw": ("PassYds", "Att", ["QB"], 200, 150),
    "completions in 100": ("Cmp", "Att", ["QB"], 200, 150),
    "touchdowns in 100 throws": ("PassTd", "Att", ["QB"], 200, 150),
    "picks in 100 throws": ("Int", "Att", ["QB"], 200, 150),
    "sacks in 100 dropbacks": ("Sacked", "Drops", ["QB"], 200, 150),
    "EPA a dropback": ("PassEpa", "Drops", ["QB"], 200, 150),
    "yards a carry": ("RushYds", "Rush", ["RB"], 80, 80),
    "yards a catch, WR": ("RecYds", "Rec", ["WR"], 30, 25),
    "yards a target, WR": ("RecYds", "Targets", ["WR"], 50, 40),
    "yards a game, WR": ("RecYds", "games", ["WR"], 10, 9),
    "yards a game, TE": ("RecYds", "games", ["TE"], 10, 9),
    "yards a game, RB": ("RushYds", "games", ["RB"], 10, 9),
    "sacks a game, line": ("Sacks", "games", ["DL"], 10, 9),
    "tackles a game, LB": ("Tackles", "games", ["LB"], 10, 9),
    "tackles a game, DB": ("Tackles", "games", ["DB"], 10, 9),
    "picks a game, DB": ("Ints", "games", ["DB"], 10, 9),
    "field goals in 100": ("FgMade", "FgAtt", ["K"], 15, 12),
}
PER = {"in 100": 100}
LEADERS = [("PassYds", 10), ("RushYds", 10), ("RecYds", 10), ("Sacks", 10), ("Ints", 10)]


def r(x, n=2):
    return None if x is None or not np.isfinite(x) else round(float(x), n)


def figures(d, seasons, level):
    """`d`: a row a man a season (year, id, yr, age, pos, games and the
    counts named above); `seasons` the first and last counted."""
    d = d.copy()
    d["spot"] = d.pos.map(SPOT)
    d["Drops"] = d.Att + d.Sacked
    now = d[d.year.between(*seasons)]
    n = seasons[1] - seasons[0] + 1
    out = {}
    top = 6 if level != "NFL" else 11
    for k in VOLUME:
        x = now.groupby(now.yr.clip(1, top))[k].sum()
        if x.sum() > 0:
            out[f"share by year, {k}"] = {int(a): r(100 * b / x.sum(), 1) for a, b in x.items()}
    for spot in ("K", "P"):
        k = "FgAtt" if spot == "K" else "Punts"
        x = now[now.spot == spot]
        band = pd.cut(x.age, [0, 22, 25, 29, 34, 39, 99], labels=["22-", "23-25", "26-29", "30-34", "35-39", "40+"])
        x = x.groupby(band, observed=False)[k].sum()
        if x.sum() > 0:
            out[f"share by age, {spot}"] = {a: r(100 * b / x.sum(), 1) for a, b in x.items()}
    for name, (up, over, spots, pro, amateur) in RATES.items():
        x = d[d.spot.isin(spots) & (d[over] >= (pro if level == "NFL" else amateur))].copy()
        if x[up].sum() == 0 or x[over].sum() == 0:
            continue
        if over == "games":
            # A regular: half a side's snaps would do, but boxes hold none.
            x = x[x[up].groupby(x.year).rank(ascending=False) <= (160 if level == "NFL" else 400)]
        x["v"] = x[up] / x[over] * (100 if "in 100" in name else 1)
        # Against the league's year, so a change of era isn't growth.
        x["v0"] = x.v - x.year.map(x.groupby("year")[[up, over]].sum().pipe(lambda s: s[up] / s[over])) * (
            100 if "in 100" in name else 1
        )
        y = x[x.year.between(*seasons)]
        got = {"men a season": r(len(y) / n, 1), "mean": r(y.v.mean()), "spread": r(y.v0.std())}
        nxt = x[["id", "year", "v0", over]].assign(year=x.year - 1)
        j = x.merge(nxt, on=["id", "year"], suffixes=("", "_n"))
        j = j[(j.year >= seasons[0]) & (j.year < seasons[1])]
        got["the same next year"] = r(j.v0.corr(j.v0_n)) if len(j) >= 40 else None
        j["up"] = j.v0_n - j.v0
        for a in range(1, 5 if level != "NFL" else 7):
            g = j[j.yr == a]
            got[f"year {a} to {a + 1}"] = r(g.up.mean()) if len(g) >= 15 else None
        out[name] = got
    for k, m in LEADERS:
        if now[k].sum() == 0:
            continue
        rank = d.groupby("year")[k].rank(ascending=False, method="first")
        best = d[(rank <= m) & d.year.between(*seasons)]
        ids = set(zip(best.id, best.year, strict=True))
        was = best[best.year < seasons[1]]
        lead = best.groupby("year")[k].agg(["max", "min"]).mean()
        out[f"leaders, {k}"] = {
            "the best": r(lead["max"], 1), "the tenth": r(lead["min"], 1),
            "back in the ten, in 100": r(100 * np.mean([(i, y + 1) in ids for i, y in zip(was.id, was.year, strict=True)]), 1)
            if len(was) else None,
            "mean year": r(best.yr.mean(), 1),
        }  # fmt: skip
    return out


def honours(m, seasons, since):
    """Pro Bowls: how old (the season less the year he was born), how often back, the first one's year, and how many
    a career gathers. `m`: year, id, pos, age, yr, pb, ap; men who entered from
    `since` on are followed for their first eight years."""
    b = m[(m.pb > 0) & m.year.between(*seasons)]
    ids = set(zip(b.id, b.year, strict=True))
    was = b[b.year < seasons[1]]
    ap = m[(m.ap == 1) & m.year.between(*seasons)]
    stars = set(zip(ap.id, ap.year, strict=True))
    # How steady the stars are has to be read on as many men a year.
    again = [((i, y + 1) in stars, (i, y + 1) in ids) for i, y in zip(ap.id, ap.year, strict=True) if y < seasons[1]]
    years = seasons[1] - seasons[0] + 1
    band = pd.cut(b.age, [0, 22, 24, 26, 28, 30, 99], labels=["22-", "23-24", "25-26", "27-28", "29-30", "31+"])
    out = {
        "Pro Bowlers a year": r(len(ids) / years, 1),
        "first-team All-Pros a year": r(len(stars) / years, 1),
        "first-team All-Pros, again the next year": r(100 * np.mean([x[0] for x in again]), 1),
        "first-team All-Pros, a Pro Bowl the next year": r(100 * np.mean([x[1] for x in again]), 1),
        "by age": {k: r(100 * v, 1) for k, v in band.value_counts(normalize=True, sort=False).items()},
        "mean age by position": {k: r(v, 1) for k, v in b.groupby(b.pos.map(SPOT)).age.mean().items()},
        "back the next year": r(100 * np.mean([(i, y + 1) in ids for i, y in zip(was.id, was.year, strict=True)]), 1),
    }
    first = m[m.pb > 0].sort_values("year").drop_duplicates("id")
    first = first[(first.year - first.yr + 1 >= since) & first.yr.between(1, 8)]
    out["first one in year"] = {int(k): r(100 * v, 1) for k, v in first.yr.value_counts(normalize=True, sort=False).sort_index().items()}
    entry = m.year - m.yr + 1
    whole = m[(entry >= since) & (entry <= seasons[1] - 7) & (m.yr <= 8)]
    if len(whole):
        c = whole.groupby("id").pb.sum()
        classes = seasons[1] - 7 - since + 1
        out["men a class with so many in eight years"] = {k: r((c >= k).sum() / classes, 1) for k in (1, 2, 3, 5, 7)}
    return out


NFL_COLS = {
    "attempts": "Att", "completions": "Cmp", "passing_yards": "PassYds", "passing_tds": "PassTd",
    "passing_interceptions": "Int", "sacks_suffered": "Sacked", "passing_epa": "PassEpa", "carries": "Rush",
    "rushing_yards": "RushYds", "rushing_tds": "RushTd", "targets": "Targets", "receptions": "Rec",
    "receiving_yards": "RecYds", "receiving_tds": "RecTd", "def_sacks": "Sacks", "def_interceptions": "Ints",
    "fg_att": "FgAtt", "fg_made": "FgMade", "pt_att": "Punts",
}  # fmt: skip


def nfl(folder):
    d = pd.concat([pd.read_csv(f"{folder}/st_{y}.csv.gz", low_memory=False) for y in range(2006, 2026)])
    d = d.rename(columns=NFL_COLS | {"season": "year", "player_id": "id"})
    d = d.copy()
    d["Tackles"] = d.def_tackles_solo.fillna(0) + d.def_tackles_with_assist.fillna(0) + d.def_tackle_assists.fillna(0)
    p = pd.read_csv(f"{folder}/players.csv", low_memory=False).drop_duplicates("gsis_id").set_index("gsis_id")
    born = pd.to_datetime(d.id.map(p.birth_date), errors="coerce")
    # On the February 1 after the season, the day the game writes its lines.
    d["age"] = (pd.to_datetime((d.year + 1).astype(str) + "-02-01") - born).dt.days // 365.25
    d["yr"] = d.year - d.id.map(p.rookie_season) + 1
    d["pos"] = d.position
    # A 3-4 rusher is listed as a linebacker; the game never does that.
    keep = ["year", "id", "yr", "age", "pos", "games", "Tackles", *NFL_COLS.values()]
    return d[keep].fillna({k: 0 for k in ["Tackles", *NFL_COLS.values()]})


def college(folder):
    first, pos = {}, {}
    for y in range(2009, 2026):
        x = pd.read_csv(f"{folder}/cfb_rosters_{y}.csv", low_memory=False, usecols=["athlete_id", "position"]).dropna()
        for i, q in zip(x.athlete_id.astype("int64").astype(str), x.position, strict=True):
            first.setdefault(i, y)
            pos[i, y] = q
    out = []
    num = {"passingYards": "PassYds", "passingTouchdowns": "PassTd", "rushingAttempts": "Rush", "rushingYards": "RushYds",
           "rushingTouchdowns": "RushTd", "receptions": "Rec", "receivingYards": "RecYds", "receivingTouchdowns": "RecTd",
           "totalTackles": "Tackles", "sacks": "Sacks", "punts": "Punts"}  # fmt: skip
    for y in range(2014, 2026):
        b = pd.read_parquet(f"{folder}/player_box_{y}.parquet")
        t = pd.read_parquet(f"{folder}/cfb_team_info_{y}.parquet", columns=["team_id", "classification"])
        b = b[b.team_id.astype(str).isin(set(t[t.classification == "fbs"].team_id.astype(str)))].copy()
        b["id"] = b.athlete_id.astype(str)
        for a, c in num.items():
            b[c] = pd.to_numeric(b[a], errors="coerce") if a in b else 0.0
        two = lambda c, i: pd.to_numeric(b[c].astype(str).str.split("/").str[i], errors="coerce") if c in b else 0.0  # noqa: E731
        b["Cmp"], b["Att"] = two("completions/passingAttempts", 0), two("completions/passingAttempts", 1)
        b["FgMade"], b["FgAtt"] = two("fieldGoalsMade/fieldGoalAttempts", 0), two("fieldGoalsMade/fieldGoalAttempts", 1)
        i = pd.to_numeric(b.interceptions, errors="coerce")
        b["Int"], b["Ints"] = i.where(b.category == "passing"), i.where(b.category == "interceptions")
        cols = [*num.values(), "Cmp", "Att", "FgMade", "FgAtt", "Int", "Ints"]
        g = b.groupby("id")[cols].sum()
        g["games"] = b.groupby("id").game_id.nunique()
        if y < 2024:
            g[["Tackles", "Sacks"]] = 0.0
        out.append(g.reset_index().assign(year=y))
    d = pd.concat(out)
    d["yr"] = d.year - d.id.map(first) + 1
    d["pos"] = [pos.get((i, y), "?") for i, y in zip(d.id, d.year, strict=True)]
    d["age"] = d.yr + 17
    d = d[d.yr >= 1]
    return d.assign(Sacked=0.0, PassEpa=0.0, Targets=0.0)


def bowls(folder):
    spec = importlib.util.spec_from_file_location("undrafted_breakouts", HERE / "undrafted_breakouts.py")
    ub = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(ub)
    m = ub.real(folder)
    p = pd.read_csv(f"{folder}/players.csv", low_memory=False).drop_duplicates("gsis_id").set_index("gsis_id")
    born = pd.to_datetime(m.id.map(p.birth_date), errors="coerce")
    m["age"] = m.season - born.dt.year
    return m.assign(year=m.season, yr=m.season - m.entry + 1)


def main(folder):
    pro, amateur = nfl(folder), college(folder)
    out = {
        "source": "nflverse stats_player 2006-2025, rosters, players, Wikipedia's Pro Bowl pages; ESPN college boxes"
        " and cfbfastR rosters 2014-2025; written by scripts/season_lines.py",
        "NFL, 2013 to 2025": figures(pro, (2013, 2025), "NFL"),
        "NFL, 2006 to 2015": figures(pro, (2006, 2015), "NFL"),
        "FBS, 2015 to 2019": figures(amateur, (2015, 2019), "FBS"),
        "FBS, 2023 to 2025": figures(amateur, (2023, 2025), "FBS"),
        "Pro Bowls, 2010 to 2025": honours(bowls(folder), (2010, 2025), 2006),
    }
    json.dump(out, sys.stdout, indent=1)


if __name__ == "__main__":
    main(sys.argv[1])
