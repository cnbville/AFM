"""A season's record read against who a team played (the schedule-weighed
win share behind a program's name, `world/program.rs`, `schedule_share`).

Reads the sportsdataverse cfb_schedules release (CFBD data):
https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfb_schedules
files cfb_schedules_YEAR.parquet (FBS and FCS from 2005, Division II and III
from 2021 or so).

Usage: python3 -I schedule_share.py DIR [OUT.json] YEAR ...

Each season, every completed game between two NCAA teams (any division,
bowls and playoffs too) is read as a win, a loss or a tie. Each team's
rating r (in logits) is fitted with the home field H on the season's games:
the home side wins with chance 1 / (1 + exp(-(r_home - r_away + H))), no
home field at a neutral site. A team's rating is pulled toward its
conference's level c by its division's within-conference spread s, and the
conference's level toward its division's m by the between-conference
spread b (an independent is a conference of its own); the division levels
and the home field sit about zero with a spread of 10, wide enough that
only the games place them. Both spreads are
fitted on the games themselves (empirical Bayes, Laplace's approximation),
so one season's few games can't send an unbeaten team to infinity, and a
conference's level comes from its games against the others.

The share is the chance it beats a team of its division picked at random,
on a neutral field: its record read against everyone at its level.

Prints each division's spreads and home field, then the FBS Power and
Group of 5 shares beside their plain win shares, and well-known seasons.
"""
import json
import sys

import numpy as np
import pandas as pd

DIVS = ["fbs", "fcs", "ii", "iii"]
INDEPENDENT = {"FBS Independents", "FCS Independents", "Independent DII", "Independent DIII"}


def power(conf, season):
    """The power conferences of the season (the BCS's automatic bids to
    2013, the Power 5 to 2023, the Power 4 after)."""
    if conf in ("SEC", "Big Ten", "Big 12", "ACC"):
        return True
    if conf in ("Pac-10", "Pac-12"):
        return season <= 2023
    if conf == "Big East":
        return season <= 2012
    return False


def season_games(path):
    g = pd.read_parquet(path)
    g = g[g.completed & g.home_points.notna() & g.away_points.notna()]
    g = g[g.home_division.isin(DIVS) & g.away_division.isin(DIVS)]
    return g


