"""How real passers play near the goal: where their throws come down by yards
to the goal line, how often those are caught, and what a dropback ends in.

1. `fbs`: 2025 FBS games whose scorers write the spot of every throw ("caught
   at the ILL04", "thrown to the ILL00"; CFBD's plays through cfbfastR). Picks
   and spikes are out, and so are throwaways when the text names no spot. A
   touchdown catch without a spot (about one in six) counts as the ones with
   one do. `throws` and `completion` are every throw, picks in.
2. `nfl`: the same from nflverse's air yards, 2022-25, picks and throwaways
   (FTN's flag) out.
3. `nfl_passers`: dropbacks by yards to the goal line, 2022-25: out of the
   pocket, thrown away, scrambles, sacks (FTN and nflverse).
4. `nfl_routes`: 2023-25 targets by route (nflverse participation): how often
   each is thrown into the end zone, and caught.

python3 -I goal_passing.py <cfbfastR folder> <nflverse folder> <out.json>
<cfbfastR folder> holds cfb_2025.parquet (play_by_play_2025); <nflverse folder>
pbp_YEAR, ftn_YEAR (ftn_charting_YEAR) and part_YEAR.parquet
(pbp_participation_YEAR). None of PFF's columns are read.
"""
import json
import re
import sys

import numpy as np
import pandas as pd

CFB, NFL, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2].rstrip("/") + "/", sys.argv[3]
EDGES, FROM = [0, 5, 10, 15, 20, 35, 45], ["1-5", "6-10", "11-15", "16-20", "21-35", "36-45"]
# Yards short of the goal line; 0 and less is in the end zone.
LAND, SHORT = [-99, 0, 5, 10, 99], ["end_zone", "1-5_short", "6-10_short", "11+_short"]
three = lambda x: round(float(x), 3)
band = lambda y: pd.cut(y, EDGES, labels=FROM)
flag = lambda s: s.fillna(False).astype(bool)


def landing(k):
    """Where throws come down (`k`: yl, air, c, w, pbu) by yards to the goal."""
    out = {}
    k = k.assign(band=band(k.yl), land=pd.cut(k.yl - k.air, LAND, labels=SHORT))
    for b, x in k.groupby("band", observed=True):
        mean = lambda col, v: three(np.average(v[col], weights=v.w))
        ez, short = x[x.land == "end_zone"], x[x.land != "end_zone"]
        row = {"throws": int(len(x))}
        row |= {s: three(x.w[x.land == s].sum() / x.w.sum()) for s in SHORT}
        row |= {"at_or_behind_line": three(x.w[x.air <= 0].sum() / x.w.sum())}
        row |= {"caught_in_end_zone": mean("c", ez), "caught_short_of_it": mean("c", short)}
        row |= {"broken_up_in_end_zone": mean("pbu", ez), "broken_up_short_of_it": mean("pbu", short)}
        out[b] = row
    return out


def fbs():
    d = pd.read_parquet(CFB + "cfb_2025.parquet")
    d = d[(d.home_team_division == "fbs") & (d.away_team_division == "fbs")]
    text = d.play_text.fillna("")
    charted = text.str.contains(r"^\(\d\d:\d\d\)") | text.str.contains(r"pass (?:complete|incomplete),? ?(?:short|deep)")
    games = d[charted].groupby("game_id").size()
    d = d[d.game_id.isin(games[games > 60].index)]
    d = d[(d["pass"] == 1) & (d.sack != 1) & ~d.play_text.fillna("").str.lower().str.contains("spike")].copy()
    text = d.play_text.fillna("")
    d["td"] = d.play_type == "Passing Touchdown"
    caught, pick, dropped = text.str.contains("pass complete") | d.td, text.str.contains("intercept", case=False), text.str.contains("incomplete")
    d["end"] = np.select([caught, pick, dropped], ["c", "int", "inc"], "")
    d = d[d.end != ""].copy()
    spot = lambda t: (m := re.search(r"(?:caught at|thrown to) (?:the )?[A-Za-z&\. ]*?(\d\d)\b", t)) and float(m[1])
    d["at"] = pd.to_numeric(d.play_text.map(spot))
    d["yl"], d["c"], d["pbu"] = d.yards_to_goal, (d.end == "c") * 1.0, d.play_text.str.contains("broken up") * 1.0
    d = d[d.yl.between(1, 45)]
    d.loc[d["at"] > d.yl + 12, "at"] = np.nan  # the other side of the 50
    d["air"], d["band"] = d.yl - d["at"], band(d.yl)
    k = d[d.end != "int"]
    known = k[k.air.notna()]
    n = k.groupby(["band", "td"], observed=True).size() / known.groupby(["band", "td"], observed=True).size()
    known = known.assign(w=[n[b, t] for b, t in zip(known.band, known.td)])
    every = d.groupby("band", observed=True).agg(throws=("c", "size"), completion=("c", "mean"), touchdowns=("td", "mean"))
    out = landing(known)
    for b, r in every.iterrows():
        out[b] = {"every_throw": int(r.throws), "completion": three(r.completion), "touchdowns": three(r.touchdowns)} | out[b]
    return {"games": int(d.game_id.nunique())} | out


