"""How long men who start keep starting, position by position and by age: a
career's worlds beside the real NFL, one measure for both. What per-position
ageing has to match (the ratings are the game's own; places on the field are
what both sides have).

    python3 -I tools/gen2/holds.py real DOWNLOADS_DIR
    python3 -I tools/gen2/holds.py <first season> <last season> NAME=PROS_FOLDER ...

`real` reads the nflverse files `data/real-world/scripts/career_order.py`
names and writes `data/real-world/starters_by_age.json`. A man starts with
half his side's snaps over a season; `again` is starting the next season
for anybody. Age is the season's year less his birth year. Guards and centers
are apart in the real rows; the game has one position for both.
"""

import json
import pathlib
import sys

import numpy as np
import pandas as pd

ROOT = pathlib.Path(__file__).resolve().parents[2]
OUT = ROOT / "data/real-world/starters_by_age.json"
POS = {"QB": "QB", "RB": "RB", "HB": "RB", "WR": "WR", "TE": "TE", "T": "OT", "OT": "OT", "G": "G", "C": "C", "DE": "EDGE", "OLB": "EDGE",
       "DT": "DT", "NT": "DT", "LB": "LB", "ILB": "LB", "MLB": "LB", "CB": "CB", "DB": "CB", "S": "S", "FS": "S", "SS": "S"}  # fmt: skip
NGS = {"EDGE": "EDGE", "INTERIOR_LINE": "DT", "MLB": "LB", "OLB": "EDGE", "CB": "CB", "SLOT_CB": "CB", "SAFETY": "S", "HIGH_SAFETY": "S",
       "T": "OT", "G": "G", "C": "C"}  # fmt: skip
ORDER = ["QB", "RB", "WR", "TE", "OT", "IOL", "G", "C", "EDGE", "DT", "LB", "CB", "S"]
BANDS = [("23-25", 23, 25), ("26-28", 26, 28), ("29-30", 29, 30), ("31-32", 31, 32), ("33-35", 33, 35), ("36+", 36, 60)]


def figures(m, first, last):
    """`m`: id, season, pos, share, age, a row a man and season."""
    m = m[m.season.between(first, last)]
    on = m[m.share >= 0.5]
    who = set(zip(on.id, on.season))
    on = on.assign(again=[(i, y + 1) in who for i, y in zip(on.id, on.season)])
    f = {}
    for p in ORDER:
        d, all_ = on[on.pos == p], m[m.pos == p]
        if p == "IOL":
            d, all_ = on[on.pos.isin(["IOL", "G", "C"])], m[m.pos.isin(["IOL", "G", "C"])]
        if d.empty:
            continue
        g = {}
        for k, lo, hi in BANDS:
            x = d[d.age.between(lo, hi) & (d.season < last)]
            g[f"again at {k}"] = [round(100 * x.again.mean(), 1) if len(x) else 0.0, len(x)]
        for k, lo, hi in [("22 or younger", 0, 22), *BANDS]:
            g[f"snaps at {k}"] = [round(100 * all_[all_.age.between(lo, hi)].share.sum() / all_.share.sum(), 1), 0]
        g["snaps at 31+"] = [round(100 * all_[all_.age >= 31].share.sum() / all_.share.sum(), 1), 0]
        f[p] = g
    return f


def nfl(folder):
    s = pd.concat(pd.read_csv(folder / f"snap_counts_{y}.csv.gz") for y in range(2013, 2026))
    s = s[s.game_type == "REG"].rename(columns={"pfr_player_id": "id"})
    s = s.groupby(["id", "season"]).agg(off=("offense_snaps", "sum"), de=("defense_snaps", "sum"),
                                        at=("position", lambda x: x.mode().iat[0])).reset_index()  # fmt: skip
    side = s.groupby("season")[["off", "de"]].sum() / 11 / 32
    s["share"] = np.maximum(s.off / s.season.map(side.off), s.de / s.season.map(side.de))
    p = pd.read_csv(folder / "players.csv", low_memory=False).dropna(subset=["pfr_id"]).drop_duplicates("pfr_id").set_index("pfr_id")
    s["age"] = s.season - s.id.map(pd.to_datetime(p.birth_date, errors="coerce").dt.year)
    s["pos"] = s["at"].str.split("/").str[0].map(POS)
    # Charting's own word for the front and the secondary, where it has one.
    ngs = s.id.map(p.ngs_position).map(NGS)
    front = s.pos.isin(["EDGE", "DT", "LB", "CB", "S"]) & ngs.isin(["EDGE", "DT", "LB", "CB", "S"])
    s.loc[front, "pos"] = ngs[front]
    return s.dropna(subset=["age", "pos"])


def world(folder):
    m = pd.read_csv(f"{folder}/careers.csv")
    m = m[(m.year > 0) & (m.entry > 0)].rename(columns={"year": "season", "def": "de"})
    side = m.groupby("season")[["off", "de"]].sum() / 11 / 32
    m["share"] = np.maximum(m.off / m.season.map(side.off), m.de / m.season.map(side.de)).fillna(0)
    return m.assign(age=m.season - m.born)


if __name__ == "__main__":
    if sys.argv[1] == "real":
        found = figures(nfl(pathlib.Path(sys.argv[2])), 2013, 2025)
        OUT.write_text(json.dumps({"source": "nflverse snap counts and players, regular seasons 2013-2025; written by tools/gen2/holds.py. "
                                   "Each value: in 100, and the men counted.", "positions": found}, indent=1) + "\n")  # fmt: skip
        arms = {"real": found}
    else:
        arms = {"real": json.loads(OUT.read_text())["positions"]}
        by = {}
        for a in sys.argv[3:]:
            name, folder = a.split("=", 1)
            arms[name] = figures(world(folder), int(sys.argv[1]), int(sys.argv[2]))
        for p in ORDER:
            for k in arms["real"][p]:
                v = [arms[n][p][k] for n in list(arms)[1:] if p in arms[n]]
                n = sum(x[1] for x in v)
                w = sum(x[0] * x[1] for x in v) / n if n else np.mean([x[0] for x in v]) if v else np.nan
                by.setdefault(p, {})[k] = [w, n]
        arms = {"real": arms["real"], "worlds": by}
    rows = {(p, n): {k: v[0] for k, v in arms[n][p].items()} for p in ORDER for n in arms if p in arms[n]}
    d = pd.DataFrame(rows).T
    d = d[[c for c in d if c.startswith("again")] + [c for c in d if c.startswith("snaps")]]
    d.columns = [c.replace("again at", "again").replace("snaps at", "snaps") for c in d]
    print("\n## Men who start who start again a season later, and snaps by age, in 100\n")
    print(d.to_string(float_format=lambda x: f"{x:.1f}", na_rep="-"))
    print("\nmen behind the last column of `again`:", {p: arms["real"][p]["again at 33-35"][1] for p in ORDER})
