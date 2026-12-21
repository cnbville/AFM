"""What a real NFL corner's forty buys in coverage, counting the throws he takes away.

The A/B tests' real side (ab_real.py) reads a corner's coverage per target:
yards, completions and yards after the catch on the balls thrown at him.
That misses the throws a fast corner takes away, since a man the passer
won't throw at has no target to chart. This script counts them: every
dropback a corner was on the field for (nflverse participation lists the
eleven defenders on each play), so his targets and the yards he gives up
are read per dropback, and the throws he takes away show up as fewer
targets.

Per corner season, regular seasons 2018-2025, 300+ dropbacks on the field:
- tgt_per_db: PFR targets over dropbacks on the field
- yds_per_db: PFR yards allowed over dropbacks on the field
- yds_per_tgt, cmp_per_tgt, yac_per_cmp, dadot
and, from 2023 on (FTN's man or zone tag on each dropback), his targets a
dropback split by the call is not possible (PFR is a season total), so the
man share of his dropbacks is kept as a control.

Each outcome is regressed on the forty (per +0.1 s), weighted by dropbacks
(or targets), "held" with the draft slot (log of the overall pick, undrafted
= 260 with an undrafted dummy) and season dummies; 95% bands cluster-robust
by player, as in ab_real.py.

Then the team's side: a target taken away is a throw to someone else. Two
reads bound what that is worth:
- "throw elsewhere": the passer finds an average target elsewhere, so only
  his own yards a target and the gap between his yards a target and the
  league's count;
- "throw gone": every yard he no longer gives up is saved.

And the defense's answer to a fast receiver, the engine's burner plan
(`calling::make_plan`, `Plan::fear`) read against real:
- the cushion: Next Gen Stats' cushion at the snap (and separation at the
  catch) by a receiver's forty, receiver seasons with 40+ targets;
- the shell: FTN's coverage tag on each dropback from 2023, the two-high
  share (Cover 2, 2-man, Cover 4, Cover 6) by the forty of the fastest
  receiver the offense has on the field, the defense's season (and the
  offense's) taken out.

Reads nflverse release files into DIR (curl when missing):
  pbp/play_by_play_YEAR.csv.gz, pbp_participation/pbp_participation_YEAR.csv,
  pfr_advstats/advstats_season_def.csv, players/players.csv, combine/combine.csv,
  nextgen_stats/ngs_receiving.csv.gz

Usage: python3 -I cb_speed_real.py [DIR] [OUT]
  DIR defaults to /tmp/claude-0/abt/nflverse, OUT to ../cb_speed.json next to this script.
"""
import json
import os
import subprocess
import sys

import numpy as np
import pandas as pd

D = sys.argv[1] if len(sys.argv) > 1 else "/tmp/claude-0/abt/nflverse"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.normpath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "cb_speed.json"))
os.makedirs(D, exist_ok=True)
BASE = "https://github.com/nflverse/nflverse-data/releases/download"
YEARS = list(range(2018, 2026))
UNDRAFTED = 260
MIN_DB = 300


def fetch(tag, name):
    path = os.path.join(D, name)
    if not os.path.exists(path) or os.path.getsize(path) < 1000:
        subprocess.run(["curl", "-sSL", "-o", path, f"{BASE}/{tag}/{name}"], check=True)
    return path


