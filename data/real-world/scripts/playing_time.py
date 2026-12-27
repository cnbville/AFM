#!/usr/bin/env python3
"""Who plays in the NFL, by age, by year in the league and by where a man was
drafted: position by position, on the field and on the rosters.

    python3 -I playing_time.py DIR [out.json]

DIR holds nflverse-data releases: `players.csv`, `draft_picks.csv`,
`roster_weekly_YEAR.csv` and `snap_counts_YEAR.csv`, 2013-2025. Writes
data/real-world/playing_time.json. `tools/gen2/playing_time.py` reads the same
figures from a world with `figures`.

A man's age is the season's year less the year he was born, so both sides need
only a birth year: a year more than his age on 1 September for a man born
from September on. A "place" is a week on the active roster, on the inactive
list or on reserve. Development checks only, never in-game tuning.
"""
import json
import sys

import numpy as np
import pandas as pd

GROUP = {
    "QB": "QB", "RB": "RB", "HB": "RB", "WR": "WR", "TE": "TE", "T": "OT", "OT": "OT", "G": "IOL", "C": "IOL",
    "OG": "IOL", "OL": "IOL", "IOL": "IOL", "DE": "EDGE", "OLB": "EDGE", "EDGE": "EDGE", "DT": "DT", "NT": "DT",
    "ILB": "LB", "LB": "LB", "MLB": "LB", "CB": "CB", "DB": "CB", "S": "S", "FS": "S", "SS": "S",
}  # fmt: skip
ORDER = ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S"]
AGES = [(0, 22), (23, 23), (24, 24), (25, 26), (27, 28), (29, 30), (31, 60)]
PICKS = [(1, 32), (33, 64), (65, 105), (106, 176), (177, 300), (0, 0)]


def band(a):
    lo, hi = a
    return f"{hi} or younger" if lo == 0 else f"{lo} or older" if hi >= 60 else f"{lo}" if lo == hi else f"{lo}-{hi}"


def slot(p):
    return "undrafted" if p[1] == 0 else f"{p[0]}-{p[1]}" if p[1] < 300 else f"{p[0]} on"


def figures(m, classes):
    """`m` a row a man a season: id, season, entry (his first spring), pick (0
    undrafted), pos, a (age), sn (snaps on offense and defense), weeks (places,
    as above). `classes` the first and last class followed through three
    years; the shares by age count every season of the frame."""
    m = m[m.pos.isin(ORDER)].copy()
    m["yr"] = m.season - m.entry + 1
    n = classes[1] - classes[0] + 1
    # A place on the field: one spot of a side for a whole season.
    spot = m.groupby("season").sn.sum() / 22 / 32
    m["spots"] = m.sn / m.season.map(spot)
    f = {}
    for pos in ORDER:
        d = m[m.pos == pos]
        c = d[d.entry.between(*classes)]
        g = {}
        g["snaps by age"] = {band(b): pct(d[d.a.between(*b)].sn.sum(), d.sn.sum()) for b in AGES}
        g["places by age"] = {band(b): pct(d[d.a.between(*b)].weeks.sum(), d.weeks.sum()) for b in AGES}
        g["snaps by NFL year"] = {str(y): pct(d[d.yr == y].sn.sum(), d.sn.sum()) for y in range(1, 6)}
        first = c[c.yr == 1]
        g["on a club again a year later, by age"] = {band(b): again(m, d, b) for b in AGES}
        g["drafted men a class"] = round(first[first.pick > 0].id.nunique() / n, 1)
        g["of them by age"] = {
            band(b): pct(first[(first.pick > 0) & first.a.between(*b)].id.nunique(), first[first.pick > 0].id.nunique())
            for b in AGES[:4]
        }
        # Every man of the class counts, with nothing for one who is out.
        g["a man's share of a side's spot in his NFL years 1 to 4, in 100, by pick"] = {
            slot(p): [rate(c[c.pick.between(*p)], y) for y in (1, 2, 3, 4)] for p in PICKS
        }
        f[pos] = g
    d = m
    f["all"] = {
        "snaps by age": {band(b): pct(d[d.a.between(*b)].sn.sum(), d.sn.sum()) for b in AGES},
        "places by age": {band(b): pct(d[d.a.between(*b)].weeks.sum(), d.weeks.sum()) for b in AGES},
        "snaps by NFL year": {str(y): pct(d[d.yr == y].sn.sum(), d.sn.sum()) for y in range(1, 6)},
    }
    return f


