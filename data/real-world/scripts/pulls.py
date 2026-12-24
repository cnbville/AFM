"""Who gets pulled during a game: `data/real-world/pulls.json`.

Usage: pulls.py <folder> > pulls.json
The folder holds, for the NFL 2021-2025 (pbp and inj from 2009) from nflverse-data's releases,
pbp_<year>.parquet, inj_<year>.csv (injuries) and snaps_<year>.csv (snap
counts), and for FBS 2022-2024 from cfbfastR-data, cfb_<year>.parquet.
Run it from an empty folder with `python3 -I`; it needs pandas and pyarrow.

- A quarterback gives way: the man who took the first dropback has his last
  one and a teammate takes three or more after it. He was healthy when
  neither of his next two injury reports name him and no play says he was
  injured; the game was live when his team's win chance stood between 2% and
  98%; week 18 is left out, when playoff teams rest starters. College has no
  injury report: a man who threw again in his team's next game wasn't hurt,
  a lower bound.
- Who starts the next game after it (`next_start`): the first passer of his
  team's next game that season, playoffs included, a third man's starts
  counted apart. NFL 2009-2025, the old man with five or more dropbacks.
  FBS: an old man who threw a pass again that season and whose day had been
  poor (expected points below 0); one hurt for a game or two is still in
  it, so its share is a little high. By the old man's starts that season
  before the game; and the weeks after the new man got the job, healthy and
  not pulled himself, by who starts next.
- A lead back's first fumble on or after a carry: quarters 1-3 within 16
  points, 45% or more of the backs' carries before it (four or more), four
  or more carries by backs on later drives.
- A starter loses his place: 88% or more of the snaps in his last three
  games, then 15% to 70% of them in a game decided by 16 or less, not hurt
  and back within two weeks. An upper bound: it holds men who left for other
  reasons.
"""

import json
import sys

import numpy as np
import pandas as pd

ROOT = sys.argv[1]
NFL = range(2021, 2026)
FBS = range(2022, 2025)
NEXT = range(2009, 2026)


def quarterbacks():
    games = two = 0
    rows = []
    for y in NFL:
        d = pd.read_parquet(
            f"{ROOT}/pbp_{y}.parquet",
            columns=["game_id", "week", "season_type", "posteam", "play_id", "qtr", "qb_dropback", "passer_player_id",
                     "passer_player_name", "rusher_player_id", "rusher_player_name", "epa", "wp", "desc",
                     "score_differential", "interception", "fumble_lost"])
        d = d[d.season_type == "REG"].sort_values(["game_id", "play_id"])
        hurt = {g: " ".join(x.desc[x.desc.str.contains("was injured", na=False)]) for g, x in d.groupby("game_id")}
        inj = pd.read_csv(f"{ROOT}/inj_{y}.csv", low_memory=False)
        listed = {(i, w) for i, w in zip(inj.gsis_id, inj.week)}
        p = d[d.qb_dropback == 1].copy()
        p["qb"] = p.passer_player_id.fillna(p.rusher_player_id)
        p["name"] = p.passer_player_name.fillna(p.rusher_player_name)
        p = p[p.qb.notna()]
        for (g, _), x in p.groupby(["game_id", "posteam"]):
            games += 1
            n = x.qb.value_counts()
            two += (n >= 5).sum() >= 2
            first = x.qb.iloc[0]
            before = x[x.qb == first]
            after = x[x.play_id > before.play_id.iloc[-1]]
            if len(after) == 0 or after.qb.value_counts().iloc[0] < 3:
                continue
            f = after.iloc[0]
            week = int(f.week)
            out = any((first, week + k) in listed for k in (1, 2)) or f"{before.name.iloc[0]} was injured" in hurt[g]
            if out or week >= 18 or not 0.02 < f.wp < 0.98:
                continue
            rows.append((len(before), before.epa.sum(), before.interception.sum() + before.fumble_lost.sum(),
                         f.score_differential, f.qtr))
    r = pd.DataFrame(rows, columns=["dropbacks", "epa", "turnovers", "margin", "quarter"])
    return {
        "team_games": games,
        "two_with_5_dropbacks": round(two / games, 4),
        "pulled": len(r),
        "pulled_a_team_game": round(len(r) / games, 4),
        "dropbacks": round(r.dropbacks.mean(), 1),
        "epa": round(r.epa.mean(), 1),
        "turnovers": round(float(r.turnovers.mean()), 1),
        "margin": round(r.margin.mean(), 1),
        "behind": round(float((r.margin < 0).mean()), 2),
        "by_quarter": [int((r.quarter == q).sum()) for q in (1, 2, 3, 4)],
    }


