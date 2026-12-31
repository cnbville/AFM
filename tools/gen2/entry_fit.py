"""Standard careers: who leaves early under other sizes, on the choices a
growth run wrote down (`entry.csv`), beside who left and was picked in it.

    python3 -I tools/gen2/entry_fit.py <first draft> <last draft> NAME=FOLDER ...
"""

import pathlib
import sys

import numpy as np
import pandas as pd

BY = [3.0, 0.05, -0.85, -1.45, -2.05, -2.45, -2.85, -3.45]
SLOT = np.array([0.135, 0.0204, 0.0079, 0.00492, 0.0042, 0.0037, 0.0033, 0.0009])
SLOTS = 257
REAL = {1: (59, 26, 15), 2: (30, 42, 28), 3: (17, 43, 40), 4: (13, 36, 52), 6: (7, 29, 64), 0: (20, 34, 46)}


def by_round(t, r):
    r = np.maximum(r, 1.0)
    k = np.clip(np.floor(r).astype(int), 1, 7)
    t = np.asarray(t)
    return np.where(r >= 8, t[7] - 1.5 * (r - 8), t[k - 1] + (t[k] - t[k - 1]) * (r - k))


def slot(r, floor):
    return SLOT[np.clip(np.floor(r) if floor else np.where(r >= 7.5, 8, np.round(r)), 1, 8).astype(int) - 1]


def chance(g, r, by, half=6.0, clock=1.5, floor=False, shift=0.0):
    z = lambda c: (g[c].to_numpy() - 10) / 10
    nil = g.nil.to_numpy() * slot(g.place.to_numpy(), False) / slot(r, floor)
    out = g.out.to_numpy()
    o = by_round(by, r) + 0.55 * np.clip(out - 3, 0, 1) + 0.35 * np.clip(out - 4, 0, 1)
    o = o - 0.25 * ((out <= 3) & (r > 2.5)) + 0.6 * g.degree.to_numpy() + 1.6 * (g.need.to_numpy() - 0.35)
    o = o - 4.5 * nil / (nil + half) + clock * (r >= 1.5)
    o = o + g.pos.map({"RB": 0.45, "QB": -0.3, "K": -0.9, "P": -0.9, "LS": -0.9}).fillna(0).to_numpy()
    o = o + 0.4 * g.new_coach.to_numpy() + 0.7 * z("ambition") + 0.3 * z("ego") + 0.25 * z("greed") - 0.4 * z("loyalty")
    return np.clip(1 / (1 + np.exp(-(o + shift))), 0, 0.97)


def places(g, new, **k):
    if not new:
        return 1 + 7 * (g["rank"].to_numpy() - 1) / SLOTS
    left, ahead, at = g["left"].to_numpy(), 0.0, []
    # The chance on a grid of rounds, then down the list.
    grid = np.arange(1, 25, 0.1)
    table = np.array([chance(g, np.full(len(g), r), **k) for r in grid])
    for i in range(len(g)):
        p = 1 + 7 * ahead / SLOTS
        at.append(p)
        ahead += 1.0 if left[i] == 0 else table[min(int(round((p - 1) * 10)), len(grid) - 1), i]
    return np.array(at)


def play(g, new, rng, **k):
    p = places(g, new, **k)
    left = g["left"].to_numpy() == 1
    n = len(g)
    first = rng.random(n) < chance(g, p, **k)
    read = np.clip(np.floor(np.round((p - 1) / 7 * SLOTS) / (SLOTS / 7)) + 1, 1, 8)
    asks = (read <= 7) | first
    sent = rng.random(n) < 0.85
    told = np.clip(np.round(read + np.where(sent, 1.5, 2.4) * rng.standard_normal(n)), 1, 8)
    goes = np.where(asks, rng.random(n) < chance(g, told + 0.5, **k), first)
    # From 2014 a graded man's advisory is 3 at most, so only the ungraded
    # read in round 5 or later think again.
    goes &= ~((~sent) & (read >= 5) & (rng.random(n) < 0.3))
    there = ~left | goes
    pick = np.where(there, np.cumsum(there), 9999)
    return p, goes & left, pick


def shares(out, r):
    rows = {}
    for name, lo, hi in ((0, 1, 7), (1, 1, 1), (2, 2, 2), (3, 3, 3), (4, 4, 5), (6, 6, 7)):
        o = out[(r >= lo) & (r <= hi)]
        rows[name] = tuple(int(round(100 * x)) for x in ((o == 3).mean(), (o == 4).mean(), (o >= 5).mean()))
    return rows


