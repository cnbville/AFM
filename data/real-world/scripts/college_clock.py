"""Where a college game's clock goes: how long plays last, how long until the next snap.

    python3 -I college_clock.py CFBFASTR_DIR ESPN_DIR OUT.json

Reads cfbfastR play-by-play (sportsdataverse-data release cfbfastR_cfb_pbp,
play_by_play_YEAR.parquet) and, for the seasons before 2014, ESPN's
(release espn_college_football_pbp, saved as e_YEAR.parquet). From October 2025 the official text of most
FBS games opens each play with the clock at the snap ("(14:37) No
Huddle-Shotgun ..."), while the feed's own clock is the one at the end of the
play, so a play's length and the seconds of game clock to the next snap are
both known. `match_check` prints the engine's seconds from snap to snap
beside these at the college levels.
"""

import json
import sys

import numpy as np
import pandas as pd

COLS = ["game_id", "period", "clock_minutes", "clock_seconds", "play_type", "play_text", "pos_team", "home_team", "away_team",
        "down", "distance", "yards_to_goal", "yards_gained", "home_team_division", "away_team_division", "season_type",
        "pos_score_diff_start", "game_row_number", "penalty_no_play"]
RUN = {"Rush", "Rushing Touchdown"}
PASS = {"Pass Reception", "Pass Completion", "Passing Touchdown", "Pass Incompletion", "Interception Return", "Interception Return Touchdown",
        "Sack", "Two Point Pass"}
FUM = {"Fumble Recovery (Opponent)", "Fumble Recovery (Own)", "Fumble", "Fumble Recovery (Opponent) Touchdown", "Fumble Return Touchdown",
       "Fumble Recovery (Own) Touchdown", "Safety"}
KICK = {"Punt": "punt", "Punt Return": "punt", "Punt Return Touchdown": "punt", "Blocked Punt": "punt", "Blocked Punt Touchdown": "punt",
        "Punt Team Fumble Recovery": "punt", "Field Goal Good": "fg", "Field Goal Missed": "fg", "Blocked Field Goal": "fg",
        "Blocked Field Goal Touchdown": "fg", "Kickoff": "ko", "Kickoff Return (Offense)": "ko", "Kickoff Return Touchdown": "ko"}


def load(folder, year, fbs=True):
    """Every row of the season's FBS v FBS games whose text has the snap's clock."""
    p = pd.read_parquet(f"{folder}/play_by_play_{year}.parquet", columns=COLS)
    if fbs:
        p = p[(p.home_team_division == "fbs") & (p.away_team_division == "fbs")]
    p = p[p.period.between(1, 4)].copy()
    m = p.play_text.str.extract(r"^\((\d\d):(\d\d)\)").astype(float)
    p["snap"] = m[0] * 60 + m[1]
    p["end"] = p.clock_minutes * 60 + p.clock_seconds
    share = p.snap.notna().groupby(p.game_id).transform("mean")
    p = p[share > 0.6]
    return p.sort_values(["game_id", "game_row_number"], kind="stable").reset_index(drop=True)


def kind(p):
    t, x = p.play_type, p.play_text.fillna("")
    k = pd.Series("other", index=p.index)
    k[t.isin(RUN)] = "run"
    k[t.isin(PASS)] = "pass"
    k[t == "Sack"] = "sack"
    k[t.isin(FUM)] = "fumble"
    k[t == "Pass Incompletion"] = "inc"
    k[t.isin({"Interception Return", "Interception Return Touchdown"})] = "int"
    for a, b in KICK.items():
        k[t == a] = b
    k[t == "Timeout"] = "timeout"
    k[t == "Penalty"] = "pen"
    k[x.str.contains("Kneel down")] = "kneel"
    k[x.str.contains("spike", case=False) & (k == "inc")] = "spike"
    return k


def rows(p):
    """One row a scrimmage play that counted: how it ended, its length and the seconds to the same side's next snap."""
    p["k"] = kind(p)
    x = p.play_text.fillna("")
    p["flag"] = x.str.contains("PENALTY") & ~x.str.contains("declined", case=False)
    p["fd"] = x.str.contains("1ST DOWN")
    p["oob"] = x.str.contains("out of bounds")
    p["td"] = p.play_type.str.contains("Touchdown")
    real = p[~p.k.isin(["timeout", "other"])].copy()
    # A timeout, or a break, between this play and the next.
    brk = p.k.isin(["timeout", "other"]).cumsum()
    real["brk"] = brk[real.index]
    g = real.groupby(["game_id", "period"])
    for c in ("snap", "k", "pos_team", "brk"):
        real["n_" + c] = g[c].shift(-1)
    real["dur"] = real.snap - real.end
    real["gap"] = real.end - real.n_snap
    real["half_left"] = real.end + np.where(real.period % 2 == 1, 900, 0)
    real["timeout"] = real.n_brk != real.brk
    return real


