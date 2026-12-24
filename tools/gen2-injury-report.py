"""Audit one completed AFM run. Write all positions and schedules as CSV to stdout."""
import csv
from itertools import product
from pathlib import Path
import sys


POSITIONS = "QB RB WR TE OT IOL EDGE DT LB CB S K P LS".split()
SITES = ("Knee", "Shoulder")
PATTERNS = ("short", "eight", "long", "two_spells", "four_spells", "alternate")


def read_run(log):
    outcomes = {}
    points = {}
    for line in log.splitlines():
        # The Rust harness prefixes the first line with the name of its test.
        if "POSITION," in line:
            pos, role, drill, field, film = line.split("POSITION,", 1)[1].split(",")
            assert pos not in points and float(field) > 55 and float(film) > 55, line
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
        assert 0 <= int(lifts) <= int(films) <= n, row
        assert int(up) + int(down) <= int(lifts), row
        assert 0 < float(recognition) < 1 and -1 < float(strength) < 1, row
        if not int(lifts):
            assert float(strength) == 0, row
        outcomes[key] = row
    assert set(points) == set(POSITIONS)
    assert set(outcomes) == set(product(POSITIONS, SITES, PATTERNS))
    total = sum(int(row[3]) for row in outcomes.values())
    assert total == 16128 and f"COMPARE,{total}" in log
    assert "test result: ok." in log and "0 failed" in log
    assert "open_development_recovers_earned_skills_after_rust" in log
    assert "open_development_results_remain_evidence_without_another_payment" in log
    return outcomes


def main():
    if len(sys.argv) != 2:
        raise SystemExit("Pass one engine test transcript recorded with --nocapture --test-threads=1")
    outcomes = read_run(Path(sys.argv[1]).read_text())
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["position", "restriction", "pattern", "pairs", "extra_film", "extra_lift",
                     "mean_recognition_difference", "mean_strength_difference", "higher", "same", "lower"])
    for key in product(POSITIONS, SITES, PATTERNS):
        writer.writerow(outcomes[key])


if __name__ == "__main__":
    main()
