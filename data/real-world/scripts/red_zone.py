"""Real red zones: what a trip inside the 20 comes to, what is called and
thrown there, and where the safeties stand on a run.

1. `trips`, `snaps`: FBS and FCS (CFBD's plays through cfbfastR, 2022-24
   regular seasons; 2025's file doesn't flag touchdowns) and the NFL (nflverse,
   2021-25): how trips end, and throws, runs and sacks by yards to the goal
   line. A trip is a drive with a snap, kicks included, at the 20 or nearer.
2. `throws_more`: log odds of a pass inside the 20 over the same down,
   distance, score and quarter outside it, by down and yards to the goal.
   Two minutes before the half and close fourth quarters are out. A college
   quarterback's runs count by the share that are scrambles
   (`college_scrambles.json`).
3. `routes`: NFL targets by route and yards to the goal (nflverse
   participation, 2023-25).
4. `safeties`: how deep NFL safeties stand on a run at the snap and each half
   second after it (the NFL's Big Data Bowl 2027 tracking of the players
   drafted in 2023-25, regular and postseasons 2023-25).
5. `zone_corners`, `man_corners`: the same for corners on dropbacks, by the
   coverage (nflverse participation).
6. `route_depth`: how deep the targeted man is as the ball gets to him, by
   route, from the same tracking (nflverse's air yards stop at the goal line).

python3 -I red_zone.py <cfbfastR folder> <nflverse folder> <tracking folder> <out.json>
<cfbfastR folder> holds cfb_YEAR.parquet (play_by_play_YEAR); <nflverse
folder> pbp_YEAR.parquet and part_YEAR.parquet (pbp_participation_YEAR);
<tracking folder> games, players, player_play and game_tracking_YEAR
(.parquet). None of PFF's columns are read.
"""
import json
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from college_scrambles import bucket

CFB, BOOK, TRACK, OUT = (a.rstrip("/") + "/" if n < 3 else a for n, a in enumerate(sys.argv[1:5]))
HERE = os.path.dirname(os.path.abspath(__file__))
SCRAMBLES = {k: v["share"] for k, v in json.load(open(HERE + "/../college_scrambles.json"))["share"].items()}
FROM = ["1-5", "6-10", "11-15", "16-20"]
three = lambda x: round(float(x), 3)


def college(fbs):
    cols = "game_id season_type pos_team home_team_division away_team_division period clock_minutes clock_seconds play_type play_text down distance yards_to_goal yards_gained drive_id drive_result_detailed pos_score_diff_start rush pass completion sack penalty_no_play passer_player_name rusher_player_name".split()
    years = []
    for y in (2022, 2023, 2024):
        d = pd.read_parquet(CFB + f"cfb_{y}.parquet", columns=cols)
        # FCS rows leave the division and the season type blank.
        both = (d.home_team_division == "fbs") & (d.away_team_division == "fbs") & (d.season_type == "regular")
        years.append(d[both] if fbs else d[d.home_team_division.isna() & d.away_team_division.isna()])
    d = pd.concat(years, ignore_index=True)
    d = d[d.down.between(1, 4) & d.yards_to_goal.between(1, 99) & (d.penalty_no_play != 1)]
    d = d[~d.play_text.fillna("").str.lower().str.contains("kneel|spike|clock")].copy()
    t = d.play_type.fillna("")
    d["kind"] = np.select(
        [t.str.contains("Field Goal"), t.str.contains("Punt"), (d["sack"] == 1) | (t == "Sack"), (d["pass"] == 1) | (t == "Interception Return"), d["rush"] == 1],
        ["fg", "punt", "sack", "pass", "run"], "")
    d = d[d.kind != ""]
    t = d.play_type.fillna("")
    threw = d[(d["pass"] == 1) & d.passer_player_name.notna()].groupby(["game_id", "pos_team", "passer_player_name"]).size()
    passers = set(threw[threw >= 4].index)
    his = [k in passers for k in zip(d.game_id, d.pos_team, d.rusher_player_name)]
    called = [SCRAMBLES[f"{int(a)}|{bucket(b)}"] if h else 0.0 for a, b, h in zip(d.down, d.distance, his)]
    end = d.drive_result_detailed.fillna("")
    return pd.DataFrame({
        "trip": d.game_id.astype(str) + "_" + d.drive_id.astype(str), "game": d.game_id, "team": d.pos_team, "quarter": d.period,
        "clock": d.clock_minutes * 60 + d.clock_seconds, "ahead": d.pos_score_diff_start, "down": d.down, "togo": d.distance, "yl": d.yards_to_goal,
        "kind": d.kind, "yards": d.yards_gained, "caught": d.completion.fillna(0),
        "td": (t.isin(["Rushing Touchdown", "Passing Touchdown"]) | ((d.yards_gained >= d.yards_to_goal) & d.kind.isin(["run", "pass"]))).astype(int),
        "threw": np.where(d.kind.isin(["pass", "sack"]), 1.0, called),
        "end": np.select([end.isin(["Rushing Touchdown", "Passing Touchdown", "Fumble Recovery (Own) Touchdown"]), end == "Field Goal Good"], ["td", "fg"], ""),
    })