def college():
    games = two = live = threw_next = 0
    quarters = [0, 0, 0, 0]
    behind = 0
    for y in FBS:
        d = pd.read_parquet(f"{ROOT}/cfb_{y}.parquet",
                            columns=["game_id", "week", "season_type", "game_play_number", "period", "pos_team",
                                     "pos_score_diff_start", "pass", "passer_player_name", "home_team_division",
                                     "away_team_division", "wp_before"])
        d = d[(d.home_team_division == "fbs") & (d.away_team_division == "fbs")]
        p = d.sort_values(["game_id", "game_play_number"])
        p = p[(p["pass"] == 1) & p.passer_player_name.notna() & (p.passer_player_name != "")]
        threw, gave = {}, []
        for (_, t), x in p.groupby(["game_id", "pos_team"]):
            games += 1
            n = x.passer_player_name.value_counts()
            two += (n >= 5).sum() >= 2
            late = 0 if x.season_type.iloc[0] in ("regular", 2) else 100
            week = x.week.iloc[0] + late
            threw[(t, week)] = set(n.index)
            first = x.passer_player_name.iloc[0]
            last = x.game_play_number[x.passer_player_name == first].iloc[-1]
            after = x[x.game_play_number > last]
            if len(after) and after.passer_player_name.value_counts().iloc[0] >= 3:
                gave.append((t, week, first, after.iloc[0]))
        for t, week, first, f in gave:
            if not 0.02 < f.wp_before < 0.98:
                continue
            live += 1
            later = [w for (u, w) in threw if u == t and w > week]
            if later and first in threw[(t, min(later))]:
                threw_next += 1
                quarters[min(int(f.period), 4) - 1] += 1
                behind += f.pos_score_diff_start < 0
    return {
        "team_games": games,
        "two_with_5_passes": round(two / games, 4),
        "gave_way_live": round(live / games, 4),
        "gave_way_live_and_threw_next_game": round(threw_next / games, 4),
        "behind": round(behind / max(threw_next, 1), 2),
        "by_quarter": quarters,
    }


def shares(rows):
    """Who started next ("new", "old" or "third") by the old man's starts."""
    r = pd.DataFrame(rows, columns=["starts", "next"])
    out = {}
    for name, x in (("all", r), ("old_man_0_to_2_starts", r[r.starts <= 2]),
                    ("old_man_3_to_6", r[(r.starts > 2) & (r.starts <= 6)]), ("old_man_7_or_more", r[r.starts > 6])):
        n = {k: int((x.next == k).sum()) for k in ("new", "old", "third")}
        out[name] = {**n, "new_of_the_two": round(n["new"] / max(n["new"] + n["old"], 1), 2)}
    return out


