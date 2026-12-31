"""The engine's baseline: many test leagues at a level beside real football.

One test league is 32 teams drawn on one seed, and two leagues on the same
engine sit further apart than most lanes move a number. So a level is read
over many leagues, each number with how far apart the leagues are and how sure
the mean is (`docs/engine-baseline.md`).

    python3 -I baseline.py play  <match_check> <nfl|fbs|fcs|hs> <out.json> [leagues] [games] [own classes]
    python3 -I baseline.py table <out.json>
    python3 -I baseline.py diff  <before.json> <after.json>

`play` runs match_check once a league (12 leagues of 1,000 games on seeds 1 to
12 by default). `own classes` gives each league that many national classes no
other league has, so nothing two leagues share hides in the mean: how the
NFL's baseline is made (8 each). Without it all leagues draw from the test
league's usual classes. `diff` reads the same leagues on two builds against each
other, league by league: far surer than two means, since both builds play the
same men. It needs an engine that grows men the same way in both.
"""

import json
import os
import re
import statistics as st
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# What the table shows: match_check's row, then how it is written
# ("n" a number with its decimals, "%" a share).
ROWS = [
    ("points", "n1"),
    ("points sd", "n1"),
    ("games decided by <= 8", "%"),
    ("plays", "n1"),
    ("drives", "n1"),
    ("points per drive", "n2"),
    ("pass attempts", "n1"),
    ("completion %", "%"),
    ("yards per attempt", "n2"),
    ("pass yards (net)", "n0"),
    ("YAC per completion", "n2"),
    ("air yards per att", "n2"),
    ("air 20+ share", "%"),
    ("interceptions", "n2"),
    ("sacks", "n2"),
    ("sack rate", "%"),
    ("scrambles", "n2"),
    ("carries", "n1"),
    ("rush yards", "n0"),
    ("yards per carry", "n2"),
    ("run<=0", "%"),
    ("run1-3", "%"),
    ("run4-6", "%"),
    ("run7-9", "%"),
    ("run10-19", "%"),
    ("run20-39", "%"),
    ("run40+", "%"),
    ("pass TD", "n2"),
    ("rush TD", "n2"),
    ("fumbles lost", "n2"),
    ("penalties", "n2"),
    ("penalty yards", "n0"),
    ("third down conv", "%"),
    ("fourth down tries", "n2"),
    ("fourth down conv", "%"),
    ("punts", "n2"),
    ("FG attempts", "n2"),
    ("drive start (to goal)", "n1"),
    ("red zone trips", "n2"),
    ("red zone TD rate", "%"),
]
NAMES = {
    "points": "Points",
    "points sd": "Points, spread of a team's games",
    "games decided by <= 8": "Games decided by 8 or less",
    "pass yards (net)": "Net pass yards",
    "YAC per completion": "Yards after a catch",
    "air yards per att": "Air yards a pass",
    "air 20+ share": "Passes of 20 air yards and more",
    "yards per attempt": "Yards a pass",
    "yards per carry": "Yards a carry",
    "completion %": "Completed",
    "run<=0": "Runs for 0 or less",
    "run1-3": "Runs of 1 to 3",
    "run4-6": "Runs of 4 to 6",
    "run7-9": "Runs of 7 to 9",
    "run10-19": "Runs of 10 to 19",
    "run20-39": "Runs of 20 to 39",
    "run40+": "Runs of 40 and more",
    "third down conv": "Third downs converted",
    "fourth down conv": "Fourth downs converted",
    "drive start (to goal)": "Drives start, yards to goal",
}
LINE = re.compile(r"^(\S.*?) {2,}(-?\d+\.\d+)(?: +(-?\d+\.\d+))?")


def read(text):
    """match_check's rows: name to the engine's number (the first of a name)."""
    out = {}
    for line in text.splitlines():
        m = LINE.match(line)
        if m and m[1] not in out:
            out[m[1]] = float(m[2])
    return out


def play(tool, level, out, leagues=12, games=1000, own=0):
    rows = {}
    for seed in range(1, leagues + 1):
        env = dict(os.environ)
        if own:
            env |= {"AFM_LEAGUE_FIRST": str((seed - 1) * own), "AFM_LEAGUE_CLASSES": str(own)}
        run = [tool, level, str(games), str(seed)]
        text = subprocess.run(run, capture_output=True, text=True, check=True, env=env).stdout
        got = read(text)
        for k, _ in ROWS:
            rows.setdefault(k, []).append(got[k])
        print(f"{level} league {seed}: {got['points']:.2f} points", file=sys.stderr, flush=True)
    data = {"level": level, "leagues": leagues, "games": games, "own_classes": own, "rows": rows}
    Path(out).write_text(json.dumps(data, indent=1) + "\n")