def fit(g, s0=None, b0=None, rounds=30):
    """One season's ratings, conference levels, division levels, home field
    and the two spreads by division: fitted on the games (`s0` and `b0`
    None), or held at the given spreads by division (one round)."""
    teams = {}
    for t, d, c in zip(pd.concat([g.home_id, g.away_id]), pd.concat([g.home_division, g.away_division]),
                       pd.concat([g.home_conference, g.away_conference])):
        teams.setdefault(t, (d, c))
    ids = sorted(teams)
    at = {t: k for k, t in enumerate(ids)}
    n = len(ids)
    groups = {}
    gid = []
    for t in ids:
        d, c = teams[t]
        key = (d, f"{c}#{t}" if (c in INDEPENDENT or c is None or (isinstance(c, float))) else c)
        gid.append(groups.setdefault(key, len(groups)))
    gid = np.array(gid)
    G = len(groups)
    gdiv = np.zeros(G, dtype=int)
    for (d, _), k in groups.items():
        gdiv[k] = DIVS.index(d)
    tdiv = gdiv[gid]
    D = len(DIVS)
    h = np.array([at[t] for t in g.home_id])
    a = np.array([at[t] for t in g.away_id])
    xh = np.where(g.neutral_site.values, 0.0, 1.0)
    y = np.where(g.home_points.values > g.away_points.values, 1.0,
                 np.where(g.home_points.values < g.away_points.values, 0.0, 0.5))
    P = n + G + D + 1
    fixed = s0 is not None
    s2 = np.array([s0[d] ** 2 for d in DIVS]) if fixed else np.full(D, 1.3 ** 2)
    b2 = np.array([b0[d] ** 2 for d in DIVS]) if fixed else np.full(D, 0.8 ** 2)
    if fixed:
        rounds = 1
    M2 = 100.0
    theta = np.zeros(P)
    for _ in range(rounds):
        for _ in range(50):
            r, c, m, H = theta[:n], theta[n:n + G], theta[n + G:n + G + D], theta[-1]
            z = r[h] - r[a] + H * xh
            p = 1.0 / (1.0 + np.exp(-z))
            e = y - p
            w = p * (1.0 - p)
            grad = np.zeros(P)
            hess = np.zeros((P, P))
            np.add.at(grad, h, e)
            np.add.at(grad, a, -e)
            grad[-1] = (e * xh).sum()
            # The games' curvature.
            np.add.at(hess, (h, h), w)
            np.add.at(hess, (a, a), w)
            np.add.at(hess, (h, a), -w)
            np.add.at(hess, (a, h), -w)
            hw = w * xh
            np.add.at(hess, (h, np.full_like(h, P - 1)), hw)
            np.add.at(hess, (np.full_like(h, P - 1), h), hw)
            np.add.at(hess, (a, np.full_like(a, P - 1)), -hw)
            np.add.at(hess, (np.full_like(a, P - 1), a), -hw)
            hess[-1, -1] += (w * xh * xh).sum()
            # Teams about their conference.
            ti = np.arange(n)
            gi = n + gid
            q = 1.0 / s2[tdiv]
            dr = r - c[gid]
            grad[ti] -= q * dr
            np.add.at(grad, gi, q * dr)
            np.add.at(hess, (ti, ti), q)
            np.add.at(hess, (gi, gi), q)
            np.add.at(hess, (ti, gi), -q)
            np.add.at(hess, (gi, ti), -q)
            # Conferences about their division.
            ci = n + np.arange(G)
            di = n + G + gdiv
            qb = 1.0 / b2[gdiv]
            dc = c - m[gdiv]
            grad[ci] -= qb * dc
            np.add.at(grad, di, qb * dc)
            np.add.at(hess, (ci, ci), qb)
            np.add.at(hess, (di, di), qb)
            np.add.at(hess, (ci, di), -qb)
            np.add.at(hess, (di, ci), -qb)
            # Divisions and the home field about zero (only keeps them finite).
            dd = n + G + np.arange(D)
            grad[dd] -= m / M2
            hess[dd, dd] += 1.0 / M2
            grad[-1] -= H / M2
            hess[-1, -1] += 1.0 / M2
            step = np.linalg.solve(hess, grad)
            theta += step
            if np.abs(step).max() < 1e-10:
                break
        cov = np.linalg.inv(hess)
        r, c, m = theta[:n], theta[n:n + G], theta[n + G:n + G + D]
        new_s2, new_b2 = s2.copy(), b2.copy()
        for d in range(D):
            tt = np.where(tdiv == d)[0]
            if len(tt) > 0:
                gg = n + gid[tt]
                v = (r[tt] - c[gid[tt]]) ** 2 + cov[tt, tt] + cov[gg, gg] - 2 * cov[tt, gg]
                new_s2[d] = v.mean()
            cg = np.where(gdiv == d)[0]
            if len(cg) > 1:
                ii = n + cg
                dd = n + G + d
                v = (c[cg] - m[d]) ** 2 + cov[ii, ii] + cov[dd, dd] - 2 * cov[ii, dd]
                new_b2[d] = v.mean()
        if fixed:
            break
        done = np.abs(new_s2 - s2).max() < 1e-6 and np.abs(new_b2 - b2).max() < 1e-6
        s2, b2 = new_s2, new_b2
        if done:
            break
    r = theta[:n]
    out = {}
    for d in range(D):
        tt = np.where(tdiv == d)[0]
        if len(tt) < 2:
            continue
        diff = r[tt][:, None] - r[tt][None, :]
        pr = 1.0 / (1.0 + np.exp(-diff))
        share = (pr.sum(axis=1) - 0.5) / (len(tt) - 1)
        for k, t in enumerate(tt):
            out[ids[t]] = share[k]
    inside = {DIVS[d]: int(((tdiv[h] == d) & (tdiv[a] == d)).sum()) for d in range(D)}
    return {"ids": ids, "teams": teams, "r": r, "share": out, "home": theta[-1],
            "s": np.sqrt(s2), "b": np.sqrt(b2), "n": {DIVS[d]: int((tdiv == d).sum()) for d in range(D)},
            "inside": inside}


def records(g):
    rec = {}
    for hh, aa, hp, ap in zip(g.home_id, g.away_id, g.home_points, g.away_points):
        for t, us, them in ((hh, hp, ap), (aa, ap, hp)):
            w, l = rec.get(t, (0.0, 0.0))
            rec[t] = (w + (us > them) + 0.5 * (us == them), l + (us < them) + 0.5 * (us == them))
    return rec


