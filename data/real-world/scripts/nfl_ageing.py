#!/usr/bin/env python3
"""How real NFL players age, position by position, and the same reads on AFM's
own careers (`age_check`), so the two can be set beside each other.

    python3 -I nfl_ageing.py build DIR OUT.json
    python3 -I nfl_ageing.py read ROWS.csv [ROWS.csv ...]

DIR holds nflverse files (github.com/nflverse/nflverse-data releases):
`players.csv`; `st_<year>.csv.gz` (`stats_player/stats_player_reg_<year>`)
1999-2025; `sn_<year>.csv.gz` (`snap_counts/snap_counts_<year>`) 2013-2025;
`ngsr.csv.gz` (`nextgen_stats/ngs_rushing`); `ngsc.csv.gz`
(`nextgen_stats/ngs_receiving`); `pfr_rush.csv`
(`pfr_advstats/advstats_season_rush`). Age is a man's age on 1 September.

`curve` follows the same men: each man's seasons against his own average
(his level taken out, weighted by carries), so good men lasting longer doesn't
hide the fall. A man is kept only while he plays well, which lifts every such
curve a little at both ends: that is why AFM's careers are read the same way.
"""
import json
import sys

import numpy as np
import pandas as pd

GROUP = {
    "QB": "QB", "RB": "RB", "HB": "RB", "WR": "WR", "TE": "TE", "T": "OT", "OT": "OT", "G": "IOL", "C": "IOL",
    "OG": "IOL", "OL": "IOL", "DE": "EDGE", "OLB": "EDGE", "DT": "DT", "NT": "DT", "ILB": "LB", "LB": "LB",
    "MLB": "LB", "CB": "CB", "DB": "CB", "S": "S", "FS": "S", "SS": "S",
}
ORDER = ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S"]


def curve(d, y, w, base=24, lo=21, hi=33):
    """Each age against `base`, following the same men."""
    d = d[["id", "season", "a", y, w]].dropna()
    d = d[d[w] > 0]
    level = d.groupby("season")[[y, w]].apply(lambda x: np.average(x[y], weights=x[w]))
    v = (d[y] - d.season.map(level)).values
    n = d[w].values.astype(float)
    _, man = np.unique(d.id, return_inverse=True)
    age = (d.a.clip(lo, hi) - lo).astype(int).values
    x = np.zeros((len(d), hi - lo + 1))
    x[np.arange(len(d)), age] = 1
    total = np.bincount(man, n)
    x -= np.stack([np.bincount(man, n * c) / total for c in x.T], 1)[man]
    v = v - (np.bincount(man, n * v) / total)[man]
    keep = [k for k in range(hi - lo + 1) if k != base - lo and np.bincount(age, minlength=hi - lo + 1)[k] >= 8]
    fit = np.linalg.lstsq((x[:, keep] * n[:, None]).T @ x[:, keep], (x[:, keep] * n[:, None]).T @ v, rcond=None)[0]
    return {str(base): 0.0} | {str(k + lo): round(float(f), 3) for k, f in zip(keep, fit)}


def share(d, w, lo=21, hi=36):
    """Percent of the position's work at each age, the last the rest."""
    t = d.groupby(d.a.clip(lo, hi).astype(int))[w].sum()
    return {str(k): round(float(v), 1) for k, v in (t / t.sum() * 100).items()}


def work(snaps):
    out = {}
    for pos in ORDER:
        d = snaps[snaps.pos == pos]
        if len(d) == 0:
            continue
        out[pos] = {
            "mean_age": round(float(np.average(d.a, weights=d.sn)), 2),
            "at_30_or_older": round(float(d[d.a >= 30].sn.sum() / d.sn.sum() * 100), 1),
            "by_age": share(d, "sn"),
        }
    return out


