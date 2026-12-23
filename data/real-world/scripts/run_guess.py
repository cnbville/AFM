"""How much a real defense knows before the snap: whether a run is coming,
from the situation and from the offense's look, and how the box follows it
(plays and tactics topic 7, 2026-12-22).

Real: nflverse release files in DIR (https://github.com/nflverse/nflverse-data/releases):
  pbp/play_by_play_YEAR.parquet, pbp_participation/pbp_participation_YEAR.parquet
  and ftn_charting/ftn_charting_YEAR.parquet
for 2022-2025, regular seasons, designed runs and dropbacks, kneels and
spikes out. The look is the receivers and tight ends on the field
(participation) and where the quarterback stands (FTN's charting).
Engine: the rows `match_check` writes with AFM_GASH=file.csv, whose call
names the look.

The chance of a run is a cross-fitted boosted tree on the situation (down,
distance, field, score, quarter, time left in the half), then on the
situation and the look. A heavy box is a man more than the receivers ask
for: 8 against one or none, 7 against two or three. Its slope on the log
odds of a run is a logistic regression by receivers.

Usage: python3 -I run_guess.py real DIR > run_guess.json
       python3 -I run_guess.py rows FILE.csv
Development checks only, never in-game tuning.
"""
import json, re, sys
import numpy as np
import pandas as pd
from sklearn.ensemble import HistGradientBoostingClassifier
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import roc_auc_score
from sklearn.model_selection import cross_val_predict

SIT = ["down", "togo", "yl", "sd", "q", "hl"]
HEAVY = {1: 8, 2: 7, 3: 7, 4: 6}
TWO = {"COVER_2", "COVER_4", "COVER_6", "2_MAN"}
ONE = {"COVER_0", "COVER_1", "COVER_3"}


def men(text, kinds):
    return sum(int(n) for n, k in re.findall(r"(\d+) ([A-Z]+)", text) if k in kinds)


def real(folder):
    out = []
    for y in (2022, 2023, 2024, 2025):
        p = pd.read_parquet(f"{folder}/play_by_play_{y}.parquet", columns=[
            "game_id", "play_id", "season_type", "defteam", "down", "ydstogo", "yardline_100", "score_differential",
            "qtr", "half_seconds_remaining", "qb_dropback", "qb_kneel", "qb_spike", "play_type"])
        a = pd.read_parquet(f"{folder}/pbp_participation_{y}.parquet", columns=[
            "nflverse_game_id", "play_id", "defenders_in_box", "offense_personnel", "offense_formation",
            "defense_coverage_type"]).rename(columns={"nflverse_game_id": "game_id"})
        f = pd.read_parquet(f"{folder}/ftn_charting_{y}.parquet", columns=[
            "nflverse_game_id", "nflverse_play_id", "qb_location"]).rename(
            columns={"nflverse_game_id": "game_id", "nflverse_play_id": "play_id"})
        key = ["game_id", "play_id"]
        out.append(p[p.season_type == "REG"].merge(a, on=key).merge(f, on=key).assign(season=y))
    d = pd.concat(out)
    d = d[d.play_type.isin(["run", "pass"]) & (d.qb_kneel == 0) & (d.qb_spike == 0) & d.down.notna()
          & (d.defenders_in_box > 0) & d.offense_personnel.notna() & d.qb_location.isin(["U", "S", "P"])].copy()
    kinds = d.offense_personnel.dropna().unique()
    d["wr"] = d.offense_personnel.map({s: men(s, {"WR"}) for s in kinds}).clip(1, 4)
    d["te"] = d.offense_personnel.map({s: men(s, {"TE"}) for s in kinds})
    d["run"] = ((d.qb_dropback == 0) & (d.play_type == "run")).astype(int)
    d["back"] = d.qb_location.map({"U": "under center", "S": "gun", "P": "pistol"})
    d["empty"] = (d.offense_formation == "EMPTY").astype(int)
    cov = d.defense_coverage_type
    d["two"] = np.where(cov.isin(TWO), 1.0, np.where(cov.isin(ONE), 0.0, np.nan))
    d["de"] = d.defteam + d.season.astype(str)
    return d.rename(columns={"defenders_in_box": "box", "ydstogo": "togo", "yardline_100": "yl",
                             "score_differential": "sd", "qtr": "q", "half_seconds_remaining": "hl"})


def rows(path):
    d = pd.read_csv(path)
    look = d.call.str.extract(r"^(.*?) (gun|pistol|under center) (doubles|trips|bunch|stack|empty|wing)")
    d["back"], d["empty"] = look[1], (look[2] == "empty").astype(int)
    d["te"] = look[0].map({"11": 1, "12": 2, "21": 1, "10": 0, "22": 2, "13": 3})
    d["wr"] = d.wr.clip(1, 4)
    return d[d.back.notna()].copy()


