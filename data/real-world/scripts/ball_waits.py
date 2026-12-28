#!/usr/bin/env python3
"""How long real NFL skill players wait for a ball, and whether a man who has
waited gets one sooner.

    python3 -I ball_waits.py DIR [out.json]

DIR holds nflverse-data releases, 2021-2024: `pbp_YEAR.parquet`,
`part_YEAR.parquet` (participation) and `roster_YEAR.csv`. Writes
data/real-world/ball_waits.json.

A wait is counted in balls: the passes he has been on the field for since his
last ball (a back: the plays), times the balls he gets for each of them in his
other games. Regular season; spikes and two-point tries are left out. A man's
place is his rank in his team's snaps that season. Development checks only,
never in-game tuning.
"""
import json
import sys

import pandas as pd

YEARS = range(2021, 2025)


def rows(d):
    """One row a play for every receiver, tight end and back on the field."""
    keep = "game_id play_id season_type posteam down epa qb_dropback qb_spike play_type receiver_player_id rusher_player_id two_point_attempt".split()
    out = []
    for y in YEARS:
        p = pd.read_parquet(f"{d}/pbp_{y}.parquet", columns=keep)
        q = pd.read_parquet(f"{d}/part_{y}.parquet", columns=["nflverse_game_id", "play_id", "offense_players"])
        q = q.rename(columns={"nflverse_game_id": "game_id"}).astype({"play_id": float})
        x = p[p.season_type == "REG"].merge(q, on=["game_id", "play_id"])
        x = x[(x.qb_spike != 1) & x.down.notna() & x.epa.notna() & (x.two_point_attempt != 1) & x.play_type.isin(["pass", "run"])]
        ro = pd.read_csv(f"{d}/roster_{y}.csv", usecols=["gsis_id", "position"])
        pos = dict(zip(ro.gsis_id, ro.position))
        for (g, t), z in x.sort_values(["game_id", "play_id"]).groupby(["game_id", "posteam"], sort=False):
            since = {}
            for r in z.itertuples():
                for i in str(r.offense_players).split(";"):
                    if pos.get(i) not in ("WR", "TE", "RB"):
                        continue
                    passes, plays = since.get(i, (0, 0))
                    drop, tgt = int(r.qb_dropback == 1), int(r.receiver_player_id == i)
                    ball = tgt or r.rusher_player_id == i
                    out.append((f"{y}{t}", g, i, pos[i], drop, tgt, int(ball), passes, plays, r.epa))
                    since[i] = (0, 0) if ball else (passes + drop, plays + 1)
    return pd.DataFrame(out, columns="team game id pos drop tgt ball passes plays epa".split())


def waits(r, chance, got, since):
    """The men with a real role, with their usual rate outside this game."""
    x = r[r[chance] == 1] if chance else r
    k = ["team", "pos", "id"]
    game = x.groupby(k + ["game"])[got].agg(["sum", "size"]).reset_index()
    man = game.groupby(k).agg(balls=("sum", "sum"), n=("size", "sum"), games=("size", "size")).reset_index()
    man["place"] = man.groupby(["team", "pos"]).n.rank(ascending=False, method="first")
    x = x.merge(game, on=k + ["game"]).merge(man, on=k)
    x["share"] = (x.balls - x["sum"] + 0.13 * 40) / (x.n - x["size"] + 40)
    x["wait"] = x[since] * x.share
    return x, man


def main():
    r = rows(sys.argv[1])
    out = {"seasons": "2021-2024", "source": "nflverse play by play and participation", "per_chance": {}, "waiting": {}, "after_a_wait": {}}
    passes, man = waits(r, "drop", "tgt", "passes")
    plays, backs = waits(r, None, "ball", "plays")
    for pos, m in (("WR", man), ("TE", man), ("RB", backs)):
        g = m[(m.pos == pos) & (m.place <= (3 if pos != "WR" else 4))].groupby("place")
        out["per_chance"][pos] = [round(v, 3) for v in (g.balls.sum() / g.n.sum())]
    groups = {
        "first receivers": passes[(passes.pos == "WR") & (passes.place == 1)],
        "receivers": passes[passes.pos == "WR"],
        "first tight ends": passes[(passes.pos == "TE") & (passes.place == 1)],
        "first backs": plays[(plays.pos == "RB") & (plays.place == 1)],
    }
    for name, x in groups.items():
        x = x[(x.games >= 8) & (x.share >= 0.12)]
        out["waiting"][name] = {str(k): round(100 * (x.wait > k).mean(), 1) for k in (1, 1.5, 2, 3, 4)}
        if name == "first backs":
            continue
        cut = pd.cut(x.wait, [-1, 1, 2, 3, 4, 99], labels=["0-1", "1-2", "2-3", "3-4", "4+"])
        got = {}
        for k, z in x.groupby(cut, observed=True):
            rate, his = z.tgt.mean(), z[z.tgt == 1].epa
            got[k] = {
                "passes": len(z),
                "over_his_usual": round(rate / z.share.mean(), 2),
                "error": round((rate * (1 - rate) / len(z)) ** 0.5 / z.share.mean(), 2),
                "epa_a_throw_to_him": round(his.mean(), 2),
                "epa_error": round(his.std() / len(his) ** 0.5, 2),
            }
        out["after_a_wait"][name] = got
    text = json.dumps(out, indent=1)
    print(text)
    if len(sys.argv) > 2:
        open(sys.argv[2], "w").write(text + "\n")


if __name__ == "__main__":
    main()
