"""Run-pass options in the real NFL, written to ../rpo.json.

nflverse play-by-play joined to FTN's charting and to its participation
file (routes, time to throw), regular seasons 2022-25:
https://github.com/nflverse/nflverse-data/releases (tags pbp, ftn_charting,
pbp_participation). FTN marks a play an RPO (`is_rpo`) whether it was thrown
or handed off. Plays with a down, runs and dropbacks only, no penalties
that wiped the play out.

Usage: python3 -I rpo_real.py <folder with the parquet files>
"""

import json
import sys
from pathlib import Path

import pandas as pd

YEARS = range(2022, 2026)
COLS = [
    "game_id", "play_id", "season", "season_type", "play_type", "down", "ydstogo", "qb_dropback", "pass_attempt",
    "complete_pass", "sack", "interception", "epa", "success", "yards_gained", "air_yards",
    "yards_after_catch", "qb_scramble", "yardline_100",
]


def load(folder: Path) -> pd.DataFrame:
    out = []
    for y in YEARS:
        p = pd.read_parquet(folder / f"play_by_play_{y}.parquet", columns=COLS)
        f = pd.read_parquet(folder / f"ftn_charting_{y}.parquet")
        f = f.rename(columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
        f = f[["game_id", "play_id", "is_rpo", "is_screen_pass", "is_qb_sneak"]]
        q = pd.read_parquet(folder / f"pbp_participation_{y}.parquet").rename(columns={"nflverse_game_id": "game_id"})
        q = q[["game_id", "play_id", "route", "time_to_throw"]]
        out.append(p.merge(f, on=["game_id", "play_id"]).merge(q, on=["game_id", "play_id"], how="left"))
    d = pd.concat(out)
    return d[(d.season_type == "REG") & d.play_type.isin(["pass", "run"]) & d["down"].notna()]


def line(x: pd.DataFrame) -> dict:
    r = {
        "plays": len(x),
        "epa": x.epa.mean(),
        "epa_se": x.epa.std() / len(x) ** 0.5,
        "success": x.success.mean(),
        "yards": x.yards_gained.mean(),
    }
    a = x[(x.pass_attempt == 1) & (x["sack"] == 0)]
    if len(a):
        c = a[a.complete_pass == 1]
        r |= {
            "sacks": x["sack"].mean(),
            "scrambles": x.qb_scramble.mean(),
            "completion": a.complete_pass.mean(),
            "interceptions": a.interception.mean(),
            "air_yards": a.air_yards.mean(),
            "yac": c.yards_after_catch.mean(),
            "yards_an_attempt": a.yards_gained.mean(),
            "gains_20": (a.yards_gained >= 20).mean(),
            "touchdowns": (a.yards_gained >= a.yardline_100).mean(),
            "time_to_throw": a.time_to_throw.mean(),
        }
    return {k: v if isinstance(v, int) else round(float(v), 4) for k, v in r.items()}


def by_down(d: pd.DataFrame) -> dict:
    """RPOs a play by down and distance, thrown and handed off alike."""
    cuts = {
        "first": d["down"] == 1,
        "second, 10 or less": (d["down"] == 2) & (d.ydstogo <= 10),
        "second, 11 or more": (d["down"] == 2) & (d.ydstogo > 10),
        "third, 3 to 6": (d["down"] == 3) & d.ydstogo.between(3, 6),
        "third, 7 or more": (d["down"] == 3) & (d.ydstogo >= 7),
        "fourth, 3 or more": (d["down"] == 4) & (d.ydstogo >= 3),
        "third and fourth, 2 or less": (d["down"] >= 3) & (d.ydstogo <= 2),
    }
    return {k: {"plays": int(c.sum()), "rpos": round(float((d[c].is_rpo == True).mean()), 4)} for k, c in cuts.items()}  # noqa: E712


def main() -> None:
    d = load(Path(sys.argv[1]))
    rpo = d[d.is_rpo == True]  # noqa: E712
    thrown = rpo[rpo.qb_dropback == 1]
    att = thrown[(thrown.pass_attempt == 1) & (thrown["sack"] == 0)]
    bands = {}
    edges = [(-99, 0), (0, 4), (4, 8), (8, 12), (12, 18), (18, 99)]
    for lo, hi in edges:
        x = att[(att.air_yards > lo) & (att.air_yards <= hi)]
        bands[f"{lo}..{hi}"] = {"share": round(len(x) / len(att), 4)} | line(x)
    named = att[att.route.fillna("") != ""]
    out = {
        "source": "nflverse play-by-play, FTN charting and participation, NFL regular seasons 2022-25",
        "share_of_plays": round(len(rpo) / len(d), 4),
        "share_of_plays_by_season": {int(k): round(float(v), 4) for k, v in d.groupby("season").is_rpo.mean().items()},
        "share_by_down": by_down(d),
        "thrown_share": round(len(thrown) / len(rpo), 4),
        "thrown": line(thrown),
        "thrown_screens": line(thrown[thrown.is_screen_pass == True]),  # noqa: E712
        "thrown_not_screens": line(thrown[thrown.is_screen_pass == False]),  # noqa: E712
        "handed_off": line(rpo[rpo.qb_dropback == 0]),
        "other_runs": line(d[(d.qb_dropback == 0) & (d.is_rpo == False) & (d.is_qb_sneak == False)]),  # noqa: E712
        "every_dropback": line(d[d.qb_dropback == 1]),
        "thrown_by_air_yards": bands,
        "routes": {k: round(v, 4) for k, v in named.route.value_counts(normalize=True).items()},
    }
    path = Path(__file__).resolve().parent.parent / "rpo.json"
    path.write_text(json.dumps(out, indent=1) + "\n")


main()
