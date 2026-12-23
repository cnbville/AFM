"""Real NFL go balls by coverage: how often they are thrown, whether the
passer looked there first, when the ball left, and how it ended by depth
(the one-on-one deep ball lane, 2026-12-22).

Reads nflverse release files in DIR (https://github.com/nflverse/nflverse-data/releases):
  pbp/play_by_play_YEAR.csv.gz, pbp_participation/pbp_participation_YEAR.csv
  and ftn_charting/ftn_charting_YEAR.csv
for 2022-2025, regular seasons. The route and coverage are participation's
`route` and `defense_coverage_type`, the read, the contest and the catchable
ball FTN's charting. Only throws with a charted route count.

Usage: python3 -I go_balls_real.py DIR > go_balls.json
Development checks only, never in-game tuning.
"""
import collections, csv, gzip, json, statistics, sys

csv.field_size_limit(10**9)
D = sys.argv[1]
YEARS = range(2022, 2026)
COVERAGES = ("COVER_0", "COVER_1", "2_MAN", "COVER_2", "COVER_3", "COVER_4", "COVER_6")
AIR = ((10, 14), (15, 19), (20, 24), (25, 29), (30, 34), (35, 39), (40, 80))

yes = lambda x: x in ("TRUE", "True", "1")
key = lambda r, g, p: (r[g], r[p].split(".")[0])
total, goes = collections.Counter(), collections.defaultdict(list)
for y in YEARS:
    with open(f"{D}/pbp_participation_{y}.csv") as f:
        part = {key(r, "nflverse_game_id", "play_id"): r for r in csv.DictReader(f)}
    with open(f"{D}/ftn_charting_{y}.csv") as f:
        ftn = {key(r, "nflverse_game_id", "nflverse_play_id"): r for r in csv.DictReader(f)}
    with gzip.open(f"{D}/play_by_play_{y}.csv.gz", "rt") as f:
        for p in csv.DictReader(f):
            if p["season_type"] != "REG" or p["pass_attempt"] != "1" or p["sack"] == "1" or not p["air_yards"]:
                continue
            a, c = part.get(key(p, "game_id", "play_id")), ftn.get(key(p, "game_id", "play_id"))
            if not a or not c or not a["route"] or a["defense_coverage_type"] not in COVERAGES:
                continue
            cov = a["defense_coverage_type"]
            total[cov] += 1
            if a["route"] != "GO":
                continue
            pick = p["interception"] == "1"
            goes[cov].append({
                "air": float(p["air_yards"]), "catch": p["complete_pass"] == "1", "pick": pick,
                "breakup": bool(p["pass_defense_1_player_id"]) and not pick,
                "yards": float(p["yards_gained"] or 0), "first": c["read_thrown"] == "1",
                "time": float(a["time_to_throw"]) if a["time_to_throw"] else None,
                "contested": yes(c["is_contested_ball"]), "catchable": yes(c["is_catchable_ball"]),
            })


def share(g, k):
    return round(sum(r[k] for r in g) / len(g), 3)


out = {"source": "nflverse play-by-play, participation and FTN charting, regular seasons 2022-2025, throws with a charted route"}
for cov in COVERAGES:
    g = goes[cov]
    out[cov] = {
        "throws": total[cov], "goes": len(g), "share": round(len(g) / total[cov], 4), "first_read": share(g, "first"),
        "median_time": round(statistics.median(r["time"] for r in g if r["time"]), 2),
        "air_yards": round(sum(r["air"] for r in g) / len(g), 1), "catch": share(g, "catch"),
        "yards_a_throw": round(sum(r["yards"] for r in g) / len(g), 2), "breakup": share(g, "breakup"),
        "pick": share(g, "pick"), "contested": share(g, "contested"), "catchable": share(g, "catchable"),
        "by_air": {f"{lo}-{hi}": {"n": len(b), "catch": share(b, "catch")}
                   for lo, hi in AIR if len(b := [r for r in g if lo <= r["air"] <= hi]) >= 30},
    }
print(json.dumps(out, indent=1))
