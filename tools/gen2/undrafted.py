"""Undrafted men who break out, a world's careers beside the real NFL's.

Reads the pros folders `open_check` writes (its last argument): `careers.csv`,
every season of every pro career, and `pros.csv`, every man in pro football on
the first of January, May and September and on July 15:

    python3 -I tools/gen2/undrafted.py <first class> <last class> <years> <first season> NAME=FOLDER ...

The classes are followed for so many NFL years each, and the league-wide
shares count from the first season to the last on the file. The real figures
are `data/real-world/undrafted_breakouts.json`, worked out by the same code
(`data/real-world/scripts/undrafted_breakouts.py`, `figures`). NFL games must
have been played on the engine: the stand-in has no snaps.

A FOLDER can also be a `men.csv` of a run on the stand-in, which has no snaps:
then only the ratings are read, the undrafted among the best men at each
position, where the real NFL's starters are 13 in 100 undrafted and its Pro
Bowlers 6 (`best`).

The second half says where the undrafted of those classes get stuck: how good
they are beside the men who start, season by season, and what became of the
ones who got good enough.
"""

import importlib.util
import json
import pathlib
import sys

import numpy as np
import pandas as pd

ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location(
    "undrafted_breakouts", ROOT / "data/real-world/scripts/undrafted_breakouts.py"
)
breakouts = importlib.util.module_from_spec(spec)
spec.loader.exec_module(breakouts)


def careers(folder):
    m = pd.read_csv(f"{folder}/careers.csv")
    m = m[(m.year > 0) & (m.entry > 0)].rename(columns={"year": "season", "ps_weeks": "squad", "all_pro": "ap"})
    m["spot"], m["pos"] = m.pos, m.pos.map(breakouts.GROUP)
    m["undrafted"], m["pb"], m["active"] = m["pick"] == 0, m.pro_bowl, m.games
    # A side's snaps over a season, a club: eleven men are on for each.
    side = m.groupby("season")[["off", "def"]].sum() / 11 / 32
    m["share"] = np.maximum(m.off / m.season.map(side.off), m["def"] / m.season.map(side["def"])).fillna(0)
    return m


def pros(folder):
    p = pd.read_csv(f"{folder}/pros.csv")
    p["when"], p["year"] = p.date.str[5:7], p.date.str[:4].astype(int)
    p["season"] = p.year - (p.when == "01")
    p["undrafted"], p["group"] = p["pick"] == 0, p.pos.map(breakouts.GROUP)
    return p


def flat(f):
    for k, v in f.items():
        if isinstance(v, dict):
            for a, b in flat(v):
                yield (f"{k.replace(', undrafted', '')}: {a}" if k.startswith("a class") else f"{k}, {a}"), b
        else:
            yield k, v


def side_by_side(arms, classes, years, first):
    real = json.loads((ROOT / "data/real-world/undrafted_breakouts.json").read_text())
    ours = real["classes of 2013 to 2021" if years <= 5 else "classes of 2013 to 2017"]
    squads = real["classes of 2017 to 2021"]["a class, first 5 years, undrafted"]
    t = {"real": {k: v for k, v in flat(ours) if ", drafted" not in k}}
    for k, v in squads.items():
        if "practice squad" in k or "there first" in k:
            t["real"][f"a class, first {years} years: {k}"] = v
    for name, folder in arms.items():
        m = careers(folder)
        f = breakouts.figures(m, classes, years, (first, m.season.max()))
        t[name] = {k: v for k, v in flat(f) if ", drafted" not in k}
    d = pd.DataFrame(t)
    d.index = [i.replace(f"a class, first {years} years: ", "a class: ") for i in d.index]
    print(f"\n## The undrafted: classes of {classes[0]} to {classes[1]}, {years} NFL years each\n")
    print(d.to_string(float_format=lambda x: f"{x:.1f}", na_rep="-"))


# Starters and Pro Bowlers the league has at a position (`league::depth_slots`,
# `pro::honors::pro_bowl_slots` twice).
STARTERS = {"QB": 1, "RB": 1, "WR": 3, "TE": 1, "OT": 2, "IOL": 3, "EDGE": 2, "DT": 2, "LB": 2, "CB": 2, "S": 2}
BOWL = {"QB": 6, "RB": 6, "WR": 8, "TE": 4, "OT": 6, "IOL": 10, "EDGE": 6, "DT": 6, "LB": 8, "CB": 8, "S": 6}