def nfl():
    cols = "game_id play_id season_type yardline_100 air_yards complete_pass interception sack qb_scramble qb_dropback qb_spike two_point_attempt pass_attempt".split()
    parts = []
    for y in range(2022, 2026):
        p = pd.read_parquet(NFL + f"pbp_{y}.parquet", columns=cols + ["incomplete_pass", "pass_defense_1_player_id"])
        f = pd.read_parquet(NFL + f"ftn_{y}.parquet")[["nflverse_game_id", "nflverse_play_id", "is_qb_out_of_pocket", "is_throw_away", "is_screen_pass"]]
        r = pd.read_parquet(NFL + f"part_{y}.parquet")[["nflverse_game_id", "play_id", "route"]]
        p = p.merge(f, left_on=["game_id", "play_id"], right_on=["nflverse_game_id", "nflverse_play_id"])
        parts.append(p.merge(r, left_on=["game_id", "play_id"], right_on=["nflverse_game_id", "play_id"], how="left").assign(year=y))
    d = pd.concat(parts, ignore_index=True)
    d = d[(d.season_type == "REG") & (d.qb_dropback == 1) & (d.qb_spike != 1) & (d.two_point_attempt != 1)].copy()
    d["band"], d["away"], d["out"] = band(d.yardline_100), flag(d.is_throw_away), flag(d.is_qb_out_of_pocket)
    d["thrown"] = (d.sack != 1) & (d.qb_scramble != 1)
    d["out_all"], d["scr"], d["sk"] = d.out * 1.0, d.qb_scramble.fillna(0), d.sack.fillna(0)
    passers = {}
    for b, x in d.groupby("band", observed=True):
        t = x[x.thrown]
        passers[b] = {"dropbacks": int(len(x)), "out_of_pocket": three(x.out_all.mean()), "scrambles": three(x.scr.mean()), "sacks": three(x.sk.mean()),
                      "thrown_away": three(t.away.mean()), "thrown_away_in_pocket": three(t.away[~t.out].mean()), "completion": three(t.complete_pass.mean())}
    k = d[d.thrown & ~d.away & (d.interception != 1) & d.air_yards.notna()].copy()
    k = k.assign(yl=k.yardline_100, air=k.air_yards, c=k.complete_pass, w=1.0, pbu=k.pass_defense_1_player_id.notna() * 1.0)
    ends = d[d.thrown & ~d.away & ~flag(d.is_screen_pass) & (d.year > 2022) & d.route.notna() & (d.route != "") & d.air_yards.notna()].copy()
    ends["ez"] = (ends.air_yards >= ends.yardline_100) * 1.0
    routes = {}
    for (r, b), x in ends.groupby(["route", "band"], observed=True):
        if len(x) >= 25 and r != "SCREEN" and b != "36-45":
            routes.setdefault(r, {})[b] = {"throws": int(len(x)), "end_zone": three(x.ez.mean()), "caught": three(x.complete_pass.mean())}
    return landing(k), passers, routes


land, passers, routes = nfl()
out = {
    "source": "CFBD plays through cfbfastR 2025 (FBS), nflverse play by play, participation and FTN charting 2022-25; scripts/goal_passing.py",
    "fbs": fbs(), "nfl": land, "nfl_passers": passers, "nfl_routes": routes,
}
text = json.dumps(out, indent=1)
text = re.sub(r"\{[^{}]*\}", lambda m: re.sub(r"\s+", " ", m[0]), text)
open(OUT, "w").write(text + "\n")