def run(sets, new, draws=6, **k):
    rng = np.random.default_rng(5)
    outs, rounds, went, un, by = [], [], [], [], []
    for g in sets:
        for _ in range(draws):
            p, goes, pick = play(g, new, rng, **k)
            m = pick <= SLOTS
            outs.append(g.out.to_numpy()[m])
            rounds.append(np.floor((pick[m] - 1) / (SLOTS / 7)) + 1)
            three = g.out.to_numpy() == 3
            went.append((goes & three).sum())
            un.append((goes & three & ~m).sum())
            keep = (g["left"].to_numpy() == 1) & (g.out.to_numpy() <= 4)
            by.append(np.column_stack([np.clip(np.floor(p[keep]), 1, 9), goes[keep]]))
    b = np.concatenate(by)
    go = [int(round(100 * b[b[:, 0] == r, 1].mean())) for r in range(1, 9)]
    return shares(np.concatenate(outs), np.concatenate(rounds)), np.mean(went), np.mean(un), go


def show(name, x):
    s, went, un, go = x
    print(f"{name:<34} all {s[0]}  r1 {s[1]} r2 {s[2]} r3 {s[3]} r4-5 {s[4]} r6-7 {s[6]}  third-years {went:.0f}, undrafted {un:.0f}; go by round {go}", flush=True)


def main():
    first, last = map(int, sys.argv[1:3])
    sets, true = [], []
    for arm in sys.argv[3:]:
        name, folder = arm.split("=", 1)
        d = pathlib.Path(folder) / "draft-check.pros"
        e = pd.read_csv(d / "entry.csv")
        c = pd.read_csv(d / "careers.csv").drop_duplicates("id").set_index("id")
        print(name, len(e), sorted(e.year.unique()), flush=True)
        e["entered"], e["pick"] = e.id.map(c.entry if "entry" in c else c.iloc[:, 0]), e.id.map(c["pick"]).fillna(0)
        e = e[e.year.between(first, last)]
        for y, g in e.groupby("year"):
            g = g.sort_values("rank").reset_index(drop=True)
            sets.append(g)
        t = e[(e["pick"] > 0) & ((e["left"] == 0) | (e.plan == 1)) & (e.entered == e.year)]
        true.append(t)
        x = shares(t.out.to_numpy(), np.floor((t["pick"].to_numpy() - 1) / (SLOTS / 7)) + 1)
        th = e[(e.out == 3) & (e.plan == 1)]
        print(f"{name}: picks among the 700 {len(t)/e.year.nunique():.0f} a draft {x}; third-years with a plan to go {len(th)/e.year.nunique():.0f}, unpicked {((th['pick']==0)|(th.entered!=th.year)).sum()/e.year.nunique():.0f}")
    t = pd.concat(true)
    print("real 2023-26", REAL)
    print("all worlds, as it happened", shares(t.out.to_numpy(), np.floor((t["pick"].to_numpy() - 1) / (SLOTS / 7)) + 1))
    a = pd.concat(sets)
    a["by_rank"] = np.clip(np.floor(1 + 7 * (a["rank"] - 1) / SLOTS), 1, 9)
    a["real"] = np.clip(np.floor(a.place), 1, 9)
    top = a[(a["rank"] <= SLOTS)]
    print(f"of December's best {SLOTS}: with a year left {100*(top['left']==1).mean():.0f}, of those planning to stay {100*(top[top['left']==1].plan!=1).mean():.0f}")
    print("the first 32 places by years out", (100 * a[a["rank"] <= 32].out.clip(upper=5).value_counts(normalize=True)).round(0).to_dict())
    lf = a[(a["left"] == 1) & (a.out <= 4)]
    print("the round by bare rank, the rule before 2026-12-30 (rows), against the round he'd go in (columns), men a draft\n", (pd.crosstab(lf.by_rank, lf.real) / len(sets)).round(1).to_string())
    print("plan to go in 100 by the round he'd go in, 3 and 4 years out\n", (100 * lf.pivot_table(index="real", columns="out", values="plan", aggfunc="mean")).round(0).to_string())
    print("reasons of those who go\n", lf[lf.plan == 1].why.value_counts(normalize=True).round(2).to_dict(), "stay, read in rounds 1-3\n", lf[(lf.plan == 0) & (lf.by_rank <= 3)].why.value_counts(normalize=True).round(2).to_dict())
    print("why codes: 1 Slot 2 Age 3 Degree 4 Family 5 Coach 6 Position 7 Drive 8 Nil 9 Young 10 Loyal 11 Service")
    show("as it is (model)", run(sets, False, by=BY))
    show("right round", run(sets, True, by=BY))
    show("right round, right slot", run(sets, True, by=BY, floor=True))
    for s in (-1.0, -0.5, 0.5):
        show(f"right round+slot, all {s}", run(sets, True, by=BY, floor=True, shift=s))
    show("open's table", run(sets, True, by=[3.5, 1.5, 0.5, -0.6, -1.5, -2.1, -2.8, -3.45], floor=True))
    show("open's table less 0.5", run(sets, True, by=[3.0, 1.0, 0.0, -1.1, -2.0, -2.6, -3.3, -3.95], floor=True))


if __name__ == "__main__":
    main()
