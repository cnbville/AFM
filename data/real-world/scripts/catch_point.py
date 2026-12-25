"""What real NFL defenders do to a thrown ball (the catch point lane,
2026-12-25): how often a throw is caught, picked, broken up or falls with
nobody's hand on it, by how far it flies and who got to it; how often a
defender who gets a hand on a ball holds it, with the receiver fighting him
for it and without; and how far defenders differ in that over careers.

Reads from DIR nflverse's release files
(https://github.com/nflverse/nflverse-data/releases):
  play_by_play_YEAR.csv.gz for 2010-2025,
  ftn_charting_YEAR.csv and pbp_participation_YEAR.csv for 2022-2025,
  players.csv.
Regular seasons. Targeted throws only: no spikes, throwaways, two-point tries
or throws without a target. A man's position is where he lines up (a 3-4 end
is an interior lineman). A breakup is the first man credited with it.

Usage: python3 -I catch_point.py DIR > catch_point.json
Development checks only, never in-game tuning.
"""
import json
import sys

import numpy as np
import pandas as pd

D = sys.argv[1]
CHARTED = range(2022, 2026)
CAREERS = range(2010, 2026)
GROUPS = ["DL", "EDGE", "LB", "CB", "S"]
BANDS = {"<0": (-99, 0), "0-4": (0, 5), "5-9": (5, 10), "10-14": (10, 15), "15-19": (15, 20), "20-29": (20, 30), "30+": (30, 99)}
PBP = [
    "game_id", "play_id", "season", "season_type", "pass_attempt", "complete_pass", "interception", "air_yards", "sack",
    "receiver_player_id", "qb_spike", "two_point_attempt", "interception_player_id", "pass_defense_1_player_id",
    "pass_defense_2_player_id",
]
PFF = {"DI": "DL", "ED": "EDGE", "LB": "LB", "CB": "CB", "S": "S"}
LISTED = {
    "DT": "DL", "NT": "DL", "DE": "EDGE", "OLB": "EDGE", "ILB": "LB", "MLB": "LB", "LB": "LB", "CB": "CB", "NCB": "CB",
    "DB": "CB", "FS": "S", "SS": "S", "S": "S", "SAF": "S",
}


def r(x, n=4):
    return None if x != x else round(float(x), n)


def men():
    p = pd.read_csv(f"{D}/players.csv", low_memory=False)
    p = p[p.gsis_id.notna()]
    where = p.pff_position.map(PFF).fillna(p.ngs_position.map(LISTED)).fillna(p.position.map(LISTED))
    return dict(zip(p.gsis_id, where))


def flag(c):
    return c.map({True: 1.0, False: 0.0, "TRUE": 1.0, "FALSE": 0.0, "True": 1.0, "False": 0.0}).astype(float)


def throws(who):
    rows = []
    for y in CHARTED:
        p = pd.read_csv(f"{D}/play_by_play_{y}.csv.gz", usecols=PBP, low_memory=False)
        key = ["game_id", "play_id"]
        f = pd.read_csv(f"{D}/ftn_charting_{y}.csv", low_memory=False)
        f = f.rename(columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
        a = pd.read_csv(f"{D}/pbp_participation_{y}.csv", low_memory=False).rename(columns={"nflverse_game_id": "game_id"})
        p = p[p.season_type == "REG"].merge(f[key + ["is_throw_away", "is_contested_ball"]], on=key, how="left")
        rows.append(p.merge(a[key + ["defense_man_zone_type"]], on=key, how="left"))
    d = pd.concat(rows, ignore_index=True)
    d = d[(d.pass_attempt == 1) & (d.sack == 0) & (d.two_point_attempt == 0) & (d.qb_spike == 0)]
    d = d[d.receiver_player_id.notna() & d.air_yards.notna() & (flag(d.is_throw_away) != 1)].copy()
    d["contested"] = flag(d.is_contested_ball).fillna(0)
    d["caught"] = d.complete_pass == 1
    d["picked"] = d.interception == 1
    d["broken"] = ~d.caught & ~d.picked & d.pass_defense_1_player_id.notna()
    d["who"] = d.interception_player_id.where(d.picked, d.pass_defense_1_player_id).map(who)
    d["cover"] = d.defense_man_zone_type.astype(str).str.upper().str[:3].map({"MAN": "man", "ZON": "zone"})
    return d


def ends(x):
    n = len(x)
    by = lambda what: {g: r((x[what] & (x.who == g)).sum() / n) for g in GROUPS}
    return {
        "throws": n, "caught": r(x.caught.mean()), "picked": r(x.picked.mean()), "broken_up": r(x.broken.mean()),
        "nobody": r((~x.caught & ~x.picked & ~x.broken).mean()), "contested": r(x.contested.mean()),
        "picked_by": by("picked"), "broken_up_by": by("broken"),
    }


def band(x, b):
    lo, hi = BANDS[b]
    return x[(x.air_yards >= lo) & (x.air_yards < hi)]


def held(x):
    """Picks as a share of the balls a defender got a hand on: [balls, share]."""
    x = x[x.picked | x.broken]
    return [len(x), r(x.picked.mean())]


def spread(who):
    """How far defenders differ in the share they hold, over careers: the
    spread left with the luck of a few balls a year taken out."""
    rows = []
    for y in CAREERS:
        p = pd.read_csv(f"{D}/play_by_play_{y}.csv.gz", usecols=PBP, low_memory=False)
        p = p[(p.season_type == "REG") & (p.pass_attempt == 1)]
        k = p[(p.interception == 1) & p.interception_player_id.notna()].interception_player_id
        rows.append(pd.DataFrame({"id": k, "held": 1.0}))
        for c in ("pass_defense_1_player_id", "pass_defense_2_player_id"):
            b = p[(p.interception != 1) & p[c].notna()][c]
            rows.append(pd.DataFrame({"id": b, "held": 0.0}))
    d = pd.concat(rows, ignore_index=True)
    d["who"] = d.id.map(who)
    out = {}
    for g in ("LB", "CB", "S"):
        m = d[d.who == g].groupby("id").held.agg(["sum", "count"])
        m = m[m["count"] >= 20]
        share, n, mean = m["sum"] / m["count"], m["count"], m["sum"].sum() / m["count"].sum()
        seen = np.average((share - mean) ** 2, weights=n)
        luck = np.average(mean * (1 - mean) / n, weights=n)
        out[g] = {"men": len(m), "balls": int(n.sum()), "mean": r(mean), "sd": r(np.sqrt(max(seen - luck, 0.0)))}
    return out


who = men()
t = throws(who)
back = ("LB", "CB", "S")
out = {
    "source": "nflverse play-by-play and participation, FTN charting; regular seasons 2022-2025 (careers 2010-2025)",
    "all": ends(t),
    "air_yards": {b: {"share": r(len(band(t, b)) / len(t)), **ends(band(t, b))} for b in BANDS},
    "cover": {c: ends(t[t.cover == c]) for c in ("man", "zone")},
    "ball": {c: ends(t[t.contested == v]) for c, v in (("contested", 1), ("open", 0))},
    "held": {
        g: {
            "all": held(t[t.who == g]),
            **{c: held(t[(t.who == g) & (t.contested == v)]) for c, v in (("contested", 1), ("open", 0))},
            "air_yards": {
                b: {c: held(band(t[(t.who == g) & (t.contested == v)], b)) for c, v in (("contested", 1), ("open", 0))}
                for b in BANDS
            },
        }
        for g in back
    },
    "held_by_man": spread(who),
}
print(json.dumps(out, indent=1))
