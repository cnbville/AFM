"""Real calls by score and clock (realism audit item 11, late-game calling).

Two outputs from the same play-by-play:

1. The pass rate table's quarter rows. `nfl_pass_rate.csv` and
   `college_pass_rate.csv` pool every snap before the fourth quarter's last
   7:00 into one "normal" clock row, so a side down 10 in the first quarter
   and one down 10 with 12 minutes left read the same rate. This adds rows
   q1, q2, q3 and q4 (the fourth quarter before its last 7:00; q2 stops at
   the half's last 2:00, which stays "two_minute") in the same buckets, and
   keeps "normal" for anything that reads it. A side up or down 22 or more
   (three scores) gets its own rows in each quarter and in the late clock,
   since the widest bucket pools 15 with 35. A thin cell (under 30 plays)
   is left out; the engine falls back to the nearest quarter, then "normal".

2. `late_calls.json`: on first and second down, the pass rate and the
   turnovers a play by the margin (nine bins) in five windows (each of the
   first three quarters, the fourth's first 7:00 and 8:00 to 2:00 left), the
   measure `match_check` prints with `AFM_LATE=1`, with the interceptions
   a pass (sacks and scrambles in the passes).

NFL: nflverse play-by-play (release "pbp", play_by_play_YEAR.csv.gz saved as
pbp_YEAR.csv.gz), regular seasons. Plays are runs and passes (sacks and
scrambles are passes), kneels and spikes left out, as nfl_situations.py.
FBS: cfbfastR play-by-play (sportsdataverse-data release "cfbfastR_cfb_pbp",
saved as cfb_YEAR.csv), FBS-vs-FBS regular seasons, as college_situations.py
(the table rows read its play types; the targets read cfbfastR's rush and
pass flags, so lost fumbles count).

Usage: python3 -I late_calls.py NFL_DIR CFB_DIR OUT_DIR
(NFL 2021-2025 and FBS 2023-2024, the tables' own seasons.)
"""
import csv, gzip, json, os, sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from college_scrambles import his_run, quarterbacks, share

csv.field_size_limit(10**8)
NFL_YEARS = [2021, 2022, 2023, 2024, 2025]
CFB_YEARS = [2023, 2024]
FINE = ("q1", "q2", "q3", "q4")
BINS = [(-99, -17, "down 17+"), (-16, -9, "down 9-16"), (-8, -4, "down 4-8"), (-3, -1, "down 1-3"), (0, 0, "tied"),
        (1, 3, "up 1-3"), (4, 8, "up 4-8"), (9, 16, "up 9-16"), (17, 99, "up 17+")]
WINDOWS = ("Q1", "Q2", "Q3", "Q4 15:00-8:00", "Q4 8:00-2:00")


