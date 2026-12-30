"""Whether clubs draft at places they already have a man for, whether they
keep the men who start for them, and how soon picks play: a career's worlds
beside the real NFL, one measure for both.

    python3 -I tools/gen2/filled.py real DOWNLOADS_DIR
    python3 -I tools/gen2/filled.py <first draft> <last draft> NAME=PROS_FOLDER ...

`real` reads the nflverse files `data/real-world/scripts/career_order.py`
names and writes `data/real-world/filled_spots.json`; the second reads the
pros folders `open_check` writes. A man starts with half his side's snaps over
a season. A place is filled on draft day when the man who had it last season
is with the club again in September. NFL games must have been played on the
engine.
"""

import importlib.util
import json
import pathlib
import sys

import numpy as np
import pandas as pd

ROOT = pathlib.Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("career_order", ROOT / "data/real-world/scripts/career_order.py")
real = importlib.util.module_from_spec(spec)
spec.loader.exec_module(real)
OUT = ROOT / "data/real-world/filled_spots.json"
# Men a club has on the field most of the time at each place.
SLOTS = {"QB": 1, "RB": 1, "WR": 3, "TE": 1, "OT": 2, "IOL": 3, "front seven": 6, "CB": 2, "S": 2}
AGES = [("26 or younger", 0, 26), ("27-29", 27, 29), ("30-32", 30, 32), ("33 or older", 33, 60)]


def figures(m, first, last):
    """`m`: a row a man and season: id, season, team, entry, pick, pos (a
    `career_order.GROUP`), share, age. Drafts of `first` to `last`."""
    m = m[m.pos.isin(list(SLOTS))]
    f = {}
    now = m[["id", "season", "team", "share"]].assign(season=m.season - 1)
    j = m[(m.share >= 0.5) & m.season.between(first - 1, last - 1)].merge(now, on=["id", "season"], how="left", suffixes=("", "_n"))
    j["stay"] = j.team == j.team_n
    j["again"] = j.stay & (j.share_n >= 0.5)
    for p, g in [("all", j), *j.groupby("pos")]:
        f[f"starters with the same club next season, in 100, {p}"] = 100 * g.stay.mean()
        f[f"starters who start there again, in 100, {p}"] = 100 * g.again.mean()
    for p, g in [("all", j), *j.groupby("pos")]:
        other = ~g.stay & g.team_n.notna()
        f[f"starters with another club next season, in 100, {p}"] = 100 * other.mean()
        f[f"starters who start for another, in 100, {p}"] = 100 * (other & (g.share_n >= 0.5)).mean()
        f[f"starters with no club next season, in 100, {p}"] = 100 * g.team_n.isna().mean()
    for k, lo, hi in AGES:
        g = j[j.age.between(lo, hi)]
        f[f"starters with no club next season, in 100, aged {k}"] = 100 * g.team_n.isna().mean()
    # By the year of his career: the fourth and fifth end a rookie's deal.
    for k in range(1, 9):
        g = j[j.season - j.entry + 1 == k]
        f[f"starters with the same club next season, in 100, year {k} to {k + 1}"] = 100 * g.stay.mean()
    f["starters a club"] = len(j) / (last - first + 1) / 32
    for k, lo, hi in AGES:
        g = j[j.age.between(lo, hi)]
        f[f"share of starters aged {k}, in 100"] = 100 * len(g) / len(j)
        f[f"starters with the same club next season, in 100, aged {k}"] = 100 * g.stay.mean()
    back = j[j.stay].groupby(["team", "season", "pos"]).agg(back=("id", "size"), old=("age", "max"))
    rook = m[(m.season == m.entry) & m.entry.between(first, last) & (m["pick"] > 0)].copy()
    rook["season"] = rook.season - 1
    rook = rook.merge(back.reset_index(), on=["team", "season", "pos"], how="left").fillna({"back": 0})
    rook["full"] = rook.back >= rook.pos.map(SLOTS)
    rook["part"] = rook.back / rook.pos.map(SLOTS)
    for name, lo, hi in real.ROUNDS[:3]:
        g = rook[rook["pick"].between(lo, hi)]
        f[f"{name}: at a place that is filled, in 100"] = 100 * g.full.mean()
        f[f"{name}: part of the place filled, in 100"] = 100 * g.part.clip(upper=1).mean()
        f[f"{name}: snaps as a rookie, in 100"] = 100 * g.share.mean()
        if lo == 1:
            for p, x in g.groupby("pos"):
                f[f"{name}: part of the place filled, in 100, {p}"] = 100 * x.part.clip(upper=1).mean()
                f[f"{name}: snaps as a rookie, in 100, {p}"] = 100 * x.share.mean()
    return {k: round(float(v), 1) for k, v in f.items()}


def nfl(folder):
    s = pd.concat(pd.read_csv(folder / f"snap_counts_{y}.csv.gz") for y in range(2013, 2026))
    s = s[s.game_type == "REG"].rename(columns={"pfr_player_id": "id"})
    s["n"] = s.offense_snaps + s.defense_snaps + s.st_snaps
    t = s.groupby(["id", "season", "team"]).n.sum().reset_index().sort_values("n")
    t["team"] = t.team.replace({"OAK": "LV", "SD": "LAC", "STL": "LA"})
    t = t.drop_duplicates(["id", "season"], keep="last")[["id", "season", "team"]]
    m = real.league(folder).merge(t, on=["id", "season"], how="left").rename(columns={"age": "born"})
    return m.assign(age=m.born + m.season - m.entry)


def world(folder):
    m = pd.read_csv(f"{folder}/careers.csv")
    m = m[(m.year > 0) & (m.entry > 0)].rename(columns={"year": "season", "def": "de"})
    m["team"] = m.team.where(m.team >= 0)
    side = m.groupby("season")[["off", "de"]].sum() / 11 / 32
    m["share"] = np.maximum(m.off / m.season.map(side.off), m.de / m.season.map(side.de)).fillna(0)
    m["pos"], m["age"] = m.pos.map(real.GROUP).fillna("ST"), m.season - m.born
    return m


if __name__ == "__main__":
    if sys.argv[1] == "real":
        found = {"source": "nflverse snap counts, draft picks and players, drafts of 2014 to 2025; written by tools/gen2/filled.py",
                 "drafts of 2014 to 2025": figures(nfl(pathlib.Path(sys.argv[2])), 2014, 2025)}  # fmt: skip
        OUT.write_text(json.dumps(found, indent=1) + "\n")
        t = {"real": found["drafts of 2014 to 2025"]}
    else:
        t = {"real": json.loads(OUT.read_text())["drafts of 2014 to 2025"]}
        for a in sys.argv[3:]:
            name, folder = a.split("=", 1)
            t[name] = figures(world(folder), int(sys.argv[1]), int(sys.argv[2]))
    d = pd.DataFrame(t)
    if d.shape[1] > 2:
        d["worlds"], d["one world's luck"] = d.iloc[:, 1:].mean(axis=1), d.iloc[:, 1:].std(axis=1)
    print("\n## Filled places and kept starters\n")
    print(d.to_string(float_format=lambda x: f"{x:.1f}"))
