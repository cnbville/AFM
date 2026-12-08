"""College scoring, home-field edge and margins by division (research area 1).

Reads the sportsdataverse cfb_schedules release (CFBD data):
https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfb_schedules
files cfb_schedules_YEAR.parquet. It has FBS, FCS, D2 and D3 games with final scores.

Usage: python3 college_scores.py DIR 2014 2015 ... > college_scores.json
Only games between two teams of the same division, completed, regular season.

How far apart a division's teams are (realism audit item 6): each season,
least-squares team ratings in points with one home edge (none at a neutral
site), fitted on the largest set of teams linked by games. `game_sd` is a
game's margin about the ratings (a game's own luck), `rating_sd` the
ratings' spread with the fit's own noise taken out (how far apart the teams
truly are), `rating_r1` how a team's rating goes with its last season's.
"""
import json, sys
import numpy as np
import pandas as pd

D, years = sys.argv[1], [int(y) for y in sys.argv[2:]]
g = pd.concat([pd.read_parquet(f"{D}/cfb_sched_{y}.parquet") for y in years])
g = g[g.completed & (g.season_type == "regular") & (g.home_division == g.away_division) & g.home_points.notna()]
g["margin"] = g.home_points - g.away_points
g["absm"] = g.margin.abs()


def summ(x, home_only):
    h = x[~x.neutral_site] if home_only else x
    pts = pd.concat([x.home_points, x.away_points])
    return {"games": int(len(x)), "points_per_team_game": round(pts.mean(), 2), "points_sd": round(pts.std(), 2),
            "home_games": int(len(h)), "home_win": round((h.margin > 0).mean(), 3), "home_margin": round(h.margin.mean(), 2),
            "decided_by_8_or_less": round((x.absm <= 8).mean(), 3), "decided_by_28_plus": round((x.absm >= 28).mean(), 3),
            "shutout_share_of_team_games": round((pts == 0).mean(), 4)}


def ratings(x):
    """One season's least-squares team ratings: (ratings by team, luck sd, true sd)."""
    adj = {}
    for h, a in zip(x.home_id, x.away_id):
        adj.setdefault(h, set()).add(a)
        adj.setdefault(a, set()).add(h)
    seen, best = set(), set()
    for t in adj:
        if t in seen:
            continue
        comp, todo = set(), [t]
        while todo:
            u = todo.pop()
            if u not in comp:
                comp.add(u)
                todo.extend(adj[u] - comp)
        seen |= comp
        best = comp if len(comp) > len(best) else best
    x = x[x.home_id.isin(best) & x.away_id.isin(best)]
    teams = sorted(best)
    idx = {t: i for i, t in enumerate(teams)}
    n = len(teams)
    X = np.zeros((len(x), n + 1))
    for k, (h, a, neu) in enumerate(zip(x.home_id, x.away_id, x.neutral_site)):
        X[k, idx[h]], X[k, idx[a]], X[k, n] = 1.0, -1.0, 0.0 if neu else 1.0
    C = np.vstack([X, np.r_[np.ones(n), 0.0] * 1e3])
    sol = np.linalg.lstsq(C, np.r_[x.margin.to_numpy(float), 0.0], rcond=None)[0]
    luck = np.sqrt(((x.margin.to_numpy(float) - X @ sol) ** 2).sum() / max(len(x) - n, 1))
    cov = luck ** 2 * np.linalg.pinv(C.T @ C)[:n, :n]
    P = np.eye(n) - np.ones((n, n)) / n
    true_sd = np.sqrt(max(sol[:n].var() - np.trace(P @ cov @ P) / n, 0.0))
    return dict(zip(teams, sol[:n])), luck, true_sd


def spread(x):
    fits = {s: ratings(y) for s, y in x.groupby("season")}
    r1 = []
    for s in fits:
        if s + 1 in fits:
            a, b = fits[s][0], fits[s + 1][0]
            both = [t for t in a if t in b]
            if len(both) > 30:
                r1.append(np.corrcoef([a[t] for t in both], [b[t] for t in both])[0, 1])
    return {"margin_abs": round(x.absm.mean(), 2), "rating_sd": round(np.mean([f[2] for f in fits.values()]), 2),
            "game_sd": round(np.mean([f[1] for f in fits.values()]), 2),
            "rating_r1": round(float(np.mean(r1)), 2) if r1 else None}


out = {"source": "sportsdataverse cfb_schedules (CFBD), regular season, same-division games",
       "seasons": years, "divisions": {}}
for dv, x in g.groupby("home_division"):
    out["divisions"][dv] = {"all": {**summ(x, True), **spread(x)},
                            "by_season": {str(s): summ(y, True) for s, y in x.groupby("season")},
                            "conference_games_only": summ(x[x.conference_game], True)}
json.dump(out, sys.stdout, indent=1)
