"""FBS head coach firings against the heat of the program's bar, 2010-2025.

The program's bar lane PB2 (`docs/design/program-bar.md`): the firing read
is sized on how often a real coach was forced out at each heat.

Reads the same sources as `coach_firings.py` (Wikipedia's "Coaching
changes" tables, YEAR.txt, and the sportsdataverse cfb_schedules release,
CFBD data 2005-2025) and replays `program_bar.py`'s bar on every program:
each season's mark is its rarest milestone's worth in its era, the bar moves
40% toward a better mark and 20% toward a worse one. Each head coach keeps
his own goodwill bank: it starts empty in his first season, a season above
the bar adds how far above, a season under it draws on the bank first, and
the bank keeps two thirds of itself a year. The heat is the shortfall the
bank doesn't cover.

Then each season with three or more seasons of bar before it is read by:
- heat band and the coach's season in the job;
- progress in his first three seasons (his win share against last season's);
- the big games: his record against teams ranked in the AP poll the week of
  the game, and the rival game (the opponent a program met last in its
  regular season most often, 2005-2025, six seasons or more);
- legacy: a national title or two or more conference titles in his years here;
- the last chance: the season after a coach was kept through one under the
  bar (`last_chance`).

Forced out is read as in `coach_firings.py` (fired, mutual, parted ways,
not renewed, reassigned, bought out, 15 August to 31 January).

Usage: python3 -I coach_heat.py WIKI_DIR SCHED_DIR OUT_JSON
"""

import importlib.util
import json
import os
import re
import sys

import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


cf = load("coach_firings")
pb = load("program_bar")

UP, DOWN, KEEP = pb.UP, pb.DOWN, pb.KEEP
HEAT = [(-1.0, 1e-9, "0"), (1e-9, 0.5, "0-0.5"), (0.5, 1.0, "0.5-1"), (1.0, 1.5, "1-1.5"), (1.5, 2.0, "1.5-2"), (2.0, 2.5, "2-2.5"), (2.5, 99.0, "2.5+")]


def heat_band(h):
    for lo, hi, name in HEAT:
        if lo <= h < hi:
            return name
    return "2.5+"


def events(wiki, teams):
    """Forced exits and each permanent coach's first season, by school key."""
    out, starts = {}, {}
    for y in cf.YEARS:
        text = open(os.path.join(wiki, f"{y}.txt")).read()
        for cells in cf.changes(text):
            school_cell, coach_cell, date_cell, reason, repl = cells[:5]
            school, target = cf.shown(school_cell)
            key = cf.norm(school)
            if key not in teams:
                key2 = cf.norm(re.sub(r"\s+football$", "", target))
                key2 = " ".join(key2.split()[:-1]) if key2 not in teams else key2
                key = key2 if key2 in teams else key
            d = cf.date_of(date_cell, y)
            coach = cf.LINK.sub(lambda m: m.group(2) or m.group(1), coach_cell).strip()
            rname = cf.LINK.sub(lambda m: m.group(2) or m.group(1), repl).strip()
            if key not in teams or d is None:
                continue
            yy, mm, dd = d
            season = yy if mm >= 8 else yy - 1
            if rname and "interim" not in rname.lower():
                starts.setdefault(key, set()).add(yy + 1 if mm >= 8 else yy)
            if "interim" in coach.lower():
                continue
            r = reason.lower()
            offseason = 2 <= mm <= 7 or (mm == 8 and dd < 15)
            if offseason:
                continue
            kind = "forced" if any(f in r for f in cf.FORCED) else "other"
            # In season: before the Sunday after rivalry week (about 22
            # November), as `coach_firings.py` reads it.
            if kind == "forced" and (mm < 11 or (mm == 11 and dd <= 22)) and mm >= 8:
                kind = "forced in season"
            out.setdefault((key, season), kind)
    return out, starts


