"""Real NFL injured lists by the week (NFL games missed, 2026-12-23).

Reads nflverse release files (https://github.com/nflverse/nflverse-data/releases), saved in DIR:
  roster_weekly_YEAR.csv (weekly_rosters), injuries_YEAR.csv (injuries) and
  snap_YEAR.csv (snap_counts, snap_counts_YEAR.csv), 2022-2025.
And, if given, ESPN's league injury page saved as a file (https://www.espn.com/nfl/injuries)
for the body parts of the men on injured reserve on the day it was saved.

Usage: python3 nfl_injured_lists.py DIR [espn.html saved_on] > nfl_injured_lists.json
Regular seasons only (from 2022: the four-game minimum and eight returns). Development checks only.

Counts:
- reserve: status RES or PUP (injured reserve, designated to return, PUP, NFI), a club by week.
- placed: a man on a 53 (ACT or INA) one week and on injured reserve (R01 or R48) the next.
- unlisted: placed with no entry on the week before's game-status report: straight to reserve,
  so the reports (and `development_injuries.json`, which reads them) never see him.
- stays: placements from weeks 2-9 (eight or more weeks of season left), weeks until he is back
  on a 53, or to the season's end.
- placed_by_week: the same men by the week they were first on the list.
- back_within: the share back on a 53 within so many weeks (product-limit read: a man still there
  in week 18 counts for the weeks he was seen), men placed from week 2 on and men on it in week 1.
- back_by_play: men placed in weeks 2-9 by their share of snaps before it (offense or defense,
  the games they played), and the share of them back.
- week_1_seasons: the men on it in week 1 by NFL seasons before this one.
- games missed: game weeks on reserve or PUP, plus game weeks listed Out while on a 53, over the
  men on a 53 or the reserve list at some point of the season, as a world's season rows count them;
  by position group too (each man at his most listed depth chart spot: DE as EDGE, every linebacker as LB).
"""
import collections, json, re, sys

import pandas as pd

D = sys.argv[1]
IR = ("R01", "R48")
out = {"source": "nflverse weekly_rosters and injuries 2022-2025 (regular seasons)", "by_season": {}}
tot = collections.Counter()
GROUP = {"QB": "QB", "RB": "RB", "FB": "RB", "WR": "WR", "TE": "TE", "T": "OL", "G": "OL", "C": "OL", "OL": "OL",
         "OT": "OL", "OG": "OL", "DT": "DL", "NT": "DL", "DL": "DL", "DE": "EDGE", "OLB": "LB", "ILB": "LB",
         "MLB": "LB", "LB": "LB", "CB": "CB", "DB": "CB", "S": "S", "SS": "S", "FS": "S", "SAF": "S", "K": "K", "P": "P"}
by_pos = collections.defaultdict(lambda: [0.0, 0])
# Each stay on the list: its first week, weeks on it, whether it ended back
# on a 53, his snaps share before it, his NFL seasons before this one.
spells = []
for y in range(2022, 2026):
    w = pd.read_csv(f"{D}/roster_weekly_{y}.csv", low_memory=False,
                    usecols=["team", "status", "status_description_abbr", "gsis_id", "pfr_id", "years_exp", "week", "game_type", "position", "depth_chart_position"])
    w = w[(w.game_type == "REG") & w.gsis_id.notna()].sort_values(["gsis_id", "week"])
    w["position"] = w.depth_chart_position.fillna(w.position)
    inj = pd.read_csv(f"{D}/injuries_{y}.csv", low_memory=False)
    inj = inj[inj.game_type == "REG"]
    listed = set(zip(inj.gsis_id, inj.week))
    out_53 = set(zip(inj[inj.report_status == "Out"].gsis_id, inj[inj.report_status == "Out"].week))
    clubs_week = w.groupby("week").team.nunique()
    res = w[w.status.isin(["RES", "PUP"])].groupby("week").size() / clubs_week
    irw = w[w.status_description_abbr.isin(IR)].groupby("week").size() / clubs_week
    s = {"reserve_a_club_by_week": {int(k): round(v, 1) for k, v in res.dropna().items()},
         "ir_a_club_by_week": {int(k): round(v, 1) for k, v in irw.dropna().items()}}
    snap = pd.read_csv(f"{D}/snap_{y}.csv", low_memory=False)
    snap = snap[snap.game_type == "REG"]
    snap["share"] = snap[["offense_pct", "defense_pct"]].max(axis=1)
    snaps = {k: list(zip(d.week, d.share)) for k, d in snap.groupby("pfr_player_id")}
    c = collections.Counter()
    stays = collections.Counter()
    for g, d in w.groupby("gsis_id"):
        on, prev, early, spell = None, None, False, None
        first = d.iloc[0]
        for k, a, st in zip(d.week, d.status_description_abbr, d.status):
            ir = a in IR
            if ir and on is None:
                on = k
                if k == 1:
                    c["week_1"] += 1
                elif prev in ("ACT", "INA"):
                    c["placed"] += 1
                    c["unlisted" if (g, k - 1) not in listed else "listed"] += 1
                    early = k <= 9
                if k == 1 or prev in ("ACT", "INA"):
                    before = [x for wk, x in snaps.get(first.pfr_id, []) if wk < k]
                    share = sum(before) / len(before) if before else 0.0
                    spell = [k, None, False, share, first.years_exp]
            elif not ir and on is not None:
                if st in ("ACT", "INA"):
                    c["back"] += 1
                    if early:
                        stays[str(min(k - on, 12))] += 1
                if spell:
                    spells.append([spell[0], k - on, st in ("ACT", "INA"), *spell[3:]])
                on, early, spell = None, False, None
            prev = st
        if on is not None and early:
            stays["end"] += 1
        if on is not None and spell:
            spells.append([spell[0], int(d.week.iloc[-1]) - on + 1, False, *spell[3:]])
    men = w[w.status.isin(["ACT", "INA"])]
    listed_men = w[w.status.isin(["ACT", "INA", "RES", "PUP"])].gsis_id.unique()
    n53 = len(listed_men)
    res_games = int(w.status_description_abbr.isin(IR + ("R04",)).sum())
    out_games = sum(1 for g, k in zip(men.gsis_id, men.week) if (g, k) in out_53)
    # By position group, each man at his most listed position that season.
    pos = w.groupby("gsis_id").position.agg(lambda x: x.mode().iat[0] if not x.mode().empty else None).map(GROUP)
    lost = (w[w.status_description_abbr.isin(IR + ("R04",))].groupby("gsis_id").size()
            .add(pd.Series(collections.Counter(g for g, k in zip(men.gsis_id, men.week) if (g, k) in out_53)), fill_value=0))
    on = pd.Series(1, index=listed_men)
    for g in sorted(set(GROUP.values())):
        ids = on.index[pos.reindex(on.index) == g]
        by_pos[g][0] += lost.reindex(ids).fillna(0).sum()
        by_pos[g][1] += len(ids)
    s.update({k: round(v / 32, 1) for k, v in c.items()})
    s["stays_from_weeks_2_9"] = dict(sorted(stays.items(), key=lambda x: (x[0] == "end", int(x[0]) if x[0] != "end" else 0)))
    s["games_missed_a_man"] = {"reserve": round(res_games / n53, 2), "out_on_53": round(out_games / n53, 2),
                               "total": round((res_games + out_games) / n53, 2), "men": n53}
    out["by_season"][y] = s
    tot.update(c)
    tot["stays_end"] += stays["end"]
    tot["stays_all"] += sum(stays.values())
