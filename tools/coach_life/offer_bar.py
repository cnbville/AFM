"""The offer bar lane's world measure: what a smooth fall at the bar does to
the coaching carousel (`staff::over_bar`, `docs/trials/offer-bar.md`).

Reads `family_check` folders built on one seed, each an arm (the first is
the before, the cliff), from the recorded seasons on. Prints, arm by arm:
1. the offers an AI coach in a job weighed, by the pull he read: calls, yes
   and the rate;
2. FBS head coach hires by where the man was, against real
   (`data/real-world/coach_moves.json`, 2021-2025: 49% head coaches, 37%
   assistants, 5% NFL, 9.2% the school's own man);
3. FBS head coach and coordinator seasons by how they ended;
4. voluntary moves a season at every level (left for another job, hired the
   same cycle), and moves after a firing.

Usage: python3 -I offer_bar.py FIRST_SEASON NAME=DIR [NAME=DIR ...]
"""

import csv
import sys
from collections import Counter

BANDS = [(-9, -0.10), (-0.10, -0.05), (-0.05, -0.02), (-0.02, 0.0), (0.0, 0.03), (0.03, 0.06), (0.06, 0.10), (0.10, 9)]


def rows(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def pct(a, b):
    return f"{100 * a / b:5.1f}%" if b else "    -"


def band(x):
    for lo, hi in BANDS:
        if lo < x <= hi:
            return (lo, hi)
    return BANDS[-1]


def offers(d, first):
    calls, yes, exp = Counter(), Counter(), Counter()
    for r in rows(d + "/offers.csv"):
        if r["kind"] != "offer" or int(r["year"]) < first:
            continue
        pull = float(r["rest"]) + (float(r["family"]) if r["applied"] == "1" else 0.0)
        b = band(pull)
        for k in (b, "all"):
            calls[k] += 1
            yes[k] += r["said"] == "yes"
            exp[k] += float(r["p_with"])
    return calls, yes, exp


def hires(d, first):
    k = Counter()
    for r in rows(d + "/moves.csv"):
        if int(r["season"]) < first or r["from_level"] == "Other":
            continue
        if r["to_level"] == "FBS" and r["to_role"] == "HC" and (r["moved"] == "1" or r["from_role"] != "HC"):
            if r["moved"] == "0":
                kind = "same school"
            elif r["from_level"] == "NFL":
                kind = "NFL"
            elif r["from_role"] == "HC":
                kind = "head coach"
            else:
                kind = "assistant"
            k[kind] += 1
    return k


def ends(d, first):
    seasons, ended = Counter(), Counter()
    for r in rows(d + "/years.csv"):
        if int(r["season"]) < first or r["level"] != "FBS" or r["role"] not in ("HC", "OC", "DC"):
            continue
        g = "head coach" if r["role"] == "HC" else "coordinator"
        seasons[g] += 1
        if r["ended"]:
            e = r["ended"]
            e = "left for another job" if e == "left for another job" else ("fired or let go" if ("fired" in e or "let go" in e) else "other")
            ended[(g, e)] += 1
            ended[(g, "any")] += 1
    return seasons, ended


def moves(d, first):
    vol, after, years = 0, 0, set()
    for r in rows(d + "/moves.csv"):
        s = int(r["season"])
        if s < first:
            continue
        years.add(s)
        if r["moved"] != "1":
            continue
        if r["ended"] == "left for another job" and r["gap"] == "0":
            vol += 1
        else:
            after += 1
    n = max(1, len(years))
    return vol / n, after / n


def main():
    first = int(sys.argv[1])
    arms = [a.split("=", 1) for a in sys.argv[2:]]

    print("## 1. Offers to men in jobs, by the pull he read\n")
    data = {name: offers(d, first) for name, d in arms}
    print("pull | " + " | ".join(f"{n} calls, yes" for n, _ in arms))
    for b in BANDS + ["all"]:
        label = "all" if b == "all" else f"{b[0]:+.2f} to {b[1]:+.2f}".replace("-9.00", "below").replace("+9.00", "up")
        cells = []
        for name, _ in arms:
            c, y, _e = data[name]
            cells.append(f"{c[b]}, {y[b]} ({pct(y[b], c[b]).strip()})")
        print(f"{label} | " + " | ".join(cells))
    print()

    print("## 2. FBS head coach hires by where the man was (real 2021-2025: head coach 49%, assistant 37%, NFL 5%, same school 9.2%)\n")
    for name, d in arms:
        k = hires(d, first)
        t = sum(k.values())
        print(f"{name}: {t} hires; " + ", ".join(f"{x} {k[x]} ({pct(k[x], t).strip()})" for x in ("head coach", "assistant", "NFL", "same school")))
    print()

    print("## 3. FBS head coach and coordinator seasons by how they ended\n")
    for name, d in arms:
        s, e = ends(d, first)
        for g in ("head coach", "coordinator"):
            print(
                f"{name} {g}: {s[g]} seasons; ended {pct(e[(g, 'any')], s[g]).strip()}: "
                + ", ".join(f"{x} {pct(e[(g, x)], s[g]).strip()}" for x in ("left for another job", "fired or let go", "other"))
            )
    print()

    print("## 4. Moves a season, every level\n")
    for name, d in arms:
        v, a = moves(d, first)
        print(f"{name}: voluntary {v:.0f}, after a firing or a gap {a:.0f}")


if __name__ == "__main__":
    main()
