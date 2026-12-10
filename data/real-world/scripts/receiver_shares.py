"""How a team's targets and receiving yards spread between its men, FBS and NFL (realism audit item 8).

Reads, saved in DIR:
  play_by_play_YEAR.parquet (sportsdataverse-data release cfbfastR_cfb_pbp: FBS play by play),
  cfb_team_info_YEAR.parquet (release cfb_team_info: which teams were FBS that year),
  pbp_YEAR.parquet (nflverse-data release pbp: NFL play by play),
  players.parquet (nflverse-data release players: each NFL man's position).
Seasons 2022-2024. A target is a pass with a named receiver (cfbfastR's `receiver_player_name` on a `target`
play; nflverse's `receiver_player_id`, two-point tries left out); NFL regular seasons only, FBS every game an
FBS team played (cfbfastR has no postseason flag on every row). Teams with under 150 such targets in a season
are left out (a handful of FBS teams with broken play by play).

For each team season the men are ranked by their targets (and separately by their receiving yards), and each
rank's share of the team's is averaged over teams: `targets_by_rank`, `yards_by_rank`, and the same among the
team's top five (`targets_top5`, `yards_top5`), the fair read for `match_check`, whose teams play the same
starters every game. `groups` are the shares of targets and yards by listed position (cfbfastR's
`position_target`; nflverse's players' position, FB counted with RB), `first` the position of each team's most
targeted man, and `top_share` the top man's share of targets and yards at the 10th, 50th and 90th percentiles.

Usage: python3 receiver_shares.py DIR > receiver_shares.json
Development checks only, never in-game tuning.
"""
import json, sys
import numpy as np
import pandas as pd

D = sys.argv[1]
YEARS = (2022, 2023, 2024)


def r(x, n=1):
    return round(float(x), n)


def summary(seasons, source):
    """seasons: a list of (targets, yards, kinds) per team season, each a pandas Series by man (kinds: his group)."""
    tr, yr, t5, y5 = np.zeros(5), np.zeros(5), np.zeros(5), np.zeros(5)
    groups = {"targets": {"WR": 0.0, "TE": 0.0, "RB": 0.0}, "yards": {"WR": 0.0, "TE": 0.0, "RB": 0.0}}
    first, tops_t, tops_y = {}, [], []
    for tg, yd, kind in seasons:
        tg = tg.sort_values(ascending=False)
        yd = yd.sort_values(ascending=False)
        for k in range(5):
            tr[k] += tg.iloc[k] / tg.sum() if len(tg) > k else 0.0
            yr[k] += yd.iloc[k] / yd.sum() if len(yd) > k else 0.0
            t5[k] += tg.iloc[k] / tg.iloc[:5].sum() if len(tg) > k else 0.0
            y5[k] += yd.iloc[k] / yd.iloc[:5].sum() if len(yd) > k else 0.0
        for g in groups["targets"]:
            groups["targets"][g] += tg[kind.reindex(tg.index) == g].sum() / tg.sum()
            groups["yards"][g] += yd[kind.reindex(yd.index) == g].sum() / yd.sum()
        f = kind.get(tg.index[0], "other")
        first[f] = first.get(f, 0) + 1
        tops_t.append(tg.iloc[0] / tg.sum())
        tops_y.append(yd.iloc[0] / yd.sum())
    n = len(seasons)
    pct = lambda v: {f"p{p}": r(100 * np.percentile(v, p)) for p in (10, 50, 90)}
    return {
        "source": source,
        "team_seasons": n,
        "targets_by_rank": [r(100 * x / n) for x in tr],
        "yards_by_rank": [r(100 * x / n) for x in yr],
        "targets_top5": [r(100 * x / n) for x in t5],
        "yards_top5": [r(100 * x / n) for x in y5],
        "groups": {k: {g: r(100 * x / n) for g, x in v.items()} for k, v in groups.items()},
        "first": {g: r(100 * c / n) for g, c in sorted(first.items(), key=lambda x: -x[1])},
        "top_share": {"targets": pct(tops_t), "yards": pct(tops_y)},
    }


def fbs():
    seasons = []
    for y in YEARS:
        p = pd.read_parquet(f"{D}/play_by_play_{y}.parquet",
                            columns=["pos_team", "target", "receiver_player_name", "position_target", "yds_receiving"])
        ti = pd.read_parquet(f"{D}/cfb_team_info_{y}.parquet", columns=["school", "classification"])
        teams = set(ti[ti.classification == "fbs"].school)
        p = p[(p.target == 1) & p.pos_team.isin(teams) & p.receiver_player_name.notna()]
        p["yds_receiving"] = pd.to_numeric(p.yds_receiving, errors="coerce").fillna(0.0)
        for _, t in p.groupby("pos_team"):
            if len(t) < 150:
                continue
            kind = t.groupby("receiver_player_name").position_target.agg(lambda s: s.mode().iat[0] if len(s.mode()) else "other")
            kind = kind.replace({"FB": "RB"})
            seasons.append((t.receiver_player_name.value_counts(), t.groupby("receiver_player_name").yds_receiving.sum(), kind))
    return summary(seasons, "cfbfastR play by play (sportsdataverse-data), FBS teams 2022-2024")


def nfl():
    pl = pd.read_parquet(f"{D}/players.parquet", columns=["gsis_id", "position"])
    pos = dict(zip(pl.gsis_id, pl.position.replace({"FB": "RB"})))
    seasons = []
    for y in YEARS:
        p = pd.read_parquet(f"{D}/pbp_{y}.parquet",
                            columns=["posteam", "receiver_player_id", "season_type", "receiving_yards", "two_point_attempt"])
        p = p[(p.season_type == "REG") & p.receiver_player_id.notna() & (p.two_point_attempt != 1)]
        p["receiving_yards"] = p.receiving_yards.fillna(0.0)
        for _, t in p.groupby("posteam"):
            men = t.receiver_player_id.unique()
            kind = pd.Series({m: pos.get(m, "other") for m in men})
            seasons.append((t.receiver_player_id.value_counts(), t.groupby("receiver_player_id").receiving_yards.sum(), kind))
    return summary(seasons, "nflverse play by play and players, NFL regular seasons 2022-2024")


print(json.dumps({"about": "How a team's targets and receiving yards spread between its men (realism audit item 8); "
                  "shares in percent, averaged over team seasons. Made by scripts/receiver_shares.py.",
                  "fbs": fbs(), "nfl": nfl()}, indent=1))
