"""Late risers, position changes and small colleges' stars, one career beside
another (Open development and a standard career on the same world).

Reads the men's files `open_check` writes (every college man and pro on
1 January, 15 July and 1 September):

    python3 -I tools/gen2/risers.py standard=a.men.csv.gz open=b.men.csv.gz

The drafts of the first years are men the world made before the career
started, and a boy of 14 on the first day is drafted seven or eight years on,
so the drafts are read four years at a time. Real figures: draft picks by stars, On3's
own drafts of 2017 to 2026; position changes, ESPN rosters 2022-25
(`data/real-world/scripts/roster_counts.py`); picks from below the FCS,
`nfl_draft_by_college.csv`.
"""

import sys

import numpy as np
import pandas as pd

GROUP = {
    "OT": "OL", "IOL": "OL", "EDGE": "DL", "DT": "DL", "CB": "DB", "S": "DB",
    "K": "ST", "P": "ST", "LS": "ST",
}
SMALL = ["D2", "NAIA", "D3", "JUCO"]
TIERS = ["FBS", "FCS", "Small"]


def load(path):
    d = pd.read_csv(path, dtype={"road": "string", "pos": "category", "level": "category", "best_other": "category"})
    d["pos"] = d.pos.astype(str)
    d["level"] = d.level.astype(str)
    d["tier"] = d.level.where(~d.level.isin(SMALL), "Small")
    d["group"] = d.pos.replace(GROUP)
    d["year"] = d.date.str[:4].astype(int)
    d["when"] = d.date.str[5:7]
    return d


def table(name, rows):
    print(f"\n## {name}\n")
    t = pd.DataFrame(rows)
    print(t.to_string(index=False, float_format=lambda x: f"{x:.1f}"))


def picks(d):
    """Each year's drafted men as they stood on 15 July, with their first
    college row and their last."""
    summer = d[(d.when == "07") & (d.drafted == d.year)].drop_duplicates("id")
    college = d[d.level != "NFL"].sort_values("date")
    first = college.groupby("id").first()[["walk_on", "tier"]].rename(columns=lambda c: f"first_{c}")
    last = college.groupby("id").last()[["tier", "level"]].rename(columns=lambda c: f"last_{c}")
    return summer.join(first, on="id").join(last, on="id")


def late_risers(arms):
    rows, stars = [], []
    for name, d in arms.items():
        p = picks(d)
        for since in range(p.year.min(), p.year.max() + 1, 4):
            part = p[(p.year >= since) & (p.year < since + 4)]
            n = len(part)
            low = part.stars <= 2
            by = part.groupby("year").stars.apply(lambda s: 100 * (s <= 2).mean())
            rows.append({
                "career": name, "drafts": f"{part.year.min()}-{part.year.max()}", "picks": n,
                "5*": 100 * (part.stars == 5).mean(), "4*": 100 * (part.stars == 4).mean(),
                "3*": 100 * (part.stars == 3).mean(), "2* or fewer": 100 * low.mean(),
                "lowest year": by.min(), "highest year": by.max(),
                "rounds 1-3": 100 * (part[part.pick <= 100].stars <= 2).mean(),
                "came as walk-ons": 100 * part.first_walk_on.mean(),
                "ever at a junior college": 100 * part.road.fillna("").str.contains("JUCO").mean(),
                "last at FCS": 100 * (part.last_tier == "FCS").mean(),
                "last below it": 100 * (part.last_tier == "Small").mean(),
                "started lower, ended FBS": 100 * ((part.last_tier == "FBS") & (part.first_tier.isin(["FCS", "Small"]))).mean(),
            })
        fresh = d[(d.when == "09") & (d["class"] == d.year) & (d.level != "NFL")].drop_duplicates("id")
        drafted = set(d[d.drafted > 0].id)
        last = d.year.max() - 5
        f = fresh[(fresh.year >= fresh.year.min()) & (fresh.year <= last)]
        for s in [5, 4, 3, 2, 0]:
            g = f[f.stars == s] if s else f[f.stars < 2]
            stars.append({"career": name, "stars": s or "none", "freshmen a year": len(g) / max(f.year.nunique(), 1),
                          "drafted in 5 years": 100 * g.id.isin(drafted).mean()})
    table("Draft picks by the stars they signed on, in 100 (real: 14 to 15 with two stars or fewer)", rows)
    table("Freshmen by stars and how many were drafted, in 100", stars)