# ---------------------------------------------------------------- dropbacks each defender was on the field for
rows = []
shells = []
for y in YEARS:
    pbp = pd.read_csv(fetch("pbp", f"play_by_play_{y}.csv.gz"),
                      usecols=["game_id", "play_id", "season_type", "qb_dropback", "play_type", "epa", "defteam",
                               "pass_attempt", "sack", "qb_scramble", "two_point_attempt"], low_memory=False)
    pbp = pbp[(pbp.season_type == "REG") & (pbp.qb_dropback == 1) & (pbp.two_point_attempt.fillna(0) == 0)
              & pbp.play_type.isin(["pass", "run"])]
    part = pd.read_csv(fetch("pbp_participation", f"pbp_participation_{y}.csv"),
                       usecols=["nflverse_game_id", "play_id", "defense_players", "defense_man_zone_type",
                                "defense_coverage_type", "offense_players", "possession_team"])
    part = part.rename(columns={"nflverse_game_id": "game_id"})
    m = pbp.merge(part, on=["game_id", "play_id"], how="inner")
    m = m[m.defense_players.notna() & (m.defense_players != "")]
    if y >= 2023:
        shells.append(m.loc[m.defense_coverage_type.notna(),
                            ["game_id", "defteam", "possession_team", "defense_coverage_type", "offense_players"]].assign(season=y))
    m["man"] = (m.defense_man_zone_type == "MAN_COVERAGE").astype(float)
    m.loc[m.defense_man_zone_type.isna(), "man"] = np.nan
    e = m[["defense_players", "man"]].assign(gsis=m.defense_players.str.split(";")).explode("gsis")
    g = e.groupby("gsis").agg(db=("man", "size"), man_n=("man", "sum"), tagged=("man", "count")).reset_index()
    g["season"] = y
    rows.append(g)
    print(y, "dropbacks", len(pbp), "with participation", len(m), file=sys.stderr)
on_field = pd.concat(rows)

players = pd.read_csv(fetch("players", "players.csv"), low_memory=False)
players = players[players.gsis_id.notna() & players.pfr_id.notna()]
on_field = on_field.merge(players[["gsis_id", "pfr_id", "position", "draft_pick"]],
                          left_on="gsis", right_on="gsis_id", how="inner")

adv = pd.read_csv(fetch("pfr_advstats", "advstats_season_def.csv"))
tm = "tm" if "tm" in adv else "team"
adv["_tot"] = adv[tm].astype(str).str.contains("TM").astype(int)
adv = adv.sort_values("_tot", ascending=False).drop_duplicates(["season", "pfr_id"])
for c in ("tgt", "cmp", "yds", "dadot", "yac", "int"):
    adv[c] = pd.to_numeric(adv[c], errors="coerce")
adv = adv[adv.season.isin(YEARS)]

cmb = pd.read_csv(fetch("combine", "combine.csv"))
cmb = cmb[cmb.pfr_id.notna()].drop_duplicates("pfr_id")[["pfr_id", "forty", "wt", "draft_ovr", "season"]]
cmb = cmb.rename(columns={"season": "combine_year"})

d = on_field.merge(adv[["season", "pfr_id", "pos", "tgt", "cmp", "yds", "dadot", "yac", "int"]],
                   on=["season", "pfr_id"], how="left")
d = d.merge(cmb, on="pfr_id", how="left")
d = d[(d.position == "CB") & (d.db >= MIN_DB) & d.forty.notna()].copy()
for c in ("tgt", "cmp", "yds", "yac", "int"):
    d[c] = d[c].fillna(0)
d["slot"] = d.draft_ovr
d.loc[d.slot.isna(), "slot"] = d.draft_pick
d["undrafted"] = d.slot.isna().astype(float)
d["slot"] = d.slot.fillna(UNDRAFTED)
d["pid"] = d.pfr_id
d["tgt_per_db"] = d.tgt / d.db
d["yds_per_db"] = d.yds / d.db
d["yds_per_tgt"] = (d.yds / d.tgt).where(d.tgt >= 30)
d["cmp_per_tgt"] = (d.cmp / d.tgt).where(d.tgt >= 30)
d["yac_per_cmp"] = (d.yac / d.cmp).where(d.cmp >= 20)
d["dadot_"] = d.dadot.where(d.tgt >= 30)
d["man_share"] = (d.man_n / d.tagged).where(d.tagged >= 100)


