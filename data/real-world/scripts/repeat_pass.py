"""What a pass that worked today is worth the next time, whether offenses go
back to it, and how coverage answers it, real NFL and the match engine on one
fit (section 12, topic 12's answer to a repeated pass, 2026-12-24).

Real: nflverse release files in DIR (https://github.com/nflverse/nflverse-data/releases):
  play_by_play_YEAR.parquet and pbp_participation_YEAR.parquet
for 2022-2025, regular seasons, spikes out. The call isn't charted, so a pass
is known by the route of the man thrown to (participation's `route`; 2022's
twelve names and 2023's on read as one list of ten, `ROUTES`), the coverage
and the rushers by the same file.
Engine: the rows `match_check` writes with AFM_GASH=file.csv.

"next": the EPA (kept in -6 to 6) and yards of a target against, all from this
game before the snap:
  same     the route's own EPA so far past its usual, over its targets plus one
  other    the same for every other route
  overuse  how much more of today's targets it has had than its season's share
with the route, the down, distance and field position, and both teams' other
games on that route held.
"back": how much more often the offense throws a route (as a share of its
usual share) for a point of EPA it has gained on it today, and how much of
today's share so far carries on.
"answers": the two-high, man and five-rusher shares against how much each kind
of route has hurt today (EPA a dropback past the usual, over the dropbacks so
far plus five), with the situation, both teams' seasons and the same answer so
far today held.
Errors, in brackets beside each number, are clustered by team game.

Usage: python3 -I repeat_pass.py real DIR > repeat_pass.json
       python3 -I repeat_pass.py rows FILE.csv
Development checks only, never in-game tuning.
"""
import json, sys
import numpy as np
import pandas as pd

ROUTES = {
    "hitch": ["HITCH/CURL", "HITCH", "curl", "hitch", "sit"], "in": ["IN/DIG", "IN", "dig"],
    "screen": ["SCREEN", "screen", "bubble"], "out": ["QUICK OUT", "OUT", "DEEP OUT", "out", "comeback"],
    "slant": ["SLANT", "slant"], "go": ["GO", "go", "fade", "seam"], "post": ["POST", "post"],
    "flat": ["SWING", "FLAT", "flat", "swing", "check-release"], "corner": ["CORNER", "corner"],
    "cross": ["SHALLOW CROSS/DRAG", "CROSS", "drag"]}
FAMILY = {name: f for f, names in ROUTES.items() for name in names}
KINDS = {"slants, crosses, hitches": ["slant", "cross", "hitch"], "gos, posts, corners": ["go", "post", "corner"],
         "outs, flats": ["out", "flat"], "digs": ["in"], "screens": ["screen"]}
TWO = {"COVER_2", "COVER_4", "COVER_6", "2_MAN"}
ONE = {"COVER_0", "COVER_1", "COVER_3"}


def code(v):
    return pd.factorize(v)[0]


def real(path):
    out = []
    for y in range(2022, 2026):
        p = pd.read_parquet(f"{path}/play_by_play_{y}.parquet", columns=[
            "game_id", "play_id", "season_type", "posteam", "defteam", "down", "ydstogo", "yardline_100", "qtr",
            "score_differential", "epa", "yards_gained", "qb_dropback", "qb_spike"])
        q = pd.read_parquet(f"{path}/pbp_participation_{y}.parquet", columns=[
            "nflverse_game_id", "play_id", "route", "defense_man_zone_type", "defense_coverage_type",
            "number_of_pass_rushers"]).rename(columns={"nflverse_game_id": "game_id"})
        d = p[p.season_type == "REG"].merge(q, on=["game_id", "play_id"], how="left")
        out.append(d.assign(off=d.posteam + str(y), de=d.defteam + str(y)))
    d = pd.concat(out)
    d = d[(d.qb_dropback == 1) & (d.qb_spike == 0) & d.down.notna() & d.epa.notna()].copy()
    c = d.defense_coverage_type
    d["two"] = np.where(c.isin(TWO), 1.0, np.where(c.isin(ONE), 0.0, np.nan))
    d["man"] = d.defense_man_zone_type.map({"MAN_COVERAGE": 1.0, "ZONE_COVERAGE": 0.0})
    d["five"] = np.where(d.number_of_pass_rushers > 0, (d.number_of_pass_rushers >= 5) * 1.0, np.nan)
    d["fam"] = d.route.map(FAMILY)
    d = d.rename(columns={"game_id": "g", "qtr": "q", "ydstogo": "togo", "yardline_100": "yl",
                          "score_differential": "sd", "yards_gained": "yds"})
    return d.sort_values(["g", "play_id"]).reset_index(drop=True)


def rows(path):
    d = pd.read_csv(path)
    d = d[d.run == 0].reset_index(drop=True)
    d["fam"] = d.route.map(FAMILY)
    d.loc[d.target == 0, "fam"] = None
    return d.astype({"off": str, "de": str})


def within(v, groups, rounds=8):
    v = np.asarray(v, float).copy()
    for _ in range(rounds):
        for k in groups:
            v -= (np.bincount(k, v) / np.maximum(np.bincount(k), 1))[k]
    return v


def fit(cols, y, cluster, names):
    x = np.column_stack(cols)
    inv = np.linalg.inv(x.T @ x)
    w = inv @ x.T @ y
    e = y - x @ w
    u = np.column_stack([np.bincount(cluster, x[:, j] * e) for j in range(x.shape[1])])
    se = np.sqrt(np.diag(inv @ (u.T @ u) @ inv))
    return {n: [round(float(a), 4), round(float(s), 4)] for n, a, s in zip(names, w, se)}


def so_far(v, by):
    return v.groupby(by).cumsum() - v


