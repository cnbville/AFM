"""Audit an AFM run and optional independent repeat. Write the checked CSV to stdout."""
import argparse
import csv
import re
from datetime import date, timedelta
from itertools import product
from pathlib import Path
import sys


DRILLS = {
    "QB": "QuickRelease", "RB": "BallSecurity", "WR": "RouteRunning", "TE": "Catching",
    "OT": "PassBlocking", "IOL": "HandUse", "EDGE": "FinesseRush", "DT": "BlockShedding",
    "LB": "Tackling", "CB": "ManCoverage", "S": "ZoneCoverage", "K": "LongKickAccuracy",
    "P": "PuntPlacement", "LS": "LongSnapping",
}
POSITIONS = tuple(DRILLS)
SITES = ("Knee", "Shoulder")
PATTERNS = ("short", "eight", "long", "two_spells", "four_spells", "alternate")
FILM_ONLY = {"QB", "WR", "CB", "S", "K", "P"}
CHECKS = {
    "all_positions_two_points_and_year_close",
    "film_cannot_pay_for_a_physical_priority",
    "nfl_mondays_two_absences_and_replay",
    "pro_absences_use_the_live_record_and_stop_at_clearance",
    "recovers_earned_skills_after_rust",
    "repeated_spells_by_position",
    "restrictions_and_return",
    "results_remain_evidence_without_another_payment",
    "retires_skill_projects_but_keeps_body_work",
}


def check_transcript(log, repeat=False):
    """The main run requires all nine controls. The repeat isolates the injury trial."""
    starts = re.findall(r"^running (\d+) tests?$", log, re.M)
    ends = re.findall(r"^test result: (.*)$", log, re.M)
    assert len(starts) == len(ends) == 1, "Expected one complete engine test run"
    count = int(starts[0])
    assert ends[0].startswith(f"ok. {count} passed; 0 failed; 0 ignored;"), ends[0]
    tests = re.findall(r"^test training::instruction::tests::open_development_(\w+) \.\.\. ", log, re.M)
    if repeat:
        assert count == 1 and tests == ["repeated_spells_by_position"], tests
        return
    assert len(tests) == len(set(tests)) <= count and CHECKS <= set(tests), CHECKS - set(tests)
    controls = re.findall(
        r"result (WR FBS Separation|EDGE NFL FinesseRush) practice 36 total 72 legacy (-?\d+\.\d+) open 0$",
        log, re.M,
    )
    assert len(controls) == 2 and set(dict(controls)) == {"WR FBS Separation", "EDGE NFL FinesseRush"}
    assert float(dict(controls)["EDGE NFL FinesseRush"]) > 0


def read_run(log):
    check_transcript(log)
    outcomes = {}
    points = {}
    for line in log.splitlines():
        # The Rust harness prefixes the first line with the name of its test.
        if "POSITION," in line:
            pos, role, drill, field, film = line.split("POSITION,", 1)[1].split(",")
            assert pos in DRILLS and pos not in points and drill == DRILLS[pos], line
            assert role == ("Specialist" if pos in {"K", "P", "LS"} else "Backup"), line
            assert 55 < float(field) <= 100 and 55 < float(film) <= 100, line
            points[pos] = (role, drill, field, film)
        if "SPELL," not in line:
            continue
        row = line.split("SPELL,", 1)[1].split(",")
        pos, site, pattern, count, films, lifts, recognition, strength, up, tie, down = row
        key = (pos, site, pattern)
        assert key not in outcomes, key
        n = 512 if pos == "EDGE" else 64
        assert int(count) == int(up) + int(tie) + int(down) == n, row
        assert min(int(up), int(tie), int(down)) >= 0, row
        # This controlled calendar provides extra film to every participant.
        # Only the positions with weekly strength can record a lift.
        assert int(films) == n and int(lifts) == (0 if pos in FILM_ONLY else n), row
        assert int(up) + int(down) <= int(lifts), row
        assert 0 < float(recognition) < 1 and -1 < float(strength) < 1, row
        if not int(lifts):
            assert float(strength) == 0, row
        outcomes[key] = row
    assert set(points) == set(POSITIONS)
    assert set(outcomes) == set(product(POSITIONS, SITES, PATTERNS))
    total = sum(int(row[3]) for row in outcomes.values())
    assert total == 16128 and re.findall(r"^COMPARE,(\d+)$", log, re.M) == [str(total)]
    summaries = re.findall(
        r"^NFL user (\d+), CPU (\d+), 12 replays, extra film \[45, 45\], "
        r"extra lifting \[45, 45\], field after return \[45, 45\]$", log, re.M,
    )
    assert len(summaries) == 1 and summaries[0][0] != summaries[0][1]
    weeks = re.findall(r"NFL (\d+), Receipt \{ id: (\d+), monday: (\d+), (.+) \}$", log, re.M)
    assert len(weeks) == log.count(", Receipt {") == 12
    for week, (k, player, day, row) in enumerate(weeks):
        assert int(k) == week and player == summaries[0][0], (week, player)
        assert int(day) == int(weeks[0][2]) + 7 * week, day
        assert (date(1970, 1, 1) + timedelta(days=int(day))).weekday() == 0, day
        week = int(k)
        injured = week % 6 < 3
        target = "Strength" if week < 6 else "LowerBody"
        field = 0 if injured else 15
        extra = f"(Some(PlayRecognition), 15), (Some({target}), 15)" if injured else "(None, 0), (None, 0)"
        assigned = f"assignments: [(Some(FinesseRush), {field}), (Some(PlayRecognition), 15)]"
        assert row == f"{assigned}, replacements: [{extra}]", row
    return outcomes


def check_repeat(log, outcomes):
    check_transcript(log, repeat=True)
    remaining = outcomes.copy()
    for line in log.splitlines():
        if "SPELL," not in line:
            continue
        row = line.split("SPELL,", 1)[1].split(",")
        key = tuple(row[:3])
        assert key in remaining, ("Unexpected or repeated group", key)
        assert row == remaining.pop(key), ("Changed result", key)
    assert not remaining, ("Missing groups", sorted(remaining))
    assert re.findall(r"^COMPARE,(\d+)$", log, re.M) == ["16128"]


def main():
    if not __debug__:
        raise SystemExit("Use Python with assertions enabled to check the engine transcript")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", type=Path, help="Full serial open_development engine transcript")
    parser.add_argument("--repeat", type=Path, help="Separate repeated_spells_by_position transcript")
    args = parser.parse_args()
    outcomes = read_run(args.run.read_text())
    if args.repeat:
        check_repeat(args.repeat.read_text(), outcomes)
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["position", "restriction", "pattern", "pairs", "extra_film", "extra_lift",
                     "mean_recognition_difference", "mean_strength_difference", "higher", "same", "lower"])
    for key in product(POSITIONS, SITES, PATTERNS):
        writer.writerow(outcomes[key])


if __name__ == "__main__":
    main()