def best(name, p):
    """The undrafted among the best by rating each 1 January, and how the
    ratings of the drafted and the undrafted spread by age. `p` is `pros.csv`
    or the NFL's rows of `men.csv`."""
    p = p[(p.date.str[5:7] == "01") & p.pos.isin(list(STARTERS))].copy()
    p["undrafted"] = p["pick"] == 0
    p["rank"] = p.groupby(["date", "pos"], observed=True).overall.rank(ascending=False, method="first")
    p["start"], p["bowl"] = p["rank"] <= p.pos.map(STARTERS) * 32, p["rank"] <= p.pos.map(BOWL)
    t = pd.DataFrame({
        "undrafted in 100 of the best to start": 100 * p[p.start].groupby("date").undrafted.mean(),
        "of the best to go to a Pro Bowl": 100 * p[p.bowl].groupby("date").undrafted.mean(),
    })  # fmt: skip
    print(f"\n## {name}: the best men by rating\n")
    print(t.round(1).to_string())
    for what in ("start", "bowl"):
        x = p[p[what] & (p.date >= sorted(p.date.unique())[-min(4, p.date.nunique())])]
        print(f"{what}, last years, by position:", (100 * x.groupby("pos").undrafted.mean()).round(0).to_dict())
    p["age"] = p.age.clip(21, 32)
    a = p[p.date >= sorted(p.date.unique())[-min(4, p.date.nunique())]].groupby([p.undrafted, "age"]).overall
    print("overall by age, last years: men, mean, spread, best tenth, best fiftieth")
    q = pd.DataFrame({"n": a.size(), "mean": a.mean(), "sd": a.std(), "p90": a.quantile(0.9), "p98": a.quantile(0.98)})
    print(q.unstack(0).round(1).to_string())


def moves(name, p):
    """How far pros move after the draft: a year's gain and its spread by age,
    how well one January's order still holds years later, and what became of
    a draft's order after four years. `p` as in `best`."""
    p = p[(p.date.str[5:7] == "01") & p.pos.isin(list(STARTERS))]
    now = p.assign(year=p.date.str[:4].astype(int), undrafted=p["pick"] == 0)
    now["beside"] = now.overall - now.groupby(["year", "pos"], observed=True).overall.transform("mean")
    print(f"\n## {name}: how far they move\n")
    for lag in (1, 3, 5):
        then = now[["id", "year", "overall", "beside"]].assign(year=now.year - lag)
        x = now.merge(then, on=["id", "year"], suffixes=("", "_then"))
        if len(x) < 100:
            continue
        x["gain"] = x.overall_then - x.overall
        young = x[x.age <= 26]
        print(
            f"{lag} years on: the order holds {x.beside.corr(x.beside_then):.2f}; men of 26 and younger "
            f"{young.beside.corr(young.beside_then):.2f}, gain {young.gain.mean():.1f}, spread {young.gain.std():.1f}"
        )
        if lag == 1:
            g = x.groupby(x.age.clip(22, 33)).gain
            print(pd.DataFrame({"n": g.size(), "gain": g.mean(), "spread": g.std()}).round(2).T.to_string())
    if "team" in now:
        # Every club's best men at its starting places: how far apart clubs
        # stand, and how much of it holds a year on.
        at = now.groupby(["year", "team", "pos"], observed=True).overall.rank(ascending=False, method="first")
        club = now[at <= now.pos.map(STARTERS)].groupby(["year", "team"]).overall.mean().unstack()
        print("how far apart the clubs' starters stand by year", club.std(axis=1).round(2).to_dict())
    n = now.groupby("year").overall
    print("level and spread by year", n.mean().round(1).to_dict(), n.std().round(1).to_dict())