def nfl_next():
    rows, held = [], {"new": 0, "old": 0, "third": 0}
    for y in NEXT:
        d = pd.read_parquet(
            f"{ROOT}/pbp_{y}.parquet",
            columns=["game_id", "week", "season_type", "posteam", "play_id", "qb_dropback", "passer_player_id",
                     "passer_player_name", "rusher_player_id", "rusher_player_name", "wp", "desc"]).sort_values("play_id")
        hurt = {g: " ".join(x.desc[x.desc.str.contains("was injured", na=False)]) for g, x in d.groupby("game_id")}
        inj = pd.read_csv(f"{ROOT}/inj_{y}.csv", low_memory=False)
        listed = {(i, w) for i, w in zip(inj.gsis_id, inj.week)}
        p = d[d.qb_dropback == 1].copy()
        p["qb"] = p.passer_player_id.fillna(p.rusher_player_id)
        p["name"] = p.passer_player_name.fillna(p.rusher_player_name)
        games = {k: x for k, x in p[p.qb.notna()].groupby(["posteam", "week"])}
        for (t, week), x in games.items():
            first = x.qb.iloc[0]
            before = x[x.qb == first]
            after = x[x.play_id > before.play_id.iloc[-1]]
            if x.season_type.iloc[0] != "REG" or len(before) < 5 or len(after) == 0:
                continue
            new = after.qb.value_counts().index[0]
            out = any((first, week + k) in listed for k in (1, 2))
            out = out or f"{before.name.iloc[0]} was injured" in hurt[x.game_id.iloc[0]]
            if (after.qb == new).sum() < 3 or out or week >= (18 if y >= 2021 else 17) or not 0.02 < after.wp.iloc[0] < 0.98:
                continue
            later = sorted(w for (u, w) in games if u == t and w > week)
            if not later:
                continue
            who = lambda w: {new: "new", first: "old"}.get(games[(t, w)].qb.iloc[0], "third")
            rows.append((sum(games[(t, w)].qb.iloc[0] == first for (u, w) in games if u == t and w < week), who(later[0])))
            for a, b in zip(later, later[1:]):
                g = games[(t, a)].qb
                if g.iloc[0] != new:
                    break
                if g.iloc[-1] == new and (new, a + 1) not in listed and (new, b) not in listed:
                    held[who(b)] += 1
    return {**shares(rows), "once_he_has_it_healthy_and_not_pulled": held}


def fbs_next():
    rows = []
    for y in FBS:
        p = pd.read_parquet(f"{ROOT}/cfb_{y}.parquet",
                            columns=["game_id", "week", "season_type", "game_play_number", "pos_team", "pass",
                                     "passer_player_name", "wp_before", "EPA"])
        p = p[(p["pass"] == 1) & p.passer_player_name.notna() & ~p.passer_player_name.isin(["", "TEAM"])]
        p = p.sort_values(["game_id", "game_play_number"]).rename(columns={"passer_player_name": "qb"})
        p["at"] = p.week + 100 * ~p.season_type.isin(["regular", 2])
        games = {k: x for k, x in p.groupby(["pos_team", "at"])}
        weeks = {}
        for t, w in games:
            weeks.setdefault(t, []).append(w)
        for (t, week), x in games.items():
            first = x.qb.iloc[0]
            before = x[x.qb == first]
            after = x[x.game_play_number > before.game_play_number.iloc[-1]]
            if len(weeks[t]) < 8 or len(before) < 5 or len(after) < 3 or before.EPA.sum() >= 0:
                continue
            new = after.qb.value_counts().index[0]
            later = sorted(w for w in weeks[t] if w > week)
            again = any((games[(t, w)].qb == first).any() for w in later)
            if (after.qb == new).sum() < 3 or not 0.02 < after.wp_before.iloc[0] < 0.98 or not again:
                continue
            starts = sum(games[(t, w)].qb.iloc[0] == first for w in weeks[t] if w < week)
            rows.append((starts, {new: "new", first: "old"}.get(games[(t, later[0])].qb.iloc[0], "third")))
    return shares(rows)