def main():
    D = sys.argv[1]
    out_path = sys.argv[2] if len(sys.argv) > 2 and sys.argv[2].endswith(".json") else None
    years = [int(y) for y in sys.argv[3 if out_path else 2:]]
    spreads = {d: {"s": [], "b": [], "home": [], "teams": [], "years": []} for d in DIVS}
    seasons = {y: season_games(f"{D}/cfb_schedules_{y}.parquet") for y in years}
    # First the spreads, fitted on each season's own games: a division's
    # season counts when the data holds its own schedule (40 teams or more,
    # four games a team inside the division), not only its games against
    # the division above.
    for y, g in seasons.items():
        f = fit(g)
        for k, d in enumerate(DIVS):
            if f["n"][d] >= 40 and f["inside"][d] >= 2 * f["n"][d]:
                spreads[d]["s"].append(float(f["s"][k]))
                spreads[d]["b"].append(float(f["b"][k]))
                spreads[d]["home"].append(float(f["home"]))
                spreads[d]["teams"].append(f["n"][d])
                spreads[d]["years"].append(y)
    within = {d: float(np.median(spreads[d]["s"])) if spreads[d]["s"] else 1.3 for d in DIVS}
    between = {d: float(np.median(spreads[d]["b"])) if spreads[d]["b"] else 0.8 for d in DIVS}
    # Then every season read at the medians, as the world reads its own.
    rows = []
    names = {}
    for y, g in seasons.items():
        f = fit(g, within, between)
        rec = records(g)
        for t, nm in zip(pd.concat([g.home_id, g.away_id]), pd.concat([g.home_team, g.away_team])):
            names[t] = nm
        for t, sh in f["share"].items():
            d, c = f["teams"][t]
            w, l = rec[t]
            rows.append({"season": y, "team": names.get(t, str(t)), "division": d, "conference": c,
                         "power": d == "fbs" and (power(c, y) or names.get(t) == "Notre Dame"),
                         "wins": w, "losses": l, "win": w / max(w + l, 1), "share": sh})
    df = pd.DataFrame(rows)
    res = {"source": "sportsdataverse cfb_schedules (CFBD), every completed game between NCAA teams, bowls and playoffs too",
           "seasons": years, "divisions": {}}
    print("Spreads by division (logits; median over the seasons that hold its schedule):")
    for d in DIVS:
        sp = spreads[d]
        if not sp["s"]:
            continue
        row = {"seasons": len(sp["s"]), "years": sp["years"], "within_conference_sd": round(float(np.median(sp["s"])), 3),
               "between_conference_sd": round(float(np.median(sp["b"])), 3),
               "home_field": round(float(np.median(sp["home"])), 3), "teams": int(np.median(sp["teams"]))}
        res["divisions"][d] = row
        print(f"  {d:4s} seasons {row['seasons']:2d} teams {row['teams']:3d} within {row['within_conference_sd']:.3f} "
              f"between {row['between_conference_sd']:.3f} home {row['home_field']:.3f}  "
              f"(within {min(sp['s']):.2f}-{max(sp['s']):.2f}, between {min(sp['b']):.2f}-{max(sp['b']):.2f})")
    fbs = df[df.division == "fbs"]
    tiers = {}
    print("FBS by tier: plain win share and the share read against the schedule:")
    for name, x in (("power", fbs[fbs.power]), ("group_of_5", fbs[~fbs.power])):
        tiers[name] = {"team_seasons": int(len(x)), "win": round(float(x.win.mean()), 3),
                       "share": round(float(x.share.mean()), 3)}
        print(f"  {name:10s} n {len(x):5d} win {x.win.mean():.3f} share {x.share.mean():.3f}")
    res["fbs_tiers"] = tiers
    print("FBS share by plain win share band (power / Group of 5):")
    bands = []
    for lo, hi in ((0.0, 0.25), (0.25, 0.42), (0.42, 0.58), (0.58, 0.75), (0.75, 0.9), (0.9, 1.01)):
        x = fbs[(fbs.win >= lo) & (fbs.win < hi)]
        pw, g5 = x[x.power], x[~x.power]
        b = {"win": [lo, min(hi, 1.0)], "power": round(float(pw.share.mean()), 3) if len(pw) else None,
             "power_n": int(len(pw)), "group_of_5": round(float(g5.share.mean()), 3) if len(g5) else None,
             "group_of_5_n": int(len(g5))}
        bands.append(b)
        print(f"  win {lo:.2f}-{min(hi, 1.0):.2f}: power {b['power']} ({b['power_n']}), Group of 5 {b['group_of_5']} ({b['group_of_5_n']})")
    res["fbs_by_win"] = bands
    known = [(2004, "Utah"), (2006, "Boise State"), (2009, "Boise State"), (2009, "TCU"), (2010, "TCU"),
             (2017, "UCF"), (2021, "Cincinnati"), (2023, "Liberty"), (2024, "Boise State"),
             (2017, "Georgia"), (2021, "Georgia"), (2023, "Michigan"), (2024, "Oregon"), (2024, "Penn State")]
    print("Seasons people remember:")
    ex = []
    for y, t in known:
        x = df[(df.season == y) & (df.team == t)]
        if len(x):
            v = x.iloc[0]
            ex.append({"season": y, "team": t, "record": f"{int(v.wins)}-{int(v.losses)}", "win": round(float(v.win), 3),
                       "share": round(float(v.share), 3), "power": bool(v.power)})
            print(f"  {y} {t:12s} {int(v.wins)}-{int(v.losses)} win {v.win:.3f} share {v.share:.3f}")
    res["examples"] = ex
    if out_path:
        with open(out_path, "w") as fh:
            json.dump(res, fh, indent=1)


if __name__ == "__main__":
    main()