def stays(snaps):
    """Of men with 200 snaps or more, percent on the field again next season."""
    last = snaps.season.max()
    again = set(zip(snaps.id, snaps.season))
    d = snaps[(snaps.season < last) & (snaps.sn >= 200)].copy()
    d["again"] = [(i, s + 1) in again for i, s in zip(d.id, d.season)]
    bands = [(21, 25), (26, 27), (28, 29), (30, 31), (32, 33), (34, 45)]
    return {
        pos: {
            f"{lo}-{hi}": round(float(x.again.mean() * 100), 1)
            for lo, hi in bands
            if len(x := d[(d.pos == pos) & d.a.between(lo, hi)]) >= 10
        }
        for pos in ORDER
    }


def ends(snaps):
    """Age in his last season of a man who once had 400 snaps, on average:
    men gone after the fifth season read, so a career is seen whole enough."""
    years = sorted(snaps.season.unique())
    d = snaps.sort_values("season").groupby("id")
    d = d.agg(a=("a", "last"), y=("season", "last"), pos=("pos", "last"), sn=("sn", "max"))
    d = d[(d.sn >= 400) & (d.y >= years[min(5, len(years) - 2)]) & (d.y < years[-1])]
    return {pos: round(float(d[d.pos == pos].a.mean()), 1) for pos in ORDER if (d.pos == pos).sum() >= 10}


def backs(d, seasons):
    """Running backs by age: `d` a row a man a season with carries and yards."""
    old = d[(d.a >= 30) & (d.yards >= 1000)]
    lead = d.sort_values("carries").groupby(["season", "club"]).tail(1)
    out = {
        "carries_by_age": share(d, "carries", hi=34),
        "thousand_yard_seasons_at_30_or_older_a_season": round(len(old) / seasons, 2),
        "clubs_a_season_whose_lead_back_is_30_or_older": round(len(lead[lead.a >= 30]) / seasons, 1),
        "clubs_a_season_whose_lead_back_is_28_or_29": round(len(lead[lead.a.between(28, 29)]) / seasons, 1),
    }
    few = d[d.carries >= 20].copy()
    few["ypc"] = few.yards / few.carries
    out["yards_a_carry_against_24"] = curve(few, "ypc", "carries")
    return out


def dated(d, born, key):
    d = d.merge(born, on=key)
    d["a"] = np.floor((pd.to_datetime(d.season.astype(str) + "-09-01") - d.b).dt.days / 365.25)
    return d


