"""Why an open career's first-rounders never start and its starters went
undrafted, man by man; and who is ready early (receivers, safeties) and who
lasts (the rush) beside the men who start.

Reads whole artifacts of the Draft check's `growth`:

    python3 -I tools/gen2/misses.py <first season> <last season> NAME=FOLDER ...

A starter plays half his side's snaps over a season, as in
`data/real-world/scripts/career_order.py`. The bar at a position is what the
lowest quarter of a season's starters there rate on September 1. The ratings
only say why; no draft reads them, and nothing here may teach the grade.
Real: of picks 1-32 of 2013-21, 7.3 in 100 never started a season in five years
(QB 14, RB 17, WR 8, OT 3, IOL 0, EDGE 11, DT 11, LB 4, CB 4, S 6, TE 0 of 9).
"""

import pathlib
import sys

import numpy as np
import pandas as pd

pd.set_option("display.width", 250)
SPOTS = ["QB", "RB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S"]
SLOTS = {"QB": 1, "RB": 1, "WR": 3, "TE": 1, "OT": 2, "IOL": 3, "EDGE": 2, "DT": 2, "LB": 2, "CB": 2, "S": 2}
PICKS = {"QB": 12, "RB": 23, "WR": 32, "TE": 15, "OT": 17, "IOL": 28, "EDGE": 27, "DT": 26, "LB": 25, "CB": 31, "S": 21}
REAL_NEVER = {"QB": 14, "RB": 17, "WR": 8, "TE": 0, "OT": 3, "IOL": 0, "EDGE": 11, "DT": 11, "LB": 4, "CB": 4, "S": 6}


def load(name, folder):
    d = pathlib.Path(folder)
    c = pd.read_csv(d / "draft-check.pros/careers.csv")
    c = c[(c.year > 0) & (c.entry > 0) & c.pos.isin(SPOTS)].rename(columns={"def": "de"})
    side = c.groupby("year")[["off", "de"]].sum() / 11 / 32
    c["share"] = np.maximum(c.off / c.year.map(side.off), c.de / c.year.map(side.de)).fillna(0)
    p = pd.read_csv(d / "draft-check.pros/pros.csv")
    p["year"] = p.date.str[:4].astype(int)
    p = p[(p.date.str[5:] == "09-01") & p.pos.isin(SPOTS)].copy()
    p = p.merge(c[["id", "year", "share", "games", "ir_weeks"]], on=["id", "year"], how="left", suffixes=("_last", ""))
    p["share"] = p.share.fillna(0)
    p["on"] = (p.team >= 0) & p.status.isin(["roster", "reserve"])
    bar = p[p.share >= 0.5].groupby(["year", "pos"]).overall.agg(bar=lambda v: v.quantile(0.25), usual="median")
    p = p.merge(bar.reset_index(), on=["year", "pos"], how="left")
    p["club_rank"] = p[p.on].groupby(["year", "team", "pos"]).overall.rank(ascending=False, method="first")
    p["ahead"] = p.club_rank.isna() | (p.club_rank > p.pos.map(SLOTS))
    f = pd.read_csv(d / "draft-check.pros/draft.csv", low_memory=False)
    m = pd.read_csv(d / "draft-check.men.csv.gz")
    m = m[m.date.str[5:] == "01-01"].assign(year=lambda x: x.date.str[:4].astype(int))
    for x in (c, p, f, m):
        x["world"] = name
    return c, p, f, m


def show(title, t, digits=1):
    print(f"\n## {title}\n")
    print(t.round(digits).to_string(na_rep="-"))


def never(x):
    return 100 * (x == 0).mean()


def evidence(near, facts, one):
    """The best the card's own facts could do at each position."""
    out = {}
    for pos in SPOTS:
        x = near[near.pos == pos].copy()
        c = [f for f in dict.fromkeys(facts) if x[f].notna().mean() > 0.5 and x[f].nunique() > 3
             and f not in ("film", "stats", "playing", "awards", "tests", "grade", "overall", "prime", "body", "skills")]
        a = x[c].fillna(x[c].median())
        a = ((a - a.mean()) / (a.std() + 1e-9)).to_numpy()
        fold = x.world.str[-3:] + x.year.astype(str)
        guess = np.zeros(len(x))
        for k in fold.unique():
            t = (fold != k).to_numpy()
            m = a[t].T @ a[t] + 30 * np.eye(len(c))
            mean = x.overall[t].mean()
            guess[~t] = mean + a[~t] @ np.linalg.solve(m, a[t].T @ (x.overall[t] - mean))
        x["guess"] = guess
        take = one[one.pos == pos].groupby(["world", "year"]).size().rename("take").reset_index()
        x = x.merge(take, on=["world", "year"], how="left")
        g = x.groupby(["world", "year"])
        r = {}
        for k in ("grade", "guess", "overall"):
            top = x[g[k].rank(ascending=False, method="first") <= x["take"]]
            r[f"agree, {k}"] = np.mean([v[k].corr(v.overall) for _, v in g])
            r[f"never, {k}"] = never(top.started)
            r[f"overall, {k}"] = top.overall.mean()
        out[pos] = r
    return pd.DataFrame(out).T


