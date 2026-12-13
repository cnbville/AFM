"""Real worth by job and by skill for the value model (lane VM2, docs/value-vs-real.md).

The value tables (crates/afm-engine/data/value/, lane VM1) say what each job,
rating and body number is worth in the engine, in team points a game. This
script measures the real side from free NFL files, regular seasons, and writes
value_real.json:

- points: what each play result is worth in real points, from nflverse's
  expected points (EPA) on 2021-2025 plays: a completion, an incompletion, an
  interception, a sack, a scramble, a lost fumble; a pressure (a pressured
  dropback against a clean one, participation 2022-2024); a breakup (a
  completion turned into an incompletion); the worth of a yard.
- steps: how far apart real regulars are in each part of the game, as points a
  game: the true spread of their level (the luck of the sample taken out, as
  in ab_real.json) times how often it comes up a game times its worth in
  points. One step is the gap between an average regular and a good one.
  Passing (all, clean, under pressure), scrambles, designed quarterback runs,
  backs' running and catching, receivers' and tight ends' catching (each with
  his quarterback's share in it), and for defenders coverage yards,
  interceptions, breakups, missed tackles and pressures. Corners' and
  linebackers' coverage spreads come from ab_real.json, which takes the noise
  out week by week.
- qb_fill_in: each team's main quarterback against the fill-ins who played.
- market: what a starter at each job is paid (share of the cap, contracts
  active in 2021-2025), above a veteran minimum, and as a share of the
  quarterback's.
- draft: draft value spent on each job a year (2011-2025), per starting slot,
  on three draft charts, and first-round picks per starting slot, each as a
  share of the quarterback's.
- war: PFF's WAR totals for the top 32 at each position in 2020 (PFF's own
  published summary; pff.com can't be reached from the cloud).

Reads, downloaded with curl into DIR when missing:
  nflverse-data releases (https://github.com/nflverse/nflverse-data/releases):
  pbp/play_by_play_YEAR.csv.gz, pbp_participation/pbp_participation_YEAR.csv,
  snap_counts/snap_counts_YEAR.csv, pfr_advstats/advstats_season_{def,rush,rec}.csv,
  players/players.csv, draft_picks/draft_picks.csv, contracts/historical_contracts.parquet;
  and nfldata's draft_values.csv (https://github.com/nflverse/nfldata).
Needs pandas, numpy and pyarrow.

Usage: python3 value_real.py [DIR] [OUT]
  DIR defaults to /tmp/value-real/nflverse, OUT to ../value_real.json next to this script.
A check for the engine's value tables, never in-game tuning: the tables always
show what the engine pays (value model topic 6).
"""
import json
import os
import subprocess
import sys

import numpy as np
import pandas as pd

D = sys.argv[1] if len(sys.argv) > 1 else "/tmp/value-real/nflverse"
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.normpath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "value_real.json"))
AB_REAL = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "ab_real.json"))
os.makedirs(D, exist_ok=True)
BASE = "https://github.com/nflverse/nflverse-data/releases/download"
NFLDATA = "https://raw.githubusercontent.com/nflverse/nfldata/master/data"
YEARS = list(range(2021, 2026))
# Participation's pressure flag: 2022's file flags no sack as pressured (2023-25
# flag 99.9% of them), so it mixed two counts across passer seasons and nearly
# doubled the spread under pressure (QB under pressure lane, 2026-12-11).
PART_YEARS = [2023, 2024, 2025]
DRAFT_YEARS = (2011, 2025)

# Proposed, not confirmed: the worth of one yard in expected points, between the
# expected points' slope on first and ten (0.049) and a designed run's (0.109).
YARD = 0.06
# Proposed, not confirmed: a veteran minimum as a share of the cap (2024: $1.21M of $255.4M).
VET_MIN = 0.0047
# Starting slots a team, as the value tables' jobs count them.
SLOTS = {"QB": 1, "RB": 1, "WR": 3, "TE": 1, "OT": 2, "IOL": 3, "EDGE": 2, "DT": 2, "LB": 2, "CB": 3, "S": 2}