out["note"] = ("A club a season, 2022-2025: on reserve in week 1, placed in weeks 2-18, how many of them "
               "unlisted (straight to reserve) or listed the week before, and back on a 53 (week 1's men included).")
out["mean_a_club"] = {k: round(tot[k] / 128, 1) for k in ("week_1", "placed", "unlisted", "listed", "back")}
out["games_missed_by_position"] = {g: round(v[0] / v[1], 2) for g, v in sorted(by_pos.items()) if v[1]}
out["mean_a_club"]["share_of_early_placements_to_season_end"] = round(tot["stays_end"] / tot["stays_all"], 3)


def back_within(men):
    stay, out = 1.0, {}
    for k in range(1, 17):
        risk = sum(1 for m in men if (m[1] >= k if m[2] else m[1] > k))
        back = sum(1 for m in men if m[2] and m[1] == k)
        stay *= 1 - back / risk if risk else 1
        if k >= 4:
            out[k] = round(1 - stay, 2)
    return out


placed, week_1 = [m for m in spells if m[0] > 1], [m for m in spells if m[0] == 1]
out["placed_by_week"] = {k: round(sum(1 for m in placed if m[0] == k) / 128, 2) for k in range(2, 19)}
out["back_within"] = {"placed": back_within(placed), "week_1": back_within(week_1)}
bands = ((0, 0.02), (0.02, 0.2), (0.2, 0.4), (0.4, 0.6), (0.6, 0.8), (0.8, 1.01))
out["back_by_play"] = {}
for lo, hi in bands:
    m = [m for m in placed if m[0] <= 9 and lo <= m[3] < hi]
    out["back_by_play"][f"{lo:.2f}-{min(hi, 1):.2f}"] = {"men": len(m), "back": round(sum(x[2] for x in m) / len(m), 2)}
exp = collections.Counter(min(int(m[4]), 7) for m in week_1 if m[4] == m[4])
out["week_1_seasons"] = {("7+" if k == 7 else str(k)): round(v / 128, 2) for k, v in sorted(exp.items())}

if len(sys.argv) > 3:
    html = open(sys.argv[2], errors="ignore").read()
    rows = re.findall(r'<td class="col-stat Table__TD"><span[^>]*>([^<]*)</span></td><td class="col-desc Table__TD">([^<]*)</td>', html)
    parts = collections.Counter()
    for status, comment in rows:
        if status != "Injured Reserve":
            continue
        m = re.search(r"\(([a-zA-Z ]+)\)", comment)
        parts[m.group(1).lower() if m else "not said"] += 1
    out["espn_reserve_parts"] = {"saved_on": sys.argv[3], "source": "https://www.espn.com/nfl/injuries",
                                 "men": sum(parts.values()), "by_part": dict(parts.most_common())}
print(json.dumps(out, indent=1))
