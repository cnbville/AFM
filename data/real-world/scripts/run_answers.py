"""How a defense answers today's game: the box, the defensive backs and the
two-high shells against how often the offense has run, how well it has run and
how well it has thrown so far, real NFL and the match engine on one fit
(section 12, topic 12's "AI defenses adjust", 2026-12-22).

Real: nflverse release files in DIR (https://github.com/nflverse/nflverse-data/releases):
  pbp/play_by_play_YEAR.parquet and pbp_participation/pbp_participation_YEAR.parquet
for 2022-2025, regular seasons, kneels and spikes out. The box, the men on the
field and the coverage are participation's (`defenders_in_box`, 0 read as not
charted; `defense_coverage_type`, on dropbacks only).
Engine: the rows `match_check` writes with AFM_GASH=file.csv.

The fit is one least squares on every snap with the offense's team season, the
defense's team season, down by distance by receivers by quarter, and field
position by score by the half's last two minutes taken out. What it reads, all
from this game before the snap:
  run    yards a carry over the offense's last 8 runs (each at most 25)
  pass   EPA a dropback (4 or more so far, each kept in -6 to 6)
  share  runs a play (10 or more plays so far)
  so_far the same answer so far today against its situation (8 snaps for the
         box and the backs, 5 dropbacks for the shell), so a plan made before
         kickoff doesn't read as an answer
Errors are clustered by team game.

Usage: python3 -I run_answers.py real DIR > run_answers.json
       python3 -I run_answers.py rows FILE.csv
Development checks only, never in-game tuning.
"""
import json, re, sys
import numpy as np
import pandas as pd

TWO = {"COVER_2", "COVER_4", "COVER_6", "2_MAN"}
ONE = {"COVER_0", "COVER_1", "COVER_3"}


def men(text, kinds):
    return sum(int(n) for n, k in re.findall(r"(\d+) ([A-Z]+)", text) if k in kinds)


def real(folder):
    cols = ["game_id", "play_id", "season_type", "posteam", "defteam", "qtr", "down", "ydstogo", "yardline_100",
            "score_differential", "epa", "yards_gained", "qb_dropback", "qb_spike", "qb_kneel", "play_type",
            "half_seconds_remaining"]
    parts = ["nflverse_game_id", "play_id", "defenders_in_box", "defense_personnel", "offense_personnel",
             "defense_coverage_type"]
    rows = []
    for y in (2022, 2023, 2024, 2025):
        p = pd.read_parquet(f"{folder}/play_by_play_{y}.parquet", columns=cols)
        q = pd.read_parquet(f"{folder}/pbp_participation_{y}.parquet", columns=parts)
        q = q.rename(columns={"nflverse_game_id": "game_id"})
        rows.append(p[p.season_type == "REG"].merge(q, on=["game_id", "play_id"], how="left").assign(season=y))
    d = pd.concat(rows)
    d = d[d.play_type.isin(["run", "pass"]) & (d.qb_kneel == 0) & (d.qb_spike == 0) & d.down.notna() & d.epa.notna()].copy()
    d["wr"] = d.offense_personnel.map({s: men(s, {"WR"}) for s in d.offense_personnel.dropna().unique()})
    d["db"] = d.defense_personnel.map({s: men(s, {"DB", "CB", "SS", "FS", "S"}) for s in d.defense_personnel.dropna().unique()})
    d["run"] = ((d.qb_dropback == 0) & (d.play_type == "run")).astype(int)
    cov = d.defense_coverage_type
    d["two"] = np.where(cov.isin(TWO), 1.0, np.where(cov.isin(ONE), 0.0, np.nan))
    d["box"] = np.where(d.defenders_in_box > 0, d.defenders_in_box, np.nan)
    d["off"] = d.posteam + d.season.astype(str)
    d["de"] = d.defteam + d.season.astype(str)
    d = d.rename(columns={"game_id": "g", "qtr": "q", "ydstogo": "togo", "yardline_100": "yl",
                          "score_differential": "sd", "yards_gained": "yds", "half_seconds_remaining": "hl"})
    return d.sort_values(["g", "play_id"]).reset_index(drop=True)


def so_far(d):
    """What each snap knew: today's run, pass, share, and today's answers."""
    key = [d.g, d.off]
    run = d.run == 1
    r = d[run]
    last = r.groupby([r.g, r.off]).yds.transform(lambda s: s.clip(upper=25).rolling(8).mean())
    d["r_run"] = last.reindex(d.index)
    d["r_run"] = d.groupby(["g", "off"]).r_run.transform(lambda s: s.shift().ffill())
    before = lambda v: v.groupby(key).cumsum() - v
    n_run, n_pass = before(run.astype(float)), before((~run).astype(float))
    d["r_pass"] = np.where(n_pass >= 4, before(d.epa.clip(-6, 6).where(~run, 0.0)) / n_pass.clip(lower=1), np.nan)
    d["r_share"] = np.where(n_run + n_pass >= 10, n_run / (n_run + n_pass).clip(lower=1), np.nan)
    cell = (d.down.clip(upper=4).astype(int) * 10000 + np.digitize(d.togo, [1.5, 3.5, 6.5, 9.5]) * 1000
            + d.wr.fillna(3).clip(1, 4).astype(int) * 100 + np.digitize(d.yl, [5.5, 20.5]) * 10 + d.run)
    for y, least in (("box", 8), ("db", 8), ("two", 5)):
        away = d[y] - d[y].groupby(cell).transform("mean")
        d["away_" + y] = away
        n = before(away.notna().astype(float))
        d["far_" + y] = np.where(n >= least, before(away.fillna(0.0)) / n.clip(lower=1), np.nan)
    return d