def pros():
    cols = "game_id season_type posteam qtr quarter_seconds_remaining score_differential down ydstogo yardline_100 play_type yards_gained pass_touchdown rush_touchdown complete_pass sack qb_scramble qb_kneel qb_spike fixed_drive fixed_drive_result".split()
    d = pd.concat([pd.read_parquet(BOOK + f"pbp_{y}.parquet", columns=cols) for y in range(2021, 2026)], ignore_index=True)
    d = d[(d.season_type == "REG") & d.down.notna() & (d.qb_kneel != 1) & (d.qb_spike != 1)].copy()
    d["kind"] = np.select(
        [d.play_type == "field_goal", d.play_type == "punt", d["sack"] == 1, d.qb_scramble == 1, d.play_type == "pass", d.play_type == "run"],
        ["fg", "punt", "sack", "scramble", "pass", "run"], "")
    d = d[d.kind != ""]
    return pd.DataFrame({
        "trip": d.game_id + "_" + d.fixed_drive.astype(str) + d.posteam, "game": d.game_id, "team": d.posteam, "quarter": d.qtr,
        "clock": d.quarter_seconds_remaining, "ahead": d.score_differential, "down": d.down, "togo": d.ydstogo, "yl": d.yardline_100, "kind": d.kind,
        "yards": d.yards_gained, "caught": d.complete_pass.fillna(0), "td": ((d.pass_touchdown == 1) | (d.rush_touchdown == 1)).astype(int),
        "threw": (d.kind != "run").astype(float),
        "end": d.fixed_drive_result.map({"Touchdown": "td", "Field goal": "fg"}).fillna(""),
    })


def trips(o):
    red = o[o.yl <= 20]
    ends = o[o.trip.isin(red.trip)].groupby("trip").end.last()
    return {
        "trips": len(ends), "a_team_game": three(len(ends) / o.drop_duplicates(["game", "team"]).shape[0]),
        "touchdown": three((ends == "td").mean()), "field_goal": three((ends == "fg").mean()),
        "field_goal_tried": three((red.kind == "fg").sum() / len(ends)),
    }


def snaps(o):
    def line(x):
        throws, runs, sacks = x[x.kind == "pass"], x[x.kind == "run"], x[x.kind == "sack"]
        return {
            "snaps": len(x), "threw": three(x.threw.mean()), "caught": three(throws.caught.mean()), "pass_td": three(throws.td.mean()),
            "sacked": three(len(sacks) / (len(sacks) + len(throws))), "a_run": three(runs.yards.mean()), "run_td": three(runs.td.mean()),
            "run_no_gain": three((runs.yards <= 0).mean()), "run_10_plus": three((runs.yards >= 10).mean()),
        }
    s = o[o.kind.isin(["run", "pass", "sack", "scramble"])]
    band = pd.cut(s.yl, [0, 5, 10, 15, 20, 35, 60, 99], labels=FROM + ["21-35", "36-60", "61-99"])
    return {b: line(x) for b, x in s.groupby(band, observed=True)}


