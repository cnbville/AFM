"""How far a team changes what it shows from game to game, and what of it is
written on the opponent, real NFL and the match engine on one read (the
week's plan, `game/week.rs`, 2026-12-24).

Real: the nflverse release files `run_answers.py` reads in DIR (play-by-play
and participation, regular seasons 2022-2025), with
  ftn_charting/ftn_charting_YEAR.parquet
Engine: the rows `match_check` writes with AFM_GASH=file.csv.

Snaps on first to third down outside the opponent's 10, within 16 points and
outside a half's last two minutes. Each answer (three or more receivers, two
or more tight ends, the gun or the pistol, motion, man coverage and five or
more rushers on dropbacks) is read against its situation (down by distance by
field, score by the fourth quarter) and the team's own season, and averaged
over a team game. Snap luck is taken out by splitting each game's snaps in
two (alternate snaps) and keeping only what both halves share.

- week: the true spread of a team's share from game to game, in share.
- past: the same with the opponent's season taken out too, so what no
  opponent gets every week.
- charter: what the two teams of one game share. FTN's charters count
  motion, and from 2023 man or zone and the rushers, game by game, and a
  charter's own count moves both teams of his game together.
- own: past with the charter's part taken out.
- corr: how two answers of one team move together from game to game.
- follows (real only): one fit of the week's change on the opponent's other
  games, points of share for one standard deviation of each, with its error.
- next, rematch (real only): how much of a game's plan the same team carries
  into its next game, and into a rematch.

Usage: python3 -I week_plan.py real DIR > week_plan.json
       python3 -I week_plan.py rows FILE.csv
Development checks only, never in-game tuning.
"""
import json, os, sys
import numpy as np
import pandas as pd
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import box_plan as bp
import run_answers as ra

code, demean, cov2 = bp.code, bp.demean, bp.cov2
# The answer, whether it is read on dropbacks only, and whose it is.
ANSWERS = {"three_receivers": ("w3", False, "off"), "two_tight_ends": ("te2", False, "off"),
           "gun": ("ngun", False, "off"), "motion": ("motion", False, "off"),
           "man": ("man", True, "de"), "five_rushers": ("five", True, "de")}
OTHER = {"off": "de", "de": "off"}


def real(folder):
    d = ra.real(folder)
    rows = []
    for y in (2022, 2023, 2024, 2025):
        key = ["nflverse_game_id", "play_id"]
        p = pd.read_parquet(f"{folder}/pbp_participation_{y}.parquet",
                            columns=key + ["offense_personnel", "defense_man_zone_type", "number_of_pass_rushers"])
        f = pd.read_parquet(f"{folder}/ftn_charting_{y}.parquet",
                            columns=["nflverse_game_id", "nflverse_play_id", "qb_location", "is_motion"])
        f = f.rename(columns={"nflverse_play_id": "play_id"})
        w = pd.read_parquet(f"{folder}/play_by_play_{y}.parquet", columns=["game_id", "play_id", "week"])
        rows.append(w.rename(columns={"game_id": "g"}).merge(
            p.merge(f, on=key, how="outer").rename(columns={"nflverse_game_id": "g", "offense_personnel": "op"}),
            on=["g", "play_id"], how="left"))
    d = d.merge(pd.concat(rows), on=["g", "play_id"], how="left")
    d["te"] = d.op.map({s: ra.men(s, {"TE"}) for s in d.op.dropna().unique()})
    d["ngun"] = d.qb_location.map({"S": 1.0, "P": 1.0, "U": 0.0})
    d["motion"] = d.is_motion.astype(float)
    drop = d.run == 0
    d["man"] = d.defense_man_zone_type.map({"MAN_COVERAGE": 1.0, "ZONE_COVERAGE": 0.0}).where(drop)
    r = d.number_of_pass_rushers
    d["five"] = (r >= 5).astype(float).where(drop & (r > 0))
    return d


def prep(d):
    d = d[d.wr.notna() & (d.yl > 10) & (d.sd.abs() <= 16) & (d.down <= 3)
          & ~((d.hl < 120) & d.q.isin([2, 4]))].copy().reset_index(drop=True)
    d["w3"], d["te2"] = (d.wr >= 3).astype(float), (d.te >= 2).astype(float)
    d["cell"] = code(d.down.astype(int) * 1000 + np.digitize(d.togo, [1.5, 3.5, 6.5, 9.5, 10.5]) * 100
                     + np.digitize(d.yl, [20.5]) * 10)
    d["sc"] = code(np.digitize(d.sd, bp.SCORE) * 10 + (d.q >= 4))
    d["off"], d["de"] = d.off.astype(str), d.de.astype(str)
    if "season" not in d:
        d["season"] = 0
    return d