def fetch(url, name):
    path = os.path.join(D, name)
    if not os.path.exists(path) or os.path.getsize(path) < 1000:
        subprocess.run(["curl", "-sSL", "--fail", "-o", path, url], check=True)
    return path


def rel(tag, name):
    return fetch(f"{BASE}/{tag}/{name}", name)


def r(x, nd=4):
    return None if x is None or not np.isfinite(x) else round(float(x), nd)


def sd_true(values, noise_var):
    """The spread of true level: the spread of the season values less the mean sampling noise."""
    v = np.asarray(values, float)
    nv = np.asarray(noise_var, float)
    var = float(np.var(v))
    return float(np.sqrt(max(0.0, var - float(np.nanmean(nv))))), float(np.sqrt(var))


def num(df, cols):
    for c in cols:
        df[c] = pd.to_numeric(df[c], errors="coerce")
    return df


def one_row(df):
    """PFR season files give a traded player one row per team and a '2TM' total; keep the total."""
    df = df.copy()
    df["_tot"] = df.tm.astype(str).str.contains("TM").astype(int)
    return df.sort_values("_tot", ascending=False).drop_duplicates(["season", "pfr_id"]).drop(columns="_tot")


# ---------------------------------------------------------------- inputs
PBP_COLS = ["game_id", "play_id", "season", "season_type", "posteam", "play_type", "down", "ydstogo",
            "yardline_100", "yards_gained", "epa", "ep", "rush", "qb_dropback", "qb_scramble", "qb_kneel", "sack",
            "complete_pass", "incomplete_pass", "interception", "passer_player_id", "rusher_player_id",
            "receiver_player_id", "yards_after_catch", "fumble_lost", "two_point_attempt", "pass_attempt",
            "pass_location", "air_yards",
            "pass_defense_1_player_id", "pass_defense_2_player_id"]
pbp = pd.concat([pd.read_csv(rel("pbp", f"play_by_play_{y}.csv.gz"), usecols=PBP_COLS, low_memory=False)
                 for y in YEARS])
pbp = pbp[(pbp.season_type == "REG") & (pbp.two_point_attempt.fillna(0) == 0)].copy()
plays = pbp[pbp.play_type.isin(["pass", "run"]) & pbp.epa.notna()].copy()
part = pd.concat([pd.read_csv(rel("pbp_participation", f"pbp_participation_{y}.csv"),
                              usecols=["nflverse_game_id", "play_id", "was_pressure"], low_memory=False)
                  for y in PART_YEARS]).rename(columns={"nflverse_game_id": "game_id"})
players = pd.read_csv(rel("players", "players.csv"), low_memory=False)
snaps = pd.concat([pd.read_csv(rel("snap_counts", f"snap_counts_{y}.csv")) for y in YEARS])
snaps = snaps[snaps.game_type == "REG"]
adv_def = one_row(pd.read_csv(rel("pfr_advstats", "advstats_season_def.csv")))
adv_def = num(adv_def[adv_def.season.isin(YEARS)].copy(), ["tgt", "yds", "int", "prss", "comb", "m_tkl"])
adv_rush = one_row(pd.read_csv(rel("pfr_advstats", "advstats_season_rush.csv")))
adv_rush = num(adv_rush[adv_rush.season.isin(YEARS)].copy(), ["att", "yac", "brk_tkl"])
draft = pd.read_csv(rel("draft_picks", "draft_picks.csv"), low_memory=False)
charts = pd.read_csv(fetch(f"{NFLDATA}/draft_values.csv", "draft_values.csv")).set_index("pick")
contracts = pd.read_parquet(rel("contracts", "historical_contracts.parquet"))
ab_real = json.load(open(AB_REAL))["spreads"]

team_games = plays.game_id.nunique() * 2
dropbacks = plays[plays.qb_dropback == 1].copy()
dropbacks["qb"] = dropbacks.passer_player_id.fillna(dropbacks.rusher_player_id)
designed = plays[(plays.rush == 1) & (plays.qb_scramble == 0) & (plays.qb_kneel == 0)].copy()