def main(first, last, arms):
    cs, ps, fs, ms = (pd.concat(x, ignore_index=True) for x in zip(*(load(*a.split("=", 1)) for a in arms)))
    key = ["world", "id"]
    drafts = (first - 4, last - 4)
    five = cs[(cs.year - cs.entry).between(0, 4)].groupby(key).agg(
        started=("share", lambda v: (v >= 0.5).sum()), best=("share", "max"), pick=("pick", "first"), entry=("entry", "first")
    )
    fs = fs[(fs.year.between(*drafts)) & fs.pos.isin(SPOTS)].merge(five, left_on=key, right_index=True, how="left")
    fs[["started", "best", "pick"]] = fs[["started", "best", "pick"]].fillna(0)
    fs.loc[fs.entry != fs.year, ["pick"]] = np.nan  # he went back to school
    fs = fs[fs.pick.notna() | fs.filmed.eq(0)].copy()
    fs["pick"] = fs.pick.fillna(0)
    group = fs.groupby(["world", "year", "pos"])
    fs["by_overall"], fs["by_grade"] = (group[k].rank(ascending=False, method="first") for k in ("overall", "grade"))
    usual = ps.drop_duplicates(["world", "year", "pos"]).set_index(["world", "year", "pos"])[["bar", "usual"]]
    fs = fs.merge(usual.reset_index(), on=["world", "year", "pos"], how="left")
    fs["over_bar"] = fs.overall - fs.bar

    one = fs[fs.pick.between(1, 32)].copy()
    one["n"] = one.groupby(["world", "year", "pos"]).id.transform("size")
    n = one.groupby(["world", "year", "pos"]).size().rename("take").reset_index()
    g = fs.merge(n, on=["world", "year", "pos"], how="left")
    ideal, graded = g[g.by_overall <= g["take"]], g[g.by_grade <= g["take"]]
    t = pd.DataFrame({
        "first-rounders": one.groupby("pos").size(),
        "never started": one.groupby("pos").started.agg(never),
        "real": pd.Series(REAL_NEVER),
        "same number by grade": graded.groupby("pos").started.agg(never),
        "same number by overall": ideal.groupby("pos").started.agg(never),
        "their overall": one.groupby("pos").overall.mean(),
        "best men's overall": ideal.groupby("pos").overall.mean(),
        "over the bar": one.groupby("pos").over_bar.mean(),
        "best men's over it": ideal.groupby("pos").over_bar.mean(),
    }).reindex(SPOTS).astype(float)
    t.loc["all"] = [len(one), never(one.started), 7.3, never(graded.started), never(ideal.started), one.overall.mean(),
                    ideal.overall.mean(), one.over_bar.mean(), ideal.over_bar.mean()]
    show(f"Picks 1-32 of {drafts[0]} to {drafts[1]}, never a starter in five years, in 100", t)

    # What stood in the way, a man and season.
    y = one[["world", "id", "year", "pos", "started", "over_bar"]].rename(columns={"year": "entry", "pos": "drafted_at"})
    y = y.loc[y.index.repeat(5)].assign(k=np.tile(range(5), len(y)))
    y["year"] = y.entry + y.k
    y = y.merge(ps.drop(columns="entry"), on=["world", "id", "year"], how="left")
    y["gap"], y["ahead"] = y.overall - y.bar, y.ahead.ne(False)
    y["on"], y["games"] = y.on.eq(True), y.games.fillna(0)
    y["why"] = np.select(
        [y.share >= 0.5, y.overall.isna(), ~y.on, y.games < 9, y.gap < 0, y.ahead],
        ["starts", "out of football", "no club or squad", "hurt or sat most games", "under the bar", "over it, better men ahead"],
        "over it, best at his club, sat",
    )
    for who, x in [("never started", y[y.started == 0]), ("started", y[y.started > 0])]:
        w = pd.crosstab(x.k + 1, x.why, normalize="index") * 100
        w["overall less bar"] = x.groupby(x.k + 1).gap.mean()
        w["overall"] = x.groupby(x.k + 1).overall.mean()
        show(f"First-rounders who {who}: their five years, in 100 men", w)
    x = y[y.started == 0]
    w = pd.crosstab(x.drafted_at, x.why, normalize="index") * 100
    w["moved position"] = 100 * (x.pos.notna() & (x.pos != x.drafted_at)).groupby(x.drafted_at).mean()
    w["at the draft less bar"] = x.groupby("drafted_at").over_bar.mean()
    w["year 3 less bar"] = x[x.k == 2].groupby("drafted_at").gap.mean()
    w["year 5 less bar"] = x[x.k == 4].groupby("drafted_at").gap.mean()
    show("The same for those who never started, by position", w.reindex(SPOTS))

    y["on_draft_day"] = np.where(y.over_bar < 0, "under the bar then", "over it then")
    w = pd.crosstab([y.on_draft_day, y.k + 1], y.why, normalize="index") * 100
    show("Every first-rounder, by where he stood on draft day", w)

    late = y[(y.k > 0) & (y.why == "over it, better men ahead")]
    ahead = late.merge(ps[ps.on], on=["world", "year", "team", "pos"], suffixes=("", "_o"))
    ahead = ahead[(ahead.id != ahead.id_o) & (ahead.club_rank_o < ahead.club_rank)]
    print("\nMen ahead of a first-rounder over the bar: age", ahead.age_o.mean().round(1), "31 or older in 100",
          round(100 * (ahead.age_o >= 31).mean(), 1), "first-rounders themselves", round(100 * ahead.pick_o.between(1, 32).mean(), 1),
          "undrafted", round(100 * (ahead.pick_o == 0).mean(), 1), "better by", (ahead.overall_o - ahead.overall).mean().round(1))

    # Never starting by how good he was on draft day.
    b = pd.cut(one.over_bar, [-99, -8, -6, -4, -2, 0, 2, 99])
    show("Picks 1-32 by their overall less the bar on draft day",
         one.groupby(b, observed=False).agg(men=("id", "size"), never=("started", never)))
    for lo, hi in [(1, 10), (11, 20), (21, 32), (33, 64), (65, 105)]:
        x = fs[fs.pick.between(lo, hi)]
        print(f"picks {lo}-{hi}: never {never(x.started):.1f}, over the bar {x.over_bar.mean():.1f}, spread {x.over_bar.std():.1f}")

    # The undrafted who start.
    st = cs[(cs.share >= 0.5) & cs.year.between(first, last)]
    und = st[(st["pick"] == 0)]
    share = pd.DataFrame({"undrafted in 100 starters": 100 * (st["pick"] == 0).groupby(st.pos).mean()}).reindex(SPOTS)
    class_ = fs.copy()
    class_["top"] = class_.by_overall <= class_.pos.map(PICKS)
    class_["topgrade"] = class_.by_grade <= class_.pos.map(PICKS)
    class_["und"] = class_["pick"] == 0
    ever = class_[class_.und & (class_.started > 0)]
    share["ever-starters undrafted, men"] = ever.groupby("pos").size()
    share["good enough by overall"] = 100 * ever.groupby("pos").top.mean()
    share["good enough by grade"] = 100 * ever.groupby("pos").topgrade.mean()
    share["their over the bar"] = ever.groupby("pos").over_bar.mean()
    dr = class_[~class_.und & (class_.started > 0) & (class_["pick"] > 32)]
    share["drafted later, who start"] = dr.groupby("pos").over_bar.mean()
    share["best by overall, undrafted"] = 100 * class_[class_.top].groupby("pos").und.mean()
    show(f"Starters of {first} to {last} and the undrafted among them", share)
    print("undrafted starters a season", round(len(und) / (last - first + 1) / len(arms), 1), "in 100", round(100 * len(und) / len(st), 1))
    if len(ever):
        q = ps[["world", "id", "year", "overall", "bar"]].merge(ever[["world", "id", "year"]].rename(columns={"year": "e"}), on=key)
        print("their overall less the bar by year:", (q.overall - q.bar).groupby(q.year - q.e + 1).mean().round(1).head(6).to_dict())

    # How the orders agree, and what the grade misses.
    rows = {}
    near = class_[(class_.by_grade <= 2 * class_.pos.map(PICKS)) | (class_.by_overall <= 2 * class_.pos.map(PICKS))].copy()
    body = ms[["world", "id", "year", "body", "skills"]]
    near = near.merge(body, on=["world", "id", "year"], how="left")
    facts = [c for c in near.columns[near.columns.get_loc("tests") + 1 :] if pd.api.types.is_numeric_dtype(near[c])
             and c not in ("started", "best", "pick", "entry", "by_overall", "by_grade", "bar", "usual", "over_bar", "top", "topgrade", "und")]
    facts = ["film", "stats", "playing", "awards", "age", "tests", "stars", *facts]
    for pos in SPOTS:
        x = near[near.pos == pos].copy()
        for k in ("overall", "grade"):
            x[k + "_d"] = x[k] - x.groupby(["world", "year"])[k].transform("mean")
        slope = np.polyfit(x.grade_d, x.overall_d, 1)[0]
        x["miss"] = x.overall_d - slope * x.grade_d
        r = {"agree": x.grade_d.corr(x.overall_d), "overall spread": x.overall_d.std(), "miss spread": x.miss.std()}
        e = x.miss
        with np.errstate(all="ignore"):
            cor = {f: x[f].fillna(x[f].median()).corr(e) for f in dict.fromkeys(facts) if x[f].nunique() > 3}
        r["what it misses"] = ", ".join(f"{k} {v:+.2f}" for k, v in sorted(cor.items(), key=lambda z: -abs(z[1]))[:8] if v == v)
        rows[pos] = r
    show("The grade beside the overall, men near the draft", pd.DataFrame(rows).T.infer_objects(), 2)
    show("How far the same facts could order them (weights from the overall, their class left out; a yardstick, never a teacher)",
         evidence(near, facts, one), 2)

    # Who is ready early.
    col = ms[(ms.level != "NFL") & ms.year.between(first - 3, last)].copy()
    col["yr"] = col.year - col["class"]
    col["rank"] = col.groupby(["world", "year", "pos"]).overall.rank(ascending=False, method="first")
    ent = cs.drop_duplicates(key).set_index(key)[["entry", "pick", "born"]]
    col = col.join(ent, on=key, rsuffix="_pro")
    col["gone"] = (col.entry == col.year) & (col.pick_pro > 0 if "pick_pro" in col else col["pick"] > 0)
    top = col[(col["rank"] <= col.pos.map(PICKS)) & col.yr.between(3, 7)]
    r = {}
    for pos in SPOTS:
        x, z = top[top.pos == pos], col[(col.pos == pos)]
        d = {f"best men, year {k}": 100 * (x.yr == k).mean() for k in (3, 4, 5)}
        d["year 3 of them drafted"] = 100 * x[x.yr == 3].gone.mean()
        d["year 4 of them drafted"] = 100 * x[x.yr == 4].gone.mean()
        for k in (2, 3, 4, 5):
            v = z[z.yr == k].groupby(["world", "year"]).overall.apply(lambda s: s.nlargest(15).mean())
            d[f"top 15 of year {k}"] = v.mean()
        pk = z[z.gone]
        d["picks 22 or younger"] = 100 * ((pk.year - pk.born) <= 22).mean()
        d["picks in year 3"] = 100 * (pk.yr == 3).mean()
        r[pos] = d
    show("The best men in college, 1 January", pd.DataFrame(r).T)

    # Who lasts.
    x = ps[ps.year.between(first, last)].copy()
    old = x.age >= 31
    r = pd.DataFrame({
        "snaps 31+": 100 * x[old].groupby("pos").share.sum() / x.groupby("pos").share.sum(),
        "men with a club 31+": 100 * (old & x.on).groupby(x.pos).sum() / x.on.groupby(x.pos).sum(),
        "over the bar, 31+": (x.overall - x.bar)[old & x.on].groupby(x.pos).mean(),
        "over the bar, 26-28": (x.overall - x.bar)[x.age.between(26, 28) & x.on].groupby(x.pos).mean(),
        "over the bar men who start, 31+": 100 * (x.share >= 0.5)[old & x.on & (x.overall >= x.bar)].groupby(x.pos).mean(),
        "over the bar men who start, 26-28": 100 * (x.share >= 0.5)[x.age.between(26, 28) & x.on & (x.overall >= x.bar)].groupby(x.pos).mean(),
        "good, no club, 31+": 100 * (~x.on)[old & (x.overall >= x.bar)].groupby(x.pos).mean(),
    })
    nxt = x[["world", "id", "year", "overall", "on"]].assign(year=x.year - 1)
    z = x[x.on & (x.overall >= x.bar - 3) & (x.year < last)].merge(nxt, on=["world", "id", "year"], how="left", suffixes=("", "_n"))
    z["left"] = ~z.on_n.eq(True)
    z["change"] = z.overall_n - z.overall
    for lo, hi in ((27, 28), (29, 30), (31, 32), (33, 40)):
        a = z[z.age.between(lo, hi)]
        r[f"leave {lo}-{hi}"] = 100 * a.groupby("pos").left.mean()
    for lo, hi in ((27, 28), (29, 30), (31, 32)):
        r[f"a year {lo}-{hi}"] = z[z.age.between(lo, hi)].groupby("pos").change.mean()
    show(f"Who lasts, seasons {first} to {last}", r.reindex(SPOTS))


if __name__ == "__main__":
    main(int(sys.argv[1]), int(sys.argv[2]), sys.argv[3:])