def report(d):
    d = d[d.yl > 10].reset_index(drop=True)
    x = d[SIT].copy()
    chance = lambda f: cross_val_predict(
        HistGradientBoostingClassifier(max_iter=60, learning_rate=0.15, max_leaf_nodes=16, early_stopping=False),
        f, d.run, cv=3, method="predict_proba")[:, 1].clip(0.01, 0.99)
    sit = chance(x)
    x = x.assign(wr=d.wr, te=d.te, under=(d.back == "under center") * 1, pistol=(d.back == "pistol") * 1, empty=d.empty)
    both = chance(x)
    odds = lambda p: np.log(p / (1 - p))
    d["s"], d["l"] = odds(sit), odds(both) - odds(sit)
    d["heavy"] = d.box >= d.wr.map(HEAVY)
    fit = lambda a, y: LogisticRegression(max_iter=500, C=1e6).fit(a, y).coef_[0]
    first = d[d.down == 1]
    late = (first.hl < 120) & first.q.isin([2, 4])
    table = lambda g: {" ".join(map(str, k)) if isinstance(k, tuple) else str(k): {
        "snaps": len(v), "run": round(float(v.run.mean()), 3), "box": round(float(v.box.mean()), 2),
        "heavy": round(float(v.heavy.mean()), 3)} for k, v in g if len(v) >= 100}
    out = {"told_by_the_situation": round(float(roc_auc_score(d.run, sit)), 3),
           "and_the_look": round(float(roc_auc_score(d.run, both)), 3), "heavy_first_down": {}, "heavy_slope": {}}
    for w in (1, 2, 3):
        g = first[first.wr == w]
        out["heavy_first_down"][f"{w}_receivers"] = {
            "runs": round(float(g.heavy[g.run == 1].mean()), 3), "dropbacks": round(float(g.heavy[g.run == 0].mean()), 3)}
        if w == 2:
            eight = g.box >= 8
            out["heavy_first_down"]["2_receivers_8_men"] = {
                "runs": round(float(eight[g.run == 1].mean()), 3), "dropbacks": round(float(eight[g.run == 0].mean()), 3)}
        g = d[d.wr == w]
        out["heavy_slope"][f"{w}_receivers"] = dict(zip(("situation", "look"), (round(float(c), 2) for c in fit(g[["s", "l"]].to_numpy(), g.heavy))))
    out["first_down_by_look"] = table(first.groupby(["wr", "back"]))
    out["first_down_3_receivers_by_time"] = table(first[first.wr == 3].groupby(np.where(late, "two minutes", "the rest")[first.wr == 3]))
    out["3_receivers_by_down"] = table(d[d.wr == 3].groupby(
        [d.down.astype(int), pd.cut(d.togo, [0, 2, 6, 99], labels=["1-2", "3-6", "7+"]).astype(str)]))
    p = d[(d.run == 0) & d.two.notna() & (d.down <= 2) & (d.togo >= 7) & ~((d.hl < 120) & d.q.isin([2, 4]))]
    c = fit(np.c_[p[["s", "l"]].to_numpy(), pd.get_dummies(p.wr).to_numpy(float)], p.two)
    out["two_high_slope_early_downs"] = {"situation": round(float(c[0]), 2), "look": round(float(c[1]), 2)}
    out["two_high_by_look"] = {k: round(float(v), 3) for k, v in p[p.wr == 3].groupby("back").two.mean().items()}
    out["men_in_the_box"] = {"runs": round(float(d.box[d.run == 1].mean()), 2), "dropbacks": round(float(d.box[d.run == 0].mean()), 2)}
    # How far defenses differ in following the guess, past their own noise.
    if "season" in d:
        found = []
        for _, g in d[d.wr.isin([2, 3])].groupby("de"):
            if g.heavy.sum() < 30:
                continue
            a = np.c_[np.ones(len(g)), g.s + g.l, g.wr == 2].astype(float)
            m = LogisticRegression(max_iter=500, C=1e6).fit(a[:, 1:], g.heavy)
            q = m.predict_proba(a[:, 1:])[:, 1]
            found.append((m.coef_[0][0], np.linalg.inv(a.T @ (a * (q * (1 - q))[:, None]))[1, 1]))
        found = np.array(found)
        out["slope_by_defense"] = {"team_seasons": len(found), "mean": round(float(found[:, 0].mean()), 2),
                                   "spread_past_noise": round(float(np.sqrt(max(found[:, 0].var() - found[:, 1].mean(), 0))), 2)}
    return out


if __name__ == "__main__":
    mode, path = sys.argv[1], sys.argv[2]
    out = {"source": "nflverse play-by-play and participation with FTN's charting, regular seasons 2022-2025, outside the 10",
           "note": "how it is made is in scripts/run_guess.py"} if mode == "real" else {}
    out.update(report(real(path) if mode == "real" else rows(path)))
    print(json.dumps(out, indent=1))
