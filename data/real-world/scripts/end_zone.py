"""Real NFL: throws into the end zone, and what a covered man does to a throw.

1. 2022 to 2025 (nflverse play-by-play, its participation file and FTN's
   charting), regular seasons, no sacks, spikes, tries or throwaways: how
   often throws at the goal line or past it, and those short of it, are
   caught, picked, broken up, dropped, catchable and contested, by yards to
   the goal and by route.
2. 2022, weeks 1 to 9 (the NFL's Big Data Bowl 2025, player tracking ten times
   a second): where the deepest men in coverage stand at the snap and at the
   throw; where a fade comes down; how often a throw is caught by the side of
   the receiver the nearest defender stands on; and how far from the receiver
   the ball comes down by how near his man was at the throw.

python3 -I end_zone.py <tracking folder> <nflverse folder> <out.json>
<tracking folder> holds plays.csv, player_play.csv and t1.csv ... t9.csv (the
competition's tracking_week_N.csv, or its red zone plays); <nflverse folder>
play_by_play_YEAR, pbp_participation_YEAR and ftn_charting_YEAR (.parquet).
None of PFF's columns are read.
"""
import glob
import json
import sys

import numpy as np
import pandas as pd

TRACK, BOOK, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2].rstrip("/") + "/", sys.argv[3]
K = ["gameId", "playId"]
FROM = ([0, 5.5, 10.5, 15.5, 20.5], ["1-5", "6-10", "11-15", "16-20"])
share = lambda s: round(float(s.astype(float).mean()), 3)


def charted():
    years = []
    for y in range(2022, 2026):
        p = pd.read_parquet(BOOK + f"play_by_play_{y}.parquet", columns=[
            "game_id", "play_id", "old_game_id", "season_type", "pass_attempt", "sack", "two_point_attempt", "yardline_100",
            "complete_pass", "air_yards", "interception", "qb_spike", "pass_defense_1_player_id"])
        key = {"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"}
        f = pd.read_parquet(BOOK + f"ftn_charting_{y}.parquet").rename(columns=key)
        p = p.merge(f[["game_id", "play_id", "is_throw_away", "is_catchable_ball", "is_contested_ball", "is_drop"]], on=["game_id", "play_id"], how="left")
        a = pd.read_parquet(BOOK + f"pbp_participation_{y}.parquet").rename(columns=key)
        p["key"] = p.game_id if "game_id" in a else p.old_game_id
        a["key"] = a.game_id if "game_id" in a else a.old_game_id
        years.append(p.merge(a[["key", "play_id", "route"]], on=["key", "play_id"], how="left"))
    m = pd.concat(years)
    m = m[(m.season_type == "REG") & (m.pass_attempt == 1) & (m.sack == 0) & (m.two_point_attempt != 1) & (m.qb_spike != 1) & m.air_yards.notna()]
    return m


m = charted()
m["from"] = pd.cut(m.yardline_100, FROM[0], labels=FROM[1])
m["end_zone"] = m.air_yards >= m.yardline_100
red = m[m["from"].notna()]


def line(x):
    return {
        "throws": len(x), "caught": share(x.complete_pass), "picked": share(x.interception),
        "broken_up": share(x.pass_defense_1_player_id.notna() & (x.interception == 0)), "dropped": share(x.is_drop.fillna(False)),
        "catchable": share(x.is_catchable_ball.fillna(False)), "contested": share(x.is_contested_ball.fillna(False)),
    }


kept = red[~red.is_throw_away.astype("boolean").fillna(False).astype(bool)]
out = {
    "source": "nflverse play-by-play and participation, FTN charting 2022-2025; Big Data Bowl 2025 tracking, 2022 weeks 1-9",
    "end_zone": {}, "short_of_it": {}, "thrown_away": {}, "end_zone_by_route": {},
}
for b in FROM[1]:
    x, every = kept[kept["from"] == b], red[red["from"] == b]
    out["end_zone"][b] = line(x[x.end_zone]) | {"of_throws": share(x.end_zone)}
    out["short_of_it"][b] = line(x[~x.end_zone])
    out["thrown_away"][b] = share(every.is_throw_away.astype("boolean").fillna(False))
deep = kept[kept.end_zone & (kept["from"] != "1-5")]
for r, x in deep.groupby(deep.route.astype(str).str.lower()):
    if len(x) >= 60 and r not in ("nan", "none", ""):
        out["end_zone_by_route"][r] = line(x)

plays = pd.read_csv(TRACK + "plays.csv", low_memory=False, usecols=K + [
    "possessionTeam", "passResult", "absoluteYardlineNumber", "playNullifiedByPenalty", "qbSpike"])
