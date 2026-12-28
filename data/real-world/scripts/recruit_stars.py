"""Where NFL draft picks, first-rounders, starters and Pro Bowlers of the
drafts of 2014 to 2022 stood as recruits, by stars.

    python3 -I data/real-world/scripts/recruit_stars.py FOLDER > data/real-world/recruit_stars.json

FOLDER holds nflverse's `draft_picks.csv` and sportsdataverse's
`cfb_recruits_YEAR.parquet`, 2008 to 2020 (needs pyarrow):
  https://github.com/nflverse/nflverse-data/releases/download/draft_picks/draft_picks.csv
  https://github.com/sportsdataverse/sportsdataverse-data/releases/download/cfb_recruits/cfb_recruits_YEAR.parquet

A pick is matched by name to a recruit two to six years before his draft; the
stars are ESPN's scale. Undrafted men are not in it (about 6 in 100 Pro Bowls,
`undrafted_breakouts.json`).
"""

import json
import pathlib
import re
import sys

import pandas as pd

SUFFIX = re.compile(r"\b(jr|sr|ii|iii|iv|v)\b")
BANDS = {"5": 5, "4": 4, "3": 3, "2 or fewer": 2, "not listed": -1}


def plain(name):
    return " ".join(SUFFIX.sub("", re.sub(r"[^a-z ]", "", str(name).lower())).split())


def main(folder):
    rec = pd.concat([pd.read_parquet(f) for f in sorted(folder.glob("cfb_recruits_*.parquet"))])
    rec["stars"] = rec.stars.fillna(0).astype(int)
    by_name = dict(list(rec.groupby(rec.player_name.map(plain))))
    d = pd.read_csv(folder / "draft_picks.csv")
    d = d[d.season.between(2014, 2022)].copy()

    def stars(x):
        g = by_name.get(plain(x.pfr_player_name))
        g = g[g.season.between(x.season - 6, x.season - 2)] if g is not None else []
        return max(2, g.sort_values("season").stars.iloc[0]) if len(g) else -1

    d["stars"] = [stars(x) for x in d.itertuples()]
    counts = {
        "picks": pd.Series(1.0, d.index),
        "first-rounders": (d["round"] == 1).astype(float),
        "seasons as a starter": d.seasons_started.fillna(0),
        "Pro Bowls": d.probowls.fillna(0),
        "All-Pro selections": d.allpro.fillna(0),
    }
    out = {"source": "nflverse draft_picks and sportsdataverse cfb_recruits, drafts of 2014 to 2022, share in 100"}
    for name, w in counts.items():
        out[name] = {"n": int(w.sum())} | {k: round(100 * w[d.stars == s].sum() / w.sum(), 1) for k, s in BANDS.items()}
    json.dump(out, sys.stdout, indent=1)
    print()


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]))