def wls(d, x, y, w, held, extra=()):
    d = d.dropna(subset=[x, y, w, *extra])
    d = d[d[w] > 0]
    cols = [np.ones(len(d)), d[x].to_numpy(float)]
    if held:
        cols += [np.log(d.slot.clip(lower=1).to_numpy(float)), d.undrafted.to_numpy(float)]
        for s in sorted(d.season.unique())[1:]:
            cols.append((d.season == s).to_numpy(float))
    for c in extra:
        cols.append(d[c].to_numpy(float))
    X = np.column_stack(cols)
    Y = d[y].to_numpy(float)
    W = d[w].to_numpy(float)
    XtW = X.T * W
    A = np.linalg.pinv(XtW @ X)
    b = A @ (XtW @ Y)
    e = Y - X @ b
    u = X * (W * e)[:, None]
    g = pd.DataFrame(u).groupby(d.pid.to_numpy()).sum().to_numpy()
    G, N, K = len(g), len(d), X.shape[1]
    meat = g.T @ g * (G / (G - 1)) * ((N - 1) / (N - K))
    se = float(np.sqrt((A @ meat @ A)[1, 1]))
    # per +0.1 s of forty
    return {"b": round(float(b[1]) / 10, 5), "lo": round(float(b[1] - 1.96 * se) / 10, 5),
            "hi": round(float(b[1] + 1.96 * se) / 10, 5), "n": int(N),
            "mean": round(float(np.average(Y, weights=W)), 5)}


slopes = {}
for y_, w_ in (("tgt_per_db", "db"), ("yds_per_db", "db"), ("yds_per_tgt", "tgt"), ("cmp_per_tgt", "tgt"),
               ("yac_per_cmp", "cmp"), ("dadot_", "tgt")):
    slopes[y_] = {"raw": wls(d, "forty", y_, w_, False), "held": wls(d, "forty", y_, w_, True)}
# 2023 on: the man share of his dropbacks held too (a man corner is thrown at more).
d23 = d[d.season >= 2023]
for y_, w_ in (("tgt_per_db", "db"), ("yds_per_db", "db")):
    slopes[y_ + "__2023_on_man_held"] = wls(d23, "forty", y_, w_, True, extra=("man_share",))


# ---------------------------------------------------------------- the defense's answer to a fast receiver
wr_forty = players[players.position == "WR"].merge(cmb[["pfr_id", "forty"]], on="pfr_id").dropna(subset=["forty"])
f40 = dict(zip(wr_forty.gsis_id, wr_forty.forty))
sh = pd.concat(shells)
sh["fast"] = sh.offense_players.fillna("").map(lambda t: min([f40[g] for g in t.split(";") if g in f40] or [np.nan]))
sh = sh[sh.fast.notna()].copy()
sh["two"] = sh.defense_coverage_type.isin(["COVER_2", "2_MAN", "COVER_4", "COVER_6"]).astype(float)


def within(d, y, keys_list):
    d = d.copy()
    d["_y"], d["_x"] = d[y], d.fast
    for keys in keys_list:
        g = d.groupby(keys)
        d["_y"] = d._y - g._y.transform("mean")
        d["_x"] = d._x - g._x.transform("mean")
    b = float((d._x * d._y).sum() / (d._x ** 2).sum())
    e = d._y - b * d._x
    cl = (d._x * e).groupby([d.season, d.possession_team]).sum()
    se = float(np.sqrt((cl ** 2).sum()) / (d._x ** 2).sum())
    return {"b": round(b / 10, 5), "lo": round((b - 1.96 * se) / 10, 5), "hi": round((b + 1.96 * se) / 10, 5)}


shell = {"dropbacks": int(len(sh)), "two_high_share": round(float(sh.two.mean()), 4),
         "per_0.1s_slower_fastest_receiver": {
             "defense_season_held": within(sh, "two", [["season", "defteam"]]),
             "defense_and_offense_season_held": within(sh, "two", [["season", "defteam"], ["season", "possession_team"]])},
         "by_forty": []}