# ---------------------------------------------------------------- points
out = {"source": "nflverse-data releases (play by play and expected points, participation, snap counts, PFR advanced "
                  "stats, players, draft picks, OverTheCap contracts) and nfldata's draft charts; PFF's 2020 WAR "
                  "totals from PFF's published summary",
       "made_by": "data/real-world/scripts/value_real.py",
       "use": "value model lane VM2 (docs/value-vs-real.md): real worth by job and by skill against the engine's "
              "value tables; a check, never in-game tuning",
       "seasons": f"{YEARS[0]}-{YEARS[-1]} regular seasons (pressure {PART_YEARS[0]}-{PART_YEARS[-1]}; draft "
                  f"{DRAFT_YEARS[0]}-{DRAFT_YEARS[1]})"}

pts = {}
mean = lambda s: r(s.mean(), 3)
pts["completion"] = mean(dropbacks[dropbacks.complete_pass == 1].epa)
pts["incompletion"] = mean(dropbacks[(dropbacks.incomplete_pass == 1) & (dropbacks.interception == 0)].epa)
pts["interception"] = mean(dropbacks[dropbacks.interception == 1].epa)
pts["sack"] = mean(dropbacks[dropbacks.sack == 1].epa)
pts["scramble"] = mean(dropbacks[dropbacks.qb_scramble == 1].epa)
pts["fumble_lost"] = mean(plays[plays.fumble_lost == 1].epa)
pts["breakup"] = r(pts["completion"] - pts["incompletion"], 3)
pts["interception_against_incompletion"] = r(pts["incompletion"] - pts["interception"], 3)
charted = dropbacks.merge(part, on=["game_id", "play_id"], how="inner")
charted = charted[charted.was_pressure.notna()].copy()
charted["pressured"] = charted.was_pressure.astype(str).str.lower().eq("true") | (charted.sack == 1)
clean = charted[~charted.pressured]
pressured = charted[charted.pressured]
pts["clean_dropback"] = mean(clean.epa)
pts["pressured_dropback"] = mean(pressured.epa)
pts["pressure"] = r(pts["clean_dropback"] - pts["pressured_dropback"], 3)
pts["pressure_share"] = r(charted.pressured.mean(), 3)
first10 = plays[(plays.down == 1) & (plays.ydstogo == 10) & plays.ep.notna() & plays.yardline_100.between(20, 80)]
pts["yard_first_and_ten"] = r(-np.polyfit(first10.yardline_100, first10.ep, 1)[0], 4)
runs = designed[designed.yards_gained.between(-5, 25)]
pts["yard_designed_run"] = r(np.polyfit(runs.yards_gained, runs.epa, 1)[0], 4)
yac = dropbacks[(dropbacks.complete_pass == 1) & dropbacks.yards_after_catch.notna() & (dropbacks.yards_after_catch <= 25)]
pts["yard_after_catch"] = r(np.polyfit(yac.yards_after_catch, yac.epa, 1)[0], 4)
pts["yard"] = YARD
pts["yard_note"] = "proposed, not confirmed: the worth of a yard gained or given up, between first and ten's slope and a designed run's"
rb_rush = adv_rush[adv_rush.att >= 100]
pts["yards_a_broken_tackle"] = r(np.polyfit(rb_rush.brk_tkl / rb_rush.att, rb_rush.yac / rb_rush.att, 1)[0], 2)
pts["yards_a_broken_tackle_note"] = ("a back's yards after contact a carry against his broken tackles a carry "
                                     "(PFR, 100+ carries): what one missed tackle costs the defense, proposed, not confirmed")
out["points"] = pts
thrown = dropbacks[(dropbacks.pass_attempt == 1) & (dropbacks.sack == 0)]
out["volume"] = {"team_games": int(team_games),
                 "dropbacks_a_team_game": r(len(dropbacks) / team_games, 2),
                 "designed_runs_a_team_game": r(len(designed) / team_games, 2),
                 "middle_throws_a_team_game": r((thrown.pass_location == "middle").sum() / team_games, 2),
                 "deep_share_of_targets": r((thrown[thrown.receiver_player_id.notna()].air_yards >= 20).mean(), 3)}