def throws_more(o):
    o = o[o.kind.isin(["run", "pass", "sack", "scramble"]) & (o.quarter <= 4)].copy()
    left = np.where(o.quarter.isin([1, 3]), 900 + o.clock, o.clock)
    o = o[(left > 120) & ~((o.quarter == 4) & (left <= 420) & (o.ahead.abs() <= 8))]
    o["key"] = pd.cut(o.ahead, [-99, -15, -9, -4, 3, 8, 14, 99]).astype(str) + (o.quarter == 4).astype(str)
    o["dn"], o["far"] = o.down.clip(upper=3).astype(int), o.togo.clip(1, 15).round().astype(int)
    out = o[o.yl > 20].groupby(["dn", "far", "key"]).threw.agg(["mean", "size"])
    red = o[o.yl <= 20].join(out[out["size"] >= 40]["mean"].rename("p"), on=["dn", "far", "key"]).dropna(subset=["p"])
    red["p"] = red.p.clip(0.01, 0.99)
    odds, table = np.linspace(-2, 2, 401), {}
    for z, b in enumerate(FROM):
        row = []
        for dn in (1, 2, 3):
            y = red[(np.ceil(red.yl / 5) == z + 1) & (red.dn == dn)]
            logit = np.log(y.p / (1 - y.p)).to_numpy()
            gap = [abs((1 / (1 + np.exp(-logit - l))).mean() - y.threw.mean()) for l in odds]
            row.append(round(float(odds[int(np.argmin(gap))]), 2))
        table[b] = row
    return table


def routes():
    years = []
    for y in range(2023, 2026):
        p = pd.read_parquet(BOOK + f"pbp_{y}.parquet", columns=["game_id", "play_id", "season_type", "pass_attempt", "sack", "two_point_attempt", "yardline_100", "qb_spike"])
        a = pd.read_parquet(BOOK + f"part_{y}.parquet").rename(columns={"nflverse_game_id": "game_id"})
        years.append(p.merge(a[["game_id", "play_id", "route", "time_to_throw"]], on=["game_id", "play_id"]))
    r = pd.concat(years, ignore_index=True)
    r = r[(r.season_type == "REG") & (r.pass_attempt == 1) & (r["sack"] == 0) & (r.two_point_attempt != 1) & (r.qb_spike != 1) & r.route.notna() & (r.route != "")]
    band = pd.cut(r.yardline_100, [0, 5, 10, 15, 20, 99], labels=FROM + ["21+"])
    return {b: {"throws": len(x), "seconds": round(float(x.time_to_throw.mean()), 2), "share": {k: three(v) for k, v in x.route.value_counts(normalize=True).sort_index().items()}} for b, x in r.groupby(band, observed=True)}


KEY = ["game_id", "play_id", "nfl_id"]
WIDE = FROM + ["21-35", "36-60", "61-85"]


def tracked(p):
    """These men's frames with their depth past the line, tenths after the snap."""
    p = p[p.down.between(1, 4) & p.yardline_number.notna() & p.play_direction.notna()].copy()
    own = (p.yardline_side == p.possession_team).fillna(False).to_numpy(dtype=bool)
    number = p.yardline_number.to_numpy(dtype=float)
    p["yl"], p["left"] = np.where(own, 100 - number, number), (p.play_direction.str.lower() == "left").to_numpy(dtype=bool)
    rows = []
    for y in (2023, 2024, 2025):
        t = pd.read_parquet(TRACK + f"game_tracking_{y}.parquet", columns=KEY + ["time", "x", "event"]).merge(p[KEY + ["yl", "left"]], on=KEY)
        t["time"] = pd.to_datetime(t.time)
        snap = t[t.event.isin(["ball_snap", "autoevent_ballsnap"])].groupby(KEY).time.min().rename("snap")
        t = t.join(snap, on=KEY)
        t["tenth"] = ((t.time - t.snap).dt.total_seconds() * 10).round()
        t["deep"] = np.where(t.left, 10 + t.yl - t.x, t.x - (110 - t.yl))
        rows.append(t[t.tenth.between(0, 25) | (t.event == "pass_arrived")])
    return pd.concat(rows)


