"""How far the draft's order and one season's snaps say who plays later, how
often a starter starts again, and how many start at each position and went
undrafted.

Reads nflverse-data releases, saved in DOWNLOADS_DIR: `players.csv`,
`draft_picks.csv` and `snap_counts_YEAR.csv.gz` (2013-2025). Writes
data/real-world/career_order.json. `tools/gen2/order.py` reads the same
figures from a world with `figures`, so both sides are one measure.

A starter plays half his side's snaps over a season, missed games included.
Drafted men who never played a snap count, with none.

Usage: python3 -I career_order.py DOWNLOADS_DIR [out.json]
Development checks only, never in-game tuning.
"""

import json
import pathlib
import sys

import numpy as np
import pandas as pd

GROUP = {
    "QB": "QB", "RB": "RB", "FB": "RB", "HB": "RB", "WR": "WR", "TE": "TE", "T": "OT", "OT": "OT", "G": "IOL",
    "C": "IOL", "OG": "IOL", "IOL": "IOL", "OL": "IOL", "DE": "front seven", "DT": "front seven", "NT": "front seven",
    "DL": "front seven", "EDGE": "front seven", "LB": "front seven", "OLB": "front seven", "ILB": "front seven",
    "MLB": "front seven", "CB": "CB", "DB": "CB", "S": "S", "FS": "S", "SS": "S", "SAF": "S",
}  # fmt: skip

# By number, so that comp picks and a world's rounds count alike.
ROUNDS = [("picks 1-32", 1, 32), ("33-64", 33, 64), ("65-105", 65, 105), ("106-176", 106, 176), ("177 on", 177, 300)]


def figures(m, classes, first, last):
    """`m` has a row a man and season: id, season, entry, pick (0 undrafted),
    pos (a `GROUP`, ST for specialists), age (his draft's year less his
    birth year), share (of his side's snaps over the
    season). `classes` are the drafts followed, `first` and `last` the
    seasons of the league-wide counts."""
    f, league = {}, m[m.season.between(first, last)]
    start, n = league[(league.share >= 0.5) & (league.pos != "ST")], last - first + 1
    f["starters a season"] = len(start) / n
    f["starters, undrafted in 100"] = 100 * (start["pick"] == 0).mean()
    f["men with a quarter of the snaps a season"] = (league.share >= 0.25).sum() / n
    for p, g in start.groupby("pos"):
        f[f"starters a season, {p}"] = len(g) / n
        f[f"starters, undrafted in 100, {p}"] = 100 * (g["pick"] == 0).mean()
    who = set(zip(start.id, start.season))
    for k in (1, 2, 3):
        then = start[start.season + k <= last]
        f[f"starters who start {k} years on, in 100"] = 100 * np.mean(
            [(i, y + k) in who for i, y in zip(then.id, then.season)]
        )
    d = m[m.entry.between(*classes) & (m["pick"] > 0) & (m.pos != "ST")]
    man = d.drop_duplicates("id").set_index("id")
    w = d.assign(k=d.season - d.entry + 1).pivot_table(index="id", columns="k", values="share", aggfunc="sum")
    w = w.reindex(index=man.index, columns=range(1, 8)).fillna(0)
    end = int(m.season.max())
    five = man.entry + 4 <= end
    starts = (w[[1, 2, 3, 4, 5]] >= 0.5).sum(axis=1)[five]
    pick = man["pick"][five]
    for name, lo, hi in ROUNDS:
        by = pick.between(lo, hi)
        f[f"{name}: never start in five years, in 100"] = 100 * (starts[by] == 0).mean()
        f[f"{name}: start in three or more, in 100"] = 100 * (starts[by] >= 3).mean()
    for k in range(1, 7):
        by = man.entry + k - 1 <= end
        if by.sum() > 100:
            f[f"the pick tells the snaps of year {k}"] = -np.corrcoef(man["pick"][by].rank(), w[k][by].rank())[0, 1]
    for a, b in [(1, 2), (2, 3), (3, 4), (2, 5), (1, 5)]:
        by = man.entry + b - 1 <= end
        if by.sum() > 100:
            f[f"year {a}'s snaps tell year {b}'s"] = np.corrcoef(w[a][by], w[b][by])[0, 1]
    f |= youth(man, w, end)
    return {k: round(float(v), 2) for k, v in f.items()}