# ---------------------------------------------------------------- steps
steps = {}


def step(group, name, per_unit, unit, per_game, worth, n, min_sample, note=None, observed=None):
    e = {"true_spread": r(per_unit, 4), "unit": unit, "per_game": r(per_game, 2), "worth_each": r(worth, 3),
         "points_a_game": r(per_unit * per_game * worth, 3), "seasons": int(n), "min_sample": min_sample}
    if observed is not None:
        e["observed_spread"] = r(observed, 4)
    if note:
        e["note"] = note
    steps.setdefault(group, {})[name] = e


def per_play(df, key, min_n, value="epa"):
    g = df.groupby(["season", key]).agg(n=(value, "size"), m=(value, "mean"), v=(value, "var"),
                                        games=("game_id", "nunique")).reset_index()
    return g[g.n >= min_n]


qb = per_play(dropbacks, "qb", 300)
t, o = sd_true(qb.m, qb.v / qb.n)
step("QB", "passing", t, "EPA a dropback", (qb.n / qb.games).mean(), 1.0, len(qb), "QB, 300+ dropbacks",
     observed=o)
charted_qb = charted.groupby(["season", "qb"]).size().rename("all").reset_index()
for name, df in (("from_a_clean_pocket", clean), ("under_pressure", pressured)):
    g = per_play(df, "qb", 1).merge(charted_qb, on=["season", "qb"])
    g = g[g["all"] >= 250]
    t, o = sd_true(g.m, g.v / g.n)
    half = df[df.set_index(["season", "qb"]).index.isin(g.set_index(["season", "qb"]).index)].copy()
    half["h"] = half.groupby(["season", "qb"]).cumcount() % 2
    hm = half.groupby(["season", "qb", "h"]).epa.mean().unstack()
    step("QB", name, t, "EPA a dropback", (g.n / g.games).mean(), 1.0, len(g),
         f"QB, 250+ charted dropbacks {PART_YEARS[0]}-{PART_YEARS[-1]}",
         note=f"odd against even plays agree at r = {hm[0].corr(hm[1]):.2f}", observed=o)
    pressured_a_game = (g.n / g.games).mean()
qbs = set(zip(qb.season, qb.qb))
for name, df in (("scrambles", dropbacks[dropbacks.qb_scramble == 1]),
                 ("designed_runs", designed[[k in qbs for k in zip(designed.season, designed.rusher_player_id)]])):
    key = "qb" if "qb" in df else "rusher_player_id"
    g = df.groupby(["season", key]).epa.agg(["size", "sum", "var"]).reset_index().rename(columns={key: "qb"})
    m = qb[["season", "qb", "games"]].merge(g, on=["season", "qb"], how="left").fillna({"size": 0, "sum": 0, "var": 0})
    t, o = sd_true(m["sum"] / m.games, m["size"] * m["var"] / m.games ** 2)
    step("QB", name, t, "EPA a game", 1.0, 1.0, len(m), "QB, 300+ dropbacks", observed=o)
# Sacks a pressured dropback on the same pressure as the count a game (it took
# ab_real.json's spread on PFR's narrower pressure, against this count).
g = per_play(pressured.assign(sk=pressured.sack.astype(float)), "qb", 1, "sk").merge(charted_qb, on=["season", "qb"])
g = g[g["all"] >= 250]
t, o = sd_true(g.m, g.v / g.n)
step("QB", "sacks_under_pressure", t, "sacks a pressure", pressured_a_game,
     -(pts["sack"] - pressured[pressured.sack == 0].epa.mean()), len(g),
     f"QB, 250+ charted dropbacks {PART_YEARS[0]}-{PART_YEARS[-1]}",
     note="a sack against a pressured dropback that is not one", observed=o)

backs = designed[[k not in qbs for k in zip(designed.season, designed.rusher_player_id)]]
rb = per_play(backs, "rusher_player_id", 100).rename(columns={"rusher_player_id": "id"})
t, o = sd_true(rb.m, rb.v / rb.n)
step("RB", "running", t, "EPA a carry", (rb.n / rb.games).mean(), 1.0, len(rb), "back, 100+ designed carries",
     note="his line's share is in it", observed=o)
