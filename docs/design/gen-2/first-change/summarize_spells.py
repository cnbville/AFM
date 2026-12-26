"""Summarize tagged output of gen2_spells. Standard library only, Python 3.9+."""
import csv
import hashlib
import math
import sys
from collections import defaultdict
from datetime import date, timedelta
from pathlib import Path
from statistics import fmean, median

POSITIONS = "QB RB WR TE OT IOL EDGE DT LB CB S K P LS".split()
BODY = set("RB TE OT IOL EDGE DT LB LS".split())
SITES = ("knee", "shoulder")
CASES = {
    # Date of first absence, length of each spell, intervening healthy weeks.
    "one": ("08-24", [1], 0), "two": ("08-24", [2], 0),
    "four": ("08-24", [4], 0), "six": ("08-24", [6], 0),
    "eight": ("08-24", [8], 0), "twelve": ("08-24", [12], 0),
    "sixteen": ("08-24", [16], 0), "long24": ("07-27", [24], 0),
    "two_twice": ("08-24", [2, 2], 2), "four_twice": ("08-24", [4, 4], 2),
    "two_four_times": ("08-24", [2, 2, 2, 2], 1), "six_twice": ("08-24", [6, 6], 2),
    "spring8": ("03-02", [8], 0), "summer8": ("06-01", [8], 0),
    "camp8": ("08-03", [8], 0), "late8": ("11-02", [8], 0),
}
FOLLOW = ("out", "plus4", "final")


def read(path):
    with path.open(newline="") as f:
        return list(csv.DictReader(f))


def write(path, rows):
    with path.open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=rows[0].keys(), lineterminator="\n")
        w.writeheader()
        w.writerows(rows)


def expected(weeks, role, pattern):
    start, runs, gap = CASES[pattern]
    day = first = date.fromisoformat("2026-" + start)
    used = 0
    for n in runs:
        for i in range(n):
            key = role, (day + timedelta(weeks=i)).isoformat()
            used += weeks[key]["eligible"] == "true"
        day += timedelta(weeks=n + gap)
    span = sum(runs) + gap * (len(runs) - 1)
    return first.isoformat(), span, sum(runs), used


def check(rows, calendar):
    weeks = {(r["role"], r["monday"]): r for r in calendar}
    assert len(weeks) == len(calendar) == 106
    for w in weeks.values():
        if w["eligible"] == "true":
            assert float(w["field"]) == 1 and float(w["film"]) > 0
            assert int(w["recovery"]) > 0 and float(w["added_load"]) >= 0
        else:
            assert w["body_base"] == w["body_edit"] and float(w["added_load"]) == 0
    groups = defaultdict(dict)
    starts, ends = {}, {}
    expect = {(p, k): expected(weeks, "Specialist" if p in ("K", "P", "LS") else "Starter", k)
              for p in POSITIONS for k in CASES}
    for r in rows:
        pos, site, k, pid = r["pos"], r["injury"], r["pattern"], int(r["id"])
        obs = r["start"], int(r["span"]), int(r["missed"]), int(r["used"])
        assert obs == expect[pos, k]
        assert r["defers"] == str(pos in BODY).lower()
        assert site in SITES and pid not in groups[pos, site, k]
        groups[pos, site, k][pid] = r
        for col in list(r)[10:]:
            r[col] = float(r[col])
            assert math.isfinite(r[col])
        initial = r["film0"], r["body0"], r["field0"]
        assert starts.setdefault((pid, site, r["start"]), initial) == initial
        healthy = r["film_final"], r["healthy_body_final"], r["healthy_field_final"]
        assert ends.setdefault((pid, site), healthy) == healthy
        for t in FOLLOW:
            film = delta(r, "film", t)
            body = delta(r, "body", t)
            assert film >= 0 and r["field_" + t] <= r["healthy_field_" + t]
            if not obs[3]:
                assert film == body == 0
            if pos not in BODY:
                assert body == 0
    for i, pos in enumerate(POSITIONS):
        base = 100000 + 1000 * i
        ids = set(range(base + 1, base + (513 if pos == "EDGE" else 129)))
        for k in CASES:
            a, b = [groups[pos, s, k] for s in SITES]
            assert a.keys() == b.keys() == ids
            for pid in ids:
                for t in FOLLOW:
                    for col in ("film_", "edit_film_", "field_", "healthy_field_"):
                        assert a[pid][col + t] == b[pid][col + t]
    assert len(rows) == 69632 and len(groups) == 448
    return groups