def backs():
    rows = []
    for y in NFL:
        d = pd.read_parquet(
            f"{ROOT}/pbp_{y}.parquet",
            columns=["game_id", "posteam", "play_id", "rusher_player_id", "passer_player_id", "fumbled_1_player_id",
                     "fumble_lost", "play_type", "qb_scramble", "qb_kneel", "score_differential", "qtr", "fixed_drive"]
        ).sort_values(["game_id", "play_id"])
        passers = set(d.passer_player_id.value_counts().loc[lambda s: s > 20].index)
        runs = d[(d.play_type == "run") & (d.qb_scramble != 1) & (d.qb_kneel != 1) & d.rusher_player_id.notna()]
        runs = dict(list(runs[~runs.rusher_player_id.isin(passers)].groupby(["game_id", "posteam"])))
        seen = set()
        for k in d[d.fumbled_1_player_id.notna() & (d.qtr <= 3) & (d.score_differential.abs() <= 16)].itertuples():
            x = runs.get((k.game_id, k.posteam))
            if x is None or (k.game_id, k.fumbled_1_player_id) in seen:
                continue
            before = x[x.play_id < k.play_id].rusher_player_id == k.fumbled_1_player_id
            if len(before) < 4 or before.mean() < 0.45:
                continue
            seen.add((k.game_id, k.fumbled_1_player_id))
            after = x[x.fixed_drive > k.fixed_drive]
            if len(after) < 4:
                continue
            nxt = after[after.fixed_drive == after.fixed_drive.min()].rusher_player_id == k.fumbled_1_player_id
            rest = after.rusher_player_id == k.fumbled_1_player_id
            rows.append((bool(k.fumble_lost), not rest.any(), not nxt.any()))
    r = pd.DataFrame(rows, columns=["lost", "never", "sat_next"])
    return {
        name: {
            "fumbles": int((r.lost == lost).sum()),
            "never_carries_again": round(float(r.never[r.lost == lost].mean()), 3),
            "no_carry_next_drive": round(float(r.sat_next[r.lost == lost].mean()), 3),
        }
        for name, lost in (("lost", True), ("recovered", False))
    }


GROUP = {"FS": "S", "SS": "S", "DB": "CB", "G": "OL", "T": "OL", "C": "OL", "ILB": "LB", "OLB": "LB", "MLB": "LB"}


def starters():
    rows = []
    for y in NFL:
        s = pd.read_csv(f"{ROOT}/snaps_{y}.csv")
        s = s[s.game_type == "REG"].sort_values("week")
        inj = pd.read_csv(f"{ROOT}/inj_{y}.csv", low_memory=False)
        listed = {(n, t, w) for n, t, w in zip(inj.full_name, inj.team, inj.week)}
        pbp = pd.read_parquet(f"{ROOT}/pbp_{y}.parquet", columns=["game_id", "total_home_score", "total_away_score", "desc"])
        games = {
            g: (abs(x.total_home_score.max() - x.total_away_score.max()), " ".join(x.desc.astype(str)))
            for g, x in pbp.groupby("game_id")
        }
        offense = s.position.isin(["QB", "RB", "WR", "TE", "T", "G", "C", "OL"])
        s = s.assign(pct=np.where(offense, s.offense_pct, s.defense_pct))
        for (n, t), x in s.groupby(["player", "team"]):
            pct, week, game = x.pct.values, x.week.values, x.game_id.values
            short = f"{n.split(' ')[0][0]}.{n.split(' ')[1]}"
            for i in range(3, len(pct)):
                if pct[i - 3:i].min() < 0.88 or week[i] >= 18 or game[i] not in games or games[game[i]][0] > 16:
                    continue
                hurt = any((n, t, week[i] + k) in listed for k in (1, 2)) or f"{short} was injured" in games[game[i]][1]
                gone = i + 1 == len(week) or week[i + 1] > week[i] + 2
                pos = x.position.iloc[0]
                rows.append((GROUP.get(pos, pos), 0.15 < pct[i] < 0.7 and not hurt and not gone))
    r = pd.DataFrame(rows, columns=["pos", "cut"])
    g = r.groupby("pos").cut.agg(["size", "mean"])
    return {
        pos: {"starts": int(g.loc[pos, "size"]), "cut": round(float(g.loc[pos, "mean"]), 4)}
        for pos in ("QB", "WR", "TE", "OL", "LB", "CB", "S")
    }


if __name__ == "__main__":
    print(json.dumps({"nfl_quarterback": quarterbacks(), "fbs_quarterback": college(),
                      "next_start": {"nfl": nfl_next(), "fbs": fbs_next()}, "nfl_lead_back_fumbles": backs(),
                      "nfl_full_time_starters": starters()}, indent=1))