def situation(d, score=False):
    s = d.down.clip(upper=4).astype(int) * 1000 + np.digitize(d.togo, [2.5, 6.5, 9.5]) * 100
    s = s + np.digitize(d.yl, [10.5, 20.5, 50.5]) * 10
    return code(s + np.digitize(d.sd, [-8.5, -0.5, 0.5, 8.5]) if score else s)


def elsewhere(t, team):
    """A team's EPA on each route in its other games, past the league's."""
    a = t.groupby([team, "fam"]).e.agg(["sum", "count"])
    b = t.groupby([team, "fam", "g"]).e.agg(["sum", "count"])
    a = a.reindex(pd.MultiIndex.from_frame(t[[team, "fam"]])).to_numpy()
    b = b.reindex(pd.MultiIndex.from_frame(t[[team, "fam", "g"]])).to_numpy()
    m = t.fam.map(t.groupby("fam").e.mean()).to_numpy()
    return (a[:, 0] - b[:, 0] + 20 * m) / (a[:, 1] - b[:, 1] + 20) - m


def report(d):
    fams = list(ROUTES)
    d["e"] = d.epa.clip(-6, 6)
    t = d[d.fam.notna()].copy()
    team = [t.g, t.off]
    past = t.e - t.fam.map(t.groupby("fam").e.mean())
    own, n = so_far(past, team + [t.fam]), t.groupby(["g", "off", "fam"]).cumcount()
    every, m = so_far(past, team), t.groupby(["g", "off"]).cumcount()
    usual = t.groupby(["off", "fam"]).e.transform("count") / t.groupby("off").e.transform("count")
    cols = [own / (n + 1), (every - own) / (m - n + 3), (n - usual * m) / (m + 5), elsewhere(t, "off"), elsewhere(t, "de")]
    sit, game = situation(t), code(t.g.astype(str) + t.off)
    nxt = {}
    for least in (1, 2):
        s = (n >= least).to_numpy()
        held = [code(sit[s]), code(t.fam[s])]
        x = [within(np.asarray(v)[s], held) for v in cols]
        for name, y in (("epa", t.e), ("yards", t.yds)):
            got = fit(x, within(y.to_numpy()[s], held), code(game[s]), ["same", "other", "overuse", "offense", "defense"])
            nxt[f"{name}, {least} or more today"] = {"targets": int(s.sum()), **got}
    # Which route next: every route a row, for targets after the fourth.
    league = np.array([(t.fam == f).mean() for f in fams])
    season = t.groupby(["off", "fam"]).size().unstack(fill_value=0)[fams]
    games = t.groupby(["off", "g", "fam"]).size().unstack(fill_value=0)[fams]
    at = {f: i for i, f in enumerate(fams)}
    y, won, used, share, who = [], [], [], [], []
    for k, ((g, o), x) in enumerate(t.assign(past=past).groupby(["g", "off"], sort=False)):
        ex = season.loc[o].to_numpy() - games.loc[(o, g)].to_numpy() + 20 * league
        ex = ex / ex.sum()
        epa, count = np.zeros(len(fams)), np.zeros(len(fams))
        for f, e in zip(x.fam.map(at), x.past):
            if count.sum() >= 4:
                y.append(np.arange(len(fams)) == f)
                won.append(ex * epa / (count + 2))
                used.append(ex * (count / count.sum() - ex))
                share.append(ex)
                who.append(np.full(len(fams), k))
            epa[f] += e
            count[f] += 1
    y, won, used, share, who = (np.concatenate(v).astype(float) for v in (y, won, used, share, who))
    held = [np.tile(np.arange(len(fams)), len(y) // len(fams))]
    back = fit([within(v, held) for v in (won, used, share)], within(y, held), who.astype(int), ["worked", "used", "usual"])
    # The coverage and the rush.
    by = [d.g, d.off]
    seen = d.groupby(["g", "off"]).cumcount()
    hurt = []
    for fs in list(KINDS.values()):
        v = pd.Series(np.where(d.fam.isin(fs), d.e - d.e.mean(), 0.0), index=d.index)
        hurt.append(so_far(v, by) / (seen + 5))
    v = pd.Series(np.where(d.fam.notna(), 0.0, d.e - d.e.mean()), index=d.index)
    hurt.append(so_far(v, by) / (seen + 5))
    sit, answers = situation(d, True), {}
    for name, a in (("two-high", d.two), ("man", d.man), ("five or more rushers", d.five)):
        off = a - a.groupby(sit).transform("mean")
        known = off.notna().astype(float)
        mine = so_far(off.fillna(0), by) / so_far(known, by).clip(lower=1)
        s = (a.notna() & (seen >= 6)).to_numpy()
        held = [code(v[s]) for v in (sit, d.off.to_numpy(), d.de.to_numpy(), d.q.clip(upper=4).to_numpy())]
        got = fit([within(np.asarray(v)[s], held) for v in hurt + [mine]], within(a.to_numpy()[s], held),
                  code((d.g.astype(str) + d.off).to_numpy()[s]), list(KINDS) + ["no route", "so far"])
        answers[name] = {"share": round(float(a.mean()), 3), **got}
    return {"targets": len(t), "games": int(t.g.nunique()), "routes": {f: round(float(x), 3) for f, x in zip(fams, league)},
            "next": nxt, "back": back, "answers": answers}


if __name__ == "__main__":
    mode, path = sys.argv[1], sys.argv[2]
    out = {}
    if mode == "real":
        out["source"] = "nflverse play-by-play and participation, regular seasons 2022-2025 (dropbacks)"
        out["note"] = "each number is [size, standard error]; what it is, and how it is made, is in scripts/repeat_pass.py"
    out.update(report(real(path) if mode == "real" else rows(path)))
    print(json.dumps(out, indent=1))