def games(sched):
    s = pd.concat([pd.read_parquet(os.path.join(sched, f"cfb_schedules_{y}.parquet")) for y in range(2005, 2026)])
    s = s[(s.completed == True) & s.home_points.notna() & s.away_points.notna()]  # noqa: E712
    return s


def rivals(s):
    """Each FBS team's rival: the opponent of its last regular-season game
    most often, if six seasons or more."""
    last = {}
    reg = s[s.season_type == "regular"].sort_values("start_date")
    for r in reg.itertuples(index=False):
        for side, other in (("home", "away"), ("away", "home")):
            last[(r.season, getattr(r, f"{side}_team"))] = getattr(r, f"{other}_team")
    count = {}
    for (y, t), o in last.items():
        count.setdefault(t, {}).setdefault(o, 0)
        count[t][o] += 1
    out = {}
    for t, c in count.items():
        o, n = max(c.items(), key=lambda kv: kv[1])
        if n >= 6:
            out[t] = o
    return out


def big_games(s, rival):
    """Each FBS season's regular-season record against ranked teams, and
    the rival game's result (True won, False lost, None not played)."""
    out = {}
    reg = s[s.season_type == "regular"]
    for r in reg.itertuples(index=False):
        for side, other in (("home", "away"), ("away", "home")):
            if getattr(r, f"{side}_division") != "fbs":
                continue
            t, o = getattr(r, f"{side}_team"), getattr(r, f"{other}_team")
            won = getattr(r, f"{side}_points") > getattr(r, f"{other}_points")
            d = out.setdefault((r.season, t), {"rw": 0, "rl": 0, "rival": None})
            rank = getattr(r, f"{other}_rank")
            if not pd.isna(rank) and rank > 0:
                d["rw" if won else "rl"] += 1
            if rival.get(t) == o:
                d["rival"] = won
    return out


def worths(rec):
    """Each era's milestone worths, as `program_bar.py` counts them."""
    import math

    years = sorted({y for y, _ in rec})
    teams_by_year = {y: sum(1 for (yy, _) in rec if yy == y) for y in years}
    count = {}
    for (y, t), d in rec.items():
        e = pb.era(y)
        for m in pb.reached(d, y):
            count.setdefault(e, {}).setdefault(m, 0)
            count[e][m] += 1
    eras = {}
    for e in ("bcs", "four", "twelve"):
        ys = [y for y in years if pb.era(y) == e]
        n = sum(teams_by_year[y] for y in ys)
        n_tg = sum(teams_by_year[y] for y in ys if y >= 2022)
        eras[e] = {m: -math.log2(c / (n_tg if m == "title game" else n)) for m, c in count.get(e, {}).items() if (n_tg if m == "title game" else n)}
    return eras


FEATURES = ["heat", "season_1", "season_2", "legacy", "beat_ranked", "ranked_losses_no_win", "rival_lost", "rival_won", "progress"]
HEAT_SCALE = 0.4


def features(r):
    t = r["tenure"]
    gain = (r["wp"] - r["prev_wp"]) if r["prev_wp"] is not None else 0.0
    weight = {1: 1.0, 2: 2 / 3, 3: 1 / 3}.get(t, 0.0)
    import math

    return [
        1 - math.exp(-r["heat"] / HEAT_SCALE),
        1.0 if t == 1 else 0.0,
        1.0 if t == 2 else 0.0,
        min(r["legacy"], 2) / 2,
        1.0 if r["ranked_w"] >= 1 else 0.0,
        1.0 if r["ranked_w"] == 0 and r["ranked_l"] >= 2 else 0.0,
        1.0 if r["rival"] is False else 0.0,
        1.0 if r["rival"] is True else 0.0,
        weight * max(-0.3, min(0.3, gain)) / 0.3,
    ]