def ended(r):
    """How a play left the clock."""
    e = pd.Series("other", index=r.index)
    scr = r.k.isin(["run", "pass", "sack", "fumble", "kneel"])
    e[scr] = "in bounds"
    e[scr & r.fd] = "first down in bounds"
    e[scr & r.oob] = "out of bounds"
    e[r.k.isin(["inc", "spike"])] = "incomplete"
    e[r.flag] = "flag"
    e[r.k == "int"] = "turnover"
    e[r.td] = "score"
    e[r.pos_team != r.n_pos_team] = "change"
    e[r.timeout] = "timeout"
    for k in ("ko", "punt", "fg"):
        e[r.k == k] = k
    return e


def part(r):
    late = (r.period.isin([2, 4])) & (r.end <= 120)
    return np.select([late, (r.period == 4) & (r.end <= 420)], ["last 2:00", "Q4 7:00-2:00"], "normal")


def table(d, by, games):
    """Counts a game and mean seconds, keyed by `by`."""
    out = {}
    for key, v in d.groupby(by):
        name = " | ".join(key) if isinstance(key, tuple) else key
        out[name] = {"a_game": round(len(v) / games, 2), "length": round(v.dur.mean(), 2),
                     "to_next_snap": round(v.gap.mean(), 2), "snap_to_snap": round(v.s2s.mean(), 2)}
    return out


def as_match_check(r):
    """Seconds from a run or pass to the next snap, split as `match_check` splits the engine's (and nfl_situations.py
    the NFL's): by whether the play stopped the clock, why, and the time at its snap."""
    d = r[r.k.isin(["run", "pass", "sack", "inc", "spike"]) & r.s2s.between(0, 60)]
    half = d.snap + np.where(d.period % 2 == 1, 900, 0)
    when = np.select([half <= 120, (d.period == 4) & (half <= 420)], ["two_minute", "late"], "normal")
    why = np.select([d.td, d.flag, d.k.isin(["inc", "spike"]), d.oob], ["touchdown", "penalty", "incomplete", "out of bounds"], "running")
    out = {f"{a}_{b}": round(v, 1) for (a, b), v in d.groupby([why, when]).s2s.mean().items()}
    for b, v in d[why != "running"].groupby(when[why != "running"]).s2s.mean().items():
        out[f"stopped_{b}"] = round(v, 1)
    return out


def mixture(n):
    """A usual and a hurried snap, the same two for every team, and how often seven groups of teams hurry."""
    d = n[(n.k == "run") & n.gap.between(3, 50)]
    m = d.groupby("pos_team").gap.agg(["size", "mean"])
    m = m[m["size"] > 100]
    group = pd.qcut(m["mean"], 7, labels=False)
    g = d.pos_team.map(group)
    x, g = d.gap[g.notna()].to_numpy(), g.dropna().astype(int).to_numpy()
    at, sd, w = np.array([32.0, 20.0]), np.array([5.0, 7.0]), np.full(7, 0.3)
    for _ in range(300):
        p = np.exp(-(((x[:, None] - at) / sd) ** 2) / 2) / sd * np.stack([1 - w[g], w[g]], 1)
        p /= p.sum(1, keepdims=True)
        at = (p * x[:, None]).sum(0) / p.sum(0)
        sd = np.sqrt((p * (x[:, None] - at) ** 2).sum(0) / p.sum(0))
        w = np.bincount(g, p[:, 1]) / np.bincount(g)
    return {"usual": [round(at[0], 1), round(sd[0], 1)], "hurried": [round(at[1], 1), round(sd[1], 1)],
            "share_hurried_fastest_to_slowest_seventh": [round(v, 2) for v in w]}


def pace(r):
    """Snap to snap after a run in bounds, by the lead and the time."""
    d = r[(r.k == "run") & r.e.isin(["in bounds", "first down in bounds"])]
    lead = pd.cut(d.pos_score_diff_start, [-99, -17, -9, -1, 0, 8, 16, 99],
                  labels=["behind 17+", "behind 9-16", "behind 1-8", "tied", "ahead 1-8", "ahead 9-16", "ahead 17+"])
    q, e = d.period, d.end
    when = np.select([q == 1, q == 3, (q == 2) & (e > 120), q == 2, e > 600, e > 420, e > 180, e > 120],
                     ["Q1", "Q3", "Q2 to 2:00", "Q2 last 2:00", "Q4 15:00-10:00", "Q4 10:00-7:00", "Q4 7:00-3:00", "Q4 3:00-2:00"],
                     "Q4 last 2:00")
    t = d.assign(lead=lead, when=when).pivot_table(index="when", columns="lead", values="s2s", observed=False)
    return {k: {c: round(v, 1) for c, v in row.dropna().items()} for k, row in t.iterrows()}