def risers(arms):
    rows = []
    for name, d in arms.items():
        c = d[d.level != "NFL"]
        fresh = c[(c.when == "09") & (c["class"] == c.year) & (c.age <= 19)].drop_duplicates("id")
        jan = d[d.when == "01"]
        for tier in ["all", *TIERS]:
            for since in sorted(fresh.year.unique()):
                f = fresh[(fresh.year == since) & ((tier == "all") | (fresh.tier == tier))]
                then = jan[jan.year == since + 4]
                if f.empty or then.empty:
                    continue
                old = then[(then.level != "NFL") & (then.age.isin([21, 22])) & ((tier == "all") | (then.tier == tier))]
                # Against the men of his own spot: an overall isn't one scale.
                usual = old.groupby("group").overall.median()
                cut = f.groupby("group").overall.quantile(0.2)
                low = f[f.overall <= f.group.map(cut)]
                top = f[f.overall >= f.group.map(f.groupby("group").overall.quantile(0.8))]
                best = d[(d.year <= since + 5) & (d.year > since)].groupby("id").overall.max()
                now = then.set_index("id").overall
                usual_of = then.drop_duplicates("id").set_index("id").group.map(usual)
                hit = (now >= usual_of).groupby(level=0).first()
                rows.append({"career": name, "tier": tier, "class": since,
                             "bottom fifth": len(low),
                             "reach": 100 * low.id.map(hit).fillna(False).astype(bool).mean(),
                             "still there": 100 * low.id.isin(now.index).mean(),
                             "top fifth reach": 100 * top.id.map(hit).fillna(False).astype(bool).mean()})
                del best
    t = pd.DataFrame(rows)
    t["classes"] = np.where(t["class"] < t["class"].min() + 4, "first four", "later")
    t = t.groupby(["career", "tier", "classes"], sort=False)[["bottom fifth", "still there", "reach", "top fifth reach"]].mean()
    table("Bottom fifth of freshmen who stand at the usual senior's level four Januaries later, in 100", t.reset_index())


def moves(arms):
    rows, tos, ups = [], [], []
    for name, d in arms.items():
        fall = d[(d.when == "09") & (d.level != "NFL")]
        summer = d[(d.when == "07") & (d.level != "NFL")]
        years = sorted(fall.year.unique())
        for a, b in zip(years, years[1:]):
            m = fall[fall.year == a].merge(fall[fall.year == b], on="id")
            at = m[m.program_x == m.program_y]
            for tier in TIERS:
                g = at[at.tier_x == tier]
                went = m[(m.tier_x == tier) & (m.program_x != m.program_y)]
                s = summer[(summer.year == b) & (summer.tier == tier) & ~summer.group.isin(["ST"])]
                rows.append({"career": name, "tier": tier, "fall": b, "returning": len(g),
                             "changed": 100 * (g.group_x != g.group_y).mean(),
                             "changed spot": 100 * (g.pos_x != g.pos_y).mean(),
                             "after year 1": 100 * (g[g.seasons_x == 0].group_x != g[g.seasons_x == 0].group_y).mean(),
                             "movers changed": 100 * (went.group_x != went.group_y).mean(),
                             "better elsewhere": 100 * (s.over > 0).mean(),
                             "by 3 or more": 100 * (s.over > 3).mean()})
            up = m[m.tier_x.isin(["FCS", "Small"]) & (m.tier_y == "FBS")]
            n = len(m[m.tier_x == "FCS"])
            ups.append({"career": name, "fall": b, "FCS men to FBS": (up.tier_x == "FCS").sum(),
                        "in 100 FCS men still playing": 100 * (up.tier_x == "FCS").sum() / max(n, 1),
                        "small to FBS": (up.tier_x == "Small").sum(),
                        "small to FCS": ((m.tier_x == "Small") & (m.tier_y == "FCS")).sum()})
            w = at[at.group_x != at.group_y]
            tos.append(w.assign(career=name, move=w.group_x + " to " + w.group_y)[["career", "move"]])
    t = pd.DataFrame(rows)
    t["falls"] = np.where(t.fall < t.fall.min() + 5, "first five", "later")
    keep = ["returning", "changed", "changed spot", "after year 1", "movers changed", "better elsewhere", "by 3 or more"]
    table("Returning men who changed position group, in 100 a year (real: 4.4 to 6.3)",
          t.groupby(["career", "tier", "falls"], sort=False)[keep].mean().reset_index())
    t["men"] = t.changed.fillna(0) * t.returning
    for c, g in t.groupby("career"):
        by = g.groupby("fall")[["men", "returning"]].sum()
        print(f"{c}, all levels by fall: " + ", ".join(f"{y} {x:.1f}" for y, x in (by.men / by.returning).items()))
    for c, g in pd.concat(tos).groupby("career"):
        v = g.move.value_counts(normalize=True).head(12)
        print(f"{c}: " + ", ".join(f"{k} {100 * x:.0f}%" for k, x in v.items()))
    u = pd.DataFrame(ups)
    u["falls"] = np.where(u.fall < u.fall.min() + 5, "first five", "later")
    table("Men who moved up, a year", u.groupby(["career", "falls"]).mean().drop(columns="fall").reset_index())