def youth(man, w, end):
    """What a year of youth is worth beyond the pick: his snaps of years 2 to
    4 on the logarithm of his pick and on his age by birth year. A year
    younger counts like a pick so many in 100 earlier."""
    f = {}
    d = man[(man.entry + 3 <= end) & man.age.between(20, 26)]
    snaps = w[[2, 3, 4]].reindex(d.index).mean(axis=1)
    for name, who in [("", d.pos != "ST")] + [(f", {p}", d.pos == p) for p in ("RB", "WR", "S", "OT")] + [
        (", picks 1-64", d["pick"] <= 64)]:  # fmt: skip
        g, y = d[who], snaps[who]
        inside = lambda v: v - v.groupby([g.pos, g.entry]).transform("mean")  # noqa: E731, B023
        x = np.column_stack([-inside(np.log(g["pick"])), -inside(g.age)])
        b, *_ = np.linalg.lstsq(x, inside(y), rcond=None)
        e = inside(y) - x @ b
        se = np.sqrt(np.linalg.inv(x.T @ x)[1, 1] * (e**2).mean())
        f[f"a year younger: more of a side's snaps, in 100{name}"] = 100 * b[1]
        f[f"  give or take{name}"] = 100 * se
        early = 22 if len(g) else 0
        f[f"picks of {early} or younger, in 100{name}"] = 100 * (g.age <= early).mean()
    return f


def league(folder):
    s = pd.concat(pd.read_csv(folder / f"snap_counts_{y}.csv.gz") for y in range(2013, 2026))
    s = s[s.game_type == "REG"].rename(columns={"pfr_player_id": "id", "offense_snaps": "off", "defense_snaps": "def"})
    s = s.groupby(["id", "season"]).agg(
        off=("off", "sum"), de=("def", "sum"), pos=("position", lambda x: x.mode().iat[0])
    ).reset_index()  # fmt: skip
    side = s.groupby("season")[["off", "de"]].sum() / 11 / 32
    s["share"] = np.maximum(s.off / s.season.map(side.off), s.de / s.season.map(side.de))
    s["pos"] = s.pos.str.split("/").str[0].map(GROUP).fillna("ST")
    d = pd.read_csv(folder / "draft_picks.csv").dropna(subset=["pfr_player_id"]).drop_duplicates("pfr_player_id")
    d = d.set_index("pfr_player_id")
    p = pd.read_csv(folder / "players.csv", low_memory=False).dropna(subset=["pfr_id"]).drop_duplicates("pfr_id")
    p = p.set_index("pfr_id")
    s["pick"] = s.id.map(d["pick"]).fillna(s.id.map(p.draft_pick)).fillna(0)
    s["entry"] = s.id.map(d.season).fillna(s.id.map(p.rookie_season)).fillna(s.groupby("id").season.transform("min"))
    born = pd.to_datetime(p.birth_date, errors="coerce").dt.year
    s["age"] = s.entry - s.id.map(born)
    never = d[d.season.between(2013, 2025) & ~d.index.isin(s.id)]
    never = pd.DataFrame({
        "id": never.index, "season": never.season.values, "entry": never.season.values, "pick": never["pick"].values,
        "pos": never.position.map(GROUP).fillna("ST").values, "share": 0.0,
        "age": never.season.values - never.index.map(born).values,
    })  # fmt: skip
    return pd.concat([s[["id", "season", "entry", "pick", "pos", "share", "age"]], never])


if __name__ == "__main__":
    m = league(pathlib.Path(sys.argv[1]))
    start = m[(m.share >= 0.5) & (m.pos != "ST")]
    found = {
        "source": "nflverse: snap counts, draft picks, players, regular seasons 2013-2025; written by scripts/career_order.py",
        "seasons 2013 to 2025, drafts of 2013 to 2020": figures(m, (2013, 2020), 2013, 2025),
        "seasons 2020 to 2025, drafts of 2017 to 2022": figures(m, (2017, 2022), 2020, 2025),
        "starters, undrafted in 100, by season": {
            int(y): round(100 * float(x), 1) for y, x in (start["pick"] == 0).groupby(start.season).mean().items()
        },
    }
    out = pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else pathlib.Path(__file__).parents[1] / "career_order.json")
    out.write_text(json.dumps(found, indent=1) + "\n")
    print(json.dumps(found, indent=1))
