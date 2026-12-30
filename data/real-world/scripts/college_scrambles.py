"""Which of a college quarterback's runs were scrambles, called passes he
ran with (converting third downs, 2026-12-30).

cfbfastR writes a scramble as a rush, with no flag. In some games the feed's
text names it ("D.Allar scrambles to PSU 31 for 2 yards"), and there every
scramble can be told from a run that was called for him. This counts both by
down and distance in the games between FBS and FCS teams whose text names
them, 2020-2025, and writes `college_scrambles.json`:

- `share`: of his runs, the part that were scrambles, with the counts. A cell
  leans on its distance's share over all downs by `LEAN` runs, so the thin
  ones say nothing on their own.
- `per_dropback`: scrambles of all dropbacks (throws, sacks, scrambles).

`college_situations.py` and `late_calls.py` use `share` to count the runs of
every quarterback as called passes by that part. A quarterback is a man who
threw or was sacked four times or more for his team in the game.

Usage: python3 -I college_scrambles.py CFB_DIR OUT_DIR
(cfb_YEAR.csv, sportsdataverse-data release "cfbfastR_cfb_pbp")
"""
import csv, json, os, re, sys
from collections import defaultdict

csv.field_size_limit(10**8)
YEARS = range(2020, 2026)
LEAN = 10
THROWN = 4
# Two text formats name the man: "#3 G.Lopez rush right" (some games since
# 2022, most since 2025) and "D.Allar scrambles to".
BY_NUMBER = re.compile(r"#\d+ ([^#(]+?) (?:pass|sacked|scrambles|rush)")
HERE = os.path.dirname(os.path.abspath(__file__))


def name(x):
    return re.sub("[^a-z]", "", (x or "").lower())


def man(r, field):
    """Who threw or ran, from the text where the feed leaves his field empty."""
    text = r["play_text"]
    if re.match(r"\(\d\d:\d\d\)", text):
        m = BY_NUMBER.search(text)
        return name(m.group(1)) if m else ""
    x = r[field]
    return name("" if x in ("NA", None) else x)


def quarterbacks(rows):
    """{(game, team, name)} of the men who dropped back `THROWN` times."""
    n = defaultdict(int)
    for r in rows:
        if r["pass"] in ("1", "TRUE"):
            who = man(r, "passer_player_name")
            if who:
                n[(r["game_id"], r["pos_team"], who)] += 1
    return {k for k, v in n.items() if v >= THROWN}


def his_run(r, qbs):
    return (r["game_id"], r["pos_team"], man(r, "rusher_player_name")) in qbs


def bucket(togo):
    return "1" if togo <= 1 else "2-3" if togo <= 3 else "4-6" if togo <= 6 else "7-10" if togo <= 10 else "11+"


SHARE = None


def share(down, togo):
    """The part of a quarterback's runs here that were called passes."""
    global SHARE
    if SHARE is None:
        with open(os.path.join(HERE, "..", "college_scrambles.json")) as fh:
            SHARE = json.load(fh)["share"]
    return SHARE[f"{int(down)}|{bucket(togo)}"]["share"]


def main():
    folder, out = sys.argv[1], sys.argv[2]
    keep, games, teams = [], 0, 0
    for y in YEARS:
        by_game = defaultdict(list)
        with open(f"{folder}/cfb_{y}.csv", newline="") as fh:
            for r in csv.DictReader(fh):
                if r["rush"] in ("1", "TRUE") or r["pass"] in ("1", "TRUE"):
                    by_game[r["game_id"]].append(
                        {k: r[k] for k in ("game_id", "pos_team", "down", "distance", "rush", "pass", "play_text",
                                           "rusher_player_name", "passer_player_name")})
        for rows in by_game.values():
            named = sum(bool(re.search("Tackled by|Catch made by|Pushed out", r["play_text"])) for r in rows)
            if named * 2 > len(rows) and any("scrambl" in r["play_text"].lower() for r in rows):
                keep += rows
                games += 1
    qbs = quarterbacks(keep)
    c = defaultdict(lambda: [0, 0, 0])
    for r in keep:
        try:
            down, togo = int(float(r["down"])), float(r["distance"])
        except ValueError:
            continue
        if not 1 <= down <= 4:
            continue
        scr = "scrambl" in r["play_text"].lower()
        t = c[(down, bucket(togo))]
        t[0] += scr
        t[1] += scr or (r["rush"] in ("1", "TRUE") and his_run(r, qbs))
        t[2] += scr or r["pass"] in ("1", "TRUE")
    every = defaultdict(lambda: [0, 0])
    for (_, b), (s, q, _) in c.items():
        every[b][0] += s
        every[b][1] += q
    cells = {}
    for d in range(1, 5):
        for b in ("1", "2-3", "4-6", "7-10", "11+"):
            s, q, n = c[(d, b)]
            base = every[b][0] / every[b][1]
            cells[f"{d}|{b}"] = {"share": round((s + LEAN * base) / (q + LEAN), 3), "scrambles": s, "runs": q,
                                 "per_dropback": round(s / n, 4) if n else None}
    total = sum(v[0] for v in c.values())
    with open(f"{out}/college_scrambles.json", "w") as fh:
        json.dump({"games": games, "scrambles": total, "a_team_game": round(total / games / 2, 2), "share": cells}, fh,
                  indent=1)
        fh.write("\n")


if __name__ == "__main__":
    main()