def bounces(arms):
    """Whether moved men move back, which spots they move between and a few
    of them, from each 1 September in college."""
    rows = []
    for name, d in arms.items():
        fall = d[(d.when == "09") & (d.level != "NFL") & ~d.group.isin(["ST"])].sort_values(["id", "year"])
        g = fall.groupby("id", sort=False)
        was, at, then = g.pos.shift(1), g.program.shift(1), g.pos.shift(-1)
        year = g.year.shift(1)
        moved = was.notna() & (fall.pos != was) & (fall.program == at) & (fall.year == year + 1)
        seen = moved & then.notna()
        spots = fall[fall.pos != was].groupby("id").pos.apply(list)
        changes = spots.map(len) - 1
        movers = changes >= 1
        back = spots.map(lambda s: any(s[i] == s[i - 2] for i in range(2, len(s))))
        rows.append({"career": name, "moves at one school": int(moved.sum()),
                     "back the next fall, in 100": 100 * (then[seen] == was[seen]).mean(),
                     "men who changed spot": int(movers.sum()),
                     "twice or more, in 100": 100 * (changes[movers] >= 2).mean(),
                     "ever back to an old spot, in 100": 100 * back[movers].mean()})
        m = fall[moved].assign(was=was[moved])
        pair = (m.was + " to " + m.pos).value_counts(normalize=True)
        print(f"{name} spots moved between, in 100 moves: " + ", ".join(f"{k} {100 * x:.1f}" for k, x in pair.head(30).items()))
        print(f"{name} moves examples (FBS, a later fall):")
        later = m[(m.level == "FBS") & (m.year >= fall.year.min() + 6)].sort_values(["year", "id"])
        rows_of = fall.set_index(["id", "year"])
        for k in pair.head(10).index:
            x = later[(later.was + " to " + later.pos) == k]
            for r in x.head(400).itertuples():
                if (r.id, r.year - 1) not in rows_of.index or (r.id, r.year + 1) not in rows_of.index:
                    continue
                a, b = rows_of.loc[(r.id, r.year - 1)], rows_of.loc[(r.id, r.year + 1)]
                if b.pos != r.pos or b.program != r.program:
                    continue
                print(f"  {k}: man {r.id}, {r.stars} stars, age {r.age}, fall {r.year}: {a.overall:.0f} at {r.was} the fall before, "
                      f"{r.overall:.0f} at {r.pos} on the move, {b.overall:.0f} a year later")
                break
    table("Do moved men move back? (college, 1 September)", rows)


def stars(arms):
    rows, who, goes = [], [], []
    for name, d in arms.items():
        jan = d[(d.when == "01") & (d.level != "NFL")]
        first = jan[jan.year == jan.year.min()] if len(jan) else d[d.date == d.date.min()]
        marks = first.groupby("tier").overall.quantile(0.99)
        for y, g in jan.groupby("year"):
            row = {"career": name, "January": y}
            for lvl in ["FBS", "FCS", *SMALL]:
                x = g[g.level == lvl]
                row[lvl] = (x.overall >= marks[lvl if lvl in ("FBS", "FCS") else "Small"]).sum()
                row[f"{lvl} spread"] = x.overall.std()
            rows.append(row)
        late = jan[jan.year >= jan.year.max() - 3]
        for tier in TIERS:
            g = late[late.tier == tier]
            s = g[g.overall >= marks[tier]]
            nxt = d[d.when == "09"].set_index(["id", "year"]).tier
            key = pd.MultiIndex.from_arrays([s.id, s.year])
            to = pd.Series(nxt.reindex(key).to_numpy()).fillna("gone")
            who.append({"career": name, "tier": tier, "mark": marks[tier], "stars a year": len(s) / late.year.nunique(),
                        "in 100 men": 100 * len(s) / max(len(g), 1), "age": s.age.mean(), "all ages": g.age.mean(),
                        "hours' worth": s.hours.mean(), "all": g.hours.mean(),
                        "skills over usual": s.skills.mean() - g.skills.mean(), "body over usual": s.body.mean() - g.body.mean(),
                        "2* or fewer": 100 * (s.stars <= 2).mean()})
            goes.append({"career": name, "tier": tier, **{f"next fall {k}": 100 * (to == k).mean() for k in ["FBS", "FCS", "Small", "NFL", "gone"]}})
    table("Men at or over the mark of the first January's best one in a hundred", rows)
    table("Who they are (the last four Januaries)", who)
    table("Where they are the next 1 September, in 100", goes)


