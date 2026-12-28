"""The real NFL behind the engine's baseline, season by season.

Reads nflverse play-by-play (https://github.com/nflverse/nflverse-data,
release "pbp", files play_by_play_YEAR.parquet) for the regular seasons given
and writes `match_check`'s headline rows as it counts them: a team game's
points, passes, runs, turnovers and drives. Each number comes with every
season's own, so a reader sees how far real seasons sit from each other
(`tools/engine-baseline/baseline.py` sets the test leagues beside it).

A red zone trip is a drive with a scrimmage snap at or inside the 20. The try
after a touchdown is snapped at the 15 (the 2 for two) and is no such snap:
`engine_targets.json` counted it, so its 3.98 trips a game were every long
touchdown's too.

Usage: python3 -I nfl_baseline.py DIR 2021 2022 2023 2024 2025 > nfl_baseline.json
"""

import json
import sys

import pandas as pd

COLS = """game_id season season_type posteam home_team away_team home_score away_score play_type down ydstogo
yardline_100 qb_dropback pass_attempt complete_pass interception sack yards_gained passing_yards rushing_yards
yards_after_catch qb_kneel qb_spike qb_scramble fumble_lost third_down_converted fourth_down_converted
pass_touchdown rush_touchdown air_yards fixed_drive fixed_drive_result penalty penalty_yards penalty_team
field_goal_result punt_attempt two_point_attempt""".split()


def season(folder, year):
    p = pd.read_parquet(f"{folder}/play_by_play_{year}.parquet", columns=COLS)
    p = p[p.season_type == "REG"]
    games = p.drop_duplicates("game_id")
    n = 2 * len(games)
    points = pd.concat([games.home_score, games.away_score])
    margin = (games.home_score - games.away_score).abs()
    p = p[p.posteam.notna() & (p.posteam != "")]
    snaps = p[p.play_type.isin(["run", "pass"]) & (p.two_point_attempt != 1)]
    drop = snaps[(snaps.play_type == "pass")]
    att = drop[(drop.sack != 1) & (drop.pass_attempt == 1)]
    # nflverse writes a scramble as a run.
    runs = snaps[(snaps.play_type == "run") & (snaps.qb_kneel != 1)]
    made = att[att.complete_pass == 1]
    sacks = drop[drop.sack == 1]
    third, fourth = snaps[snaps.down == 3], snaps[snaps.down == 4]
    ball = p[p.play_type.isin(["run", "pass", "punt", "field_goal", "qb_kneel", "qb_spike"]) & (p.two_point_attempt != 1)]
    drives = ball.groupby(["game_id", "posteam", "fixed_drive"]).agg(
        near=("yardline_100", "min"), start=("yardline_100", "first"), end=("fixed_drive_result", "first")
    )
    red = drives[drives.near <= 20]
    flags = p[(p.penalty == 1) & p.penalty_team.notna()]
    fg = p[p.play_type == "field_goal"]
    yac = made.yards_after_catch.dropna()
    y = runs.rushing_yards.fillna(0)
    scr = runs.qb_scramble == 1
    air = att[att.air_yards.notna()].air_yards
    def share(s):
        return float(s.mean())
    return {
        "points": points.mean(),
        "points sd": points.std(ddof=0),
        "games decided by <= 8": share(margin <= 8),
        "plays": len(snaps) / n,
        "pass attempts": len(att) / n,
        "completion %": len(made) / len(att),
        "yards per attempt": att.passing_yards.fillna(0).sum() / len(att),
        "pass yards (net)": (att.passing_yards.fillna(0).sum() + sacks.yards_gained.sum()) / n,
        "YAC per completion": yac.mean(),
        "air yards per att": air.mean(),
        "air 20+ share": share(air >= 20),
        "interceptions": att.interception.sum() / n,
        "int rate": att.interception.sum() / len(att),
        "sacks": len(sacks) / n,
        "sack rate": len(sacks) / (len(att) + len(sacks) + scr.sum()),
        "scrambles": scr.sum() / n,
        "carries": len(runs) / n,
        "rush yards": y.sum() / n,
        "yards per carry": y.mean(),
        "run<=0": share(y[~scr] <= 0),
        "run1-3": share((y[~scr] >= 1) & (y[~scr] <= 3)),
        "run4-6": share((y[~scr] >= 4) & (y[~scr] <= 6)),
        "run7-9": share((y[~scr] >= 7) & (y[~scr] <= 9)),
        "run10-19": share((y[~scr] >= 10) & (y[~scr] <= 19)),
        "run20-39": share((y[~scr] >= 20) & (y[~scr] <= 39)),
        "run40+": share(y[~scr] >= 40),
        "pass TD": att.pass_touchdown.sum() / n,
        "rush TD": runs.rush_touchdown.sum() / n,
        "fumbles lost": snaps.fumble_lost.sum() / n,
        "penalties": len(flags) / n,
        "penalty yards": flags.penalty_yards.sum() / n,
        "third down conv": share(third.third_down_converted == 1),
        "fourth down tries": len(fourth) / n,
        "fourth down conv": share(fourth.fourth_down_converted == 1),
        "punts": (p.play_type == "punt").sum() / n,
        "FG attempts": len(fg) / n,
        "drives": len(drives) / n,
        "drive start (to goal)": drives.start.mean(),
        "points per drive": points.sum() / len(drives),
        "red zone trips": len(red) / n,
        "red zone TD rate": share(red.end == "Touchdown"),
    }


def main():
    folder, years = sys.argv[1], sys.argv[2:]
    by = {y: season(folder, y) for y in years}
    keys = list(by[years[0]])
    print(
        json.dumps(
            {
                "source": "nflverse play-by-play, regular seasons " + ", ".join(years),
                "note": "A team game's numbers and rates as match_check counts them; mean is over the seasons.",
                "mean": {k: round(sum(float(by[y][k]) for y in years) / len(years), 4) for k in keys},
                "by_season": {k: [round(float(by[y][k]), 4) for y in years] for k in keys},
            },
            indent=1,
        )
    )


if __name__ == "__main__":
    main()
