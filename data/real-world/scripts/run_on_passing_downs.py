"""What a back's run gains by down and distance, the same teams compared
(converting third downs, 2026-12-30).

Teams that run on third and long are not the average team, so each run is
read against its own offense's and its own defense's season (both taken out
in turn, three passes), then averaged by down and yards to go. Backs' runs
only: no quarterback's (`college_scrambles.quarterbacks`; in the NFL a man
with 20 dropbacks), no kneels, 26 yards or more from the end zone, college
within 16 points, 4 yards or more to go.
Third and 11 to 14 holds sacks and lost snaps the college feed files as runs
(33% go nowhere, 14 to 17% at the distances either side), so the size in the
engine doesn't read it.

Writes `run_on_passing_downs.json`: runs, yards (teams taken out), its
standard error, and the shares at 0 or less and at 10 or more.

Usage: python3 -I run_on_passing_downs.py CFB_DIR NFL_DIR OUT_DIR
(cfb_YEAR.csv, cfbfastR; nfl_YEAR.csv.gz, nflverse play-by-play)
"""
import csv, gzip, json, os, sys
from collections import defaultdict

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from college_scrambles import his_run, quarterbacks

csv.field_size_limit(10**8)
YES = ("1", "1.0", "TRUE")
BANDS = ((4, 6), (7, 8), (9, 10), (11, 14), (15, 99))


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return None


def college(folder, years, level):
    runs = []
    keys = ("game_id", "pos_team", "def_pos_team", "down", "distance", "rush", "pass", "play_text", "yards_gained",
            "yards_to_goal", "pos_score_diff_start", "rusher_player_name", "passer_player_name")
    for y in years:
        with open(f"{folder}/cfb_{y}.csv", newline="") as fh:
            rows = [{k: r[k] for k in keys} for r in csv.DictReader(fh)
                    if (r["home_team_division"] or "fcs") == level == (r["away_team_division"] or "fcs")
                    and (r["rush"] in YES or r["pass"] in YES)]
        qbs = quarterbacks(rows)
        for r in rows:
            if r["rush"] in YES and not his_run(r, qbs):
                runs.append((y, r["pos_team"], r["def_pos_team"], num(r["down"]), num(r["distance"]),
                             num(r["yards_gained"]), num(r["yards_to_goal"]), num(r["pos_score_diff_start"])))
    return runs


def nfl(folder, years):
    runs = []
    for y in years:
        with gzip.open(f"{folder}/nfl_{y}.csv.gz", "rt", newline="") as fh:
            rows = [r for r in csv.DictReader(fh) if r["season_type"] == "REG" and r["play_type"] in ("run", "pass")]
        drops = defaultdict(int)
        for r in rows:
            drops[r["passer_player_id"]] += 1
        for r in rows:
            back = drops[r["rusher_player_id"]] < 20 and r["rusher_player_id"] not in ("", "NA")
            if r["play_type"] == "run" and back and r["qb_scramble"] not in YES and r["qb_kneel"] not in YES:
                runs.append((y, r["posteam"], r["defteam"], num(r["down"]), num(r["ydstogo"]), num(r["yards_gained"]),
                             num(r["yardline_100"]), 0.0))
    return runs


def read(runs):
    runs = [r for r in runs if None not in r]
    mean = sum(r[5] for r in runs) / len(runs)
    off, dfn = defaultdict(float), defaultdict(float)
    for _ in range(3):
        for mine, other, i, j in ((off, dfn, 1, 2), (dfn, off, 2, 1)):
            t = defaultdict(lambda: [0.0, 0])
            for r in runs:
                a = t[(r[0], r[i])]
                a[0] += r[5] - other[(r[0], r[j])] - mean
                a[1] += 1
            for k, (total, n) in t.items():
                mine[k] = total / n
    cells = defaultdict(list)
    for y, o, d, down, togo, yards, goal, lead in runs:
        band = next((f"{a}-{b}" if b < 99 else f"{a}+" for a, b in BANDS if a <= togo <= b), None)
        if band and 1 <= down <= 3 and goal > 25 and abs(lead) <= 16:
            cells[f"{int(down)}|{band}"].append((yards - off[(y, o)] - dfn[(y, d)], yards))
    out = {}
    for k in sorted(cells):
        v = cells[k]
        n = len(v)
        if n < 150:
            continue
        m = sum(a for a, _ in v) / n
        se = (sum((a - m) ** 2 for a, _ in v) / n / n) ** 0.5
        out[k] = {"runs": n, "yards": round(m, 2), "se": round(se, 2),
                  "stuffed": round(sum(b <= 0 for _, b in v) / n, 3), "ten": round(sum(b >= 10 for _, b in v) / n, 3)}
    return out


def main():
    cfb, pro, out = sys.argv[1:4]
    res = {
        "source": "cfbfastR play-by-play, FBS 2022-2025 and FCS 2024-2025; nflverse play-by-play, NFL 2023-2025",
        "note": "backs' runs by down|yards to go: yards with the offense's and the defense's season taken out, "
                "stuffed at 0 or less, ten at 10 or more; see scripts/run_on_passing_downs.py",
        "fbs": read(college(cfb, range(2022, 2026), "fbs")),
        "fcs": read(college(cfb, range(2024, 2026), "fcs")),
        "nfl": read(nfl(pro, range(2023, 2026))),
    }
    with open(f"{out}/run_on_passing_downs.json", "w") as fh:
        json.dump(res, fh, indent=1)
        fh.write("\n")


if __name__ == "__main__":
    main()
