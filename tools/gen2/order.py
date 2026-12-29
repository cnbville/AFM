"""How far the draft's order and one season's snaps say who plays later, and
who starts at each position, a career's worlds beside the real NFL's
(`data/real-world/career_order.json`, the same measure).

    python3 -I tools/gen2/order.py <first season> <last season> <first draft> <last draft> NAME=FOLDER ...

A FOLDER is the pros folder `open_check` writes. NFL games must have been
played on the engine.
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


def seasons(folder):
    m = pd.read_csv(f"{folder}/careers.csv")
    m = m[(m.year > 0) & (m.entry > 0)].rename(columns={"year": "season", "def": "de"})
    side = m.groupby("season")[["off", "de"]].sum() / 11 / 32
    m["share"] = np.maximum(m.off / m.season.map(side.off), m.de / m.season.map(side.de)).fillna(0)
    m["pos"] = m.pos.map(real.GROUP).fillna("ST")
    m["age"] = m.entry - m.born
    return m[["id", "season", "entry", "pick", "pos", "share", "age"]]


if __name__ == "__main__":
    first, last, one, end = map(int, sys.argv[1:5])
    found = json.loads((ROOT / "data/real-world/career_order.json").read_text())
    t = {"real 2013-25": found["seasons 2013 to 2025, drafts of 2013 to 2020"],
         "real 2020-25": found["seasons 2020 to 2025, drafts of 2017 to 2022"]}  # fmt: skip
    for arm in sys.argv[5:]:
        name, folder = arm.split("=", 1)
        t[name] = real.figures(seasons(folder), (one, end), first, last)
    d = pd.DataFrame(t)
    worlds = d.iloc[:, 2:]
    if worlds.shape[1] > 1:
        d["worlds"], d["one world's luck"] = worlds.mean(axis=1), worlds.std(axis=1)
    print(f"\n## The draft's order and who plays, seasons {first} to {last}, drafts of {one} to {end}\n")
    print(d.to_string(float_format=lambda x: f"{x:.2f}"))
