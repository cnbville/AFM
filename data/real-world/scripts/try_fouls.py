"""Flags on tries after a touchdown and what the scoring team did next: the
try played again, a kick traded for two, a good kick kept.

Writes try_fouls.json from nflverse play-by-play 2015-2026 (2026 through
week 15; the 15-yard extra point came in 2015):
https://github.com/nflverse/nflverse-data/releases/tag/pbp

    python3 -I try_fouls.py <folder with YEAR.parquet>
"""
import json, re, sys
from collections import Counter

import pandas as pd

d = sys.argv[1]
N = ["game_id", "season", "season_type", "desc", "touchdown", "td_team", "play_type", "play_type_nfl", "yardline_100",
     "posteam", "down", "ydstogo", "two_point_attempt", "two_point_conv_result", "extra_point_attempt",
     "kickoff_attempt"]
f = pd.concat([pd.read_parquet(f"{d}/{y}.parquet", columns=N) for y in range(2015, 2027)], ignore_index=True)
f = f[f.play_type_nfl.notna()
      & ~f.play_type_nfl.isin(["TIMEOUT", "GAME_START", "END_QUARTER", "END_GAME", "COMMENT"])].reset_index(drop=True)
t = f.desc.fillna("")
f["two"], f["xp"] = t.str.contains("TWO-POINT CONVERSION"), t.str.contains("extra point")
f["wiped"] = t.str.contains("No Play")
tries = f.two | f.xp
FOUL = re.compile(r"PENALTY on (\w+)(?:-[^,]*)?, ([^,]*), (\d+) yards?, enforced (at|between)")
name = lambda j: "two" if f.two[j] else "kick" if f.xp[j] else "other"

# A flag during a try: whose, on what, and the next try (or the score kept).
during = Counter()
good_kicks = {}
for i in f.index[tries][:-1]:
    m = FOUL.search(t[i])
    both = "offsetting" in t[i].lower()
    if not m and not both:
        continue
    good = "SUCCEEDS" in t[i] or "is GOOD" in t[i]
    side = "both" if both else "offense" if m.group(1) == f.posteam[i] else "defense"
    nxt = "kept" if m and m.group(4) == "between" else name(i + 1)
    yards = 0 if both else int(m.group(3))
    during[f"{name(i)}, {'good' if good else 'failed'}, {side}'s foul, then {nxt}"] += 1
    if f.xp[i] and good and side == "defense" and nxt in ("kept", "two"):
        # A kept foul reads its full yards; one taken for two is cut to half
        # the distance, so its size is the foul's name.
        big = bool(re.search("Rough|Unnec|Unsport|Taunt|Lever|Leap|Disq|Face", m.group(2)))
        era = "2015-2023" if f.season[i] < 2024 else "2024-2026"
        e = good_kicks.setdefault(era, {}).setdefault("15 yards" if big else "5 or 10 yards", {})
        e[nxt] = e.get(nxt, 0) + 1

# A flag before a try's snap: the try that followed it, by where the foul was
# marked from (the 15 a kick's, the 2 a try for two's).
before = Counter()
state = False
for i in range(1, len(f)):
    if f.touchdown[i - 1] == 1 or tries[i - 1]:
        state = True
    if f.kickoff_attempt[i] == 1 or f.play_type_nfl[i] in ("RUSH", "PASS", "PUNT"):
        state = False
    if not state or tries[i] or not f.wiped[i]:
        continue
    m = re.search(r"PENALTY on (\w+)(?:-[^,]*)?, ([^,]*), (\d+) yards?, enforced at \w+ (\d+)", t[i])
    if not m:
        continue
    j = i + 1
    while j < len(f) - 1 and not tries[j] and f.kickoff_attempt[j] != 1:
        j += 1
    was = "two" if int(m.group(4)) <= 7 else "kick"
    side = "offense" if m.group(1) == f.posteam[i] else "defense"
    before[f"{was}, {side}'s foul, then {name(j)}"] += 1

two = f[f.two_point_attempt == 1]
won = two.two_point_conv_result == "success"
reg = f[(f.season >= 2021) & (f.season <= 2025) & (f.season_type == "REG")]
games = reg.game_id.nunique() * 2
r2 = reg[reg.two_point_attempt == 1]
goal = f[(f.season <= 2025) & f.play_type.isin(["run", "pass"]) & (f.two_point_attempt != 1) & f.down.isin([3, 4])
         & (f.yardline_100 <= 20) & (f.ydstogo == f.yardline_100)]
td = (goal.touchdown == 1) & (goal.td_team == goal.posteam)
share = lambda ok: [int(len(ok)), round(float(ok.mean()), 3)]
ranked = lambda c: dict(sorted(c.items(), key=lambda x: (-x[1], x[0])))
out = {
    "seasons": "2015-2026 (2026 through week 15), regular season and playoffs",
    "snaps_and_wiped_out": {"two": [int(f.two.sum()), int((f.two & f.wiped).sum())],
                            "kick": [int(f.xp.sum()), int((f.xp & f.wiped).sum())]},
    "flag_during_the_try": ranked(during),
    "good_kick_with_the_defenses_foul": good_kicks,
    "flag_before_the_snap": ranked(before),
    "two_point_tries_good_by_spot": {str(int(y)): share(won[two.yardline_100 == y])
                                     for y in sorted(two.yardline_100.unique()) if (two.yardline_100 == y).sum() >= 5},
    "2021_2025_regular_season": {
        "two_point_tries_a_team_game": round(len(r2) / games, 3),
        "good": round(float((r2.two_point_conv_result == "success").mean()), 3),
        "extra_points_a_team_game": round(int((reg.extra_point_attempt == 1).sum()) / games, 2),
        "two_point_tries_from_the_1_a_team_game": round(int((r2.yardline_100 == 1).sum()) / games, 4),
    },
    "third_and_fourth_and_goal_touchdowns_by_yard": {str(y): share(td[goal.yardline_100 == y]) for y in range(1, 21)},
}
json.dump(out, open("try_fouls.json", "w"), indent=1)
print(json.dumps(out, indent=1))
