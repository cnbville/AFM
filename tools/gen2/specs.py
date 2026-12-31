"""Everything single in an Open development world beside real football: each
skill of each position over the years, high school boys by age, season lines by
class year and by year in the NFL, what a year adds to the same man, how steady
men are, how long the best stay the best, kickers and punters, Pro Bowls and
what stars became.

Reads whole artifacts of the Draft check's `growth`:

    python3 -I tools/gen2/specs.py <first season> <last season> NAME=FOLDER ...

Names that end in digits are worlds of one arm (`open421 open431` are both
`open`): an arm's number is the mean of its worlds, `+-` how far one world
stands from another. The real side is `data/real-world/season_lines.json`,
counted by the same code (`data/real-world/scripts/season_lines.py`).
"""

import importlib.util
import json
import pathlib
import re
import sys
import warnings

import numpy as np
import pandas as pd

ROOT = pathlib.Path(__file__).resolve().parents[2]
REAL = ROOT / "data/real-world"
spec = importlib.util.spec_from_file_location("season_lines", REAL / "scripts/season_lines.py")
sl = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sl)
warnings.simplefilter("ignore")
LEVELS = ["HS", "FBS", "FCS", "Small", "NFL"]
SPOTS = ["QB", "RB", "FB", "WR", "TE", "OT", "IOL", "EDGE", "DT", "LB", "CB", "S", "K", "P", "LS"]


BODY = {"agility", "stamina", "balance", "jumping", "flexibility", "acceleration", "speed", "strength", "lowerBody"}


def arms_of(names):
    out = {}
    for n in names:
        out.setdefault(re.sub(r"\d+$", "", n) or n, []).append(n)
    return out


def flat(d, at=()):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from flat(v, (*at, str(k)))
        elif not isinstance(v, str):
            yield (*at, str(k)), v


def beside(title, got, arms, real=None):
    """`got`: a nested dict a world. A row a number: real, then each arm."""
    cells = {n: dict(flat(g)) for n, g in got.items() if g}
    if not cells:
        return
    keys = list(dict.fromkeys(k for c in cells.values() for k in c))
    names = [a for a in arms if any(n in cells for n in arms[a])]
    heads = [*(real or {}), *names]
    print(f"\n== {title}\n{'':66}" + "".join(f"{h:>18}" for h in heads))
    truth = [dict(flat(x)) for x in (real or {}).values()]
    for k in keys:
        row = "".join(f"{'-' if t.get(k) is None else t[k]:>18}" for t in truth)
        for a in names:
            v = [cells[n][k] for n in arms[a] if n in cells and cells[n].get(k) is not None]
            v = [x for x in v if np.isfinite(x)]
            row += f"{'-':>18}" if not v else f"{np.mean(v):>11.2f}" + (f" +-{np.std(v, ddof=1):<4.2g}" if len(v) > 1 else " " * 7)
        print(f"{': '.join(k):66}" + row)


def skills_over_time(files, arms):
    """How far each skill of each spot has moved since the first January, and
    how the spread between men there has moved."""
    t = {}
    for n, f in files.items():
        d = pd.read_csv(f)
        a, b = d[d.date == d.date.min()], d[d.date == d.date.max()]
        j = a.merge(b, on=["level", "pos", "skill"], suffixes=("0", "1"))
        t[n] = j.assign(up=j.rating1 - j.rating0, wider=j.apart1 / j.apart0.clip(lower=0.1))
    for a, names in arms.items():
        x = [t[n].set_index(["level", "pos", "skill"]) for n in names if n in t]
        if not x:
            continue
        m = pd.concat(x).groupby(level=[0, 1, 2]).agg(
            r0=("rating0", "mean"), r1=("rating1", "mean"), up=("up", "mean"), sd=("up", "std"), a0=("apart0", "mean"),
            a1=("apart1", "mean"), gain=("gain1", "mean"), least=("least_gain1", "mean"), most=("most_gain1", "mean"),
            worlds=("up", "size"))  # fmt: skip
        print(f"\n== {a}: every skill, first January to last: rating (change), spread between men then > now")
        for lv in LEVELS:
            for s in SPOTS:
                if (lv, s) not in m.index:
                    continue
                g = m.loc[(lv, s)].sort_values("up")
                w = (g.a1 / g.a0.clip(lower=0.1)).mean()
                print(f"{lv:<5} {s:<4} all {g.up.mean():+5.1f}, spread x{w:.2f}: " + ", ".join(
                    f"{k} {v.r1:.0f} ({v.up:+.1f}) {v.a0:.1f}>{v.a1:.1f}" for k, v in g.iterrows()))
    if len(arms) > 1:
        base, *rest = arms
        mean = lambda a: pd.concat([t[n].set_index(["level", "pos", "skill"]) for n in arms[a] if n in t]).groupby(level=[0, 1, 2])[["rating1", "apart1"]].mean()  # noqa: E731
        for a in rest:
            j = mean(a).join(mean(base), rsuffix="b")
            j["d"] = j.rating1 - j.rating1b
            print(f"\n== the last January, {a} less {base}: every skill 2 or more apart")
            for (lv, s), g in j.groupby(level=[0, 1], sort=False):
                g = g[g.d.abs() >= 2].sort_values("d")
                if len(g):
                    print(f"{lv:<5} {s:<4} " + ", ".join(f"{k[2]} {v.d:+.1f} ({v.rating1b:.0f}>{v.rating1:.0f})" for k, v in g.iterrows()))


