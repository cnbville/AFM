"""Real NFL dropbacks by the defense's backs on the field and the down: how
often the passer goes down, who is on the field to rush him and who gets him
(the nickel and dime sacks lane, 2026-12-22).

Reads nflverse release files in DIR (https://github.com/nflverse/nflverse-data/releases):
  pbp/play_by_play_YEAR.parquet, pbp_participation/pbp_participation_YEAR.parquet,
  ftn_charting/ftn_charting_YEAR.parquet for 2022-2025, regular seasons, and
  players/players.parquet for PFF's position (where a man lines up most: a
  3-4 end is interior, a 3-4 outside linebacker an edge).
Backs, rushers, time to throw and pressure (Next Gen Stats, wider than PFR's)
come from participation; play action and screens from FTN. The men on the
field and the sacks by position are 2023-2025, where all 11 defenders have a
PFF position.

Usage: python3 -I package_rush.py DIR > package_rush.json
Development checks only, never in-game tuning.
"""
import json, sys
import numpy as np
import pandas as pd

D = sys.argv[1]
SITS = ["early", "3rd_1_2", "3rd_3_6", "3rd_7_plus"]
KEY = ["game_id", "play_id"]


def backs(s):
    if not isinstance(s, str):
        return np.nan
    n = 0
    for t in s.split(","):
        t = t.strip().split(" ")
        if len(t) < 2:
            return np.nan
        n += int(t[0]) if t[1] in ("CB", "FS", "SS", "S", "DB", "SAF") else 0
    return n


