#!/usr/bin/env python3
"""Who lasts in the NFL: what a man of 27 looks like and how many seasons he
still plays, in real life and in AFM's own careers (`age_check`).

    python3 -I nfl_longevity.py build DIR OUT.json
    python3 -I nfl_longevity.py read ROWS [ROWS ...]

ROWS is a file of `age_check`'s or the pros folder of `open_check`.

DIR holds nflverse files (github.com/nflverse/nflverse-data releases):
`players.csv`, `combine.csv`, `contracts.csv.gz`, `rw_<year>.csv.gz`
(`weekly_rosters/roster_weekly_<year>`) 2002-2026 and `sn_<year>.csv.gz`
(`snap_counts/snap_counts_<year>`) 2013-2026. Age is a man's age on
1 September.

A season counts when he is active for six games or more. Every man who
played one at 27 is followed (whole careers for those of 27 by 2017, five
years for those of 27 by 2020), and the seasons he still played are read on
his quality, the seasons he had lost to injury (45% of its weeks on a reserve
list), his weight and his athletic tests against the men at his position. A
real man's quality is his pay when he was 27, as a share of the cap, and the
games he had played in three years; a man of AFM's is his rating.
"""
import json
import os
import sys

import numpy as np
import pandas as pd

GROUP = {
    "QB": "QB", "RB": "RB", "HB": "RB", "WR": "WR", "TE": "TE", "T": "OT", "OT": "OT", "G": "IOL", "C": "IOL",
    "OG": "IOL", "OL": "IOL", "DE": "EDGE", "OLB": "EDGE", "DT": "DT", "NT": "DT", "ILB": "LB", "LB": "LB",
    "MLB": "LB", "CB": "CB", "DB": "CB", "S": "S", "FS": "S", "SS": "S",
}
ORDER = ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S"]
AT = 27
# The years after 27 a world of ten seasons can follow.
WITHIN = 5


def spreads(v, pos):
    g = v.groupby(pos)
    return (v - g.transform("mean")) / g.transform("std")


def fit(d, y, xs):
    """Least squares with each position's own level; robust errors."""
    d = d.dropna(subset=[y] + xs)
    x = np.column_stack([d[xs].to_numpy(float)] + [(d.pos == p).to_numpy(float) for p in ORDER if (d.pos == p).any()])
    v = d[y].to_numpy(float)
    inv = np.linalg.inv(x.T @ x)
    b = inv @ x.T @ v
    e = v - x @ b
    se = np.sqrt(np.diag(inv @ (x.T * e**2) @ x @ inv) * len(v) / (len(v) - x.shape[1]))
    return {k: [round(float(b[i]), 2), round(float(se[i]), 2)] for i, k in enumerate(xs)} | {"men": len(v)}


def real(where):
    people = pd.read_csv(f"{where}/players.csv", low_memory=False)
    weeks = []
    for y in range(2002, 2027):
        d = pd.read_csv(f"{where}/rw_{y}.csv.gz", low_memory=False)
        d = d[(d.game_type == "REG") & d.gsis_id.notna()]
        hurt = d.status_description_abbr.isin(["I01", "I02"])
        d = d.assign(act=(d.status == "ACT") & ~hurt, out=d.status.isin(["RES", "PUP", "NFI"]))
        g = d.groupby(["gsis_id", "week"])[["act", "out"]].max().groupby("gsis_id").sum()
        weeks.append(g.assign(season=y, lost=(g.out / d.week.max() >= 0.45).astype(int)).reset_index())
    m = pd.concat(weeks)
    spots = []
    for y in range(2013, 2027):
        d = pd.read_csv(f"{where}/sn_{y}.csv.gz")
        spots.append(d[d.game_type == "REG"][["pfr_player_id", "position"]].assign(season=y))
    spots = pd.concat(spots).groupby(["pfr_player_id", "season"]).position.agg(lambda x: x.mode()[0]).reset_index()
    ids = people[["pfr_id", "gsis_id"]].dropna().drop_duplicates("pfr_id")
    spots = spots.merge(ids, left_on="pfr_player_id", right_on="pfr_id")[["gsis_id", "season", "position"]]
    m = m.merge(spots.drop_duplicates(["gsis_id", "season"]).rename(columns={"position": "at"}), how="left")
    m = m.merge(people[["gsis_id", "pfr_id", "birth_date", "position", "weight", "draft_pick"]], on="gsis_id")
    m["pos"] = m["at"].map(GROUP).fillna(m.position.map(GROUP))
    born = pd.to_datetime(m.birth_date, errors="coerce")
    m = m[m.pos.notna() & born.notna()]
    m["a"] = np.floor((pd.to_datetime(m.season.astype(str) + "-09-01") - born).dt.days / 365.25)
    tests = pd.read_csv(f"{where}/combine.csv").dropna(subset=["pfr_id"]).drop_duplicates("pfr_id")
    m = m.merge(tests[["pfr_id", "wt", "forty", "vertical", "broad_jump", "cone", "shuttle"]], on="pfr_id", how="left")
    m["lbs"] = m.wt.fillna(m.weight)
    return m.sort_values(["gsis_id", "season"])