def levels(file):
    d = pd.read_csv(file)
    d = d[d.date.str[5:] == "01-01"].sort_values("date")
    out = {f"{lv} all": {k: g[k].tail(4).mean() for k in ("overall", "p90", "p99", "skills", "body")}
           for lv, g in d[d.age == "all"].groupby("level")}  # fmt: skip
    for lv, g in d.groupby("level"):
        for age, x in g[g.age != "all"].astype({"age": int}).groupby("age"):
            if lv == "NFL" and age > 36 or len(x) < 3:
                continue
            x = x.sort_values("date")
            out[f"{lv} {age}"] = {k: x[k].tail(4).mean() for k in ("overall", "p90", "p99", "skills")} | {
                "p99 since day one": x.p99.tail(4).mean() - x.p99.iloc[0]}
    return out


def ages(d):
    """The same man's change in every skill from one September to the next, in
    the NFL: the age it is best at, and what is gone of it by 32."""
    d = d[(d.level == "NFL") & ~d.pos.isin(["K", "P", "LS", "FB"])]
    skills = list(d.columns[8:])
    j = d.merge(d.assign(year=d.year - 1), on=["id", "year", "pos"], suffixes=("", "_n"))
    out = {}
    for s, g in j.groupby("pos"):
        key = d[d.pos == s][skills].mean().sort_values(ascending=False).index[:14]
        up = pd.DataFrame({k: g[f"{k}_n"] - g[k] for k in key}).assign(age=g.age)
        m = up.groupby("age").agg("mean")
        n = up.groupby("age").size()
        m = m[(n >= 12) & (m.index >= 22) & (m.index <= 34)]
        for k in key:
            c = m[k].cumsum()
            best = int(c.idxmax()) + 1 if c.max() > 0 else int(m.index[0])
            out.setdefault(s, {})[k] = {"best at": best, "22 to 26": m[k][m.index < 26].sum(), "26 to 30": m[k][(m.index >= 26) & (m.index < 30)].sum(),
                                        "30 to 33": m[k][(m.index >= 30) & (m.index < 33)].sum()}  # fmt: skip
    return out


def kinds(d, last):
    """How unlike each other the men of one spot are: a man's skills round his
    own mean, less what everybody there has, then how many pros and FBS men
    hold a 90 and a 95 anywhere."""
    skills = list(d.columns[8:])
    first, out = d.year.min(), {}
    for lv in ("NFL", "FBS"):
        for y, tag in [(first, "first"), (last, "last")]:
            g = d[(d.level == lv) & (d.year == y)]
            for s, x in g.groupby("pos"):
                x = x.nlargest({"NFL": 64, "FBS": 200}[lv], "overall")
                key = x[skills].mean().sort_values(ascending=False).index[:14]
                z = x[key].sub(x[key].mean(axis=1), axis=0)
                out.setdefault(f"{lv} {s}, the best {len(x)}", {})[f"unlike, {tag}"] = z.std().mean()
                out[f"{lv} {s}, the best {len(x)}"][f"skills at 90, {tag}"] = (x[key] >= 90).sum(axis=1).mean()
    return out