men = pd.read_csv(TRACK + "player_play.csv", low_memory=False, usecols=K + ["nflId", "wasTargettedReceiver", "routeRan", "wasInitialPassRusher"])
him = men[men.wasTargettedReceiver == 1].drop_duplicates(K)[K + ["nflId", "routeRan"]].rename(columns={"nflId": "him"})
rush = set(map(tuple, men[men.wasInitialPassRusher == 1][K + ["nflId"]].astype(int).values))
plays = plays[(plays.playNullifiedByPenalty != "Y") & plays.passResult.isin(["C", "I", "IN"]) & (plays.qbSpike.astype(str) != "True")]
f = pd.read_parquet(BOOK + "ftn_charting_2022.parquet").rename(columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
b = pd.read_parquet(BOOK + "play_by_play_2022.parquet", columns=["game_id", "play_id", "old_game_id"]).merge(f[["game_id", "play_id", "is_throw_away"]], on=["game_id", "play_id"])
gone = set(zip(b[b.is_throw_away == True].old_game_id.astype(int), b[b.is_throw_away == True].play_id.astype(int)))
plays = plays.merge(him, on=K).set_index(K)

rows, spots = [], []
for path in sorted(glob.glob(TRACK + "t?.csv")):
    t = pd.read_csv(path, low_memory=False, usecols=K + ["nflId", "club", "frameId", "playDirection", "x", "y", "event"])
    for key, g in t.groupby(K):
        if key not in plays.index or key in gone:
            continue
        p = plays.loc[key]
        left = g.playDirection.iloc[0] == "left"
        # The goal line at 0, the end line at 10, the offense going up.
        g = g.assign(x=np.where(left, 120 - g.x, g.x) - 110, y=np.where(left, 53.33 - g.y, g.y))
        los = (120 - p.absoluteYardlineNumber if left else p.absoluteYardlineNumber) - 110
        if los < -25.5:
            continue
        ev = g.dropna(subset=["event"]).groupby("event").frameId.min()
        first = lambda names: min((ev[e] for e in names if e in ev.index), default=None)
        snap, throw = first(["ball_snap", "snap_direct"]), first(["pass_forward", "pass_shovel"])
        down = first(["pass_arrived", "pass_outcome_caught", "pass_outcome_touchdown", "pass_outcome_incomplete", "pass_outcome_interception"])
        if None in (snap, throw, down):
            continue
        at = {k: g[g.frameId == v] for k, v in (("snap", snap), ("throw", throw), ("down", down))}
        mate = lambda s: s[s.nflId == p.him]
        foes = lambda s: s[(s.club != "football") & (s.club != p.possessionTeam)]
        ball = lambda s: s[s.club == "football"]
        h0, h1, b0, b1 = mate(at["throw"]), mate(at["down"]), ball(at["throw"]), ball(at["down"])
        if min(len(h0), len(h1), len(b0), len(b1)) == 0:
            continue
        h0, h1, b0, b1 = h0.iloc[0], h1.iloc[0], b0.iloc[0], b1.iloc[0]
        d0, d1 = foes(at["throw"]), foes(at["down"])
        n1 = np.hypot(d1.x - h1.x, d1.y - h1.y)
        near = d1.iloc[int(n1.to_numpy().argmin())]
        way = np.array([h1.x - b0.x, h1.y - b0.y])
        way = way / max(np.hypot(*way), 0.1)
        rows.append({
            "togo": -los, "caught": p.passResult == "C", "route": p.routeRan, "depth": h1.x, "wide": min(h1.y, 53.33 - h1.y), "wide0": abs(h0.y - 26.67),
            "air": (down - throw) / 10, "near0": np.hypot(d0.x - h0.x, d0.y - h0.y).min(), "near1": n1.min(),
            "ahead": -((near.x - h1.x) * way[0] + (near.y - h1.y) * way[1]), "miss": np.hypot(b1.x - h1.x, b1.y - h1.y)})
        for when in ("snap", "throw"):
            d = foes(at[when])
            x = sorted((r.x for r in d.itertuples() if (key[0], key[1], int(r.nflId)) not in rush), reverse=True)
            spots.append((-los, when, *(x + [np.nan] * 3)[:3]))
r = pd.DataFrame(rows)
s = pd.DataFrame(spots, columns=["togo", "when", "a", "b", "c"])
s["from"] = pd.cut(s.togo, FROM[0], labels=FROM[1])
out["tracked_throws"] = len(r)
out["deepest_three"] = {
    b: {w: [round(float(v), 1) for v in x[["a", "b", "c"]].median()] for w, x in g.groupby("when")} for b, g in s.groupby("from", observed=True)}
fade = r[(r.route == "GO") & (r.depth >= 0) & (r.wide0 > 12) & r.togo.between(5.5, 20.5)]
out["fades"] = {"throws": len(fade), "deep_in_end_zone": round(fade.depth.median(), 1), "from_the_sideline": round(fade.wide.median(), 1)}
r = r[r.air > 0.6]
side = lambda x: pd.cut(x.ahead, [-99, -0.35, 0.35, 99], labels=["behind", "level", "in_front"])
out["caught_by_side"] = {}
for name, x in (("end_zone", r[(r.depth >= 0) & (r.togo <= 20.5)]), ("field", r[r.depth < 0])):
    x = x[x.near1 < 1.5]
    out["caught_by_side"][name] = {k: {"throws": len(g), "of_throws": round(len(g) / len(x), 2), "caught": share(g.caught)} for k, g in x.groupby(side(x), observed=True)}
out["miss_by_cover"] = {}
for name, x in (("in_the_air_under_1.25_s", r[r.air < 1.25]), ("longer", r[r.air >= 1.25])):
    cut = pd.cut(x.near0, [-1, 0.75, 1.5, 2.5, 4, 40], labels=["<0.75", "0.75-1.5", "1.5-2.5", "2.5-4", "4+"])
    out["miss_by_cover"][name] = {k: {"throws": len(g), "past_2.25_yards": share(g.miss > 2.25), "caught": share(g.caught)} for k, g in x.groupby(cut, observed=True)}
off = r[r.miss.between(2, 3, inclusive="right")]
out["caught_two_to_three_yards_off"] = {
    k: {"throws": len(g), "caught": share(g.caught)}
    for k, g in off.groupby(pd.cut(off.near1, [-1, 1.5, 2.5, 40], labels=["<1.5", "1.5-2.5", "2.5+"]), observed=True)}
json.dump(out, open(OUT, "w"), indent=1)