def growth(arms):
    """A year's gain at a small college and up, by his own hours, and how
    long the gain runs in one man."""
    rows = []
    for name, d in arms.items():
        jan = d[(d.when == "01") & (d.level != "NFL")]
        for tier in TIERS:
            j = jan[jan.tier == tier]
            m = j.merge(j.assign(year=j.year - 1), on=["id", "year"])
            if m.empty:
                continue
            gain = m.skills_y - m.skills_x
            m3 = j.merge(j.assign(year=j.year - 2), on=["id", "year"])
            q = m.hours_x.quantile([0.1, 0.9])
            prog = (m.overall_y - m.overall_x).groupby(m.program_x).mean()
            rows.append({"career": name, "tier": tier, "men": len(m), "overall gain": (m.overall_y - m.overall_x).mean(),
                         "spread of gains": (m.overall_y - m.overall_x).std(), "skills gain": gain.mean(),
                         "hours p10": q[0.1], "p90": q[0.9],
                         "gain, low hours": (m.overall_y - m.overall_x)[m.hours_x <= q[0.1]].mean(),
                         "gain, high hours": (m.overall_y - m.overall_x)[m.hours_x >= q[0.9]].mean(),
                         "programs apart": prog.std(),
                         "hours year to year r": np.corrcoef(m.hours_x, m.hours_y)[0, 1],
                         "good men's edge kept r": np.corrcoef(m3.overall_x, m3.overall_y)[0, 1] if len(m3) > 9 else np.nan})
    table("A year's gain", rows)


def what_moves_cost(arms):
    """How good men who changed spots are beside men of their level and year
    who never did: at the old spot the January before, then each January at
    the new one, and how much of a level's average the changed men take."""
    rows, share = [], []
    for name, d in arms.items():
        c = d[(d.level != "NFL") & ~d.group.isin(["ST"])]
        jan = c[c.when == "01"].copy()
        jan["out"] = (jan.year - jan["class"]).clip(1, 5)
        first = c.sort_values("date").groupby("id").pos.first()
        jan["beside"] = jan.overall - jan.groupby(["tier", "year", "out"]).overall.transform("mean")
        jan["moved"] = jan.pos != jan.id.map(first)
        for tier, j in jan.groupby("tier"):
            late = j[j.year >= j.year.max() - 3]
            share.append({"career": name, "tier": tier, "moved in 100": 100 * late.moved.mean(),
                          "their edge": late[late.moved].beside.mean(), "the others'": late[~late.moved].beside.mean()})
            by = j.set_index(["id", "year"])
            nxt = j.assign(year=j.year - 1).set_index(["id", "year"]).pos
            m = by.join(nxt.rename("pos_next"), how="inner")
            m = m[m.pos != m.pos_next].reset_index()
            row = {"career": name, "tier": tier, "moves": len(m), "the January before": m.beside.mean()}
            for k in (1, 2, 3):
                then = m.assign(year=m.year + k)[["id", "year", "pos_next", "beside"]].merge(
                    j[["id", "year", "pos", "beside"]], on=["id", "year"], suffixes=("", "_then"))
                then = then[then.pos == then.pos_next]
                row[f"change by year {k}"] = (then.beside_then - then.beside).mean()
            rows.append(row)
    table("What changing spots does to a man, beside men of his level and year who are there too", rows)
    table("Men not at the spot they came to college with, the last four Januaries", share)


def levels(arms):
    """How good each year of college is every January: whether a level moves
    with what the men learn or with who is on the rosters."""
    rows = []
    for name, d in arms.items():
        jan = d[(d.when == "01") & (d.level != "NFL")]
        for (tier, year), j in jan.groupby(["tier", "year"]):
            out = (j.year - j["class"]).clip(1, 5)
            row = {"career": name, "tier": tier, "January": year, "men": len(j), "overall": j.overall.mean()}
            for k in range(1, 6):
                row[f"year {k}"] = j.overall[out == k].mean()
            for k in range(1, 6):
                row[f"in 100, {k}"] = 100 * (out == k).mean()
            rows.append(row | {"skills": j.skills.mean(), "body": j.body.mean()})
    table("How good they are by years since high school", rows)


def main():
    arms = {k: load(v) for k, v in (a.split("=", 1) for a in sys.argv[1:])}
    late_risers(arms)
    risers(arms)
    moves(arms)
    bounces(arms)
    stars(arms)
    growth(arms)
    what_moves_cost(arms)
    levels(arms)


if __name__ == "__main__":
    main()