def by_spot(d, last):
    """How good the men of each spot are at each level, the whole roster and
    the ones who would start, and the nine numbers of the body."""
    body = [k for k in d.columns[8:] if k in BODY]
    out = {}
    for y, tag in [(d.year.min(), "first"), (last, "last")]:
        for (lv, s), g in d[(d.year == y) & (d.level != "HS")].groupby(["level", "pos"]):
            if len(g) < 25:
                continue
            top = g.nlargest(max(len(g) * 2 // 5, 20), "overall")
            out[f"{lv} {s}, {tag}"] = {"overall": g.overall.mean(), "best two fifths": top.overall.mean(), "the best tenth": g.overall.quantile(0.9),
                                       "the best tenth's body": g[g.overall >= g.overall.quantile(0.9)][body].mean().mean(), "age": g.age.mean()}  # fmt: skip
    return out


def stars_grow(d, last):
    """Where the four- and five-stars of 17 stand among everybody of their
    age as they grow, and how many stars the best of 21 had."""
    boys = d[(d.level == "HS") & d.age.between(17, 18)].sort_values("year").drop_duplicates("id", keep="last")
    boys = boys[boys.year <= last - 4]
    later = d[["id", "year", "overall", "level"]]
    out = {}
    for name, g in [("5 stars", boys[boys.stars == 5]), ("4 stars", boys[boys.stars == 4]), ("3 stars", boys[boys.stars == 3])]:
        f = {"at 17": g.overall.mean()}
        for k in range(1, 6):
            j = g.merge(later.assign(year=later.year - k), on=["id", "year"], suffixes=("", "_n"))
            f[f"{k} years on: overall"] = j.overall_n.mean()
            f[f"{k} years on: at an FBS school or a pro, in 100"] = 100 * j.level_n.isin(["FBS", "NFL"]).sum() / max(len(g), 1)
        out[name] = f
    # The best 100 of 21 of each class: how many had four stars or five.
    old = d[(d.age == 21) & (d.level != "HS")]
    best = pd.concat([x.nlargest(100, "overall") for _, x in old[old.year == last].groupby("year")])
    out["the best 100 of 21"] = {"five stars, in 100": 100 * (best.stars == 5).mean(), "four, in 100": 100 * (best.stars == 4).mean(),
                                 "two or fewer, in 100": 100 * (best.stars <= 2).mean(), "overall": best.overall.mean()}  # fmt: skip
    j = boys[boys.stars >= 4].merge(old[["id", "overall"]], on="id", suffixes=("", "_n"))
    out["four and five stars, the order at 17 beside 21"] = {"rank correlation": j.groupby("pos").apply(lambda x: x.overall.rank().corr(x.overall_n.rank())).mean()}
    return out


def stars_play(d, lines, last):
    """How much recruits with stars play in their college years, and what a
    year adds by the snaps they played in it."""
    boys = d[(d.level == "HS") & d.age.between(17, 18) & (d.stars >= 3)].sort_values("year").drop_duplicates("id", keep="last")
    boys = boys[boys.year <= last - 4]
    snaps = lines[lines.level != "NFL"].assign(snaps=lambda x: x.SnapsOff + x.SnapsDef)
    snaps = snaps.groupby(["id", "year"]).snaps.sum().reset_index()
    a = d[["id", "year", "overall", "level"]]
    out = {}
    for k in range(1, 5):
        j = boys[["id", "year", "stars"]].assign(year=lambda x: x.year + k)
        j = j.merge(a, on=["id", "year"]).merge(a.assign(year=a.year - 1)[["id", "year", "overall"]], on=["id", "year"], suffixes=("", "_n"))
        j = j[j.level != "HS"].merge(snaps, on=["id", "year"], how="left").fillna({"snaps": 0})
        j["gain"] = j.overall_n - j.overall
        for st, g in j.groupby("stars"):
            f = out.setdefault(f"{int(st)} stars", {})
            f[f"season {k} on: 100 snaps or more, in 100"] = 100 * (g.snaps >= 100).mean()
            f[f"season {k} on: 400 snaps or more, in 100"] = 100 * (g.snaps >= 400).mean()
            for lo, hi, n in [(0, 50, "under 50"), (50, 400, "50 to 399"), (400, 9999, "400 or more")]:
                x = g[(g.snaps >= lo) & (g.snaps < hi)]
                f[f"season {k} on: gained on {n} snaps"] = x.gain.mean() if len(x) >= 15 else float("nan")
    return out


def drafted(d, careers, first, last):
    """What became of recruits by stars and of each spot's four- and five-stars
    (HS boys on September 1 at 17), drafted by the class's fifth spring."""
    boys = d[(d.level == "HS") & (d.stars >= 4)].sort_values("year").drop_duplicates("id", keep="last")
    boys = boys[boys.year.between(first - 6, last - 5)]
    picks = careers[careers["pick"] > 0].drop_duplicates("id").set_index("id")["pick"]
    boys = boys.assign(pick=boys.id.map(picks).fillna(0))
    out = {}
    for k in (4, 5):
        g = boys[boys.stars == k]
        out[f"{k} stars"] = {"boys": len(g), "drafted in 100": 100 * (g.pick > 0).mean(), "first round": 100 * g.pick.between(1, 32).mean()}
    for s, g in boys.groupby("pos"):
        if len(g) >= 40:
            out[f"4 and 5 stars, {s}"] = {"boys": len(g), "drafted in 100": 100 * (g.pick > 0).mean()}
    return out


def main(first, last, folders):
    d = {n: pathlib.Path(f) for n, f in folders.items()}
    arms = arms_of(d)
    has = lambda x: {n: f / x for n, f in d.items() if (f / x).exists()}  # noqa: E731
    skills_over_time(has("draft-check.skills.csv"), arms)
    beside("overall and skills by level and age, the last four Januaries", {n: levels(f) for n, f in has("draft-check.csv").items()}, arms)
    real = json.loads((REAL / "season_lines.json").read_text())
    careers = {n: pd.read_csv(f) for n, f in has("draft-check.pros/careers.csv").items()}
    bowls = {}
    for n, c in careers.items():
        c = c[c.year > 0]
        m = c.assign(yr=c.year - c.entry + 1, pb=c.pro_bowl, ap=c.all_pro, age=c.year - c.born)
        bowls[n] = sl.honours(m[~m.pos.isin(["K", "P", "LS"])], (first, last), 2026)
    beside("Pro Bowls", bowls, arms, {"real 2010-25": real["Pro Bowls, 2010 to 2025"]})
    lines = {n: pd.read_csv(f).fillna(0) for n, f in has("draft-check.pros/lines.csv").items()}
    if lines:
        for lv, a, b in [("NFL", "NFL, 2013 to 2025", "NFL, 2006 to 2015"), ("FBS", "FBS, 2015 to 2019", "FBS, 2023 to 2025")]:
            beside(f"season lines, {lv}", {n: sl.figures(x[x.level == lv], (first, last), lv) for n, x in lines.items()}, arms,
                   {a.split(", ")[1]: real[a], b.split(", ")[1]: real[b]})  # fmt: skip
    ratings = {n: pd.read_csv(f) for n, f in has("draft-check.pros/ratings.csv").items()}
    if ratings:
        beside("a pro's skills by age (September to September, the 14 his spot has most of)", {n: ages(x) for n, x in ratings.items()}, arms)
        beside("how unlike each other men of one spot are", {n: kinds(x, last) for n, x in ratings.items()}, arms)
        beside("each spot's level", {n: by_spot(x, last) for n, x in ratings.items()}, arms)
        beside("recruits with stars as they grow", {n: stars_grow(x, last) for n, x in ratings.items()}, arms)
        beside("how much recruits with stars play", {n: stars_play(x, lines[n], last) for n, x in ratings.items() if n in lines}, arms)
        beside("recruits with stars (real: 4 stars 24.4, first round 3.4; 5 stars 62.2 and 21.0)",
               {n: drafted(x, careers[n], first, last) for n, x in ratings.items() if n in careers}, arms)


if __name__ == "__main__":
    a, b = map(int, sys.argv[1:3])
    main(a, b, dict(x.split("=", 1) for x in sys.argv[3:]))
