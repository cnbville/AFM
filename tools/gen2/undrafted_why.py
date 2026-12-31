"""Why the starters nobody drafted start, position by position: too few men
drafted there, men the grade missed, men who changed position, or clubs who
play them over better ones.

    python3 -I tools/gen2/undrafted_why.py <first season> <last season> NAME=FOLDER ...

FOLDER is a whole artifact of the Draft check's `growth` (`misses.py` reads the
same). Ratings only say why; no draft reads them. Real, 2013-25, from
`career_order.json` and its snap counts.
"""

import importlib.util
import pathlib
import sys

import numpy as np
import pandas as pd

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("misses", HERE / "misses.py")
mi = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mi)
SPOTS, show = mi.SPOTS, mi.show
# starters a season, undrafted in 100 of them, men with a quarter of the snaps, undrafted in 100, picks a draft
REAL = {"QB": (29.8, 3.6, 40.3, 6.7, 11.6), "RB": (19.1, 8.9, 59.2, 17.7, 22.6), "WR": (75.4, 15.5, 122.8, 20.4, 31.8),
        "TE": (32.1, 10.3, 69.6, 17.9, 14.5), "OT": (61.5, 14.9, 83.0, 17.9, 18.7), "IOL": (95.8, 15.9, 123.7, 18.7, 25.0),
        "CB": (81.8, 16.2, 123.5, 19.7, 32.7), "S": (67.3, 16.7, 92.5, 19.0, 18.8)}


