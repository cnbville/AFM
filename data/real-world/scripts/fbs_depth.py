"""How deep real FBS passers throw, beside the NFL's (the FBS passing lane,
2026-12-22): where the ball is caught and what comes after it, how often a
throw goes 20 or more yards by down, distance and field, and what a throw
gains by length.

Reads from DIR:
  cfb_YEAR.csv for 2022-2025: cfbfastR's play_by_play_YEAR.csv, renamed
    (https://github.com/sportsdataverse/cfbfastR-data);
  nfl_YEAR.csv.gz for 2023-2025: nflverse's play_by_play_YEAR.csv.gz, renamed
    (https://github.com/nflverse/nflverse-data/releases).
Regular-season games between two FBS teams, and the NFL's regular season.

No open file gives a college throw's air yards. Since 2025 many schools'
scorers write where a pass was caught ("caught at OSU34") and call a throw
"deep" when it goes 20 or more yards, so the depth comes from the 2025 text.
A yard line without its side is settled by the spot the play ended at.

Usage: python3 -I fbs_depth.py DIR > fbs_depth.json
Development checks only, never in-game tuning.
"""
import json
import re
import sys

import polars as pl

D = sys.argv[1]
BANDS = [(-20, 0), (0, 5), (5, 10), (10, 15), (15, 20), (20, 30), (30, 99)]
SITS = [(1, 7, 10), (2, 1, 3), (2, 4, 6), (2, 7, 10), (2, 11, 40), (3, 1, 3), (3, 4, 6), (3, 7, 10), (3, 11, 40)]
FIELD = [(21, 40), (41, 60), (61, 80), (81, 99)]
LONG = (10, 20, 30, 40, 50)
KEEP = [
    "season_type", "home_team_division", "away_team_division", "game_id", "pos_team", "down", "distance", "yards_to_goal",
    "yards_gained", "pass", "sack", "pass_attempt", "completion", "play_text",
]


def r(x, n=4):
    return round(float(x), n)


def college(year):
    d = pl.read_csv(f"{D}/cfb_{year}.csv", infer_schema_length=0, columns=KEEP, null_values=["NA", ""])
    d = d.filter(
        (pl.col("season_type") == "regular")
        & (pl.col("home_team_division") == "fbs")
        & (pl.col("away_team_division") == "fbs")
    )
    flag = {"TRUE": "1", "FALSE": "0"}
    num = [c for c in KEEP[5:-1]]
    return d.with_columns([pl.col(c).replace(flag).cast(pl.Float64, strict=False) for c in num])


def lengths(g, got):
    y = g.filter(got)["yards_gained"].fill_null(0)
    out = {"attempts": g.height, "completion": r(y.len() / g.height), "yards_per_attempt": r(y.sum() / g.height, 3)}
    out["yards_per_catch"] = r(y.mean(), 3)
    for t in LONG:
        out[f"gains_{t}_plus"] = r((y >= t).sum() / g.height)
    return out


def bands(c):
    out = {}
    for lo, hi in BANDS:
        g = c.filter((pl.col("air") > lo) & (pl.col("air") <= hi))
        key = "behind_or_at_line" if hi == 0 else f"{lo + 1}_plus" if hi == 99 else f"{lo + 1}_{hi}"
        out[key] = {"share_of_catches": r(g.height / c.height), "yards_after": r(g["yac"].mean(), 2)}
    return out


def deep_share(t):
    out = {"throws": t.height, "deep_share": r(t["deep"].mean())}
    out["deep_completion"] = r(t.filter("deep")["caught"].mean())
    out["short_completion"] = r(t.filter(~pl.col("deep"))["caught"].mean())
    for dn, lo, hi in SITS:
        g = t.filter((pl.col("down") == dn) & pl.col("distance").is_between(lo, hi))
        out[f"down_{dn}_and_{lo}_{hi}"] = r(g["deep"].mean())
    for lo, hi in FIELD:
        out[f"to_goal_{lo}_{hi}"] = r(t.filter(pl.col("yards_to_goal").is_between(lo, hi))["deep"].mean())
    return out


CAUGHT = re.compile(
    r"pass complete ?(?:quick|short|deep|screen)?,? ?(?:left|right|middle)? .*?caught at (?:the )?([A-Z&]+?)(\d\d)\b"
    r",? .*?for (?:(\d+) yards? ?(loss|gain)?|no gain|loss of (\d+))",
    re.I,
)
ENDED = re.compile(r"to the ([A-Z&]+?)(\d\d)\b")