targets = dropbacks[dropbacks.receiver_player_id.notna() & (dropbacks.sack == 0)]
rec = per_play(targets, "receiver_player_id", 1).rename(columns={"receiver_player_id": "id"})
rbr = rb[["season", "id", "games"]].merge(rec, on=["season", "id"], suffixes=("_rb", ""))
rbr = rbr[rbr.n >= 20]
t, o = sd_true(rbr.m, rbr.v / rbr.n)
step("RB", "catching", t, "EPA a target", (rbr.n / rbr.games_rb).mean(), 1.0, len(rbr),
     "back, 100+ designed carries and 20+ targets", note="his quarterback's share is in it", observed=o)
pos = players.dropna(subset=["gsis_id"]).drop_duplicates("gsis_id").set_index("gsis_id")["position"]
rec["pos"] = rec.id.map(pos)
for p, name in (("WR", "WR"), ("TE", "TE")):
    x = rec[(rec.pos == p) & (rec.n >= 40)]
    t, o = sd_true(x.m, x.v / x.n)
    step(name, "catching", t, "EPA a target", (x.n / x.games).mean(), 1.0, len(x), f"{p}, 40+ targets",
         note="his quarterback's share is in it", observed=o)

# Defenders: PFR's season lines with PFF's position, snaps a game from the snap counts.
pff = players.dropna(subset=["pfr_id"]).drop_duplicates("pfr_id").set_index("pfr_id")["pff_position"]
d = adv_def[["season", "pfr_id", "tgt", "yds", "int", "prss", "comb", "m_tkl"]].copy()
sn = snaps.groupby(["season", "pfr_player_id"], as_index=False).agg(dsnap=("defense_snaps", "sum"),
                                                                     gp=("game_id", "nunique"))
d = d.merge(sn.rename(columns={"pfr_player_id": "pfr_id"}), on=["season", "pfr_id"], how="left")
d["pos"] = d.pfr_id.map(pff)
incomplete = pbp[(pbp.play_type == "pass") & (pbp.incomplete_pass == 1) & (pbp.interception == 0)]
pbu = pd.concat([incomplete[["season", c]].rename(columns={c: "gsis"})
                 for c in ("pass_defense_1_player_id", "pass_defense_2_player_id")]).dropna()