def fit(rows):
    """A logistic fit of forced out on the features (Newton's method, a
    small ridge so a thin cell stays finite)."""
    import numpy as np

    x = np.array([[1.0] + features(r) for r in rows])
    y = np.array([1.0 if r["forced"] else 0.0 for r in rows])
    b = np.zeros(x.shape[1])
    ridge = np.eye(x.shape[1]) * 0.5
    ridge[0, 0] = 0.0
    for _ in range(50):
        p = 1 / (1 + np.exp(-x @ b))
        g = x.T @ (y - p) - ridge @ b
        h = (x * (p * (1 - p))[:, None]).T @ x + ridge
        step = np.linalg.solve(h, g)
        b += step
        if np.abs(step).max() < 1e-8:
            break
    p = 1 / (1 + np.exp(-x @ b))
    cov = np.linalg.inv((x * (p * (1 - p))[:, None]).T @ x + ridge)
    se = np.sqrt(np.diag(cov))
    return {
        "note": "logistic: forced out on 1 - exp(-heat / 0.4), seasons 1 and 2 in the job, legacy (a national title counts 2, a conference title 1, capped at 2, over 2), beat a ranked team, two or more ranked losses and no ranked win, lost or won the rival game, progress (win share gain on last season, held to 0.3, over 0.3, weighed 1, 2/3, 1/3 in seasons 1-3); ridge 0.5",
        "seasons": len(rows),
        "forced": int(y.sum()),
        "intercept": round(float(b[0]), 3),
        "coefficients": {n: round(float(v), 3) for n, v in zip(FEATURES, b[1:])},
        "standard_errors": {n: round(float(v), 3) for n, v in zip(["intercept"] + FEATURES, se)},
        "predicted_forced": round(float(p.sum()), 1),
    }


def rate(rows):
    n = len(rows)
    k = sum(r["forced"] for r in rows)
    return {"seasons": n, "forced": k, "rate": round(k / n, 3) if n else None}


def last_chance(rows, shipped):
    """The season after a coach was kept through one under the bar (the
    prove-it year): how often he went after it, and one term fitted on top
    of the shipped fit (its sizes held) for coaches five seasons or more in
    the job at the down year: the down year's heat times this one's, both
    on the fit's bend. The review after the regular season, as
    `fit_after_the_season` reads it."""
    import math

    at = {(r["team"], r["season"]): r for r in rows}
    bend = lambda h: 1 - math.exp(-h / HEAT_SCALE)  # noqa: E731
    pairs = []
    for r in rows:
        if r["tenure"] is None or r["in_season"]:
            continue
        p = at.get((r["team"], r["season"] - 1))
        kept = p is not None and p["tenure"] is not None and r["tenure"] == p["tenure"] + 1 and not p["forced"]
        z = shipped["intercept"] + sum(shipped["coefficients"][n] * v for n, v in zip(FEATURES, features(r)))
        pairs.append((r, p if kept else None, z))

    def term(r, p):
        return bend(p["heat"]) * bend(r["heat"]) if p is not None and p["tenure"] >= 5 else 0.0

    b, h = 0.0, 1.0
    for _ in range(100):
        g = h = 0.0
        for r, p, z in pairs:
            x = term(r, p)
            q = 1 / (1 + math.exp(-(z + b * x)))
            g += x * ((1.0 if r["forced"] else 0.0) - q)
            h += x * x * q * (1 - q)
        b += g / h

    def cohort(keep):
        part = [(r, p, z) for r, p, z in pairs if p is not None and keep(r, p)]
        out = rate([r for r, _, _ in part])
        if part:
            out["shipped_fit"] = round(sum(1 / (1 + math.exp(-z)) for _, _, z in part) / len(part), 3)
            out["with_the_term"] = round(sum(1 / (1 + math.exp(-(z + b * term(r, p)))) for r, p, z in part) / len(part), 3)
        return out

    return {
        "note": "the season after a coach five seasons or more in the job was kept through one under the bar; forced out after the regular season; the term is fitted on top of fit_after_the_season with its sizes held",
        "term": {"down_year_heat_times_this_heat": round(b, 3), "standard_error": round(1 / math.sqrt(h), 3)},
        "kept_after_heat_0.5+_then_heat_0.12+": cohort(lambda r, p: p["tenure"] >= 5 and p["heat"] >= 0.5 and r["heat"] >= 0.12),
        "kept_after_heat_0.5+_then_under_0.12": cohort(lambda r, p: p["tenure"] >= 5 and p["heat"] >= 0.5 and r["heat"] < 0.12),
        "kept_after_heat_1+_then_heat_0.12+": cohort(lambda r, p: p["tenure"] >= 5 and p["heat"] >= 1.0 and r["heat"] >= 0.12),
        "short_0.5+_covered_by_goodwill_or_titles_then_heat_0.12+": cohort(
            lambda r, p: p["tenure"] >= 5 and p["bar"] - p["mark"] >= 0.5 and (p["bank"] > 0.1 or p["legacy"] > 0) and r["heat"] >= 0.12
        ),
        "three_seasons_in_kept_after_heat_0.5+_then_heat_0.12+": cohort(lambda r, p: p["tenure"] >= 3 and p["heat"] >= 0.5 and r["heat"] >= 0.12),
    }