def by_year(name, folder):
    """The league's undrafted season by season, and each class's own: a world
    starts with careers of the other rules, so only the last seasons and the
    classes after the first few show what this one does."""
    m = careers(folder)
    m = m[m.pos != "ST"]
    m["nfl_year"] = m.season - m.entry + 1
    share = lambda d: 100 * d.groupby("season").undrafted.mean()  # noqa: E731
    count = lambda d: d[d.undrafted].groupby("season").size()  # noqa: E731
    st = m[m.share >= 0.5]
    t = pd.DataFrame({
        "starters, undrafted in 100": share(st), "Pro Bowl": share(m[m.pb > 0]),
        "All-Pro, either team": share(m[m.ap > 0]), "Pro Bowl men": count(m[m.pb > 0]),
        "All-Pro men": count(m[m.ap > 0]), "first starts, any man": st.drop_duplicates("id").groupby("season").size(),
    })  # fmt: skip
    print(f"\n## {name}: season by season\n")
    print(t[t.index >= 2024].round(1).to_string())
    u = m[m.undrafted & (m.entry >= 2022)]
    first = u[u.share >= 0.5].sort_values("season").drop_duplicates("id")
    rows = {"men": u.groupby("entry").id.nunique()}
    for k in range(1, 9):
        rows[f"first start year {k}"] = first[first.nfl_year == k].groupby("entry").size()
    rows["Pro Bowlers so far"] = u[u.pb > 0].groupby("entry").id.nunique()
    rows["All-Pros so far"] = u[u.ap > 0].groupby("entry").id.nunique()
    print("\nthe undrafted, class by class")
    print(pd.DataFrame(rows).fillna(0).astype(int).to_string())
    late = first[(first.nfl_year == 1) & (first.entry >= 2028)]
    print("\nstarters in their first NFL year, classes since 2028, by position:", late.spot.value_counts().to_dict())
    stars = u[(u.pb > 0) | (u.ap > 0)].groupby(["id", "spot", "entry"]).season.agg(["min", "size"]).reset_index()
    print("the undrafted who made a Pro Bowl or an All-Pro team: spot, class, first season, how many")
    print(stars.drop(columns="id").sort_values(["entry", "min"]).to_string(index=False))


def arrivals(name, folder, since=2028):
    """Whom the drafts leave: each position's picks beside the real drafts',
    how good the picks and the best men left over are on the first September,
    and who starts in his first season."""
    m, p = careers(folder), pros(folder)
    real = json.loads((ROOT / "data/real-world/draft_demand.json").read_text())["draft_share"]
    r = p[(p.when == "09") & (p.entry == p.year) & (p.year >= since) & p.pos.isin(list(STARTERS))]
    if r.empty:
        return
    n = r.year.nunique()
    y1 = m[(m.season == m.entry) & (m.season >= since) & (m.share >= 0.5)]
    rows = []
    for pos in STARTERS:
        d, u = r[(r.pos == pos) & ~r.undrafted], r[(r.pos == pos) & r.undrafted]
        late = d[d["round"] >= 4].overall
        top = u.sort_values("overall", ascending=False).groupby("year")
        old = p[(p.when == "09") & (p.year >= since) & (p.pos == pos) & (p.entry < p.year)]
        best = old.sort_values("overall", ascending=False).groupby("year").head(32 * STARTERS[pos])
        s = y1[y1.spot == pos]
        rows.append({
            "pos": pos, "picks": len(d) / n, "in 100": 100 * len(d) / max((~r.undrafted).sum(), 1), "real": real[pos],
            "undrafted men": len(u) / n, "rounds 1-3": d[d["round"] <= 3].overall.mean(), "rounds 4-7": late.mean(),
            "best 2 left": top.head(2).overall.mean(), "best 5 left": top.head(5).overall.mean(),
            "left over the usual late pick": (u.overall > late.median()).sum() / n, "typical starter": best.overall.median(),
            "start at once, drafted": (~s.undrafted).sum() / s.season.nunique() if len(s) else 0.0,
            "undrafted": s.undrafted.sum() / s.season.nunique() if len(s) else 0.0,
        })  # fmt: skip
    # Real classes of 2013 to 2021 beside this world's first classes drafted on film.
    real = json.loads((ROOT / "data/real-world/undrafted_breakouts.json").read_text())
    real = real["a class by round and NFL year, classes of 2013 to 2021"]
    m["round"] = m.id.map(p.drop_duplicates("id").set_index("id")["round"]).fillna(0).astype(int).where(~m.undrafted, 0)
    for k, years in ((1, 5), (2, 4), (4, 2)):
        lo, hi = since if k > 1 else since - 1, int(m.season.max()) - years + 1
        if hi < lo:
            continue
        ours = breakouts.by_round(m, (lo, hi), years)
        print(f"\n## {name}: a class by round, NFL years 1 to {years}, classes {lo} to {hi} / real")
        for what, rows in ours.items():
            print(what)
            for who, v in rows.items():
                r = real[what][who][:years]
                print(f"  {who:10}", "  ".join(f"{a:5.1f}/{b:<5.1f}" for a, b in zip(v, r)))
    print(f"\n## {name}: whom the drafts leave, classes since {since}, a year\n")
    print(pd.DataFrame(rows).to_string(index=False, float_format=lambda x: f"{x:.1f}"))


