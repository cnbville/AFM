"""Where scoring teams take a personal foul on their touchdown: on the try,
half the distance closer, or on the kickoff (match rules gap 10).

Writes td_fouls.json from:
- nflverse play-by-play 2019-2026 (the choice came in 2019; 2026 through
  week 15, counted on its own): touchdowns whose
  text has the other team's foul "enforced between downs", then the try's
  spot and the kickoff's
  (https://github.com/nflverse/nflverse-data/releases/tag/pbp)
- cfbfastR play-by-play 2021-2025 (FBS and FCS games it covers): touchdowns
  with a personal foul in the text whose next kickoff is from the 50 (taken
  there) or the 35 (on the try, or the scorer's own foul or a declined one,
  so its try count reads high)
  (https://github.com/sportsdataverse/sportsdataverse-data)

    python3 -I td_fouls.py <folder with play_by_play_YEAR.csv.gz and cfb_YEAR.parquet>
"""
import json, re, sys
import pandas as pd

d = sys.argv[1]
N = ["game_id", "season", "desc", "touchdown", "td_team", "penalty_team", "play_type", "yardline_100", "posteam",
     "two_point_attempt", "two_point_conv_result", "extra_point_attempt", "extra_point_result", "kickoff_attempt"]
nfl = pd.concat([pd.read_csv(f"{d}/play_by_play_{y}.csv.gz", usecols=N, low_memory=False) for y in range(2019, 2027)],
                ignore_index=True)
desc = nfl.desc.fillna("")
td = nfl[(nfl.touchdown == 1) & desc.str.contains("enforced between downs") & (nfl.penalty_team != nfl.td_team)]
picks = {}
for i in td.index:
    kick = two = None
    for j in range(i + 1, min(i + 7, len(nfl))):
        if nfl.game_id[j] != nfl.game_id[i]:
            break
        if two is None and nfl.two_point_attempt[j] == 1:
            two = ("two", nfl.yardline_100[j])
        if two is None and nfl.extra_point_attempt[j] == 1:
            two = ("kick", nfl.yardline_100[j])
        if nfl.kickoff_attempt[j] == 1:
            kick = nfl.yardline_100[j]
            break
    era = "2019-2023" if nfl.season[i] < 2024 else "2024-2025" if nfl.season[i] < 2026 else "2026"
    if two and two[1] in (1, 7):
        how = f"try_{two[0]}"
    elif kick == 50:
        how = "kickoff"
    else:
        how = "neither"
    e = picks.setdefault(era, {})
    e[how] = e.get(how, 0) + 1
old = nfl.season < 2026
two = nfl[(nfl.two_point_attempt == 1) & old]
xp = nfl[(nfl.extra_point_attempt == 1) & old]
good = lambda t, c, y, w: [int((t.yardline_100 == y).sum()), round(float((t[c][t.yardline_100 == y] == w).mean()), 3)]
nx = nfl.groupby("game_id")
nxt = nfl.assign(ny=nx.yardline_100.shift(-1), np=nx.posteam.shift(-1), nt=nx.play_type.shift(-1))
ko = nxt[(nxt.kickoff_attempt == 1) & nxt.nt.isin(["run", "pass"]) & (nxt.np == nxt.posteam)
         & ~desc.str.contains("onside")]
starts = lambda ko: {
    f"from_{y}": [int((ko.yardline_100 == y).sum()), round(float((100 - ko.ny[ko.yardline_100 == y]).mean()), 2)]
    for y in (35, 50)}
out = {
    "nfl": {
        "touchdowns": int(((nfl.touchdown == 1) & old).sum()),
        "other_teams_personal_foul_enforced": int((td.season < 2026).sum()),
        "2026_touchdowns_and_fouls": [int(((nfl.touchdown == 1) & ~old).sum()), int((td.season == 2026).sum())],
        "taken": picks,
        "two_point_tries_from_1_and_2": [good(two, "two_point_conv_result", y, "success") for y in (1, 2)],
        "extra_points_snapped_from_7_and_15": [good(xp, "extra_point_result", y, "good") for y in (7, 15)],
        "next_start_after_a_kickoff": starts(ko[ko.season < 2026]),
        "next_start_after_a_kickoff_2026": starts(ko[ko.season == 2026]),
    }
}
cfb = pd.concat([pd.read_parquet(f"{d}/cfb_{y}.parquet",
                                 columns=["game_id", "play_text", "yards_to_goal", "kickoff_play"])
                 for y in range(2021, 2026)], ignore_index=True)
t = cfb.play_text.fillna("")
foul = (t.str.contains(r"TD|TOUCHDOWN") & (cfb.kickoff_play != 1) & ~t.str.contains(r"nullified|NO PLAY")
        & t.str.contains(r"personal foul|roughing|unsportsmanlike|unnecessary|face ?mask|targeting", case=False))
from_ = cfb.yards_to_goal.where(cfb.kickoff_play == 1).groupby(cfb.game_id).bfill(limit=2).groupby(cfb.game_id).shift(-1)
out["college"] = {"next_kickoff_from_50": int((foul & (from_ == 50)).sum()),
                  "next_kickoff_from_35": int((foul & (from_ == 65)).sum())}
json.dump(out, open("td_fouls.json", "w"), indent=1)
print(json.dumps(out, indent=1))
