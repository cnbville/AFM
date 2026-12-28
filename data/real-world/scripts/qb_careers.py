#!/usr/bin/env python3
"""How a quarterback's play moves over his NFL career, and who the starters are.

    python3 -I qb_careers.py DIR [out.json]

DIR holds nflverse-data releases: `players.csv`, `draft_picks.csv` and
`stats_YEAR.csv` (player stats, regular and postseason by season), 2006-2025. Writes
data/real-world/qb_careers.json. `tools/nfl/quarterbacks.py` reads the same
figures from a world with `same_man`.

Play is expected points a dropback less the league's that season. The career
curve holds the man fixed (each man against himself, weighted by dropbacks),
so it says what a year does to a quarterback who lasts, not who lasts.
Development checks only, never in-game tuning.
"""
import json
import sys

import numpy as np
import pandas as pd

SLOTS = [(1, 10), (11, 32), (33, 64), (65, 105), (106, 300)]


def same_man(d, by, lo, hi, base, y, weight):
    """Each value of `by` against `base`, the same men on both sides, with its
    standard error."""
    d = d.copy()
    d["k"] = d[by].clip(lo, hi).astype(int)
    keys = [k for k in sorted(d.k.unique()) if k != base]
    ids = pd.factorize(d.id)[0]
    w = d[weight].to_numpy(float)
    x = np.stack([(d.k == k).to_numpy(float) for k in keys], 1)

    def centred(v):
        s = np.zeros((ids.max() + 1,) + v.shape[1:])
        np.add.at(s, ids, (v.T * w).T)
        return v - (s.T / np.bincount(ids, w)).T[ids]

    r = np.sqrt(w)[:, None]
    a, b = centred(x) * r, centred(d[y].to_numpy(float)[:, None]) * r
    m = np.linalg.lstsq(a, b, rcond=None)[0][:, 0]
    left = (b[:, 0] - a @ m) ** 2
    var = left.sum() / max(len(d) - len(keys) - ids.max() - 1, 1)
    se = np.sqrt(np.diag(np.linalg.pinv(a.T @ a)) * var)
    return {str(k): [float(u), float(v)] for k, u, v in zip(keys, m, se)}


def drafted_again(q, years=3, last=None):
    """Of the clubs that took a quarterback in round one, how many took another
    in rounds 1-3 one, two and three drafts later: [clubs, of]. `q` has a
    drafted quarterback a row: `season`, `team`, `round`."""
    last = last or q.season.max()
    early = {(t, y) for t, y in zip(q.team[q["round"] <= 3], q.season[q["round"] <= 3])}
    first = q[q["round"] == 1]
    out = []
    for k in range(1, years + 1):
        g = first[first.season + k <= last]
        out.append([sum((t, y + k) in early for t, y in zip(g.team, g.season)), len(g)])
    return out


def by_round(q):
    """Quarterbacks a draft in round 1, rounds 2-3 and rounds 4-7."""
    n = q.season.nunique()
    return [round(float(q["round"].between(a, b).sum()) / n, 1) for a, b in [(1, 1), (2, 3), (4, 7)]]


def rounded(d, n):
    return {k: [round(x, n) for x in v] for k, v in d.items()}


def main():
    where = sys.argv[1].rstrip("/")
    out = sys.argv[2] if len(sys.argv) > 2 else "data/real-world/qb_careers.json"
    men = pd.read_csv(f"{where}/players.csv", low_memory=False)
    men = men[["gsis_id", "birth_date", "draft_year", "draft_pick", "rookie_season"]]
    s = pd.concat([pd.read_csv(f"{where}/stats_{y}.csv", low_memory=False) for y in range(2006, 2026)])
    q = s[s.position == "QB"].merge(men, left_on="player_id", right_on="gsis_id")
    q["dropbacks"] = q.attempts + q.sacks_suffered
    q["epa"] = q.passing_epa.fillna(0)
    q["year"] = q.season - q.draft_year.fillna(q.rookie_season) + 1
    q["age"] = q.season - pd.to_datetime(q.birth_date).dt.year
    q["id"] = q.player_id
    q = q[q.year.notna() & q.age.notna()]
    league = q.groupby("season")[["dropbacks", "epa"]].sum()
    q["over"] = q.epa / q.dropbacks - q.season.map(league.epa / league.dropbacks)
    played = q[(q.dropbacks >= 60) & q.age.between(21, 41)]
    played = played[played.groupby("id").season.transform("nunique") >= 3]
    slots = {}
    for a, b in SLOTS:
        g = q[q.draft_pick.between(a, b) & q.year.between(1, 8) & (q.dropbacks > 0)]
        t = g.groupby("year").apply(lambda v: np.average(v.over, weights=v.dropbacks), include_groups=False)
        slots[f"{a}-{b}"] = [round(x, 3) for x in t]
    picks = pd.read_csv(f"{where}/draft_picks.csv")
    picks = picks[(picks.position == "QB") & picks.season.between(1996, 2025)]
    json.dump(
        {
            "source": "nflverse player stats and players, 2006-2025, regular season; written by scripts/qb_careers.py",
            "unit": "expected points a dropback less the league's that season; the career curves are [size, standard error]",
            "quarterbacks a draft in round 1, rounds 2-3 and 4-7, 2006-2025": by_round(picks[picks.season >= 2006]),
            "clubs with a first-round quarterback that took another in rounds 1-3 one, two and three drafts later, 1996-2025": drafted_again(picks),
            "same man by NFL year against year 4": rounded(same_man(played, "year", 1, 15, 4, "over", "dropbacks"), 3),
            "same man by age against 27": rounded(same_man(played, "age", 21, 40, 27, "over", "dropbacks"), 3),
            "by draft slot, NFL years 1 to 8": slots,
            "spread among men with 300 dropbacks": round(float(q[q.dropbacks >= 300].over.std()), 3),
        },
        open(out, "w"),
        indent=1,
    )


if __name__ == "__main__":
    main()