def delta(r, metric, t):
    key = metric + "_" + t
    return r["edit_" + key] - r[key]


def avg(values):
    return f"{fmean(values):.7f}"


def score(xs, prefix):
    return {prefix + "_mean": avg(xs), prefix + "_higher": sum(x > 0 for x in xs),
            prefix + "_tied": xs.count(0), prefix + "_lower": sum(x < 0 for x in xs)}


def summarize(sample, detailed):
    r = sample[0]
    out = {k: r[k] for k in ("pos", "injury", "pattern", "start", "span", "missed", "used", "defers")}
    out["n"] = len(sample)
    if detailed:
        for key in ("film0", "body0", "field0"):
            out[key] = avg(x[key] for x in sample)
    for t in FOLLOW:
        film = [delta(x, "film", t) for x in sample]
        body = sorted(delta(x, "body", t) for x in sample)
        if detailed:
            for name in ("film", "edit_film", "body", "edit_body", "field", "healthy_field", "healthy_body"):
                key = name + "_" + t
                out[key] = avg(x[key] for x in sample)
            out["median_" + t] = f"{median(body):.7f}"
            out["p10_" + t] = f"{body[math.ceil(0.10 * len(body))-1]:.7f}"
            out["p90_" + t] = f"{body[math.ceil(0.90 * len(body))-1]:.7f}"
            out["rounded_up_" + t] = sum(math.floor(x["edit_body_" + t] + .5)
                                          > math.floor(x["body_" + t] + .5) for x in sample)
            out["rounded_down_" + t] = sum(math.floor(x["edit_body_" + t] + .5)
                                            < math.floor(x["body_" + t] + .5) for x in sample)
            out["lost_lead_" + t] = sum(delta(x, "body", "out") > 0 >= delta(x, "body", t)
                                         for x in sample)
        if t != "plus4" or detailed:
            out["extra_film_" + t] = avg(film)
            out["film_higher_" + t] = sum(x > 0 for x in film)
            out["missed_field_" + t] = avg(x["healthy_field_" + t] - x["field_" + t] for x in sample)
            out.update(score(body, "strength_" + t))
    return out


def recurrence(groups):
    output = []
    for site in SITES:
        for single, split in (("four", "two_twice"), ("eight", "four_twice"),
                              ("eight", "two_four_times"), ("twelve", "six_twice")):
            a, b = [groups["EDGE", site, k] for k in (single, split)]
            for pid in a:
                for key in ("missed", "used", "body0", "field0", "film0"):
                    assert a[pid][key] == b[pid][key]
            row = dict(injury=site, continuous=single, split=split, n=len(a))
            for metric in ("film", "body"):
                diffs = [delta(b[i], metric, "final") - delta(a[i], metric, "final") for i in a]
                row.update(score(diffs, metric))
            row.update(score([b[i]["field_final"] - a[i]["field_final"] for i in a], "field"))
            output.append(row)
    return output


def main():
    if not __debug__:
        raise RuntimeError("Run with Python assertions enabled")
    path, calendar, output = map(Path, sys.argv[1:])
    rows = read(path)
    groups = check(rows, read(calendar))
    print("Matched", len(rows), "pairs on", len({r["id"] for r in rows}), "players")
    print("SHA256", hashlib.sha256(path.read_bytes()).hexdigest())
    detailed, positions, examples = [], [], []
    for site in SITES:
        for k in CASES:
            for pos in POSITIONS:
                sample = list(groups[pos, site, k].values())
                positions.append(summarize(sample, False))
                if pos == "EDGE":
                    detailed.append(summarize(sample, True))
                if k == "eight":
                    examples.append(sample[0])
    # Include the lowest ID with each result, rather than picking the
    # biggest improvements or losses. Keep all knee patterns for each.
    base = groups["EDGE", "knee", "eight"]
    for sign in (1, 0, -1):
        pid = min(i for i, r in base.items() if
                  (delta(r, "body", "out") > 0) - (delta(r, "body", "out") < 0) == sign)
        print("EDGE knee eight", sign, pid)
        for k in CASES:
            row = groups["EDGE", "knee", k][pid]
            if row not in examples:
                examples.append(row)
    output.mkdir(exist_ok=True, parents=True)
    write(output / "stretches.csv", detailed)
    write(output / "stretch-positions.csv", positions)
    write(output / "stretch-examples.csv", examples)
    write(output / "stretch-repeat.csv", recurrence(groups))
    print("Verified", len(positions), "cells and", len(examples), "example rows")


if __name__ == "__main__":
    main()