def build(folder, out):
    who = pd.read_csv(f"{folder}/players.csv", low_memory=False)
    who["b"] = pd.to_datetime(who.birth_date, errors="coerce")
    gsis = who[["gsis_id", "b"]].dropna().drop_duplicates("gsis_id")
    pfr = who[["pfr_id", "b"]].dropna().drop_duplicates("pfr_id")

    s = pd.concat([pd.read_csv(f"{folder}/sn_{y}.csv.gz") for y in range(2013, 2026)])
    s = s[s.game_type == "REG"].rename(columns={"pfr_player_id": "pfr_id"})
    s["sn"] = s.offense_snaps.fillna(0) + s.defense_snaps.fillna(0)
    s = s.groupby(["pfr_id", "season", "position"], as_index=False).sn.sum().sort_values("sn")
    s = s.groupby(["pfr_id", "season"], as_index=False).agg(sn=("sn", "sum"), position=("position", "last"))
    s = dated(s, pfr, "pfr_id").rename(columns={"pfr_id": "id"})
    s["pos"] = s.position.map(GROUP)
    s = s.dropna(subset=["pos"])

    st = pd.concat([pd.read_csv(f"{folder}/st_{y}.csv.gz", low_memory=False) for y in range(1999, 2026)])
    st = dated(st.rename(columns={"player_id": "gsis_id"}), gsis, "gsis_id")
    rb = st[(st.position_group == "RB") & (st.position != "FB")].rename(
        columns={"gsis_id": "id", "rushing_yards": "yards", "recent_team": "club"}
    )
    rb["long"] = rb.rushing_10 / rb.carries.clip(lower=1) * 100
    old = rb[(rb.a >= 30) & (rb.yards >= 1000)].sort_values("yards", ascending=False)

    ngs = pd.read_csv(f"{folder}/ngsr.csv.gz")
    ngs = ngs[(ngs.week == 0) & (ngs.season_type == "REG") & (ngs.player_position == "RB")]
    ngs = dated(ngs.rename(columns={"player_gsis_id": "gsis_id"}), gsis, "gsis_id").rename(columns={"gsis_id": "id"})
    rec = pd.read_csv(f"{folder}/ngsc.csv.gz")
    rec = rec[(rec.week == 0) & (rec.season_type == "REG") & (rec.player_position == "WR")]
    rec = dated(rec.rename(columns={"player_gsis_id": "gsis_id"}), gsis, "gsis_id").rename(columns={"gsis_id": "id"})
    adv = pd.read_csv(f"{folder}/pfr_rush.csv")
    adv = adv[adv.pos.isin(["RB", "HB"]) & (adv.att >= 20)].rename(columns={"pfr_id": "id", "age": "a"})
    adv["broken"] = adv.brk_tkl / adv.att * 100

    data = {
        "source": "nflverse: players, player season stats 1999-2025, snap counts 2013-2025, Next Gen Stats "
        "2016-2025, PFR advanced rushing 2018-2025; age on 1 September",
        "snaps": work(s),
        "back_next_season": stays(s),
        "age_in_the_last_season": ends(s),
        "running_backs_1999_2010": backs(rb[rb.season <= 2010], 12),
        "running_backs_2011_2025": backs(rb[rb.season >= 2011], 15),
        "same_men_against_24": {
            "yards_a_carry": backs(rb, 27)["yards_a_carry_against_24"],
            "runs_of_10_or_more_per_100": curve(rb[rb.carries >= 20], "long", "carries"),
            "rush_yards_over_expected": curve(ngs, "rush_yards_over_expected_per_att", "rush_attempts"),
            "yards_after_contact": curve(adv, "yac_att", "att"),
            "broken_tackles_per_100": curve(adv, "broken", "att"),
            "receivers_separation": curve(rec, "avg_separation", "targets"),
            "receivers_yards_after_catch_over_expected": curve(rec, "avg_yac_above_expectation", "receptions"),
        },
        "thousand_yard_backs_at_30_or_older": [
            f"{r.season} {r.player_display_name}, {int(r.a)}: {int(r.yards)} on {int(r.carries)}"
            for r in old.itertuples()
        ],
        "body_speed_outside_football": {
            "note": "speed itself, which no NFL source publishes by age: about half a percent a year, "
            "nearly the same each year from the late twenties to the mid thirties",
            "baseball_sprint_speed_feet_a_second_a_year": [-0.13, -0.16],
            "baseball_sprint_speed_at_33": -0.21,
            "usual_sprint_speed_feet_a_second": 27,
            "world_class_sprinters_best_age": [25, 27],
            "sources": [
                "MLB Statcast sprint speed by age, matched pairs (FanGraphs; arXiv 2608.06635)",
                "Haugen et al. 2018, peak age and performance progression in world-class track athletes",
            ],
        },
    }
    with open(out, "w") as f:
        json.dump(data, f, indent=1)
        f.write("\n")


