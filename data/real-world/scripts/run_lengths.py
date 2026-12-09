"""Real run-length curves by level for match_check's SF9 read-out (run_lengths.json).

Backs' designed runs, 2024 regular season and bowls as each source keeps them,
no flag on the play, yards rounded to the yard as spots are. For each level:
the share of runs gaining k yards or more, yards a carry, and two conditionals
(20 or more of the runs that reach 10, 40 or more of those that reach 20).

- NFL: nflverse play-by-play 2024, regular season, `play_type` run, not a
  scramble, `penalty` 0, the carrier a RB in the players table (`position`).
- FBS and FCS: cfbfastR play-by-play 2024 (sportsdataverse-data release
  `cfbfastR_cfb_pbp`), `play_type` Rush or Rushing Touchdown, `position_rush`
  RB, no `penalty_flag`, both teams in the division. FCS lists the carrier's
  position on about 60% of its runs (FBS 94%); 2023 (80%) gives the same curve
  within half a point at every k, so the gap is in roster matching, not a lean.
- D2, D3, NAIA, junior college and high school: no free play-by-play with the
  carrier's position, so no real curve (the read-out says so).

Usage, from data/real-world: python3 -I scripts/run_lengths.py DIR
(downloads the three files into DIR when missing; writes run_lengths.json here)
"""
import json, os, subprocess, sys
import pandas as pd

KS = [1, 2, 3, 4, 5, 6, 8, 10, 12, 15, 20, 25, 30, 40]
D = sys.argv[1] if len(sys.argv) > 1 else "."
FILES = {
    "nfl.parquet": "https://github.com/nflverse/nflverse-data/releases/download/pbp/play_by_play_2024.parquet",
    "players.parquet": "https://github.com/nflverse/nflverse-data/releases/download/players/players.parquet",
    "cfb.parquet": "https://github.com/sportsdataverse/sportsdataverse-data/releases/download/cfbfastR_cfb_pbp/play_by_play_2024.parquet",
}
for f, u in FILES.items():
    p = os.path.join(D, f)
    if not os.path.exists(p):
        subprocess.run(["curl", "-sL", "-o", p, u], check=True)


def curve(yards, n_note):
    y = yards.round()
    g = lambda k: int((y >= k).sum())
    return {
        "runs": int(len(y)),
        "ypc": round(float(yards.mean()), 3),
        "ge": [round(float((y >= k).mean()), 4) for k in KS],
        "ge20_of_ge10": round(g(20) / g(10), 3),
        "ge40_of_ge20": round(g(40) / g(20), 3),
        "source": n_note,
    }


out = {"k": KS}
p = pd.read_parquet(os.path.join(D, "nfl.parquet"),
                    columns=["play_type", "rusher_player_id", "qb_scramble", "penalty", "season_type", "yards_gained"])
pl = pd.read_parquet(os.path.join(D, "players.parquet"), columns=["gsis_id", "position"])
pos = dict(zip(pl.gsis_id, pl.position))
r = p[(p.play_type == "run") & (p.qb_scramble == 0) & (p.season_type == "REG") & (p.penalty == 0)]
r = r[r.rusher_player_id.map(pos) == "RB"]
out["nfl"] = curve(r.yards_gained, "nflverse 2024, regular season, backs' designed runs, no flag")

c = pd.read_parquet(os.path.join(D, "cfb.parquet"),
                    columns=["play_type", "yards_gained", "position_rush", "home_team_division", "away_team_division", "penalty_flag"])
c = c[c.play_type.isin(["Rush", "Rushing Touchdown"]) & (c.position_rush == "RB") & (c.penalty_flag != True)]
for d in ["fbs", "fcs"]:
    x = c[(c.home_team_division == d) & (c.away_team_division == d)]
    out[d] = curve(x.yards_gained, f"cfbfastR 2024, {d.upper()} against {d.upper()}, backs' runs, no flag")

json.dump(out, open("run_lengths.json", "w"), indent=1)
print(json.dumps(out, indent=1))
