"""Whether a starter back from injury has his job: `job_after_injury.json`.

Usage: job_after_injury.py <folder> > job_after_injury.json
The folder holds, from nflverse-data's releases, players.csv and for each
year snaps_<year>.csv (snap counts, from 2013), ros_<year>.csv (weekly
rosters), inj_<year>.csv (injuries) and pbp_<year>.parquet, the last three
from 2009. Run it from an empty folder with `python3 -I`; it needs pandas
and pyarrow. Regular seasons only.

- `every_position` (2013-2025): a starter took a starter's share of his
  side's snaps in the third and second game before he was out (80%
  quarterbacks, 75% linemen, linebackers and defensive backs, 60%
  receivers, 50% tight ends and defensive linemen, 45% backs). He missed a
  game or more on injured reserve or inactive and on the injury report. He
  is back in the first week he is active and not listed out or doubtful.
  The new man is the teammate at his position whose share rose most while he
  was out. The job is lost when in his second and third games back he plays
  under 60% of his old share and less than the new man; `second_game` and
  `third_game` alone both do so in `both_games`. Men with fewer than three
  games left are left out.
- `without_an_injury`: a starter who missed nothing, on no injury report and
  under half his old share in two games running, a week: the background.
- `back_in_the_job`: the weeks after a job lost in both games, until he
  plays 80% of his old share again with the new man still dressed.
- `quarterbacks` (2009-2025): the starter of the game before misses one or
  more hurt; who takes the first dropback of his first game back, a third
  man's left out. By the two men's expected points a dropback over the
  league's, against 60 more dropbacks (the starter's before he was hurt, the
  new man's in his place). `not_on_the_report` leaves out the men listed
  questionable that week, some of them not yet well.
"""

import json
import sys

import numpy as np
import pandas as pd

ROOT = sys.argv[1]
SNAPS = range(2013, 2026)
PASSES = range(2009, 2026)
GROUP = {
    "QB": "QB", "RB": "RB", "FB": "RB", "HB": "RB", "WR": "WR", "TE": "TE", "T": "OL", "G": "OL", "C": "OL",
    "OL": "OL", "OT": "OL", "OG": "OL", "DE": "DL", "DT": "DL", "NT": "DL", "DL": "DL", "LB": "LB", "OLB": "LB",
    "ILB": "LB", "MLB": "LB", "CB": "CB", "DB": "CB", "S": "S", "FS": "S", "SS": "S",
}
SHARE = {"QB": 0.8, "RB": 0.45, "WR": 0.6, "TE": 0.5, "DL": 0.5}


def lists(year):
    """Each man's roster status and injury report by week."""
    r = pd.read_csv(f"{ROOT}/ros_{year}.csv", low_memory=False, usecols=["gsis_id", "week", "status", "position"])
    i = pd.read_csv(f"{ROOT}/inj_{year}.csv", low_memory=False)
    status = dict(zip(zip(r.gsis_id, r.week), r.status))
    report = dict(zip(zip(i.gsis_id, i.week), i.report_status))
    return status, report, set(r.gsis_id[r.position == "QB"])


def every_position():
    ids = pd.read_csv(f"{ROOT}/players.csv", low_memory=False).dropna(subset=["pfr_id"])
    ids = ids.drop_duplicates("pfr_id").set_index("pfr_id").gsis_id
    rows, usual = [], []
    for year in SNAPS:
        s = pd.read_csv(f"{ROOT}/snaps_{year}.csv")
        s = s[s.game_type == "REG"]
        s = s.assign(g=s.position.map(GROUP), id=s.pfr_player_id.map(ids))
        s = s[s.g.notna()]
        s["share"] = np.where(s.g.isin(["QB", "RB", "WR", "TE", "OL"]), s.offense_pct, s.defense_pct)
        status, report, _ = lists(year)
        for _, team in s.groupby("team"):
            weeks = sorted(team.week.unique())
            n = len(weeks)
            table = team.pivot_table(index="id", columns="week", values="share", aggfunc="max").fillna(0)
            group = team.drop_duplicates("id").set_index("id").g
            for p in table.index:
                v = table.loc[p].tolist()
                bar = SHARE.get(group[p], 0.75)
                at = lambda m: (p, weeks[m])
                sits = lambda m: report.get(at(m)) in ("Out", "Doubtful")
                k = 3
                while k < n - 1:
                    old = np.mean(v[k - 3:k - 1])
                    if min(v[k - 3:k]) <= 0 or old < bar or min(v[k - 3:k - 1]) < 0.8 * bar:
                        k += 1
                        continue
                    if v[k] > 0:
                        if v[k + 1] > 0:
                            clean = at(k) not in report and at(k + 1) not in report and status.get(at(k)) == "ACT"
                            usual.append(clean and max(v[k], v[k + 1]) < 0.5 * old)
                        k += 1
                        continue
                    j = next((m for m in range(k, n) if v[m] > 0), n)
                    hurt = any(
                        status.get(at(m)) == "RES"
                        or status.get(at(m)) in ("PUP", "INA") and report.get(at(m)) in ("Out", "Doubtful", "Questionable")
                        for m in range(k, j)
                    )
                    back = next((m for m in range(k, n) if status.get(at(m)) == "ACT" and not sits(m)), None)
                    if back is None or not hurt or back == k:
                        k = j + 1
                        continue
                    active = [v[m] for m in range(back, min(n, back + 4)) if status.get(at(m)) == "ACT"]
                    mates = [q for q in table.index if q != p and group[q] == group[p]]
                    if n - back >= 3 and len(active) >= 3 and mates:
                        gain = table.loc[mates, weeks[k:back]].mean(axis=1) - table.loc[mates, weeks[k - 3:k - 1]].mean(axis=1)
                        new = table.loc[gain.idxmax()].tolist()
                        lost = [active[g] < 0.6 * old and new[back + g] > active[g] for g in (1, 2)]
                        mean = np.mean(active[1:3])
                        later = 0
                        again = False
                        if all(lost):
                            for m in range(back + 3, n):
                                later += 1
                                if v[m] > 0.8 * old:
                                    again = new[m] > 0
                                    break
                        rows.append(dict(
                            g=group[p], missed=back - k, starts=sum(x >= 0.8 * bar for x in v[:k]), both=all(lost),
                            lost=mean < 0.6 * old and np.mean(new[back + 1:back + 3]) > mean, later=later, again=again,
                        ))
                    k = max(j, back) + 1
    return pd.DataFrame(rows), usual