people = pd.read_parquet(f"{D}/players.parquet", columns=["gsis_id", "pff_position", "weight"])
pounds = people.dropna().set_index("gsis_id").weight.to_dict()
pos = people[["gsis_id", "pff_position"]].dropna()
pos = pos.set_index("gsis_id").pff_position.to_dict()
rows = []
for y in (2022, 2023, 2024, 2025):
    c = KEY + ["season_type", "down", "ydstogo", "qb_dropback", "qb_spike", "two_point_attempt", "sack", "qb_hit",
               "sack_player_id", "half_sack_1_player_id", "half_sack_2_player_id", "qb_hit_1_player_id", "qb_hit_2_player_id"]
    p = pd.read_parquet(f"{D}/play_by_play_{y}.parquet", columns=c)
    p = p[(p.season_type == "REG") & (p.qb_dropback == 1) & (p.qb_spike == 0) & (p.two_point_attempt == 0) & p.down.notna()]
    q = pd.read_parquet(f"{D}/pbp_participation_{y}.parquet", columns=["nflverse_game_id", "play_id", "defense_personnel",
                        "number_of_pass_rushers", "time_to_throw", "was_pressure", "defense_players"])
    f = pd.read_parquet(f"{D}/ftn_charting_{y}.parquet", columns=["nflverse_game_id", "nflverse_play_id", "is_play_action", "is_screen_pass"])
    q = q.rename(columns={"nflverse_game_id": "game_id"})
    f = f.rename(columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
    rows.append(p.merge(q, on=KEY, how="left").merge(f, on=KEY, how="left").assign(season=y))
d = pd.concat(rows, ignore_index=True)
d["db"] = d.defense_personnel.map(backs)
d = d[d.db >= 3]
d["pkg"] = d.db.clip(4, 6).astype(int)
d["sit"] = np.select([d.down < 3, d.ydstogo <= 2, d.ydstogo <= 6], [0, 1, 2], 3)
d["pa"] = d.is_play_action.eq(True)
d["scr"] = d.is_screen_pass.eq(True)
d["pressed"] = pd.to_numeric(d.was_pressure.map({True: 1, False: 0}), errors="coerce")


def men(s):
    ids = s.split(";") if isinstance(s, str) else []
    g = [pos.get(i) for i in ids]
    if len(g) != 11 or None in g:
        return (np.nan, np.nan)
    return (g.count("DI"), g.count("ED"))


m = [men(s) if y >= 2023 else (np.nan, np.nan) for s, y in zip(d.defense_players, d.season)]
d["di"], d["ed"] = [x[0] for x in m], [x[1] for x in m]
for g in ("ED", "DI", "LB", "CB", "S"):
    d["s_" + g] = sum(d[c].map(pos).eq(g) * w for c, w in (("sack_player_id", 1), ("half_sack_1_player_id", 0.5), ("half_sack_2_player_id", 0.5)))


def r(x, n=3):
    return None if pd.isna(x) else round(float(x), n)


def cell(g):
    k = g[g.di.notna()]
    s = g[(g.number_of_pass_rushers == 4) & ~g.pa & ~g.scr]
    return {
        "dropbacks": len(g), "sacked": r(g.sack.mean(), 4), "hit": r(g.qb_hit.mean()), "pressured": r(g.pressed.mean()),
        "rushers": r(g.number_of_pass_rushers.mean(), 2), "five_or_more": r((g.number_of_pass_rushers >= 5).mean()),
        "play_action": r(g.pa.mean()), "time_to_throw": r(g.time_to_throw.median(), 2),
        "interior": r(k.di.mean(), 2), "edges": r(k.ed.mean(), 2),
        "one_interior_or_none": r((k.di <= 1).mean()), "three_or_more_edges": r((k.ed >= 3).mean()),
        "sacks_per_1000": {x: r(1000 * k["s_" + x].mean(), 1) for x in ("ED", "DI", "LB", "CB", "S")} if len(k) else None,
        "four_man_straight": {"dropbacks": len(s), "sacked": r(s.sack.mean(), 4), "pressured": r(s.pressed.mean()),
                              "time_to_throw": r(s.time_to_throw.median(), 2)},
    }


names = {4: "four_backs", 5: "five_backs", 6: "six_backs"}
out = {
    "source": "nflverse-data releases: play-by-play, participation, FTN charting 2022-2025 (regular seasons), players",
    "note": "Dropbacks by the backs on the field (6 is six or more) and the down: early is first and second, 3rd is third and fourth by yards to go. pressured is Next Gen Stats' flag, wider than PFR's. interior, edges and sacks_per_1000 (dropbacks) read PFF's position, 2023-2025. four_man_straight: four rushers, no play action, no screen.",
    "by_package": {names[k]: cell(d[d.pkg == k]) for k in names},
    "by_situation": {s: cell(d[d.sit == i]) for i, s in enumerate(SITS)},
    "by_situation_and_package": {s: {names[k]: cell(d[(d.sit == i) & (d.pkg == k)]) for k in names} for i, s in enumerate(SITS)},
}
# The front by the rush on passing downs: how often a lineman less, an edge
# more goes with a sack (five or six backs, four-man straight rushes).
s = d[(d.db >= 5) & (d.number_of_pass_rushers == 4) & ~d.pa & ~d.scr & d.di.notna()]
# How often a third edge is on for a tackle, by five or six backs and the down.
out["edge_inside"] = {names[k]: [r(((g.ed >= 3) & (g.di <= 1)).mean()) for g in [d[(d.pkg == k) & (d.sit == i) & d.di.notna()] for i in range(4)]] for k in (5, 6)}
out["by_interior_men"] = {
    ("early" if e else "third"): {str(k): [int(len(g)), r(g.sack.mean(), 4), r(g.pressed.mean())]
        for k, g in s[(s.sit == 0) == e].groupby(s.di.clip(0, 3).astype(int))} for e in (True, False)}
t = d[(d.sit == 3) & (d.db >= 5) & d.di.notna()]
out["one_interior_3rd_7_plus_by_season"] = {str(k): r((g.di <= 1).mean()) for k, g in t.groupby("season")}
# Which tackles are on: their pounds, and how often each had hit or sacked the
# passer on first and second down in the season's other weeks (odd against
# even, 100 dropbacks at the average mixed in).
z = d[d.di.notna()]
who = [(s, w % 2, e, i, i in hit) for s, w, e, ids, hit in zip(
    z.season, z.game_id.str[5:7].astype(int), z.sit, z.defense_players.str.split(";"),
    z[["sack_player_id", "half_sack_1_player_id", "half_sack_2_player_id", "qb_hit_1_player_id", "qb_hit_2_player_id"]].values.tolist())
    for i in ids if pos.get(i) == "DI"]
z = pd.DataFrame(who, columns=["season", "odd", "sit", "id", "hit"])
e = z[z.sit == 0]
mean = e.hit.mean()
rate = e.groupby(["season", "odd", "id"]).hit.agg(["sum", "count"])
rate = ((rate["sum"] + 100 * mean) / (rate["count"] + 100)).to_dict()
z["rate"] = [rate.get((s, 1 - o, i), mean) for s, o, i in zip(z.season, z.odd, z.id)]
z["lb"] = z.id.map(pounds)
out["tackles_on"] = {SITS[k]: {"pounds": r(g.lb.mean(), 1), "early_down_hit_rate": r(g.rate.mean(), 4)} for k, g in z.groupby("sit")}
print(json.dumps(out, indent=1))
