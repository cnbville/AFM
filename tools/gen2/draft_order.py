"""How a draft grade orders the men of a class, position by position, beside
how good they are: an open career's `draft.csv`, which `open_check` writes.

    python3 -I tools/gen2/draft_order.py <first draft> <name>=<pros folder> ...

`agree` is how far the grade and the overall agree among the men who might be
drafted (1 is one order), `lost` how much better the best men are than the men
the grade picks, `left` how many men it leaves are better than its usual late
pick, and `hardly played` how many of its picks in 100 had less than a third of
their position's usual snaps in their last season. Only a score: no draft reads
the overall.
"""

import sys

import numpy as np
import pandas as pd

# Men a draft takes at a position (`data/real-world/draft_demand.json`).
PICKS = {"QB": 12, "RB": 23, "WR": 32, "TE": 15, "OT": 17, "IOL": 28, "EDGE": 27, "DT": 26, "LB": 25, "CB": 31, "S": 21}


def score(x, n):
    x = x.sort_values("grade", ascending=False)
    o = x.overall.to_numpy()
    near, late, left = x.head(2 * n), o[round(0.35 * n) : n].mean(), o[n:]
    few = (x.snaps0.head(n) < 0.35 * x.snaps0.head(n).median()).mean()
    lost = np.sort(o)[::-1][:n].mean() - o[:n].mean()
    return near.grade.corr(near.overall), lost, (left > late).sum(), 100 * few


def main(first, arms):
    out = {}
    for arm in arms:
        name, folder = arm.split("=", 1)
        d = pd.read_csv(f"{folder}/draft.csv", low_memory=False)
        d = d[(d.year >= first) & (d.filmed > 0)]
        for pos, n in PICKS.items():
            of = [score(x, n) for _, x in d[d.pos == pos].groupby("year")]
            for what, v in zip(("agree", "lost", "left", "hardly played"), np.mean(of, 0), strict=True):
                out.setdefault((what, name), {})[pos] = v
    t = pd.DataFrame(out)
    print(t[[w for w in ("agree", "lost", "left", "hardly played") if w in t]].round(2).to_string())


if __name__ == "__main__":
    main(int(sys.argv[1]), sys.argv[2:])