def build(where, out):
    m = real(where)
    # The usual man at his position: everyone who played.
    men = m[m.act >= 6].drop_duplicates("gsis_id").set_index("gsis_id")
    z = pd.DataFrame({k: spreads(men[k], men.pos) for k in ["lbs", "forty", "vertical", "broad_jump", "cone", "shuttle"]})
    z["athlete"] = -(z.forty - z.vertical - z.broad_jump + z.cone.fillna(z.shuttle)) / 4
    x = m[(m.a == AT) & (m.act >= 6) & (m.season <= 2020)].drop_duplicates("gsis_id").set_index("gsis_id")
    x["lost"] = m[m.a <= AT].groupby("gsis_id").lost.sum()
    x["games"] = m[m.a.between(AT - 2, AT)].groupby("gsis_id").act.sum() / 16
    x["heavy"], x["athlete"] = z.lbs.reindex(x.index), z.athlete.reindex(x.index)
    after = m[(m.a > AT) & (m.act >= 6)]
    x["more"] = after.groupby("gsis_id").size().reindex(x.index).fillna(0)
    x["soon"] = after[after.a <= AT + WITHIN].groupby("gsis_id").size().reindex(x.index).fillna(0)
    pay = pd.read_csv(f"{where}/contracts.csv.gz", low_memory=False)
    pay = pay[pay.gsis_id.notna() & (pay.year_signed > 2000)][["gsis_id", "year_signed", "apy_cap_pct"]].dropna()
    pay = pay.rename(columns={"year_signed": "season"}).astype({"season": "int64"}).sort_values("season")
    x = pd.merge_asof(x.reset_index().astype({"season": "int64"}).sort_values("season"), pay, on="season", by="gsis_id")
    share = np.sqrt(x.apy_cap_pct.fillna(0.004).clip(0, 0.25))
    x["quality"] = share / share.groupby(x.pos).transform("std")
    x["pick"] = np.log(x.draft_pick.fillna(260))
    whole = x[x.season <= 2017]
    base = ["quality", "games", "pick", "lost", "heavy"]
    result = {
        "what": "NFL men who played at 27: the seasons (six games active or more) they still played",
        "source": "nflverse weekly rosters 2002-2026, snap counts, combine, contracts",
        "seasons_after_27": whole.groupby("pos").more.agg(["mean", "std", "size"]).round(2).reindex(ORDER).to_dict("index"),
        "lost_by_27": round(float(whole.lost.mean()), 2),
        "whole_careers": fit(whole, "more", base) | {"athlete": fit(whole, "more", base + ["athlete"])["athlete"]},
        "within_five_years": fit(x, "soon", base),
        "heavy_by_position": {p: fit(whole[whole.pos == p], "more", base)["heavy"] for p in ORDER},
        "mean_within_five_years": round(float(x.soon.mean()), 2),
    }
    with open(out, "w") as f:
        json.dump(result, f, indent=1)
        f.write("\n")
    print(json.dumps(result, indent=1))


def pros(folder):
    """`open_check`'s men each September beside the season they then played."""
    p = pd.read_csv(f"{folder}/pros.csv")
    p = p[p.date.str[5:7] == "09"].assign(year=lambda x: x.date.str[:4].astype(int)).drop(columns="games")
    c = pd.read_csv(f"{folder}/careers.csv")
    c = c[c.year > 0].drop_duplicates(["id", "year"])[["id", "year", "games"]]
    return p.drop_duplicates(["id", "year"]).merge(c, on=["id", "year"])


def read(files):
    """`age_check` rows beside the real men."""
    with open(f"{__file__.rsplit('/', 2)[0]}/nfl_longevity.json") as f:
        truth = json.load(f)
    r = truth["within_five_years"]
    print(f"who still plays, {WITHIN} years on from {AT}: seasons for one more season lost to injury, and for a spread of weight")
    print(f"  real: injury {r['lost'][0]:+.2f} ± {r['lost'][1]:.2f}, weight {r['heavy'][0]:+.2f} ± {r['heavy'][1]:.2f}, "
          f"of {truth['mean_within_five_years']} seasons; {truth['lost_by_27']} seasons lost by {AT}")
    for name in files:
        d = pros(name) if os.path.isdir(name) else pd.read_csv(name)
        # The engine's age runs a year ahead of the birthday's during a season.
        d["a"] = d.age_on_day if "age_on_day" in d else d.age - 1
        if "games" in d:
            d["in"] = d.games >= 6
        else:
            d = d.assign(year=d.groupby("id").cumcount())
            d["in"] = ~d.role.isin(["Unsigned", "PracticeSquad", "None"])
        x = d[(d.a == AT) & d["in"]].drop_duplicates("id").set_index("id")
        if "games" in d:
            x = x[x.year <= d.year.max() - WITHIN]
        after = d[(d.a > AT) & (d.a <= AT + WITHIN) & d["in"]]
        x["soon"] = after.groupby("id").size().reindex(x.index).fillna(0)
        if "habits" not in x:
            x["habits"] = x.ethic + x.pro
        x["quality"], x["heavy"], x["habits"] = (spreads(x[k], x.pos) for k in ("overall", "lbs", "habits"))
        x = x.rename(columns={"majors": "lost"}).assign(born=lambda v: v.longevity)
        f = fit(x, "soon", ["quality", "lost", "heavy", "habits", "born"])
        print(f"  {name}: {f['men']} men, {x.soon.mean():.2f} seasons; injury {f['lost'][0]:+.2f} ± {f['lost'][1]:.2f}, "
              f"weight {f['heavy'][0]:+.2f} ± {f['heavy'][1]:.2f}, habits {f['habits'][0]:+.2f} ± {f['habits'][1]:.2f}, "
              f"a year born with {f['born'][0]:+.2f} ± {f['born'][1]:.2f}")
        on = d[d["in"]]
        print("   by age, major injuries, years his habits gave, years his body lasts beyond the usual man's:",
              "; ".join(f"{int(a)} {g.majors.mean():.2f} {g.cared.mean():+.2f} {g.lasts.mean():+.2f}"
                        for a, g in on.groupby("a") if 22 <= a <= 34 and "lasts" in g))


if __name__ == "__main__":
    if sys.argv[1] == "build":
        build(sys.argv[2], sys.argv[3])
    else:
        read(sys.argv[2:])