def main(first, last, arms):
    cs, ps, fs, ms = (pd.concat(x, ignore_index=True) for x in zip(*(mi.load(*a.split("=", 1)) for a in arms)))
    n = (last - first + 1) * len(arms)
    key = ["world", "id"]
    # His position in the season and at his first September.
    now = ps[["world", "id", "year", "pos", "overall", "bar", "grade", "depth", "club_rank", "ahead"]].rename(columns={"pos": "spot"})
    cs = cs.merge(now, on=["world", "id", "year"], how="left")
    cs["spot"] = cs.spot.fillna(cs.pos)
    at = fs.sort_values("year").drop_duplicates(key, keep="last").set_index(key).pos.rename("drafted_at")
    cs = cs.join(at, on=key)
    cs["und"] = cs["pick"] == 0
    cs["k"] = cs.year - cs.entry + 1
    st = cs[(cs.share >= 0.5) & cs.year.between(first, last)]
    q = cs[(cs.share >= 0.25) & cs.year.between(first, last)]
    dr = fs[fs.year.between(first - 4, last)].merge(cs.drop_duplicates(key)[["world", "id", "entry", "pick"]], on=key, how="left")
    dr = dr[(dr.entry == dr.year)]
    t = pd.DataFrame({
        "starters": st.groupby("spot").size() / n, "undrafted in 100": 100 * st.groupby("spot").und.mean(),
        "quarter men": q.groupby("spot").size() / n, "undrafted in 100 of them": 100 * q.groupby("spot").und.mean(),
        "picks a draft": dr[dr["pick"] > 0].groupby("pos").size() / len(arms) / (last - first + 5),
        "undrafted starters": st[st.und].groupby("spot").size() / n,
    })
    r = pd.DataFrame(REAL, index=["r starters", "r und", "r quarter", "r und q", "r picks"]).T
    t = t.join(r).reindex(SPOTS)
    for a in sorted(cs.world.unique()):
        x = st[st.world == a]
        t[a] = 100 * x.groupby("spot").und.mean()
    show("Who starts", t)
    show("Undrafted starters by where the draft had them (down: now)", pd.crosstab(st[st.und].spot, st[st.und].drafted_at.fillna("-")) / n, 2)
    show("Drafted starters by where the draft had them (down: now)", pd.crosstab(st[~st.und].spot, st[~st.und].drafted_at.fillna("-")) / n, 2)
    x = st[st.und]
    show("Undrafted starters by NFL year", pd.crosstab(x.spot, x.k.clip(1, 9)).reindex(SPOTS) / n, 2)
    show("... in 100 starters of that year", 100 * st.pivot_table(index="spot", columns=st.k.clip(1, 9), values="und").reindex(SPOTS))
    show("All starters by NFL year", pd.crosstab(st.spot, st.k.clip(1, 9)).reindex(SPOTS) / n, 1)

    # The same number of men, the best by overall on September 1, by the clubs' own grade.
    p = ps[ps.year.between(first, last)].copy()
    p["und"] = p["pick"] == 0
    take = st.groupby(["world", "year", "spot"]).size().rename("take").reset_index().rename(columns={"spot": "pos"})
    p = p.merge(take, on=["world", "year", "pos"], how="left")
    out = {}
    for what, x in [("all", p), ("with a club", p[p.on])]:
        for by in ("overall", "grade"):
            if x[by].notna().mean() < 0.5:
                continue
            rk = x.groupby(["world", "year", "pos"])[by].rank(ascending=False, method="first")
            out[f"best by {by}, {what}"] = 100 * x[rk <= x["take"]].groupby("pos").und.mean()
    out["the men who start"] = 100 * p[p.share >= 0.5].groupby("pos").und.mean()
    # The best at each club, one a place.
    y = p[p.on & (p.club_rank <= p.pos.map(mi.SLOTS))]
    out["best at their clubs"] = 100 * y.groupby("pos").und.mean()
    show("Undrafted in 100 of the best, as many as start", pd.DataFrame(out).reindex(SPOTS))
    o = p[p.on]
    show("How good, over the bar", pd.DataFrame({
        "drafted starters": (o.overall - o.bar)[(o.share >= .5) & ~o.und].groupby(o.pos).mean(),
        "undrafted starters": (o.overall - o.bar)[(o.share >= .5) & o.und].groupby(o.pos).mean(),
        "drafted who sit": (o.overall - o.bar)[(o.share < .25) & ~o.und].groupby(o.pos).mean(),
        "undrafted who sit": (o.overall - o.bar)[(o.share < .25) & o.und].groupby(o.pos).mean(),
        "men a club": o.groupby("pos").size() / n / 32, "undrafted in 100 of them": 100 * o.und.groupby(o.pos).mean(),
        "starter spread": o[o.share >= .5].groupby("pos").overall.std(), "bar": o.groupby("pos").bar.mean(), "usual": o.groupby("pos").usual.mean(),
    }).reindex(SPOTS))

    # A class against its own draft: overall of the men by pick, and after.
    d = dr.copy()
    d["band"] = pd.cut(d["pick"], [-1, 0, 32, 64, 105, 176, 300], labels=["none", "1-32", "33-64", "65-105", "106-176", "177+"])
    rk = d[d["pick"] == 0].groupby(["world", "year", "pos"]).overall.rank(ascending=False, method="first")
    d["band"] = d.band.astype(str)
    d.loc[rk[rk <= 5].index, "band"] = "best 5 left"
    five = p0 = ps[["world", "id", "year", "overall", "bar", "share"]].rename(columns={"overall": "o"})
    order = ["1-32", "33-64", "65-105", "106-176", "177+", "best 5 left"]
    show("Overall on draft day by band", d.pivot_table(index="pos", columns="band", values="overall").reindex(SPOTS)[order])
    d2 = d[d.year.between(first - 4, last - 4)]
    grow = {}
    for k in (1, 2, 3, 4):
        z = d2.assign(y=d2.year + k).merge(p0.rename(columns={"year": "y"}), on=["world", "id", "y"], how="inner")
        z["gain"] = z.o - z.overall
        grow[k] = z.pivot_table(index="pos", columns="band", values="gain").reindex(SPOTS)[order]
        show(f"Gained from draft day to September {k + 1} of his career", grow[k])
    z = d2.merge(cs[(cs.share >= .5)].groupby(key).agg(first_start=("k", "min"), n=("k", "size")).reset_index(), on=key, how="left")
    z["ever"] = z.first_start.le(5)
    show("Ever start in five years, in 100, by band", 100 * z.pivot_table(index="pos", columns="band", values="ever").reindex(SPOTS)[order])
    e = z[(z["pick"] == 0) & z.ever].copy()
    show("Undrafted who start: men a class, by place in the grade, less the picks there",
         pd.DataFrame({"men a class": e.groupby("pos").size() / len(arms) / 7,
                       "overall": e.groupby("pos").overall.mean(), "grade": e.groupby("pos").grade.mean(),
                       "grade of picks 177+": z[z.band == "177+"].groupby("pos").grade.mean(),
                       "grade of 106-176": z[z.band == "106-176"].groupby("pos").grade.mean(),
                       "first start": e.groupby("pos").first_start.mean()}).reindex(SPOTS))
    z["place"] = z.groupby(["world", "year", "pos"]).grade.rank(ascending=False, method="first")
    z["over_n"] = pd.cut(z.place / z.pos.map(mi.PICKS), [0, .5, 1, 1.25, 1.5, 2, 3, 99])
    show("Undrafted who start in five years, men a class by place in the grade over the picks there",
         z[(z["pick"] == 0) & z.ever].pivot_table(index="pos", columns="over_n", values="id", aggfunc="size", observed=False).reindex(SPOTS) / len(arms) / 7, 2)
    show("All undrafted, in 100 who start, same places",
         100 * z[(z["pick"] == 0)].pivot_table(index="pos", columns="over_n", values="ever", observed=False).reindex(SPOTS))
    show("Drafted, in 100 who start, same places",
         100 * z[(z["pick"] > 0)].pivot_table(index="pos", columns="over_n", values="ever", observed=False).reindex(SPOTS))


if __name__ == "__main__":
    main(int(sys.argv[1]), int(sys.argv[2]), sys.argv[3:])