def era(folder, espn, y):
    """The clock from the end of an in-bounds run to the end of the next play, a run, in normal time: every season's
    feed has it (the snap's clock only from October 2025)."""
    if y <= 2013:
        c = ["game_id", "period.number", "type.text", "text", "start.team.id", "start.down", "clock.minutes", "clock.seconds"]
        p = pd.read_parquet(f"{espn}/e_{y}.parquet", columns=c)
        p.columns = ["game", "per", "kind", "text", "off", "down", "m", "s"]
    else:
        c = ["game_id", "period", "play_type", "play_text", "pos_team", "down", "clock_minutes", "clock_seconds", "game_row_number"]
        p = pd.read_parquet(f"{folder}/play_by_play_{y}.parquet", columns=c).sort_values(["game_id", "game_row_number"])
        p = p.drop(columns="game_row_number")
        p.columns = ["game", "per", "kind", "text", "off", "down", "m", "s"]
    p = p[p.per.between(1, 4)].reset_index(drop=True)
    p["t"] = pd.to_numeric(p.m, errors="coerce") * 60 + pd.to_numeric(p.s, errors="coerce")
    # Games whose clock moves on most plays.
    p = p[p.t.groupby(p.game).transform("nunique") / p.groupby("game").t.transform("size") > 0.75]
    x, k = p.text.fillna(""), p.kind.fillna("")
    g = p.assign(k=k).groupby(["game", "per"])
    gap, nk, no, nd = p.t - g.t.shift(-1), g.k.shift(-1), g.off.shift(-1), g.down.shift(-1)
    run = (k == "Rush") & ~x.str.contains("enalty|PENALTY|out of bounds|TD|fumble|1ST down|1ST DOWN", regex=True)
    # No first down: they stopped the clock to 2022.
    ok = run & (p.off == no) & (nd > p.down) & (nk == "Rush") & gap.between(0, 75) & (p.t > 120) & ((p.per < 4) | (p.t > 420))
    # The ball changing hands: from a punt's or a kickoff's end to the end of the next run.
    q = (p.t > 150) & gap.between(0, 75) & (nk == "Rush")
    return {"games": int(p.game.nunique()), "run_to_run": round(gap[ok].mean(), 1),
            "after_punt": round(gap[q & k.str.startswith("Punt")].mean(), 1),
            "after_kickoff": round(gap[q & k.str.startswith("Kickoff")].mean(), 1),
            "after_interception": round(gap[q & k.str.contains("Interception")].mean(), 1)}


def plays(folder, years, fbs):
    """Runs and passes a team game by season, counted as college_game_targets.py counts them. FCS seasons before 2025 are
    left out: one FCS log in seven of 2022 (one in 15 of 2023, one in 25 of 2024) misses part of the game."""
    out = {}
    for y in years:
        p = pd.read_parquet(f"{folder}/play_by_play_{y}.parquet", columns=["game_id", "rush", "pass", "home_team_division", "away_team_division"])
        fcs = p.home_team_division.isna() & p.away_team_division.isna()
        p = p[(p.home_team_division == "fbs") & (p.away_team_division == "fbs") if fbs else fcs]
        n = ((p.rush == 1) | (p["pass"] == 1)).groupby(p.game_id).sum()
        out[y] = round(float(n.mean()) / 2, 1)
    return out


def main():
    folder, espn, path = sys.argv[1:4]
    r = pd.concat([rows(load(folder, y)) for y in (2025, 2026)], ignore_index=True)
    r["e"], r["part"], r["s2s"] = ended(r), part(r), r.snap - r.n_snap
    games = r.game_id.nunique()
    r = r[r.s2s.between(-1, 75)]
    k = r.assign(k=r.k.replace({"spike": "inc"}))
    n = k[(k.part == "normal") & k.e.isin(["in bounds", "first down in bounds"])]
    t = n.groupby("pos_team").s2s.agg(["size", "mean"])
    t = t[t["size"] > 100]["mean"]
    out = {
        "source": "cfbfastR play by play (sportsdataverse-data release cfbfastR_cfb_pbp), FBS v FBS games of 2025 and 2026 "
                  "whose text gives the clock at the snap; eras: the same and ESPN's college play by play "
                  "(espn_college_football_pbp) before 2014",
        "games": games,
        "by_ending": table(k[k.k.isin(["run", "pass", "sack", "inc", "punt", "fg", "ko"])], ["part", "e", "k"], games),
        "seconds_between_snaps": as_match_check(r),
        "normal_in_bounds_snap_to_snap": round(n.s2s.mean(), 2),
        "teams_snap_to_snap": {"teams": len(t), "sd": round(t.std(), 2),
                               "p5_25_50_75_95": [round(v, 1) for v in t.quantile([0.05, 0.25, 0.5, 0.75, 0.95])]},
        "slowest_and_fastest": {"slowest": t.sort_values().tail(8).round(1).to_dict(), "fastest": t.sort_values().head(8).round(1).to_dict()},
        "mixture": mixture(n),
        "pace_after_runs": pace(k),
        "plays_a_team_game": {"fbs": plays(folder, range(2014, 2027), True), "fcs": plays(folder, (2025, 2026), False)},
        "eras": {y: era(folder, espn, y) for y in range(2005, 2027)},
    }
    out["by_ending"] = {a: b for a, b in out["by_ending"].items() if b["a_game"] >= 0.05}
    with open(path, "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