def games(d, y, both):
    col, drops, own = ANSWERS[y]
    s = d[d[col].notna() & ((d.run == 0) if drops else True)].copy()
    groups = [code(s.cell), code(s.sc), code(s[own])] + ([code(s[OTHER[own]])] if both else [])
    s["r"] = demean(s[col], groups)
    s["h"] = s.groupby(["g", "off"]).cumcount() % 2
    return s.groupby(["season", "g", "off", "de", "h"]).r.mean().unstack().dropna()


def sd(v):
    return round(float(np.sqrt(max(v, 0.0))), 3)


def spread(week, past):
    pairs = past.mean(axis=1).groupby(level="g").apply(list)
    pairs = np.array([x for x in pairs if len(x) == 2])
    shared = float((pairs[:, 0] * pairs[:, 1]).mean())
    v = cov2(past, past)
    return {"week": sd(cov2(week, week)), "past": sd(v), "charter": sd(shared), "own": sd(v - max(shared, 0.0)),
            "games": int(len(past))}


def corr(a, b):
    j = a.join(b, lsuffix="a", rsuffix="b", how="inner")
    x, y = j[["0a", "1a"]].set_axis([0, 1], axis=1), j[["0b", "1b"]].set_axis([0, 1], axis=1)
    return round(float(cov2(x, y) / np.sqrt(max(cov2(x, x) * cov2(y, y), 1e-12))), 2)


def others(s, key, col):
    """Each game's mean of `col` over the team's other games."""
    g = s.groupby([key, "g"])[col].agg(["sum", "count"])
    t = g.groupby(level=0).transform("sum")
    return (t["sum"] - g["sum"]) / (t["count"] - g["count"])


def follows(d, y):
    own = ANSWERS[y][2]
    opp = OTHER[own]
    d = d.copy()
    for c in ("man", "five", "motion"):
        d["a_" + c] = d[c] - d.groupby("cell")[c].transform("mean")
    d["pass"] = 1.0 - d.run
    d["poe"] = d["pass"] - d.groupby(["cell", "sc"])["pass"].transform("mean")
    p, r = d[d.run == 0], d[d.run == 1]
    traits = {"pass_epa": others(p, opp, "epa"), "run_epa": others(r, opp, "epa")}
    if own == "off":
        traits |= {"man": others(p, opp, "a_man"), "five_rushers": others(p, opp, "a_five")}
    else:
        traits |= {"passes": others(d, opp, "poe"), "motion": others(d, opp, "a_motion")}
    x = games(d, y, False).mean(axis=1).rename("r").reset_index()
    x = x.merge(pd.DataFrame(traits).reset_index(), on=[opp, "g"]).dropna()
    cs = list(traits)
    z = np.column_stack([np.ones(len(x)), (x[cs] - x[cs].mean()) / x[cs].std()])
    w, *_ = np.linalg.lstsq(z, x.r, rcond=None)
    e = x.r - z @ w
    se = np.sqrt(np.diag(np.linalg.inv(z.T @ z)) * e.var())
    return {c: {"share": round(float(a), 4), "error": round(float(b), 4), "one_sd": round(float(x[c].std()), 3)}
            for c, a, b in zip(cs, w[1:], se[1:])}


def carry(d, y):
    past = games(d, y, True)
    own, v = ANSWERS[y][2], cov2(past, past)
    m = past.mean(axis=1).rename("r").reset_index()
    m["week"] = m.g.map(d.drop_duplicates("g").set_index("g").week)
    m = m.sort_values(["season", "week"])
    nxt = m.groupby(own).r.shift(-1)
    pair = m.groupby(["off", "de"]).r.apply(list)
    pair = np.array([x[:2] for x in pair if len(x) >= 2])
    return {"next": round(float((m.r * nxt).mean() / v), 2),
            "rematch": round(float((pair[:, 0] * pair[:, 1]).mean() / v), 2)}


def read(d):
    past = {y: games(d, y, True) for y in ANSWERS}
    out = {}
    for y in ANSWERS:
        col, drops, _ = ANSWERS[y]
        s = d[d.run == 0] if drops else d
        out[y] = {"share": round(float(s[col].mean()), 3), **spread(games(d, y, False), past[y])}
    side = lambda s: [y for y in ANSWERS if ANSWERS[y][2] == s]
    out["corr"] = {f"{a}, {b}": corr(past[a], past[b]) for s in ("off", "de")
                   for i, a in enumerate(side(s)) for b in side(s)[i + 1:]}
    return out


if __name__ == "__main__":
    mode, path = sys.argv[1], sys.argv[2]
    if mode == "real":
        d = prep(real(path))
        res = {"source": "nflverse play-by-play, participation and FTN charting, regular seasons 2022-2025",
               "note": "how each number is made is in scripts/week_plan.py"}
        for s in (2022, 2023, 2024, 2025):
            res[str(s)] = read(d[d.season == s])
        res["2022-2025"] = {**read(d), "follows": {y: follows(d, y) for y in ANSWERS},
                            "carry": {y: carry(d, y) for y in ANSWERS}}
        print(json.dumps(res, indent=1))
    else:
        print(json.dumps(read(prep(pd.read_csv(path))), indent=1))
