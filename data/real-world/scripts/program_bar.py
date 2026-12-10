"""The program's bar replayed on real FBS seasons (design doc program-bar.md).

Reads the sportsdataverse cfb_schedules release (CFBD data,
cfb_schedules_YEAR.parquet 2005-2025) and:
1. counts how many FBS teams reach each milestone each season (bowl,
   winning season, 9, 10 and 11 wins, conference title game, conference
   title, playoff, each playoff round, national title game and title),
   so each milestone's worth is how rare it is: -log2(share);
2. replays the proposed bar on every program: each season's mark is the
   rarest milestone reached; the bar moves 40% of the way up toward a
   better mark and 20% of the way down toward a worse one; seasons above
   the bar fill a goodwill bank that keeps two thirds a year and pays a
   shortfall first; the heat is the shortfall the bank doesn't cover.

Conference titles here are title game wins only (a conference with no
game that season has no champion here). The 4-team playoff era is
2014-2023, the 12-team 2024-2026; the 24-team field from 2027 is
projected from its size (24 of 136 teams, 16 reach the second round).

Sizes are the design's proposals, not confirmed.

Usage: python3 -I program_bar.py SCHED_DIR OUT_JSON
"""

import json
import math
import os
import sys

import pandas as pd

UP, DOWN, KEEP = 0.4, 0.2, 2 / 3
NAMES = ["Clemson", "Boise State", "James Madison", "Vanderbilt", "Penn State", "LSU", "Indiana", "Florida", "Auburn", "Michigan"]


def seasons(sched):
    s = pd.concat([pd.read_parquet(os.path.join(sched, f"cfb_schedules_{y}.parquet")) for y in range(2005, 2026)])
    s = s[s.completed == True]  # noqa: E712
    out = {}
    for r in s.itertuples(index=False):
        if pd.isna(r.home_points) or pd.isna(r.away_points):
            continue
        notes = r.notes if isinstance(r.notes, str) else ""
        conf_game = "Championship" in notes and r.season_type == "regular" and "FCS" not in notes
        cfp = r.playoff_competition == "cfp" or "College Football Playoff" in notes
        bcs_final = r.season_type == "postseason" and "BCS National Championship" in notes
        for side, other in (("home", "away"), ("away", "home")):
            if getattr(r, f"{side}_division") != "fbs":
                continue
            d = out.setdefault((r.season, getattr(r, f"{side}_team")), {"w": 0, "l": 0, "bowl": False, "tg": False, "ct": False, "rounds": set(), "final": False, "title": False})
            won = getattr(r, f"{side}_points") > getattr(r, f"{other}_points")
            d["w" if won else "l"] += 1
            if r.season_type == "postseason":
                d["bowl"] = True
            if conf_game:
                d["tg"] = True
                d["ct"] |= won
            if cfp:
                if isinstance(r.playoff_round_name, str):
                    d["rounds"].add(r.playoff_round_name)
                    if r.playoff_round_name == "National Championship":
                        d["final"] = True
                        d["title"] = won
                if "National Championship" in notes:
                    d["final"] = True
                    d["title"] = won
            if bcs_final:
                d["final"] = True
                d["title"] = won
    # Seasons with no title game in the data (CFBD's notes name them from
    # 2022): the best conference record is the champion.
    reg = s[(s.season_type == "regular") & (s.conference_game == True) & (s.home_conference == s.away_conference) & (s.home_division == "fbs")]  # noqa: E712
    with_game = {(y, c) for (y, c), d in ((k, v) for k, v in {(r.season, r.home_conference): 1 for r in reg.itertuples(index=False) if isinstance(r.notes, str) and "Championship" in r.notes}.items())}
    table = {}
    for r in reg.itertuples(index=False):
        if (r.season, r.home_conference) in with_game:
            continue
        hw = r.home_points > r.away_points
        for team, won in ((r.home_team, hw), (r.away_team, not hw)):
            t = table.setdefault((r.season, r.home_conference), {}).setdefault(team, [0, 0])
            t[0 if won else 1] += 1
    for (y, c), teams in table.items():
        best = max(w / max(w + l, 1) for w, l in teams.values())
        for team, (w, l) in teams.items():
            if w / max(w + l, 1) == best and (y, team) in out:
                out[(y, team)]["ct"] = True
    return {k: v for k, v in out.items() if v["w"] + v["l"] >= 6}


