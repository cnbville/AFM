"""Which personnel groups offenses put on the field, real NFL and the match
engine on one read ("Two tight ends like real offenses", 2026-12-24).

Real: the nflverse release files `week_plan.py` reads in DIR (play-by-play,
participation and FTN charting, regular seasons 2022-2025).
Engine: the rows `match_check` writes with AFM_GASH=file.csv.

Groups are named backs then tight ends (12 is one back and two tight ends).
"normal" is first to third down outside the opponent's 10, within 16 points
and outside a half's last two minutes, as in `week_plan.py`.

- shares: each group's share of snaps, all of them and the normal ones, on
  first and ten by run or pass, on second and ten or more, third and three or
  more, third or fourth and one, and on fourth-quarter first and tens down or
  up two scores.
- teams: the mean and the spread of a team season's own shares.
- gun (real only): two-tight-end and three-receiver shares by quarter of
  team seasons, from least to most in the gun.
- situation (real only): one logistic fit for each group against 11 personnel
  on the log odds of a throw in the snap's own cell (down and distance, score
  and fourth-quarter clock; second and nine or less reads first and ten's),
  with run or pass taken out. The slope is what
  `game/groups.rs`'s `SITUATION` is sized on.

College has no public play-level count; the published ones are in the file's
"college" part, each with its source.

Usage: python3 -I personnel.py real DIR > personnel.json
       python3 -I personnel.py rows FILE.csv
Development checks only, never in-game tuning.
"""
import json, os, sys
import numpy as np
import pandas as pd
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import run_answers as ra
import week_plan as wp

GROUPS = ["11", "12", "21", "13", "22", "10"]
# The search engine's read of each article (2026-12-24); the pages
# themselves can't be reached from the cloud container.
COLLEGE = {
    "12_personnel": {"2016": 0.176, "2024": 0.240, "2025": 0.230,
                     "source": "CBS Sports, 'TE revolution has arrived in college football'"},
    "12_and_13": {"2016": 0.192, "2025": 0.252, "source": "the same article"},
    "13_21_22": {"2022": 0.096, "source": "StatsBomb, 'Personnel Usage & Diversity: NFL vs. College Football' (NFL 0.166)"},
    "10_20_empty": {"2022": 0.133, "source": "the same article (NFL 0.042)"},
    "plays_2025": {"10": 5750, "11": 78343, "source": "On3, 'The Pipe Dream of 10 Personnel'"},
    "high_school": "no count found",
}


def shares(x):
    v = x.grp.value_counts(normalize=True)
    return {g: round(float(v.get(g, 0.0)), 3) for g in GROUPS} | {"snaps": int(len(x))}


def read(d):
    n = d[(d.yl > 10) & (d.sd.abs() <= 16) & (d.down <= 3) & ~((d.hl < 120) & d.q.isin([2, 4]))]
    ten = n[(n.down == 1) & (n.togo == 10)]
    late = d[(d.q == 4) & (d.hl > 120) & (d.down == 1) & (d.togo == 10) & (d.yl > 10)]
    out = {"all": shares(d), "normal": shares(n), "first_and_ten_runs": shares(ten[ten.run == 1]),
           "first_and_ten_passes": shares(ten[ten.run == 0]),
           "second_and_ten_or_more": shares(n[(n.down == 2) & (n.togo >= 10)]),
           "third_and_three_or_more": shares(n[(n.down == 3) & (n.togo >= 3)]),
           "third_or_fourth_and_one": shares(d[(d.down >= 3) & (d.togo <= 1)]),
           "goal_line_three_or_closer": shares(d[(d.yl <= 3) & (d.down <= 2)]),
           "fourth_quarter_down_two_scores": shares(late[(late.sd >= -16) & (late.sd <= -9)]),
           "fourth_quarter_up_two_scores": shares(late[(late.sd >= 9) & (late.sd <= 16)])}
    t = n.groupby("off").grp.value_counts(normalize=True).unstack().fillna(0.0)
    out["teams"] = {g: {"mean": round(float(t[g].mean()), 3), "sd": round(float(t[g].std()), 3)} for g in GROUPS if g in t}
    return out, n


def situation(d):
    o = d[(d.yl > 20) & ~((d.hl < 120) & d.q.isin([2, 4])) & ~((d.down >= 3) & (d.togo <= 2))].copy()
    o["clock"] = np.select([o.q <= 3, o.hl > 480, o.hl > 300], [0, 1, 2], 3)
    o["score"] = np.digitize(o.sd, [-16, -8, 0, 1, 9, 17])
    o["yard"] = np.select([(o.down == 1) & (o.togo <= 10), o.down == 1, (o.down == 2) & (o.togo < 10),
                           (o.down == 2) & (o.togo == 10), o.down == 2, o.togo <= 6, o.togo <= 9], range(7), 7)
    cells = o.groupby(["yard", "clock", "score"]).run.agg(["sum", "size"]).reset_index()
    cells["odds"] = np.log((cells["size"] - cells["sum"] + 1) / (cells["sum"] + 1))
    first = cells[cells.yard == 0].set_index(["clock", "score"]).odds
    cells.loc[cells.yard == 2, "odds"] = [first[(c, s)] for c, s in cells[cells.yard == 2][["clock", "score"]].values]
    o = o.merge(cells[["yard", "clock", "score", "odds"]], on=["yard", "clock", "score"])
    out = {}
    for g in GROUPS[1:]:
        s = o[o.grp.isin(["11", g])]
        y = (s.grp == g).to_numpy(float)
        x = np.column_stack([np.ones(len(s)), s.odds, s.run])
        b = np.zeros(3)
        for _ in range(25):
            m = 1 / (1 + np.exp(-x @ b))
            b += np.linalg.solve(x.T @ (x * (m * (1 - m))[:, None]), x.T @ (y - m))
        out[g] = {"a_point_of_pass_log_odds": round(float(b[1]), 2), "a_run": round(float(b[2]), 2)}
    return out


def real(folder):
    d = wp.real(folder)
    d["rb"] = d.op.map({s: ra.men(s, {"RB", "FB", "HB"}) for s in d.op.dropna().unique()})
    d = d[d.rb + d.te + d.wr == 5].copy()
    d["grp"] = d.rb.astype(int).astype(str) + d.te.astype(int).astype(str)
    d["off"] = d.season.astype(str) + " " + d.posteam
    out, n = read(d)
    t = n.groupby("off").agg(gun=("ngun", "mean"), two_tight_ends=("te", lambda v: (v >= 2).mean()),
                             three_receivers=("wr", lambda v: (v >= 3).mean()))
    out["gun"] = [{k: round(float(v), 3) for k, v in r.items()}
                  for r in t.groupby(pd.qcut(t.gun, 4), observed=True).mean().to_dict("records")]
    out["situation"] = situation(d)
    out["by_season"] = {str(y): shares(x) for y, x in n.groupby("season")}
    return out


def rows(path):
    d = pd.read_csv(path)
    two = d.wr == 2
    d["grp"] = np.select([d.wr == 4, d.wr == 3, two & (d.te == 2), two, d.te == 3], ["10", "11", "12", "21", "13"], "22")
    return read(d)[0]


if __name__ == "__main__":
    if sys.argv[1] == "real":
        print(json.dumps({"source": "nflverse play-by-play, participation and FTN charting, regular seasons 2022-2025",
                          "note": "how each number is made is in scripts/personnel.py",
                          "nfl": real(sys.argv[2]), "college": COLLEGE}, indent=1))
    else:
        for k, v in rows(sys.argv[2]).items():
            print(k, v)