def plays(*more):
    p = pd.read_parquet(TRACK + "player_play.parquet", columns=KEY + ["team_abbr", "play_description", "down", "possession_team", "yardline_side", "yardline_number", "play_direction", "pass_result", *more])
    games = pd.read_parquet(TRACK + "games.parquet")
    men = pd.read_parquet(TRACK + "players.parquet")[["nfl_id", "nfl_position"]]
    return p[p.game_id.isin(games[games.season_type != "PRE"].game_id)].merge(men, on="nfl_id")


def by_step(t):
    t = t[t.tenth.between(0, 25)]
    band = pd.cut(t.yl, [0, 5, 10, 15, 20, 35, 60, 85], labels=WIDE)
    return {b: {"men": int((x.tenth == 0).sum()), "deep": [round(float(x[x.tenth == k].deep.mean()), 2) for k in range(0, 26, 5)]} for b, x in t.groupby(band, observed=True)}


def safeties():
    p = plays()
    p = p[p.nfl_position.isin(["SS", "FS"]) & (p.team_abbr != p.possession_team) & p.pass_result.isna()]
    p = p[~p.play_description.str.lower().str.contains("punt|field goal|kick|kneel|spike| pass |sack|scramble|two-point|no play", na=True)]
    t = tracked(p)
    at = t[t.tenth == 0].drop_duplicates(KEY).set_index(KEY).deep.rename("stood")
    t = t.join(at, on=KEY)
    return by_step(t[t.stood >= 5])


def corners():
    p = plays()
    p = p[(p.nfl_position == "CB") & (p.team_abbr != p.possession_team) & p.pass_result.notna()]
    a = pd.concat([pd.read_parquet(BOOK + f"part_{y}.parquet", columns=["old_game_id", "play_id", "defense_man_zone_type"]) for y in (2023, 2024, 2025)])
    a["game_id"], a["play_id"] = a.old_game_id.astype("int64"), a.play_id.astype(int)
    t = tracked(p.merge(a[["game_id", "play_id", "defense_man_zone_type"]], on=["game_id", "play_id"]))
    t = t.merge(a[["game_id", "play_id", "defense_man_zone_type"]], on=["game_id", "play_id"])
    return {k: by_step(t[t.defense_man_zone_type == v]) for k, v in (("zone_corners", "ZONE_COVERAGE"), ("man_corners", "MAN_COVERAGE"))}


def route_depth():
    p = plays("target", "route_ran")
    p = p[p.target.fillna(False).to_numpy(dtype=bool) & p.route_ran.notna() & p.pass_result.notna()]
    t = tracked(p)
    t = t[t.event == "pass_arrived"].merge(p[KEY + ["route_ran"]], on=KEY)
    band = pd.cut(t.yl, [0, 5, 10, 15, 35, 99], labels=["1-5", "6-10", "11-15", "16-35", "36-99"])
    return {r: {b: {"throws": len(y), "deep": round(float(y.deep.mean()), 1)} for b, y in x.groupby(band.loc[x.index], observed=True)} for r, x in t.groupby("route_ran") if len(x) >= 100}


levels = {"fbs": college(True), "fcs": college(False), "nfl": pros()}
json.dump({
    "source": "CFBD plays through cfbfastR 2022-24, nflverse 2021-25, NFL Big Data Bowl 2027 tracking 2023-25; scripts/red_zone.py",
    "trips": {k: trips(o) for k, o in levels.items()},
    "snaps": {k: snaps(o) for k, o in levels.items()},
    "throws_more": {k: throws_more(o) for k, o in levels.items()},
    "routes": routes(),
    "safeties": safeties(),
    **corners(),
    "route_depth": route_depth(),
}, open(OUT, "w"), indent=1)