def fit(d, y):
    xs = ["r_run", "r_pass", "r_share", "far_" + y]
    s = d[d[y].notna() & d[xs].notna().all(axis=1) & d.wr.notna()]
    code = lambda v: pd.factorize(v)[0]
    dist = np.digitize(s.togo, [1.5, 3.5, 6.5, 9.5, 10.5])
    late = ((s.hl < 120) & s.q.isin([2, 4])).astype(int)
    groups = [code(s.down.clip(upper=4).astype(int) * 1000 + dist * 100 + s.wr.clip(1, 4).astype(int) * 10
                   + s.q.clip(upper=4).astype(int)),
              code(pd.Series(np.digitize(s.yl, [5.5, 10.5, 20.5, 50.5]) * 100
                             + np.digitize(s.sd, [-16.5, -8.5, -3.5, -0.5, 0.5, 3.5, 8.5, 16.5]) * 10 + late.to_numpy())),
              code(s.off), code(s.de)]

    def out(v):
        v = v.to_numpy(float).copy()
        for _ in range(12):
            for k in groups:
                v -= (np.bincount(k, v) / np.bincount(k))[k]
        return v

    a, b = np.column_stack([out(s[x]) for x in xs]), out(s[y])
    inv = np.linalg.inv(a.T @ a)
    w = inv @ a.T @ b
    game = code(s.g.astype(str) + "|" + s.off.astype(str))
    u = np.column_stack([np.bincount(game, a[:, j] * (b - a @ w)) for j in range(a.shape[1])])
    se = np.sqrt(np.diag(inv @ (u.T @ u) @ inv))
    return {"snaps": int(len(s)), "mean": round(float(s[y].mean()), 3),
            **{k: [round(float(v), 4), round(float(e), 4)] for k, v, e in zip(("run", "pass", "share", "so_far"), w, se)}}


def report(d):
    d = so_far(d)
    early = d[d.down <= 2]
    bins = pd.cut(early.r_run, [-9, 2, 3, 4, 5, 6, 7, 8.5, 30])
    by_run = early.groupby(bins, observed=True)[["away_box", "away_two", "away_db"]].agg(["mean", "count"])
    first = d[(d.down == 1) & (d.yl > 10) & d.box.notna()]
    boxes = {}
    for w, usual in ((3, 6), (2, 7)):
        x = first[first.wr == w]
        boxes[f"{w}_receivers"] = {
            "box": round(float(x.box.mean()), 2), "heavier": round(float((x.box > usual).mean()), 3),
            "heavier_on_runs": round(float((x.box > usual)[x.run == 1].mean()), 3),
            "heavier_on_dropbacks": round(float((x.box > usual)[x.run == 0].mean()), 3),
            "lighter": round(float((x.box < usual).mean()), 3),
            "by_backs": {str(int(k)): round(float(v), 2) for k, v in x.groupby("db").box.mean().items() if k in (4, 5, 6)}}
    runs = d[d.run == 1]
    return {"fit": {"box, first and second down": fit(early, "box"),
                    "defensive backs, first and second down": fit(early, "db"),
                    "two-high share, dropbacks": fit(d[d.run == 0], "two")},
            "against_the_situation_by_yards_a_carry_over_the_last_8": {
                str(k): {"box": round(float(r[("away_box", "mean")]), 3), "two_high": round(float(r[("away_two", "mean")]), 3),
                         "backs": round(float(r[("away_db", "mean")]), 3), "snaps": int(r[("away_box", "count")])}
                for k, r in by_run.iterrows()},
            "first_down_boxes": boxes,
            "run_box": round(float(runs.box.mean()), 3), "two_high": round(float(d.two.mean()), 3),
            "backs": round(float(d.db.mean()), 3), "yards_a_carry": round(float(runs.yds.mean()), 3)}


if __name__ == "__main__":
    mode, path = sys.argv[1], sys.argv[2]
    out = {}
    if mode == "real":
        out["source"] = "nflverse play-by-play and participation, regular seasons 2022-2025 (designed runs and dropbacks)"
        out["note"] = ("fit: [change, standard error] of the answer for one yard a carry (run), one EPA a dropback (pass) and "
                       "all runs against none (share); how it is made is in scripts/run_answers.py")
        out.update(report(real(path)))
    else:
        out.update(report(pd.read_csv(path)))
    print(json.dumps(out, indent=1))