def read(files):
    """`age_check world` rows beside the real ones."""
    here = __file__.rsplit("/", 2)[0]
    with open(f"{here}/nfl_ageing.json") as f:
        real = json.load(f)
    sets = {}
    for name in files:
        d = pd.read_csv(name).rename(columns={"year": "season", "rush_yds": "yards", "rush": "carries"})
        # The engine's age runs a year ahead of the birthday's during a season.
        d["a"] = d.age_on_day if "age_on_day" in d else d.age - 1
        d["sn"] = d.snaps_off + d.snaps_def
        d["ypc"] = d.yards / d.carries.clip(lower=1)
        sets[name] = d
    years = {n: sorted(d.season.unique()) for n, d in sets.items()}
    late = {n: d[d.season >= years[n][-6]] for n, d in sets.items()}
    print("the last six seasons of:", *[f"{n} ({len(years[n])} seasons)" for n in files], sep="\n  ")
    print("\nshare of the snaps by men of 30 or older, and the snaps' mean age: real, then each file")
    w = {n: work(d) for n, d in late.items()}
    for p in ORDER:
        r = real["snaps"][p]
        print(f"  {p:4} {r['at_30_or_older']:5} {r['mean_age']:6} |", *[f"{w[n][p]['at_30_or_older']:5} {w[n][p]['mean_age']:6} |" for n in files])
    print("\non the field again next season, of men with 200 snaps, by age: real, then each file")
    t = {n: stays(d) for n, d in late.items()}
    for p in ORDER:
        for band, r in real["back_next_season"][p].items():
            print(f"  {p:4} {band} {r:5} |", *[f"{t[n][p].get(band, '-'):>5} |" for n in files])
    print("\nage in the last season of men who once had 400 snaps: real, then each file")
    t = {n: ends(d) for n, d in sets.items()}
    for p in ORDER:
        print(f"  {p:4} {real['age_in_the_last_season'][p]:5} |", *[f"{t[n].get(p, '-'):>5} |" for n in files])
    rb = {n: d[d.pos == "RB"] for n, d in late.items()}
    b = {n: backs(d.assign(club=d.club), 6) for n, d in rb.items()}
    r = real["running_backs_2011_2025"]
    print("\nrunning backs: real 2011-2025, then each file")
    for k in r:
        if isinstance(r[k], dict):
            print(" ", k)
            for age in sorted(r[k], key=int):
                print(f"    {age} {r[k][age]:6} |", *[f"{b[n][k].get(age, '-'):>6} |" for n in files])
        else:
            print(f"  {k}: {r[k]} |", *[f"{b[n][k]} |" for n in files])
    print("\nthe same backs through every season of each file, yards a carry against 24: real 1999-2025, then each file")
    c = {n: curve(d[(d.pos == "RB") & (d.carries >= 20)], "ypc", "carries") for n, d in sets.items()}
    for age, v in sorted(real["same_men_against_24"]["yards_a_carry"].items(), key=lambda x: int(x[0])):
        print(f"    {age} {v:6} |", *[f"{c[n].get(age, '-'):>6} |" for n in files])
    for n in files:
        d = sets[n].assign(quick=lambda x: (x.Speed + x.Acceleration + x.Agility + x.Elusiveness) / 4)
        nxt = d[["id", "season", "Speed", "Elusiveness", "overall", "quick"]].assign(season=lambda x: x.season - 1)
        m = d.merge(nxt, on=["id", "season"], suffixes=("", "_next"))
        print(f"\n{n}: points a year, from each age to the next")
        for p in ORDER:
            for k in ("Speed", "overall"):
                g = m[m.pos == p]
                x = (g[k + "_next"] - g[k]).groupby(g.a).agg(["mean", "size"])
                print(f"  {p:4} {k:8}", *[f"{int(a)} {v['mean']:+.1f}" for a, v in x.iterrows() if v["size"] >= 15 and a <= 36])
        best = d[(d.pos == "RB") & (d.a <= 25)].groupby("id").quick.max()
        for age in (26, 27, 28, 29, 30, 31):
            now = d[(d.pos == "RB") & (d.a == age)].set_index("id").quick
            lost = (best.reindex(now.index) - now).dropna()
            if len(lost) >= 15:
                print(f"  backs of {age}: {len(lost)}, quickness {-lost.mean():+.1f} from their best by 25, "
                      f"{(lost >= 4).mean() * 100:.1f}% have lost 4 or more")
        old = d[(d.pos == "RB") & (d.a >= 30)].sort_values("yards", ascending=False).head(8)
        print("  the best backs' seasons at 30 or older:",
              "; ".join(f"{int(o.a)}, rated {o.overall:.0f}, speed {o.Speed:.0f}: {o.yards:.0f} on {o.carries}" for o in old.itertuples()))


if __name__ == "__main__":
    if sys.argv[1] == "build":
        build(sys.argv[2], sys.argv[3])
    else:
        read(sys.argv[2:])
