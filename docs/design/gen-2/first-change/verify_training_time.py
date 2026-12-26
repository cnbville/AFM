"""Verify the paired AFM engine runs and build the training-time tables."""
import csv
import hashlib
import itertools
import math
import sys
from collections import Counter, defaultdict
from pathlib import Path
from statistics import fmean

SITES = ("knee", "shoulder")
PLANS = ("lift15", "split15", "film15", "split30", "both30", "split60", "both60")
CASES = ("eight", "four_twice", "two_four_times", "camp8", "summer8", "long24")
NEW = {"QB", "WR", "CB", "S", "K", "P"}
POSITIONS = "QB RB WR TE OT IOL EDGE DT LB CB S K P LS".split()


def read(file):
    with file.open(newline="") as stream:
        yield from csv.DictReader(stream)


def write(file, rows):
    with file.open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=rows[0].keys(), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def average(values):
    return f"{fmean(values):.7f}"


def summary(rows, detailed):
    r = rows[0]
    out = {k: r[k] for k in ("pos", "injury", "pattern", "plan")}
    out["n"] = len(rows)
    for col in ("minutes_film", "minutes_lift", "load"):
        assert all(x[col] == r[col] for x in rows)
        out[col] = r[col]
    if detailed:
        for col in ("film0", "film", "edit_film", "body0", "body", "edit_body"):
            out[col] = average(x[col] for x in rows)
    for attr in ("film", "body"):
        delta = [x["edit_" + attr] - x[attr] for x in rows]
        out[attr + "_delta"] = average(delta)
        out[attr + "_up"] = sum(v > 0 for v in delta)
        if attr == "body":
            out["tied"] = delta.count(0)
            out["down"] = sum(v < 0 for v in delta)
        rounded = [math.floor(x["edit_" + attr] + .5) - math.floor(x[attr] + .5) for x in rows]
        out[attr + "_rounded_up"] = sum(v > 0 for v in rounded)
        out[attr + "_rounded_down"] = sum(v < 0 for v in rounded)
        if detailed:
            out[attr + "_end_delta"] = average(x["edit_" + attr + "_end"] - x[attr + "_end"] for x in rows)
    if detailed:
        vs = [x["vs_split"] for x in rows]
        out["vs_split15"] = average(vs)
        out["beats_split15"] = sum(d > 0 for d in vs)
        out["ties_split15"] = vs.count(0)
        out["loses_to_split15"] = sum(d < 0 for d in vs)
    return out


def current(file):
    for x in read(file):
        for col in list(x)[8:]:
            x[col] = float(x[col])
            assert math.isfinite(x[col])
        if x["pos"] in NEW:
            assert x["body"] == x["edit_body"] and x["body_end"] == x["edit_body_end"]
        yield x


def verify_year(file):
    sample = list(read(file))
    assert len(sample) == len({r["id"] for r in sample}) == 2176
    new = [r for r in sample if r["pos"] in NEW]
    assert len(new) == 768 and all(r["weekly"] == r["weighted"] == "false" for r in new)
    for key in ("upper", "lower"):
        change = sum(r[key + "0"] != r[key + "_open"] for r in new)
        print(key, "changed at opening", change, "of", len(new))
        assert all(r[key + "_open"] == r[key + "_close"] for r in new)
        print(key, "changed after opening", 0, "of", len(new))



def main():
    if not __debug__:
        raise RuntimeError("Enable assertions for the verification pass")
    src, dest = map(Path, sys.argv[1:])
    dest.mkdir(exist_ok=True, parents=True)
    verify_year(src / "current-year.csv")
    days = list(read(src / "schedule.csv"))
    assert len(days) == 53 * len(PLANS) * 2
    for d in days:
        combined = int(d["lift"]) + int(d["extra_film"])
        assert combined <= int(d["available"])
        assert combined <= int(d["plan"][-2:])
        assert int(d["extra_film"]) <= 15
        if combined:
            assert int(d["recovery"]) > 0
    write(dest / "time-calendar.csv", [r for r in days if r["role"] == "Starter" and
                                        r["plan"] in ("split15", "split30", "split60")])
    data = current(src / "current.csv")
    tables, positions, examples = [], [], []
    counts = Counter()
    cells = defaultdict(list)
    for position, block in itertools.groupby(data, lambda r: r["pos"]):
        expected = 512 if position == "EDGE" else 128
        for (pid, injury, case), player in itertools.groupby(
                block, lambda r: (r["id"], r["injury"], r["pattern"])):
            assert injury in SITES and case in CASES
            index = POSITIONS.index(position)
            assert 0 < int(pid) - 100000 - index * 1000 <= expected
            rows = list(player)
            assert [r["plan"] for r in rows] == list(PLANS)
            ref = rows[1]
            for r in rows:
                assert all(r[k] == ref[k] for k in ("body0", "body", "body_end", "film0", "film", "film_end"))
                assert r["edit_film"] >= r["film"] and r["edit_film_end"] >= r["film_end"]
                assert r["minutes_lift"] != "0" or r["edit_body"] == r["body"]
                if r["plan"].startswith("split"):
                    assert r["edit_film"] == ref["edit_film"]
                if case == "summer8":
                    assert r["minutes_film"] == r["minutes_lift"] == "0"
                r["vs_split"] = r["edit_body"] - ref["edit_body"]
                cells[injury, case, r["plan"]].append(r)
                counts[position] += 1
                if (case == "eight" and injury == "knee"
                        and (int(pid) % 1000 == 1 or int(pid) in (106004, 106077, 106130))):
                    examples.append(r)
        assert counts[position] == expected * len(SITES) * len(CASES) * len(PLANS)
        for injury in SITES:
            for case in CASES:
                for plan in PLANS:
                    rows = cells[injury, case, plan]
                    assert len(rows) == len({x["id"] for x in rows}) == expected
                    if position == "EDGE":
                        tables.append(summary(rows, True))
                    if case == "eight":
                        positions.append(summary(rows, False))
        cells.clear()
    assert sum(counts.values()) == 182784 and len(counts) == 14
    write(dest / "time-edge.csv", tables)
    write(dest / "time-positions.csv", positions)
    write(dest / "time-examples.csv", examples)
    print("Paired rows per engine", sum(counts.values()))
    for name in ("current-year", "current", "schedule"):
        h = hashlib.sha256()
        with (src / (name + ".csv")).open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                h.update(chunk)
        print(name, h.hexdigest())


if __name__ == "__main__":
    main()