def spots(d):
    """Each catch's air yards and yards after, where the text settles both."""
    out = []
    for x in d.filter(pl.col("play_text").str.contains("caught at")).iter_rows(named=True):
        m, e = CAUGHT.search(x["play_text"]), ENDED.search(x["play_text"])
        if not m or not e or x["yards_gained"] is None or x["yards_to_goal"] is None:
            continue
        ytg, gain, yd = x["yards_to_goal"], x["yards_gained"], int(m.group(2))
        said = -int(m.group(5)) if m.group(5) else int(m.group(3) or 0) * (-1 if (m.group(4) or "").lower() == "loss" else 1)
        if said != gain:
            continue  # a penalty's yards, or a row whose text is another play's
        end = ytg - gain
        theirs, ours = abs(int(e.group(2)) - end) < 1.5, abs(100 - int(e.group(2)) - end) < 1.5
        own, opp = ytg - (100 - yd), ytg - yd
        if theirs != ours:
            air = opp if theirs == (m.group(1) == e.group(1)) else own
        else:
            air = min((own, opp), key=lambda v: abs(v - 0.6 * gain))
        if -15 <= air <= gain + 25:
            out.append((air, gain - air))
    return pl.DataFrame(out, schema=["air", "yac"], orient="row")


ncaa = {y: college(y) for y in (2022, 2023, 2024, 2025)}
att = {y: d.filter((pl.col("pass") == 1) & (pl.col("sack") != 1) & (pl.col("pass_attempt") == 1)) for y, d in ncaa.items()}
book = pl.concat([att[y] for y in (2022, 2023, 2024)])

text = ncaa[2025].filter(
    (pl.col("pass") == 1) & pl.col("play_text").str.contains(r"pass (complete|incomplete),? ?(short|deep) (left|right|middle)")
)
text = text.with_columns(
    pl.col("play_text").str.contains(r"(complete|incomplete),? ?deep").alias("deep"),
    pl.col("play_text").str.contains("pass complete").alias("caught"),
)

pro = pl.concat(
    [
        pl.read_csv(
            f"{D}/nfl_{y}.csv.gz",
            infer_schema_length=0,
            null_values=["NA", ""],
            columns=[
                "season_type", "play_type", "pass_attempt", "sack", "complete_pass", "interception", "air_yards",
                "yards_after_catch", "yards_gained", "down", "ydstogo", "yardline_100", "receiver_player_id",
            ],
        )
        for y in (2023, 2024, 2025)
    ]
).filter((pl.col("season_type") == "REG") & (pl.col("play_type") == "pass") & (pl.col("sack") == "0"))
pro = pro.with_columns(
    [pl.col(c).cast(pl.Float64) for c in ("complete_pass", "interception", "air_yards", "yards_after_catch", "yards_gained", "down")]
    + [pl.col("ydstogo").cast(pl.Float64).alias("distance"), pl.col("yardline_100").cast(pl.Float64).alias("yards_to_goal")]
).with_columns((pl.col("air_yards") >= 20).alias("deep"), (pl.col("complete_pass") == 1).alias("caught"))
pro_air = pro.filter(pl.col("air_yards").is_not_null())
aimed = pro_air.filter(pl.col("receiver_player_id").is_not_null())
pro_caught = pro_air.filter("caught").with_columns(pl.col("air_yards").alias("air"), pl.col("yards_after_catch").alias("yac"))
by_band = {}
for lo, hi in BANDS:
    g = aimed.filter((pl.col("air_yards") > lo) & (pl.col("air_yards") <= hi))
    key = "behind_or_at_line" if hi == 0 else f"{lo + 1}_plus" if hi == 99 else f"{lo + 1}_{hi}"
    by_band[key] = {"share_of_throws": r(g.height / aimed.height), "completion": r(g["complete_pass"].mean())}

seen = spots(ncaa[2025])
print(
    json.dumps(
        {
            "source": "cfbfastR play-by-play 2022-2025 (FBS against FBS) and nflverse 2023-2025, regular seasons",
            "by": "scripts/fbs_depth.py",
            "note": "picks are left out of the deep shares on both sides: a college pick's text gives no depth",
            "fbs": {
                "attempts_2022_24": lengths(book, pl.col("completion") == 1),
                "first_and_10_2022_24": lengths(
                    book.filter((pl.col("down") == 1) & pl.col("distance").is_between(7, 10)), pl.col("completion") == 1
                ),
                "attempts_2025": lengths(att[2025], pl.col("completion") == 1),
                "deep_2025": deep_share(text),
                "caught_2025": {"catches": seen.height, "air": r(seen["air"].mean(), 2), "after": r(seen["yac"].mean(), 2)}
                | bands(seen),
            },
            "nfl": {
                "attempts_2023_25": lengths(pro, pl.col("complete_pass") == 1),
                "deep_2023_25": deep_share(pro_air.filter(pl.col("interception") == 0)),
                "caught_2023_25": {
                    "catches": pro_caught.height,
                    "air": r(pro_caught["air"].mean(), 2),
                    "after": r(pro_caught["yac"].mean(), 2),
                }
                | bands(pro_caught),
                "thrown_2023_25": by_band,
            },
        },
        indent=1,
    )
)