def real(level):
    """Real football's own numbers: name to (mean, each season's), or none."""
    real_world = ROOT / "data/real-world"
    if level == "nfl":
        d = json.loads((real_world / "nfl_baseline.json").read_text())
        return {k: (v, d["by_season"][k]) for k, v in d["mean"].items()}
    if level in ("fbs", "fcs"):
        d = json.loads((real_world / "college_game_targets.json").read_text())["divisions"][level]
        g, r = d["per_team_game"], d["rates"]
        found = {
            "points": g.get("final_score"),
            "plays": g.get("plays"),
            "pass attempts": g.get("att"),
            "carries": g.get("carries"),
            "rush yards": g.get("rush_yards"),
            "pass TD": g.get("pass_td"),
            "rush TD": g.get("rush_td"),
            "sacks": g.get("sacks"),
            "interceptions": g.get("int"),
            "completion %": r.get("completion_pct"),
            "yards per attempt": r.get("yards_per_attempt"),
            "yards per carry": r.get("yards_per_carry"),
            "third down conv": r.get("third_down_conversion"),
        }
        found = {k: (v, []) for k, v in found.items() if v is not None}
        # Plays by season under today's clock (first downs since 2023). The
        # FCS counts of 2022-24 miss parts of games.
        clock = json.loads((real_world / "college_clock.json").read_text())["plays_a_team_game"][level]
        now = [v for y, v in clock.items() if int(y) >= 2023]
        found["plays"] = (sum(now) / len(now), now)
        return found
    # MaxPreps' 11-man games, winners and losers together. Its runs hold the
    # sacks, as high schools count them, so they aren't the engine's runs.
    d = json.loads((real_world / "hs_games.json").read_text())
    score, pair = d["scores"]["11_man"], d["team_lines_11_man"]["paired_games"]
    sides = [pair["winners"], pair["losers"]]
    passes = sum(t["passes"] for t in sides)
    # Only the games whose defense was typed in count its sacks.
    sacks = json.loads((real_world / "hs_sacks.json").read_text())["tackles_on_9_plays_in_10_and_losses_kept"]
    found = {
        "points": score["points_per_team_game"],
        "games decided by <= 8": score["decided_by_8_or_less"],
        "plays": sum(t["plays"] for t in sides) / 2,
        "pass attempts": passes / 2,
        "completion %": sum(t["completion"] * t["passes"] for t in sides) / passes,
        "yards per attempt": sum(t["pass_yards"] for t in sides) / passes,
        "interceptions": sum(t["picks_thrown"] for t in sides) / 2,
        "sacks": sacks["sacked"],
        "sack rate": sacks["sack_rate"],
        "punts": sum(t["punts"] for t in sides) / 2,
    }
    # The sacks rest on few games, so the read's own 95% range stands where
    # other levels have their seasons.
    ranges = {"sacks": sacks["sacked_95"], "sack rate": sacks["sack_rate_95"]}
    return {k: (v, ranges.get(k, [])) for k, v in found.items()}


def write(v, kind):
    return f"{100 * v:.1f}%" if kind == "%" else f"{v:.{kind[1]}f}"


def table(path):
    d = json.loads(Path(path).read_text())
    n, truth = d["leagues"], real(d["level"])
    print("| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |")
    print("|---|---|---|---|---|---|---|")
    for k, kind in ROWS:
        v = d["rows"][k]
        m, sd = st.mean(v), st.stdev(v)
        se = sd / n**0.5
        cells = [NAMES.get(k, k[0].upper() + k[1:]), write(m, kind)]
        more = kind if kind == "%" else f"n{int(kind[1]) + 1}"
        cells += [write(1.96 * se, more), write(sd, more)]
        if k in truth:
            r, seasons = truth[k]
            lo, hi = (min(seasons), max(seasons)) if seasons else (r, r)
            cells += [write(r, kind), f"{write(lo, kind)} to {write(hi, kind)}" if seasons else ""]
            off = f"{100 * (m / r - 1):+.0f}%"
            inside = lo - 1.96 * se <= m <= hi + 1.96 * se
            cells.append(("like real, " if inside else "**off**, ") + off)
        else:
            cells += ["", "", ""]
        print("| " + " | ".join(cells) + " |")


def diff(a, b):
    a, b = (json.loads(Path(p).read_text()) for p in (a, b))
    if any(a[k] != b[k] for k in ("level", "leagues", "games", "own_classes")):
        sys.exit("the two runs played other leagues")
    print("| A team game | Before | After | Change | Sure to ± | |\n|---|---|---|---|---|---|")
    for k, kind in ROWS:
        x, y = a["rows"][k], b["rows"][k]
        gap = [q - p for p, q in zip(x, y)]
        m, sure = st.mean(gap), 1.96 * st.stdev(gap) / len(gap) ** 0.5
        more = kind if kind == "%" else f"n{int(kind[1]) + 1}"
        cells = [NAMES.get(k, k[0].upper() + k[1:]), write(st.mean(x), kind), write(st.mean(y), kind)]
        cells += [("+" if m >= 0 else "") + write(m, more), write(sure, more), "moved" if abs(m) > sure else ""]
        print("| " + " | ".join(cells) + " |")


if __name__ == "__main__":
    what, args = (sys.argv[1] if len(sys.argv) > 1 else ""), sys.argv[2:]
    if what == "play":
        play(*args[:3], *map(int, args[3:]))
    elif what in ("table", "diff"):
        {"table": table, "diff": diff}[what](*args)
    else:
        sys.exit(__doc__)
