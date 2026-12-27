"""Who plays in a world's NFL by age, by year in the league and by where a man
was drafted, beside the real NFL.

Reads the pros folders `open_check` writes (its last argument): `careers.csv`
and `pros.csv` (`tools/gen2/undrafted.py` says what they hold):

    python3 -I tools/gen2/playing_time.py <first season> <last season> NAME=FOLDER ...

The shares by age count those seasons; the men followed by pick are the
classes from the first season to three before the last. The real figures are
`data/real-world/playing_time.json`, worked out by the same code
(`data/real-world/scripts/playing_time.py`, `figures`). NFL games must have
been played on the engine: the stand-in has no snaps.

The second half says why: how good each class is beside the men who start, on
opening day, and where its men stand on their clubs' depth charts.
"""

import importlib.util
import json
import pathlib
import sys

import pandas as pd

ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("playing_time", ROOT / "data/real-world/scripts/playing_time.py")
real = importlib.util.module_from_spec(spec)
spec.loader.exec_module(real)
STARTERS = {"QB": 1, "RB": 1, "WR": 3, "TE": 1, "OT": 2, "IOL": 3, "EDGE": 2, "DT": 2, "LB": 2, "CB": 3, "S": 2}


def careers(folder, first, last):
    m = pd.read_csv(f"{folder}/careers.csv")
    m = m[m.year.between(first, last) & (m.entry > 0)].rename(columns={"year": "season", "full_pay_weeks": "weeks"})
    m["sn"], m["a"] = m.off + m["def"], m.season - m.born
    return m


def opening(folder, first, last):
    """Every man on a 53 on 1 September, with how far he is from the usual
    starter at his spot (the league's typical one of its starters' jobs)."""
    p = pd.read_csv(f"{folder}/pros.csv")
    p = p[(p.date.str[5:7] == "09") & p.pos.isin(real.ORDER)].copy()
    p["season"] = p.date.str[:4].astype(int)
    p = p[p.season.between(first, last) & (p.status == "roster")]
    # The engine's age is a year ahead from August; the birth year's isn't.
    p["a"], p["yr"] = p.age, p.season - p.entry + 1
    jobs = p.pos.map(STARTERS)
    best = p.groupby(["season", "team", "pos"]).overall.rank(ascending=False, method="first")
    mark = p[best <= jobs].groupby(["season", "pos"]).overall.median()
    p["gap"] = p.overall - [mark[k] for k in zip(p.season, p.pos)]
    p["starts"], p["best"] = p.depth.between(0, jobs - 1), best <= jobs
    return p


def peek(path):
    """Whether a men.csv has no header line."""
    return pd.read_csv(path, nrows=0).columns[0] != "date"


def lines(name, r, w):
    for k, v in r.items():
        if isinstance(v, dict):
            for a, b in v.items():
                yield k, a, b, [x[k].get(a, "") for x in w]
        else:
            yield "", k, v, [x[k] for x in w]


def main(first, last, arms):
    truth = json.loads((ROOT / "data/real-world/playing_time.json").read_text())["seasons 2013 to 2025"]
    f = {n: real.figures(careers(d, first, last), (first, last - 3)) for n, d in arms.items()}
    print(f"seasons {first} to {last}; real, then", ", ".join(arms))
    for pos in ["all", *real.ORDER]:
        print(f"\n== {pos}")
        head = None
        for k, a, r, w in lines(pos, truth[pos], [f[n][pos] for n in arms]):
            if k != head:
                print(f"  {k}")
                head = k
            print(f"    {a:16} {r!s:>26} |", " |".join(f"{x!s:>26}" for x in w))
    print("\n\n== drafted men in 100 by draft: 22 or younger, 23, 24, 25 or older; and by years out of high school: 3 or fewer, 4, 5, 6 or more")
    for n, d in arms.items():
        c = careers(d, 1990, last)
        c = c[c["pick"] > 0].drop_duplicates("id")
        c["at"] = (c.entry - c.born).clip(22, 25)
        men = pathlib.Path(d).with_name("draft-check.men.csv.gz")
        out = {}
        if men.exists():
            m = pd.read_csv(men, header=None if peek(men) else 0)
            m = m.rename(columns=dict(zip(m.columns[[1, 5]], ["id", "class_of"])))
            out = m.drop_duplicates("id").set_index("id").class_of.to_dict()
        c["years"] = (c.entry - c.id.map(out)).clip(3, 6)
        for y, g in c[c.entry.between(first - 5, last)].groupby("entry"):
            k = lambda s, vals: [round(100 * float((s == v).mean())) for v in vals]
            print(f"  {n} {y} {len(g):4} men {k(g['at'], (22, 23, 24, 25))} {k(g.years, (3, 4, 5, 6)) if g.years.notna().any() else ''}")
    print("\n\n== why: 1 September, men on a 53")
    o = {n: opening(d, first, last) for n, d in arms.items()}
    for pos in real.ORDER:
        print(f"\n== {pos}: points from the usual starter, spots on the chart in 100, among his club's best by rating in 100")
        for title, by in [
            ("by age", [(real.band(b), lambda p, b=b: p.a.between(*b)) for b in real.AGES]),
            ("rookies", [(real.slot(b), lambda p, b=b: (p.yr == 1) & p.pick.between(*b)) for b in real.PICKS]),
            ("third year", [(real.slot(b), lambda p, b=b: (p.yr == 3) & p.pick.between(*b)) for b in real.PICKS]),
        ]:
            print(f"  {title}")
            for label, pick in by:
                row = []
                for n in arms:
                    p = o[n][o[n].pos == pos]
                    p = p[pick(p)]
                    row.append(
                        f"{len(p):5} men {p.gap.mean():+5.1f} {100 * p.starts.mean():4.0f} {100 * p.best.mean():4.0f}"
                        if len(p)
                        else "-"
                    )
                print(f"    {label:16}", " | ".join(f"{x:>26}" for x in row))


if __name__ == "__main__":
    first, last = map(int, sys.argv[1:3])
    main(first, last, dict(a.split("=", 1) for a in sys.argv[3:]))