def quarterbacks():
    rows = []
    for year in PASSES:
        p = pd.read_parquet(
            f"{ROOT}/pbp_{year}.parquet",
            columns=["game_id", "week", "season_type", "home_team", "result", "posteam", "play_id", "qb_dropback",
                     "passer_player_id", "rusher_player_id", "epa"])
        p = p[(p.season_type == "REG") & (p.qb_dropback == 1) & p.posteam.notna()].sort_values(["week", "play_id"])
        status, report, passers = lists(year)
        p["qb"] = p.passer_player_id.fillna(p.rusher_player_id)
        p = p[p.qb.isin(passers)]
        usual = p.epa.mean()
        for _, team in p.groupby("posteam"):
            games = []
            for week, x in team.groupby("week"):
                won = x.result.iloc[0] * (1 if x.home_team.iloc[0] == x.posteam.iloc[0] else -1) > 0
                games.append((week, x.qb.iloc[0], {q: (y.epa.sum() - usual * len(y), len(y)) for q, y in x.groupby("qb")}, won))
            k = 1
            while k < len(games):
                old = games[k - 1][1]

                def out(m):
                    at = (old, games[m][0])
                    return (report.get(at) in ("Out", "Doubtful") or status.get(at) in ("RES", "PUP")
                            or status.get(at) == "INA" and at in report)

                if games[k][1] == old or not out(k):
                    k += 1
                    continue
                j = next((m for m in range(k, len(games)) if not out(m)), None)
                if j is None:
                    break
                new = games[j - 1][1]
                at = (old, games[j][0])
                if new != old and status.get(at) == "ACT" and games[j][1] in (old, new):
                    form = lambda who, g: (sum(x[2].get(who, (0, 0))[0] for x in g)
                                           / (sum(x[2].get(who, (0, 0))[1] for x in g) + 60))
                    rows.append(dict(
                        missed=j - k, starts=sum(x[1] == old for x in games[:k]), lost=games[j][1] == new,
                        won=np.mean([x[3] for x in games[k:j]]), old=form(old, games[:k]), new=form(new, games[k:j]),
                        listed=isinstance(report.get(at), str) and report.get(at) == "Questionable",
                    ))
                k = j + 1
    return pd.DataFrame(rows)


def count(x, what="lost"):
    return {"returns": int(len(x)), "lost": int(x[what].sum()), "share": round(float(x[what].mean()), 3)}


def by(x, col, cuts, names):
    return {name: count(y) for name, y in x.groupby(pd.cut(x[col], cuts, labels=names), observed=True)}


d, usual = every_position()
q = quarterbacks()
gone = d[d.both]
form = ([-9, -0.08, 0, 0.08, 9], ["under_-0.08", "-0.08_to_0", "0_to_0.08", "over_0.08"])
json.dump({
    "every_position": {
        "all": count(d),
        "both_games": count(d, "both"),
        "by_position": {g: count(x) for g, x in d.groupby("g")},
        "by_games_missed": by(d, "missed", [0, 1, 2, 4, 8, 99], ["1", "2", "3_to_4", "5_to_8", "9_or_more"]),
        "by_starts_before": by(d, "starts", [-1, 3, 6, 99], ["0_to_3", "4_to_6", "7_or_more"]),
    },
    "without_an_injury": {"weeks": len(usual), "share": round(float(np.mean(usual)), 4)},
    "back_in_the_job": {"weeks": int(gone.later.sum()), "back": int(gone.again.sum()),
                        "share": round(float(gone.again.sum() / gone.later.sum()), 3)},
    "quarterbacks": {
        "all": count(q),
        "not_on_the_report": count(q[~q.listed]),
        "by_games_missed": by(q, "missed", [0, 1, 2, 4, 99], ["1", "2", "3_to_4", "5_or_more"]),
        "by_his_play_before": by(q, "old", *form),
        "by_the_new_mans_play": by(q, "new", *form),
        "by_the_new_mans_wins": by(q, "won", [-1, 0.01, 0.99, 1], ["none", "some", "all"]),
    },
}, sys.stdout, indent=1)
print()