g2p = players.dropna(subset=["pfr_id", "gsis_id"]).drop_duplicates("gsis_id").set_index("gsis_id")["pfr_id"]
pbu["pfr_id"] = pbu.gsis.map(g2p)
pbu = pbu.dropna(subset=["pfr_id"]).groupby(["season", "pfr_id"]).size().rename("pbu").reset_index()
d = d.merge(pbu, on=["season", "pfr_id"], how="left").fillna({"pbu": 0})
per_target_yards = float(targets.yards_gained.fillna(0).var())
for p, group in (("CB", "CB"), ("S", "S"), ("LB", "LB"), ("ED", "EDGE"), ("DI", "DT")):
    x = d[d.pos == p]
    cov = x[(x.tgt >= 30) & (x.dsnap >= 200)]
    if group in ("CB", "S", "LB") and len(cov) > 20:
        tg = (cov.tgt / cov.gp).mean()
        ab = ab_real.get(f"{group.lower()}_yds_per_tgt")
        if ab:
            step(group, "coverage_yards", ab["sd_true"], "yards a target", tg, YARD, ab["n"], ab["min_sample"],
                 note="spread from ab_real.json; his pass rush's and scheme's share is in it")
        else:
            ypt = cov.yds / cov.tgt
            t, o = sd_true(ypt, per_target_yards / cov.tgt)
            step(group, "coverage_yards", t, "yards a target", tg, YARD, len(cov), f"{p}, 200+ snaps and 30+ targets",
                 note="his pass rush's and scheme's share is in it", observed=o)
        for name, col, worth in (("interceptions", "int", pts["interception_against_incompletion"]),
                                 ("breakups", "pbu", pts["breakup"])):
            ab = ab_real.get(f"{group.lower()}_{col}_per_tgt")
            if ab:
                step(group, name, ab["sd_true"], f"{name} a target", tg, worth, ab["n"], ab["min_sample"],
                     note="spread from ab_real.json")
            else:
                rate = cov[col] / cov.tgt
                pm = np.average(rate, weights=cov.tgt)
                t, o = sd_true(rate, pm * (1 - pm) / cov.tgt)
                step(group, name, t, f"{name} a target", tg, worth, len(cov), f"{p}, 200+ snaps and 30+ targets",
                     observed=o)
    tk = x[(x.dsnap >= 200) & ((x.comb + x.m_tkl) >= 30)]
    if len(tk) > 20:
        att = tk.comb + tk.m_tkl
        ab = ab_real.get(f"{group.lower()}_mtkl_pct")
        miss_worth = pts["yards_a_broken_tackle"] * YARD
        if ab:
            step(group, "missed_tackles", ab["sd_true"], "missed tackles a try", (att / tk.gp).mean(), miss_worth,
                 ab["n"], ab["min_sample"], note="spread from ab_real.json; a miss costs the yards a broken tackle adds")
        else:
            rate = tk.m_tkl / att
            pm = np.average(rate, weights=att)
            t, o = sd_true(rate, pm * (1 - pm) / att)
            step(group, "missed_tackles", t, "missed tackles a try", (att / tk.gp).mean(), miss_worth, len(tk),
                 f"{p}, 200+ snaps and 30+ tries", note="a miss costs the yards a broken tackle adds", observed=o)
    rush = x[x.dsnap >= 200]
    if group in ("EDGE", "DT", "LB") and len(rush) > 20:
        ab = ab_real.get(f"{group.lower()}_prss_per_snap")
        per = (rush.dsnap / rush.gp).mean()
        if ab:
            step(group, "pressures", ab["sd_true"], "pressures a snap", per, pts["pressure"], ab["n"], ab["min_sample"],
                 note="spread from ab_real.json; snaps are all his defensive snaps")
        else:
            rate = rush.prss / rush.dsnap
            pm = np.average(rate, weights=rush.dsnap)
            t, o = sd_true(rate, pm / rush.dsnap)
            step(group, "pressures", t, "pressures a snap", per, pts["pressure"], len(rush), f"{p}, 200+ snaps",
                 note="snaps are all his defensive snaps", observed=o)
out["steps"] = steps

# ---------------------------------------------------------------- the starting quarterback against fill-ins
tq = dropbacks.groupby(["season", "posteam", "qb"]).epa.agg(["size", "mean"]).reset_index()
tq["rank"] = tq.groupby(["season", "posteam"])["size"].rank(ascending=False, method="first")
st = tq[tq["rank"] == 1]
fill = tq[(tq["rank"] > 1) & (tq["size"] >= 50)]
ws, wf = np.average(st["mean"], weights=st["size"]), np.average(fill["mean"], weights=fill["size"])
out["qb_fill_in"] = {"starter_epa_a_dropback": r(ws, 3), "fill_in_epa_a_dropback": r(wf, 3),
                     "points_a_game": r((ws - wf) * out["volume"]["dropbacks_a_team_game"], 2),
                     "starters": int(len(st)), "fill_ins": int(len(fill)),
                     "note": "each team's dropback leader against its other quarterbacks with 50+ dropbacks"}

# ---------------------------------------------------------------- market
GROUPS = {"QB": ["QB"], "RB": ["RB"], "WR": ["WR"], "TE": ["TE"], "OT": ["LT", "RT"], "IOL": ["LG", "C", "RG"],
          "EDGE": ["ED"], "DT": ["IDL"], "LB": ["LB"], "CB": ["CB"], "S": ["S"]}
c = contracts[contracts.apy_cap_pct.notna() & contracts.years.notna() & (contracts.years > 0)]
rows = []
for s in YEARS:
    a = c[(c.year_signed <= s) & (s < c.year_signed + c.years)]
    a = a.sort_values("apy_cap_pct", ascending=False).drop_duplicates("player")
    for g, ps in GROUPS.items():
        n = 32 * SLOTS[g]
        x = a[a.position.isin(ps)].sort_values("apy_cap_pct", ascending=False)
        rows.append((s, g, x.head(n).apy_cap_pct.mean(), x.iloc[n:2 * n].apy_cap_pct.mean()))
