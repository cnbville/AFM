"""Screen passes in the real NFL, written to ../screens.json.

nflverse play-by-play joined to FTN's charting (screens, play fakes, run-pass
options, drops) and to its participation file (time to throw, man or zone),
regular seasons 2022-25:
https://github.com/nflverse/nflverse-data/releases (tags pbp, ftn_charting,
pbp_participation, players). Every dropback but spikes. FTN's screens
(`is_screen_pass`) are throws behind the line with blockers out in front, to a
back, a tight end or a receiver.

Usage: python3 -I screens.py <folder with the parquet files>
"""

import json
import sys
from pathlib import Path

import pandas as pd

YEARS = range(2022, 2026)
COLS = [
    "game_id", "play_id", "season_type", "qb_dropback", "qb_spike", "epa", "down", "ydstogo",
    "yards_gained", "complete_pass", "air_yards", "receiver_player_id", "sack", "qb_hit",
    "interception", "yardline_100", "half_seconds_remaining",
]
SITUATIONS = [
    ("first down", lambda d: d.down == 1),
    ("second, 1 to 3", lambda d: (d.down == 2) & (d.ydstogo <= 3)),
    ("second, 4 to 7", lambda d: (d.down == 2) & d.ydstogo.between(4, 7)),
    ("second, 8 to 11", lambda d: (d.down == 2) & d.ydstogo.between(8, 11)),
    ("second, 12 or more", lambda d: (d.down == 2) & (d.ydstogo >= 12)),
    ("third and fourth, 1 to 3", lambda d: (d.down >= 3) & (d.ydstogo <= 3)),
    ("third and fourth, 4 to 7", lambda d: (d.down >= 3) & d.ydstogo.between(4, 7)),
    ("third and fourth, 8 to 11", lambda d: (d.down >= 3) & d.ydstogo.between(8, 11)),
    ("third and fourth, 12 or more", lambda d: (d.down >= 3) & (d.ydstogo >= 12)),
    ("inside the 5", lambda d: d.yardline_100 <= 5),
    ("the 6 to the 10", lambda d: d.yardline_100.between(6, 10)),
    ("the 11 to the 20", lambda d: d.yardline_100.between(11, 20)),
    ("last two minutes of a half", lambda d: d.half_seconds_remaining <= 120),
]


def load(folder: Path) -> pd.DataFrame:
    out = []
    for y in YEARS:
        p = pd.read_parquet(folder / f"play_by_play_{y}.parquet", columns=COLS)
        f = pd.read_parquet(folder / f"ftn_charting_{y}.parquet")
        f = f.rename(columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
        f = f[["game_id", "play_id", "is_rpo", "is_play_action", "is_screen_pass", "is_drop"]]
        q = pd.read_parquet(folder / f"pbp_participation_{y}.parquet")
        q = q.rename(columns={"nflverse_game_id": "game_id"})
        q = q[["game_id", "play_id", "time_to_throw", "defense_man_zone_type"]]
        out.append(p.merge(f, on=["game_id", "play_id"]).merge(q, on=["game_id", "play_id"], how="left"))
    d = pd.concat(out, ignore_index=True)
    d = d[(d.season_type == "REG") & (d.qb_dropback == 1) & (d.qb_spike != 1)]
    who = pd.read_parquet(folder / "players.parquet")[["gsis_id", "position"]]
    d = d.merge(who, left_on="receiver_player_id", right_on="gsis_id", how="left")
    d["to"] = d.position.replace({"FB": "RB", "HB": "RB"})
    d["off"] = "straight"
    d.loc[d.is_play_action == True, "off"] = "play fake"  # noqa: E712
    d.loc[d.is_rpo == True, "off"] = "run-pass option"  # noqa: E712
    return d


def line(g: pd.DataFrame, dropbacks: int) -> dict:
    caught = g[g.complete_pass == 1].yards_gained
    return {
        "plays": len(g),
        "per_100_dropbacks": round(100 * len(g) / dropbacks, 2),
        "epa": round(g.epa.mean(), 3),
        "epa_se": round(g.epa.std() / len(g) ** 0.5, 3),
        "yards": round(g.yards_gained.mean(), 2),
        "completion": round(g.complete_pass.mean(), 3),
        "interceptions": round(g.interception.mean(), 4),
        "sacks": round(g.sack.mean(), 4),
        "hit": round(g.qb_hit.mean(), 3),
        "drops": round((g.is_drop == True).mean(), 3),  # noqa: E712
        "air_yards": round(g.air_yards.mean(), 2),
        "time_to_throw": round(g.time_to_throw.mean(), 2),
        "catches_for_nothing_or_less": round((caught <= 0).mean(), 3),
        "catches_of_10": round((caught >= 10).mean(), 3),
        "catches_of_20": round((caught >= 20).mean(), 3),
    }


def main() -> None:
    d = load(Path(sys.argv[1]))
    s = d[d.is_screen_pass == True]  # noqa: E712
    n = len(d)
    rest = d[d.is_screen_pass != True]  # noqa: E712
    own = d[d.off != "run-pass option"]
    thrown = d[d.to.isin(["WR", "TE", "RB"])]
    out = {
        "source": "nflverse play-by-play, FTN charting and participation, NFL regular seasons 2022-25",
        "dropbacks": n,
        "all": line(s, n),
        "to": {
            f"{to}, {off}": line(s[(s.to == to) & (s.off == off)], n)
            for to in ("RB", "TE", "WR")
            for off in ("straight", "play fake", "run-pass option")
            if ((s.to == to) & (s.off == off)).sum() >= 50
        },
        "man": {to: line(s[(s.to == to) & (s.defense_man_zone_type == "MAN_COVERAGE")], n) for to in ("RB", "TE", "WR")},
        "zone": {to: line(s[(s.to == to) & (s.defense_man_zone_type == "ZONE_COVERAGE")], n) for to in ("RB", "TE", "WR")},
        "share_of_dropbacks_without_options": {
            name: {"dropbacks": int(at(own).sum()), "screens": round(100 * (own[at(own)].is_screen_pass == True).mean(), 1)}  # noqa: E712
            for name, at in SITUATIONS
        },
        "other_dropbacks": {
            "epa": round(rest.epa.mean(), 3),
            "sacks": round(rest.sack.mean(), 4),
            "interceptions": round(rest.interception.mean(), 4),
            "completion": round(rest.complete_pass.mean(), 3),
            "air_yards": round(rest.air_yards.mean(), 2),
        },
        "targets": {k: round(v, 3) for k, v in thrown.to.value_counts(normalize=True).items()},
    }
    path = Path(__file__).resolve().parent.parent / "screens.json"
    path.write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
