"""Real FBS and NFL: what a first and 10 gains and how far the next downs are.

python3 -I first_downs.py <folder> <out.json>
<folder> holds cfb_YEAR.parquet (cfbfastR's play-by-play, 2023-2025, FBS
against FBS) and nfl_YEAR.csv.gz (nflverse's, 2023-2025), regular seasons.
Gains are the book's: whole yards. First and 10s inside the 25 are left out.
"""
import glob
import json
import sys

import polars as pl

DIR, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2]
C = pl.col
BANDS = [("lost", -99, -1), ("0", 0, 0), ("1-2", 1, 2), ("3-5", 3, 5), ("6-9", 6, 9), ("10-19", 10, 19), ("20+", 20, 199)]
num = lambda c: C(c).cast(pl.String).replace({"TRUE": "1", "FALSE": "0", "true": "1", "false": "0"}).cast(pl.Float64, strict=False)


def college():
    d = pl.concat([pl.read_parquet(f) for f in sorted(glob.glob(DIR + "cfb_202[345].parquet"))], how="diagonal")
    d = d.filter((C("season_type") == "regular") & (C("home_team_division") == "fbs") & (C("away_team_division") == "fbs"))
    d = d.filter(~C("play_text").str.to_lowercase().str.contains("kneel|spike"))
    d = d.with_columns(num(c).alias(c) for c in ("down", "distance", "yards_to_goal", "yards_gained", "rush", "pass", "completion", "penalty_no_play"))
    d = d.filter(((C("rush") == 1) | (C("pass") == 1)) & (C("penalty_no_play").fill_null(0) == 0))
    return d.select("down", togo="distance", goal="yards_to_goal", y=C("yards_gained").fill_null(0), run=C("rush") == 1, inc=(C("pass") == 1) & (C("completion").fill_null(0) == 0) & (C("yards_gained").fill_null(0) == 0))


def pro():
    d = pl.concat([pl.read_csv(f, infer_schema_length=0, null_values=["NA"]).select("season_type", "play_type", "down", "ydstogo", "yardline_100", "yards_gained", "incomplete_pass", "rush_attempt") for f in sorted(glob.glob(DIR + "nfl_202[345].csv.gz"))])
    d = d.filter((C("season_type") == "REG") & C("play_type").is_in(["run", "pass"]))
    d = d.with_columns(num(c).alias(c) for c in ("down", "ydstogo", "yardline_100", "yards_gained", "incomplete_pass", "rush_attempt"))
    return d.select("down", togo="ydstogo", goal="yardline_100", y=C("yards_gained").fill_null(0), run=C("play_type") == "run", inc=C("incomplete_pass") == 1)


def read(d):
    f = d.filter((C("down") == 1) & (C("togo") == 10) & (C("goal") > 25))
    r = f.filter(C("run"))["y"]
    down = lambda n: d.filter(C("down") == n)["togo"]
    return {
        "first_and_10": f.height, "runs": round(float(f["run"].mean()), 3), "run_mean": round(float(r.mean()), 2),
        "run_gains": {n: round(float(((r >= a) & (r <= b)).mean()), 4) for n, a, b in BANDS},
        "incomplete": round(float(f["inc"].mean()), 3),
        "second_and_10": round(float((down(2) == 10).mean()), 4), "third_and_10": round(float((down(3) == 10).mean()), 4),
        "third_and_7_plus": round(float((down(3) >= 7).mean()), 4),
    }


out = {"source": "cfbfastR play-by-play (FBS against FBS) and nflverse, regular seasons 2023-2025 (first_downs.py)", "fbs": read(college()), "nfl": read(pro())}
json.dump(out, open(OUT, "w"), indent=1)
print(json.dumps(out))