def main():
    wiki, sched, out_path = sys.argv[1:4]
    rec = pb.seasons(sched)
    eras = worths(rec)
    by_key = {}
    for (y, t), d in rec.items():
        by_key[(y, cf.norm(t))] = (t, d)
    teams = {k for _, k in by_key}
    exits, starts = events(wiki, teams)
    s = games(sched)
    rival = rivals(s)
    big = big_games(s, rival)
    names = sorted({t for (_, t) in rec})
    rows = []
    for t in names:
        key = cf.norm(t)
        path = sorted((y, d) for (y, tt), d in rec.items() if tt == t)
        bar, bank, seen, first = None, 0.0, 0, None
        legacy = 0
        for y, d in path:
            w = eras[pb.era(y)] if y >= 2010 or pb.era(y) != "bcs" else eras["bcs"]
            mk = max([w[m] for m in pb.reached(d, y) if m in w] + [0.0])
            firsts = [f for f in starts.get(key, ()) if f <= y]
            this_first = max(firsts) if firsts else None
            if this_first != first:
                bank, legacy, first = 0.0, 0, this_first
            # A coach here since before 2010 (no change on the pages): from
            # 2012 he is in his third season or later.
            tenure = y - first + 1 if first is not None else (3 if y >= 2012 else None)
            if bar is None:
                bar, seen = mk, 1
                continue
            gap = mk - bar
            short = max(-gap, 0.0)
            paid = min(bank, short)
            heat = short - paid
            bank_before = bank
            if seen >= 3 and y >= 2010:
                e = exits.get((key, y))
                b = big.get((y, t), {"rw": 0, "rl": 0, "rival": None})
                prev = rec.get((y - 1, t))
                rows.append({
                    "season": y,
                    "team": t,
                    "mark": mk,
                    "bar": bar,
                    "bank": bank_before,
                    "heat": heat,
                    "tenure": tenure,
                    "wp": d["w"] / (d["w"] + d["l"]),
                    "prev_wp": prev["w"] / (prev["w"] + prev["l"]) if prev else None,
                    "ranked_w": b["rw"],
                    "ranked_l": b["rl"],
                    "rival": b["rival"],
                    "legacy": legacy,
                    "forced": e in ("forced", "forced in season"),
                    "in_season": e == "forced in season",
                })
            bank = KEEP * (bank - paid) + max(gap, 0.0)
            bar += (UP if gap > 0 else DOWN) * gap
            seen += 1
            if d["title"]:
                legacy += 2
            elif d["ct"]:
                legacy += 1

    def bands(part):
        return {name: rate([r for r in part if heat_band(r["heat"]) == name]) for _, _, name in HEAT}

    known = [r for r in rows if r["tenure"] is not None]
    late = [r for r in known if r["tenure"] >= 3]
    early = [r for r in known if r["tenure"] <= 3]
    hot = [r for r in late if r["heat"] >= 1.0]
    warm = [r for r in late if 1e-9 <= r["heat"] < 1.0]
    table = {
        "source": "Wikipedia FBS coaching changes 2010-2025 x sportsdataverse cfb_schedules (CFBD); scripts/coach_heat.py",
        "sizes": {"up": UP, "down": DOWN, "bank_keeps": round(KEEP, 3), "note": "the bar's proposed sizes, not confirmed"},
        "seasons": len(rows),
        "with_tenure": len(known),
        "by_heat": bands(known),
        "by_heat_season_3_on": bands(late),
        "by_heat_and_season": {str(k): bands([r for r in known if min(r["tenure"], 4) == k]) for k in (1, 2, 3, 4)},
        "progress_seasons_1_to_3": {
            "heat_0.5+_and_0.15+_better_than_last_season": rate([r for r in early if r["heat"] >= 0.5 and r["prev_wp"] is not None and r["wp"] - r["prev_wp"] >= 0.15]),
            "heat_0.5+_and_about_the_same": rate([r for r in early if r["heat"] >= 0.5 and r["prev_wp"] is not None and abs(r["wp"] - r["prev_wp"]) < 0.15]),
            "heat_0.5+_and_0.15+_worse": rate([r for r in early if r["heat"] >= 0.5 and r["prev_wp"] is not None and r["wp"] - r["prev_wp"] <= -0.15]),
        },
        "big_games_season_3_on": {
            "heat_1+_beat_a_ranked_team": rate([r for r in hot if r["ranked_w"] >= 1]),
            "heat_1+_no_ranked_win_two_or_more_ranked_losses": rate([r for r in hot if r["ranked_w"] == 0 and r["ranked_l"] >= 2]),
            "heat_1+_no_ranked_games": rate([r for r in hot if r["ranked_w"] + r["ranked_l"] == 0]),
            "heat_under_1_beat_a_ranked_team": rate([r for r in warm if r["ranked_w"] >= 1]),
            "heat_under_1_no_ranked_win_two_or_more_ranked_losses": rate([r for r in warm if r["ranked_w"] == 0 and r["ranked_l"] >= 2]),
            "heat_1+_won_the_rival_game": rate([r for r in hot if r["rival"] is True]),
            "heat_1+_lost_the_rival_game": rate([r for r in hot if r["rival"] is False]),
            "heat_under_1_won_the_rival_game": rate([r for r in warm if r["rival"] is True]),
            "heat_under_1_lost_the_rival_game": rate([r for r in warm if r["rival"] is False]),
        },
        "legacy_season_3_on": {
            "heat_1+_a_national_title_or_two_conference_titles_here": rate([r for r in hot if r["legacy"] >= 2]),
            "heat_1+_one_conference_title_here": rate([r for r in hot if r["legacy"] == 1]),
            "heat_1+_none": rate([r for r in hot if r["legacy"] == 0]),
        },
        "bank_season_3_on": {
            "heat_shortfall_1+_bank_covered_some": rate([r for r in late if r["bar"] - r["mark"] >= 1.0 and r["bank"] > 0.3]),
            "heat_shortfall_1+_bank_empty": rate([r for r in late if r["bar"] - r["mark"] >= 1.0 and r["bank"] <= 0.3]),
        },
    }
    table["fit"] = fit(known)
    # The review after the regular season: the coaches still there that
    # Sunday, forced out at it or after.
    after = [dict(r, forced=r["forced"] and not r["in_season"]) for r in known if not r["in_season"]]
    table["fit_after_the_season"] = fit(after)
    table["last_chance"] = last_chance(rows, table["fit_after_the_season"])
    json.dump(table, open(out_path, "w"), indent=1)
    print(json.dumps({k: v for k, v in table.items() if k != "source"}, indent=1))


if __name__ == "__main__":
    main()