def era(y):
    return "bcs" if y < 2014 else ("four" if y < 2024 else "twelve")


def reached(d, y):
    """Milestones a season reached."""
    m = set()
    if d["bowl"]:
        m.add("bowl")
    if d["w"] > d["l"]:
        m.add("winning season")
    for k in (9, 10, 11):
        if d["w"] >= k:
            m.add(f"{k} wins")
    if d["tg"]:
        m.add("title game")
    if d["ct"]:
        m.add("conference title")
    if d["rounds"]:
        m.add("playoff")
    for name, key in (("Quarterfinal", "quarterfinal"), ("Semifinal", "semifinal"), ("National Championship", "final")):
        if name in d["rounds"]:
            m.add(key)
    if d["final"]:
        m.add("final")
    if d["title"]:
        m.add("national title")
    return m


def main():
    sched, out = sys.argv[1:3]
    rec = seasons(sched)
    years = sorted({y for y, _ in rec})
    teams_by_year = {y: sum(1 for (yy, _) in rec if yy == y) for y in years}
    count = {}
    for (y, t), d in rec.items():
        if y < 2010:
            continue
        for m in reached(d, y):
            count.setdefault(era(y), {}).setdefault(m, 0)
            count[era(y)][m] += 1
    eras = {}
    for e in ("bcs", "four", "twelve"):
        ys = [y for y in years if era(y) == e and y >= 2010]
        n = sum(teams_by_year[y] for y in ys)
        # A title game is seen in the data only from 2022 (CFBD's notes).
        n_tg = sum(teams_by_year[y] for y in ys if y >= 2022)
        eras[e] = {m: round(-math.log2(c / (n_tg if m == "title game" else n)), 2) for m, c in sorted(count.get(e, {}).items(), key=lambda kv: -kv[1])} if n else {}
        eras[e]["_team_seasons"] = n
    # The 24-team field, projected: shares from its size on 136 teams.
    eras["twenty_four_projected"] = dict(eras["twelve"])
    for m, k in (("playoff", 24), ("second round", 16), ("quarterfinal", 8), ("semifinal", 4), ("final", 2), ("national title", 1)):
        eras["twenty_four_projected"][m] = round(-math.log2(k / 136), 2)
    eras["twenty_four_projected"].pop("title game", None)

    def mark(d, y):
        w = eras[era(y)]
        got = reached(d, y)
        return max([w[m] for m in got if m in w] + [0.0])

    paths = {}
    for name in NAMES:
        rows = sorted([(y, d) for (y, t), d in rec.items() if t == name])
        if not rows:
            continue
        bar, bank, out_rows = None, 0.0, []
        for y, d in rows:
            mk = mark(d, y)
            if bar is None or y < 2010:
                bar = mk if bar is None else bar + (UP if mk > bar else DOWN) * (mk - bar)
                continue
            gap = mk - bar
            short = max(-gap, 0.0)
            paid = min(bank, short)
            heat = short - paid
            bank = KEEP * (bank - paid) + max(gap, 0.0)
            out_rows.append({"season": y, "record": f"{d['w']}-{d['l']}", "milestones": sorted(reached(d, y) & set(eras[era(y)]), key=lambda m: eras[era(y)].get(m, 0)), "mark": round(mk, 2), "bar_before": round(bar, 2), "heat": round(heat, 2), "bank_after": round(bank, 2)})
            bar += (UP if gap > 0 else DOWN) * gap
        paths[name] = out_rows
    json.dump({"source": "sportsdataverse cfb_schedules 2005-2025 (CFBD); scripts/program_bar.py", "sizes": {"up": UP, "down": DOWN, "bank_keeps": round(KEEP, 3), "note": "proposed, not confirmed"}, "milestone_worth": eras, "paths": paths}, open(out, "w"), indent=1)
    print(json.dumps(eras, indent=1))
    for n, p in paths.items():
        print(n, " ".join(f"{r['season'] % 100:02d}:{r['record']} m{r['mark']} b{r['bar_before']} h{r['heat']}" for r in p))


if __name__ == "__main__":
    main()
