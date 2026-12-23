"""Recalculate the AFM injury comparison from paired-results.csv.

Optionally pass the output of the documented Cargo run. The comparison
uses player IDs and random keys, so test order and elapsed time can vary.
"""

import csv
from decimal import Decimal
from pathlib import Path
import sys


def require(condition, reason):
    if not condition:
        raise SystemExit(reason)


def compare(first, second):
    return (sum(a > b for a, b in zip(first, second)),
            sum(a == b for a, b in zip(first, second)),
            sum(a < b for a, b in zip(first, second)))


def read_rows(lines):
    header = ("sample,injury,player_id,random_key,strength_attribute,"
              "film_before,film_original,film_revised,strength_before,"
              "strength_original,strength_revised,other_ratings_changed")
    require(lines and lines[0] == header, "Unexpected columns")
    data = {}
    for row in csv.DictReader(lines):
        key = (row["sample"], row["injury"], int(row["player_id"]), int(row["random_key"]))
        require(key not in data, f"Duplicate pair {key}")
        require(row["other_ratings_changed"] == "0", f"Other ratings changed for {key}")
        target = {"Knee": "Strength", "Shoulder": "LowerBody"}.get(key[1])
        require(row["strength_attribute"] == target, f"Wrong target for {key}")
        require(None not in row, f"Extra columns for {key}")
        values = tuple(Decimal(row[name]) for name in header.split(",")[5:-1])
        require(all(v.is_finite() and 1 <= v <= 150 for v in values), f"Invalid rating for {key}")
        data[key] = values
    expected = set()
    for injury in ("Knee", "Shoulder"):
        expected.update(("reference", injury, 7, k) for k in range(128))
        expected.update(("cohort", injury, i, 0) for i in range(1000, 1064))
    require(data.keys() == expected, "Missing or unexpected player, scenario or key")
    for sample, injury, player, key in expected:
        paired = data[sample, "Shoulder", player, key]
        require(data[sample, injury, player, key][:3] == paired[:3],
                f"Film values differ across restrictions for {player}, {key}")
    return data


def main():
    lines = Path(__file__).with_name("paired-results.csv").read_text().splitlines()
    data = read_rows(lines)
    print(f"{len(data)} unique pairs. Counts are higher / equal / lower.")
    for sample in ("cohort", "reference"):
        for injury in ("Knee", "Shoulder"):
            group = [v for k, v in data.items() if k[:2] == (sample, injury)]
            for offset, skill in [(0, "film"), (3, "strength")]:
                start, control, edit = list(zip(*group))[offset:offset+3]
                delta = [a - b for a, b in zip(edit, control)]
                print(f"{sample} {injury} {skill} n={len(group)} "
                      f"vs original {compare(edit, control)} "
                      f"vs start {compare(edit, start)} "
                      f"mean difference {sum(delta)/len(delta):+.8f} "
                      f"range [{min(delta):+.8f}, {max(delta):+.8f}]")
    for filename in sys.argv[1:]:
        output = Path(filename).read_text().splitlines()
        require(any(s.startswith("test result: ok. 25 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;")
                    for s in output), "Expected all 25 tests to run and pass")
        pairs = [s[5:] for s in output if s.startswith("PAIR,")]
        observed = read_rows([lines[0], *pairs])
        require(observed == data, "Run differs from the recorded pairs")
        print(f"All 25 tests passed and all {len(data)} pairs matched for {filename}")


if __name__ == "__main__":
    main()