def stuck(name, folder, classes):
    m, p = careers(folder), pros(folder)
    p = p[p.group.notna() & (p.group != "ST")]
    if p.season.nunique() < 2:
        return
    print(f"\n## {name}: where they get stuck\n")
    ends = p[p.when == "01"].merge(m[["id", "season", "share"]], on=["id", "season"], how="left").fillna({"share": 0})
    bar = ends[ends.share >= 0.5].groupby("pos").overall.quantile([0.25, 0.5]).unstack()
    print("the men who start, overall (a quarter are below, half are below)")
    print(bar.round(1).T.to_string())
    ends["good"] = ends.overall >= ends.pos.map(bar[0.25])
    ends["nfl_year"] = ends.season - ends.entry + 1
    c = ends[ends.entry.between(*classes) & ends.nfl_year.between(1, 8)]
    n = classes[1] - classes[0] + 1
    rows = []
    for (undrafted, year), d in c.groupby(["undrafted", "nfl_year"]):
        g = d[d.good]
        rows.append({
            "who": "undrafted" if undrafted else "drafted", "NFL year": year, "in football": len(d) / n,
            "on a club": (d.team >= 0).sum() / n, "on the 53": d.status.isin(["roster", "reserve"]).sum() / n,
            "overall": d.overall.mean(), "best tenth": d.overall.quantile(0.9), "good enough": len(g) / n,
            "of them on the 53": g.status.isin(["roster", "reserve"]).sum() / n, "starting": (g.share >= 0.5).sum() / n,
            "a quarter of the snaps": (g.share >= 0.25).sum() / n,
        })  # fmt: skip
    print("\na class on 1 January after each NFL year; good enough: as good as the weakest quarter of starters")
    print(pd.DataFrame(rows).to_string(index=False, float_format=lambda x: f"{x:.1f}"))

    c = c.assign(ahead=c.overall - c.pos.map(bar[0.25])).sort_values("season")
    c["gain"] = c.groupby("id").overall.shift(-1) - c.overall
    c["next"] = c.groupby("id").season.shift(-1)
    g = c[(c.next == c.season + 1) & c.nfl_year.between(1, 5)]
    where = np.select(
        [g.share >= 0.5, g.share >= 0.15, g.status.isin(["roster", "reserve"]), g.status == "squad"],
        ["1 starts", "2 plays some", "3 on the 53", "4 practice squad"], "5 no club",
    )  # fmt: skip
    print("\na year's gain in overall, by what he does and his NFL year")
    print(
        g.groupby([np.where(g.undrafted, "undrafted", "drafted"), where, "nfl_year"])
        .gain.mean().unstack().round(2).to_string()
    )  # fmt: skip
    print("\nhow far below that bar the undrafted stand after their first NFL year, and how many a class")
    y1 = c[c.undrafted & (c.nfl_year == 1)]
    print((pd.cut(-y1.ahead, [-99, 0, 2, 4, 6, 8, 10, 15, 99]).value_counts(sort=False) / n).round(1).to_string())