mk = pd.DataFrame(rows, columns=["season", "group", "starter", "next"]).groupby("group")[["starter", "next"]].mean()
mk["above_min"] = mk.starter - VET_MIN
market = {g: {"slots": SLOTS[g], "starter_cap_share": r(mk.starter[g]), "next_cap_share": r(mk.next[g]),
              "above_min": r(mk.above_min[g]), "of_qb": r(mk.above_min[g] / mk.above_min["QB"], 3)}
          for g in SLOTS}
market["note"] = (f"contracts active each season {YEARS[0]}-{YEARS[-1]} (one per player, his highest), the top 32 "
                  f"per starting slot at each job as the starters, the next as their backups; above a veteran "
                  f"minimum of {VET_MIN} of the cap (proposed, not confirmed)")
out["market"] = market

# ---------------------------------------------------------------- draft
dp = draft[draft.season.between(*DRAFT_YEARS)].copy()
pfp = players.dropna(subset=["gsis_id"]).drop_duplicates("gsis_id").set_index("gsis_id")["pff_position"]
pfr = players.dropna(subset=["pfr_id"]).drop_duplicates("pfr_id").set_index("pfr_id")["pff_position"]
dp["pff"] = dp.gsis_id.map(pfp)
miss = dp.pff.isna()
dp.loc[miss, "pff"] = dp.loc[miss, "pfr_player_id"].map(pfr)
FALL = {"QB": "QB", "RB": "HB", "FB": "FB", "WR": "WR", "TE": "TE", "T": "T", "OT": "T", "G": "G", "OG": "G",
        "C": "C", "OL": "G", "DE": "ED", "OLB": "ED", "DT": "DI", "NT": "DI", "DL": "DI", "LB": "LB", "ILB": "LB",
        "CB": "CB", "DB": "CB", "S": "S", "SAF": "S", "FS": "S"}
miss = dp.pff.isna()
dp.loc[miss, "pff"] = dp.loc[miss, "position"].map(FALL)
TO_GROUP = {"QB": "QB", "HB": "RB", "WR": "WR", "TE": "TE", "T": "OT", "G": "IOL", "C": "IOL", "ED": "EDGE",
            "DI": "DT", "LB": "LB", "CB": "CB", "S": "S"}
dp["group"] = dp.pff.map(TO_GROUP)
years = dp.season.nunique()
slots = pd.Series(SLOTS)
dr = {}
for chart in ("otc", "johnson", "stuart"):
    dp["v"] = dp.pick.map(charts[chart])
    per = dp.groupby("group").v.sum() / years / slots
    dr[chart] = {g: r(per[g] / per["QB"], 3) for g in SLOTS}
first = dp[dp["round"] == 1].groupby("group").size() / years / slots
dr["first_round"] = {g: r(first[g] / first["QB"], 3) for g in SLOTS}
dr["note"] = (f"drafts {DRAFT_YEARS[0]}-{DRAFT_YEARS[1]}, PFF's position for each pick (players.csv, else the "
              "draft's), value a year per starting slot as a share of the quarterback's; charts from nfldata's "
              "draft_values.csv; the jobs where teams play more men than the slots count (backs, tight ends) read high")
out["draft"] = dr

# ---------------------------------------------------------------- PFF WAR (published summary)
out["war_2020_top32"] = {"QB": 53.3, "CB": 26.9, "S": 25.3, "EDGE": 7.46, "OT": 6.00, "DT": 4.31, "C": 2.53,
                         "note": "PFF WAR, the season total of the top 32 at each position in 2020, from PFF's "
                                 "published summary (pff.com is blocked from the cloud); the top 32 are every "
                                 "starter at quarterback and center but the best third at corner"}

with open(OUT, "w") as f:
    json.dump(out, f, indent=1)
    f.write("\n")
print(f"wrote {OUT}")