def f(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return None


def togo_b(t):
    return 1 if t <= 1 else 3 if t <= 3 else 6 if t <= 6 else 10 if t <= 10 else 15


def score_b(s):
    for b in (-15, -8, -1):
        if s <= b:
            return b
    if s == 0:
        return 0
    for b in (7, 14):
        if s <= b:
            return b
    return 15


def blowout_b(s):
    """Three scores or more (22+ points): the table's widest bucket pools
    up 15 with up 35, and real sides up 28 run more than sides up 15 (NFL
    fourth quarters after leading by 15-20 after three, 36% passes; by 28+,
    28%, garbage_time.json)."""
    return 22 if s >= 22 else -22 if s <= -22 else None


def fine_b(half_sec, qtr):
    """The quarter row, or None where the table's late or two-minute row
    already holds the snap (or overtime)."""
    if half_sec <= 120 or qtr > 4 or (qtr == 4 and half_sec <= 420):
        return None
    return FINE[int(qtr) - 1]


def window(half_sec, qtr):
    if qtr in (1, 2, 3):
        if qtr == 2 and half_sec <= 120:
            return None
        return WINDOWS[int(qtr) - 1]
    if qtr == 4 and half_sec > 480:
        return WINDOWS[3]
    if qtr == 4 and 120 < half_sec <= 480:
        return WINDOWS[4]
    return None


def keys(down, togo, sd, hs, q, fb):
    """The new rows a snap counts in: its quarter row, and a blowout's own
    row in its quarter or in the fourth quarter's last 7:00 (the table's
    late row, before the last 2:00)."""
    d, t, b = int(down), togo_b(togo), blowout_b(sd)
    out = []
    if fb:
        out.append((d, t, score_b(sd), fb))
    if b is not None:
        if fb:
            out.append((d, t, b, fb))
        elif q == 4 and 120 < hs <= 420:
            out.append((d, t, b, "late"))
    return out


def margin_b(s):
    for lo, hi, name in BINS:
        if lo <= s <= hi:
            return name
    return None


def nfl(folder):
    rows = defaultdict(lambda: [0, 0])
    tgt = defaultdict(lambda: [0, 0, 0, 0])
    for y in NFL_YEARS:
        with gzip.open(f"{folder}/pbp_{y}.csv.gz", "rt", newline="") as fh:
            for r in csv.DictReader(fh):
                if r["season_type"] != "REG" or r["play_type"] not in ("run", "pass"):
                    continue
                if r["qb_kneel"] == "1" or r["qb_spike"] == "1":
                    continue
                down, togo = f(r["down"]), f(r["ydstogo"])
                sd, hs, q = f(r["score_differential"]), f(r["half_seconds_remaining"]), f(r["qtr"])
                if down is None or togo is None or sd is None or hs is None or q is None or down > 3:
                    continue
                # nflverse files a scramble under play_type "run"; it was a
                # pass call.
                passing = r["play_type"] == "pass" or r["qb_scramble"] == "1"
                fb = fine_b(hs, q)
                for k in keys(down, togo, sd, hs, q, fb):
                    rows[k][0] += passing
                    rows[k][1] += 1
                w = window(hs, q)
                if w and down <= 2:
                    t = tgt[(w, margin_b(int(sd)))]
                    t[0] += passing
                    t[1] += r["interception"] == "1" or r["fumble_lost"] == "1"
                    t[2] += 1
                    t[3] += r["interception"] == "1"
    return rows, tgt


RUNS = {"Rush", "Rushing Touchdown"}
INTS = {"Interception Return", "Interception Return Touchdown", "Pass Interception Return"}
PASSES = {"Pass Reception", "Pass Incompletion", "Passing Touchdown", "Sack", "Interception Return",
          "Interception Return Touchdown", "Pass Completion", "Pass Interception Return"}


def cfb(folder):
    rows = defaultdict(lambda: [0.0, 0, 0])
    tgt = defaultdict(lambda: [0, 0, 0, 0])
    for y in CFB_YEARS:
        with open(f"{folder}/cfb_{y}.csv", newline="") as fh:
            plays = [r for r in csv.DictReader(fh) if r["season_type"] == "regular"
                     and r["home_team_division"] == "fbs" and r["away_team_division"] == "fbs"]
            qbs = quarterbacks(plays)
            for r in plays:
                text = r["play_text"].lower()
                if "kneel" in text or "spike" in text:
                    continue
                down, togo = f(r["down"]), f(r["distance"])
                sd, hs, q = f(r["pos_score_diff_start"]), f(r["TimeSecsRem"]), f(r["period"])
                if down is None or togo is None or sd is None or hs is None or q is None or not 1 <= down <= 3:
                    continue
                pt = r["play_type"]
                run, passing = pt in RUNS, pt in PASSES
                fb = fine_b(hs, q)
                # cfbfastR writes a scramble as a rush; it was a pass call
                # (college_scrambles.py).
                mine = share(down, togo) if his_run(r, qbs) else 0.0
                for k in keys(down, togo, sd, hs, q, fb) if run or passing else ():
                    rows[k][0] += 1 if passing else mine
                    rows[k][1] += 1
                    rows[k][2] += passing
                w = window(hs, q)
                rush_f, pass_f = f(r["rush"]) or 0, f(r["pass"]) or 0
                if w and down <= 2 and (rush_f or pass_f):
                    t = tgt[(w, margin_b(int(sd)))]
                    t[0] += 1 if pass_f > 0 else mine
                    t[1] += (f(r["turnover"]) or 0) > 0
                    t[2] += 1
                    t[3] += pt in INTS
    return rows, tgt


def write_rows(path, rows):
    """Keep the table's own rows as they are; put the quarter rows after
    them."""
    with open(path, newline="") as fh:
        old = [r for r in csv.reader(fh)]
    head, body = old[0], [r for r in old[1:] if r and r[3] not in FINE and abs(int(r[2])) != 22]
    new = []
    for k, v in rows.items():
        if v[1] >= 30:
            new.append([str(k[0]), str(k[1]), str(k[2]), k[3], str(round(v[0] / v[1], 4)), str(v[1])]
                       + [str(round(x / v[1], 4)) for x in v[2:]])
    new.sort(key=lambda r: (int(r[0]), int(r[1]), int(r[2]), r[3]))
    with open(path, "w", newline="") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(head)
        w.writerows(body + new)


def targets(tgt):
    out = {}
    for w in WINDOWS:
        out[w] = {}
        for _, _, b in BINS:
            p, to, n, i = tgt.get((w, b), (0, 0, 0, 0))
            if n:
                out[w][b] = {"pass": round(p / n, 4), "to_per_play": round(to / n, 5),
                             "int_per_pass": round(i / max(p, 1), 5), "n": n}
    return out


def main():
    nfl_dir, cfb_dir, out_dir = sys.argv[1], sys.argv[2], sys.argv[3]
    nr, nt = nfl(nfl_dir)
    cr, ct = cfb(cfb_dir)
    write_rows(f"{out_dir}/nfl_pass_rate.csv", nr)
    write_rows(f"{out_dir}/college_pass_rate.csv", cr)
    out = {
        "source": "First and second downs, runs and passes (sacks and scrambles are passes), kneels and spikes left out. "
                  "NFL: nflverse play-by-play, regular seasons 2021-2025. FBS: cfbfastR play-by-play, FBS-vs-FBS regular "
                  "seasons 2023-2024. Margin is the offense's before the snap; turnovers are interceptions and lost fumbles. "
                  "Built by scripts/late_calls.py.",
        "windows": "Q2 stops at the half's last 2:00; Q4 15:00-8:00 and 8:00-2:00 are the game clock in the fourth quarter.",
        "nfl": targets(nt),
        "fbs": targets(ct),
    }
    with open(f"{out_dir}/late_calls.json", "w") as fh:
        json.dump(out, fh, indent=1)
        fh.write("\n")


if __name__ == "__main__":
    main()