for lo, hi in ((4.2, 4.33), (4.33, 4.40), (4.40, 4.47), (4.47, 4.8)):
    x = sh[(sh.fast >= lo) & (sh.fast < hi)]
    shell["by_forty"].append({"forty": f"{lo}-{hi}", "dropbacks": int(len(x)), "two_high": round(float(x.two.mean()), 4)})

ngs = pd.read_csv(fetch("nextgen_stats", "ngs_receiving.csv.gz"))
ngs = ngs[(ngs.week == 0) & (ngs.season_type == "REG") & ngs.season.isin(YEARS) & (ngs.player_position == "WR")
          & (ngs.targets >= 40)]
ngs = ngs.merge(players[["gsis_id", "pfr_id"]], left_on="player_gsis_id", right_on="gsis_id").merge(
    cmb[["pfr_id", "forty"]], on="pfr_id").dropna(subset=["forty"])
cushion = {"receiver_seasons": int(len(ngs)), "by_forty": []}
for lo, hi in ((4.2, 4.35), (4.35, 4.42), (4.42, 4.5), (4.5, 4.58), (4.58, 4.8)):
    x = ngs[(ngs.forty >= lo) & (ngs.forty < hi)]
    cushion["by_forty"].append({"forty": f"{lo}-{hi}", "seasons": int(len(x)),
                                "cushion": round(float(np.average(x.avg_cushion, weights=x.targets)), 3),
                                "separation": round(float(np.average(x.avg_separation, weights=x.targets)), 3)})

# League yards a target on every target (all defenders), for the "throw elsewhere" read.
lg = adv[adv.tgt > 0]
league_ypt = float(lg.yds.sum() / lg.tgt.sum())
cb_ypt = float(d.yds.sum() / d.tgt.sum())
cb_tpd = float(d.tgt.sum() / d.db.sum())
cb_dbs_game = float(d.db.sum() / d.season.nunique() / 32 / 17)  # corner dropbacks a team game (all men)

h = {k: v["held"]["b"] for k, v in slopes.items() if "held" in v}
# per +0.1 s slower: team yards a dropback the corner costs
gone = h["yds_per_db"]
elsewhere = cb_tpd * h["yds_per_tgt"] + h["tgt_per_db"] * (cb_ypt - league_ypt)

out = {
    "source": "nflverse play-by-play and participation 2018-2025 (regular season dropbacks), PFR advanced defense, "
              "nflverse combine and players",
    "made_by": "data/real-world/scripts/cb_speed_real.py",
    "use": "a corner's forty in coverage counting the throws he takes away (docs/value-vs-real.md, "
           "'A corner's speed'); real numbers to check the engine, never in-game tuning",
    "sample": {"corner_seasons": int(len(d)), "players": int(d.pid.nunique()), "min_dropbacks": MIN_DB,
               "dropbacks_on_field": int(d.db.sum())},
    "means": {"targets_a_dropback": round(cb_tpd, 4), "yards_a_target_corners": round(cb_ypt, 3),
              "yards_a_target_league": round(league_ypt, 3),
              "corner_dropbacks_a_team_game_per_man": round(float(d.db.mean() / 17), 2)},
    "slopes_per_0.1s_slower": slopes,
    "team_yards_a_dropback_per_0.1s_slower": {"throw_gone": round(gone, 5), "throw_elsewhere": round(elsewhere, 5)},
    "shell_by_fastest_receiver": shell,
    "cushion_by_receiver_forty": cushion,
    "notes": ["Slopes are per +0.1 s of forty (slower). 'held' holds the draft slot and the season.",
              "PFR's coverage target is the charter's call on who was responsible; zone targets are shared out the same way.",
              "No alignment in the free files: slot and outside corners are pooled."],
}
json.dump(out, open(OUT, "w"), indent=1)
print(json.dumps({k: out[k] for k in ("sample", "means", "team_yards_a_dropback_per_0.1s_slower",
                                        "shell_by_fastest_receiver", "cushion_by_receiver_forty")}, indent=1))
for k, v in slopes.items():
    print(k, v)