def what_if(name, folder, since=2029):
    """TRIAL: who would start if clubs held it against a man that they passed
    on him, for sizes of it (`world::pro`, `unproven`)."""
    m, p = careers(folder), pros(folder)
    p = p[(p.when == "09") & (p.year >= since) & (p.status == "roster") & p.pos.isin(list(STARTERS))].copy()
    slots = {**STARTERS, "CB": 3}
    m = m.assign(snaps=m.off + m["def"])
    parts = []
    for y, d in p.groupby("year"):
        b = m[m.season < y].groupby("id").agg(snaps=("snaps", "sum"), years=("season", "size"))
        l = m[(m.season == y - 1) & (m.starts >= 8)].set_index(["id", "team"]).index
        d = d.join(b, on="id").fillna({"snaps": 0, "years": 0})
        d["held"] = [k in l for k in zip(d.id, d.team)]
        parts.append(d)
    d = pd.concat(parts)
    d["shown"], n = d.snaps / 900 + 0.25 * d.years, d.year.nunique()
    late = [1.0, 0.0, 0.05, 0.15, 0.3, 0.4, 0.55, 0.8]
    early = [1.0, 0.0, 0.25, 0.4, 0.6, 0.7, 0.8, 0.9]
    even = [1.0, 0.0, 0.1, 0.2, 0.4, 0.55, 0.7, 0.85]
    rng = np.random.default_rng(7)
    miss = rng.normal(size=len(d)) * 1.8 / (1 + 0.4 * d.years)
    nfl = (d.year - d.entry + 1).clip(1, 6)
    print(f"\n## {name}: what if, starters a year by round (1-7, undrafted), NFL years 1, 2, 3 and the undrafted in 100; the starters' overall")
    m["round"] = m.id.map(p.drop_duplicates("id").set_index("id")["round"]).fillna(0).astype(int)
    s = m[(m.season >= since) & (m.share >= 0.5)]
    row = lambda x, k: " ".join(f"{(x[x.k == k]['round'] == r).sum() / n:5.1f}" for r in [1, 2, 3, 4, 5, 6, 7, 0])
    s = s.assign(k=s.season - s.entry + 1)
    for k in (1, 2, 3):
        print(f"  played  year {k}: {row(s, k)}   {100 * s.undrafted.mean():.1f}")
    for shape, table in (("late", late), ("even", even), ("early", early)):
        for size in (0, 3, 5, 7, 9, 12) if shape == "even" else (5, 9):
            for years in (0.25, 0.4):
                shown = d.snaps / 900 + years * d.years
                v = d.overall + miss + 1.5 * (d.held & (d.age < 32)) - (d.age - 30).clip(lower=0) * 0.6
                v -= size * d["round"].map(dict(enumerate(table))) * (1 - shown).clip(lower=0)
                on = v.groupby([d.year, d.team, d.pos]).rank(ascending=False, method="first") <= d.pos.map(slots)
                x = d[on].assign(k=nfl[on])
                print(f"  {shape:5} {size:2} {years}: " + " | ".join(row(x, k) for k in (1, 2, 3)) + f" | {100 * x.undrafted.mean():.1f}  {x.overall.mean():.2f}")
    print("  overall on 1 September, on the 53, NFL year 1: " + str(d[nfl == 1].groupby("round").overall.mean().round(1).to_dict()))
    top = d[(nfl == 1) & d.undrafted]
    print("  undrafted rookies on the 53 by position a year " + str((top.groupby("pos").size() / n).round(1).to_dict()))


def main():
    lo, hi, years, first = map(int, sys.argv[1:5])
    arms = dict(a.split("=", 1) for a in sys.argv[5:])
    for name, path in arms.items():
        if path.endswith((".csv", ".csv.gz")):
            d = pd.read_csv(path, usecols=["date", "id", "level", "age", "pos", "overall", "pick"])
            best(name, d[d.level == "NFL"])
            moves(name, d[d.level == "NFL"])
        elif (pathlib.Path(path) / "pros.csv").exists():
            p = pd.read_csv(f"{path}/pros.csv")
            best(name, p[p.team >= 0])
            moves(name, p[p.team >= 0])
    arms = {n: p for n, p in arms.items() if not p.endswith((".csv", ".csv.gz"))}
    if not arms:
        return
    side_by_side(arms, (lo, hi), years, first)
    for name, folder in arms.items():
        by_year(name, folder)
        arrivals(name, folder)
        stuck(name, folder, (lo, hi))
        what_if(name, folder)


if __name__ == "__main__":
    main()