def pct(a, b):
    return round(100.0 * float(a) / float(b), 1) if b else 0.0


def again(m, d, b):
    """Of the men of an age band with a place, those with one the next season."""
    last = m.season.max()
    here = d[(d.weeks > 0) & (d.season < last) & d.a.between(*b)]
    there = m[m.weeks > 0]
    next_year = set(zip(there.id, there.season))
    return pct(sum((i, s + 1) in next_year for i, s in zip(here.id, here.season)), len(here))


def rate(c, y):
    men = c.id.nunique()
    return round(100.0 * float(c[c.yr == y].spots.sum()) / men, 1) if men else 0.0


def real(folder):
    read = lambda name, **k: pd.read_csv(f"{folder}/{name}.csv", low_memory=False, **k)  # noqa: E731
    years = range(2013, 2026)
    who = read("players").drop_duplicates("gsis_id").set_index("gsis_id")
    picks = read("draft_picks").dropna(subset=["gsis_id"]).drop_duplicates("gsis_id").set_index("gsis_id")
    s = pd.concat([read(f"snap_counts_{y}") for y in years])
    s = s[s.game_type == "REG"]
    s["sn"] = s.offense_snaps.fillna(0) + s.defense_snaps.fillna(0)
    at = s.groupby(["season", "pfr_player_id", "position"]).sn.sum().reset_index().sort_values("sn")
    at = at.groupby(["season", "pfr_player_id"]).agg(sn=("sn", "sum"), at=("position", "last")).reset_index()
    cols = ["season", "position", "depth_chart_position", "status", "gsis_id", "pfr_id", "game_type", "entry_year"]
    w = pd.concat([read(f"roster_weekly_{y}", usecols=cols) for y in years])
    w = w[(w.game_type == "REG") & w.gsis_id.notna()].rename(columns={"gsis_id": "id"})
    w["weeks"] = w.status.isin(["ACT", "INA", "RES"])
    m = w.groupby(["season", "id"]).agg(
        listed=("depth_chart_position", "first"), role=("position", "first"), pfr=("pfr_id", "first"),
        entry=("entry_year", "first"), weeks=("weeks", "sum"),
    ).reset_index()  # fmt: skip
    m["pfr"] = m.pfr.fillna(m.id.map(who.pfr_id))
    m = m.merge(at.rename(columns={"pfr_player_id": "pfr"}), on=["season", "pfr"], how="left").fillna({"sn": 0.0})
    m["pos"] = m["at"].map(GROUP).fillna(m.listed.map(GROUP)).fillna(m.role.map(GROUP))
    m["a"] = m.season - pd.to_datetime(m.id.map(who.birth_date), errors="coerce").dt.year
    m["pick"] = m.id.map(picks.pick).fillna(m.id.map(who.draft_pick)).fillna(0).astype(int)
    drafted = m.id.map(picks.season)
    m["entry"] = drafted.fillna(m.entry).fillna(m.id.map(who.rookie_season)).fillna(m.season)
    print("snaps found on a roster:", round(m.sn.sum() / s.sn.sum() * 100, 1), "% of", int(s.sn.sum()), file=sys.stderr)
    return m.dropna(subset=["a"])


def main(folder, out):
    m = real(folder)
    data = {
        "source": "nflverse: rosters, snap counts, players and draft picks, 2013-2025, regular season; "
        "written by scripts/playing_time.py",
        "seasons 2013 to 2025": figures(m, (2013, 2022)),
        "seasons 2021 to 2025": {
            p: {k: v for k, v in g.items() if "age" in k or "NFL year" in k and "man's" not in k}
            for p, g in figures(m[m.season >= 2021], (2021, 2022)).items()
        },
    }
    with open(out, "w") as f:
        json.dump(data, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else __file__.rsplit("/", 2)[0] + "/playing_time.json")
