"""Searches that read interest: the world measure (`staff::interest`,
`docs/trials/searches-read-interest.md`).

Reads `family_check` folders built on one seed, each an arm (the first is
the before), from the recorded seasons on. Prints, arm by arm:
1. FBS head searches: the calls each made to men in jobs, who was called
   and who said yes (the trace's tables, `docs/trials/sitting-head-coaches.md`).
   A search is a run of offers in a row for one job (one year, level, role
   and state, no man twice): the log has no search id, so two searches for
   the same job in one state can run together, rarely;
2. every college and NFL search by level and job: calls to men in jobs, the
   share under the bar (a pull under 0.03, `staff::OFFER_BAR`) and yes;
3. FBS head coach hires by where the man was, against real
   (`data/real-world/coach_moves.json`, 2021-2025: 49% head coaches, 37%
   assistants, 5% NFL, 9.2% the school's own man);
4. FBS head coach and coordinator seasons by how they ended;
5. moves a season at every level (left for another job, hired the same
   cycle), and moves after a firing or a gap.

Usage: python3 -I interest.py FIRST_SEASON NAME=DIR [NAME=DIR ...]
"""

import csv
import statistics
import sys
from collections import Counter

BAR = 0.03
LEVELS = ["FBS", "FCS", "D2", "NAIA", "D3", "JUCO", "NFL", "HS", "Other"]
JOBS = ["HC", "coordinator", "PC"]


def rows(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def pct(a, b):
    return f"{100 * a / b:.1f}%" if b else "-"


def pull(r):
    return float(r["rest"]) + (float(r["family"]) if r["applied"] == "1" else 0.0)


def job(role):
    return "coordinator" if role in ("OC", "DC") else role


def searches(offers):
    """The offers in runs, one run a search."""
    out, cur, key, seen = [], [], None, set()
    for r in offers:
        k = (r["year"], r["to_level"], r["to_role"], r["to_state"])
        if k != key or r["coach"] in seen:
            if cur:
                out.append(cur)
            cur, key, seen = [], k, set()
        cur.append(r)
        seen.add(r["coach"])
    if cur:
        out.append(cur)
    return out


def who(r):
    lv, ro = r["from_level"], r["from_role"]
    if ro == "HC":
        if lv == "FBS":
            return "sitting FBS head coach"
        if lv == "FCS":
            return "FCS head coach"
        if lv == "NFL":
            return "NFL head coach"
        return "head coach below FCS"
    if lv == "FBS" and ro in ("OC", "DC"):
        return f"FBS {'offensive' if ro == 'OC' else 'defensive'} coordinator"
    if lv == "NFL" and ro in ("OC", "DC"):
        return "NFL coordinator"
    return "anyone else"


WHO = [
    "sitting FBS head coach",
    "FCS head coach",
    "head coach below FCS",
    "NFL head coach",
    "FBS offensive coordinator",
    "FBS defensive coordinator",
    "NFL coordinator",
    "anyone else",
]


def fbs_heads(offers):
    runs = [s for s in searches(offers) if s[0]["to_level"] == "FBS" and s[0]["to_role"] == "HC"]
    calls = [r for s in runs for r in s]
    sitting = [r for r in calls if who(r) == "sitting FBS head coach"]
    under = [r for r in sitting if pull(r) < BAR]
    never = sum(1 for s in runs if not any(r["from_role"] == "HC" and pull(r) >= BAR for r in s))
    print(f"- searches: {len(runs)}; calls a search, median {statistics.median([len(s) for s in runs]) if runs else 0}")
    print(f"- first call to a sitting FBS head coach: {sum(1 for s in runs if who(s[0]) == 'sitting FBS head coach')} of {len(runs)}")
    print(f"- calls to sitting FBS head coaches: {len(sitting)} of {len(calls)} ({pct(len(sitting), len(calls))})")
    if sitting:
        print(f"  under the bar: {pct(len(under), len(sitting))} (median pull {statistics.median([pull(r) for r in sitting]):+.2f})")
    print(f"- searches that never called a head coach the job was a step up for: {never} of {len(runs)} ({pct(never, len(runs))})")
    print()
    print("called man | calls | under the bar | yes")
    print("---|---|---|---")
    by = Counter()
    for r in calls:
        k = who(r)
        by[(k, "calls")] += 1
        by[(k, "under")] += pull(r) < BAR
        by[(k, "yes")] += r["said"] == "yes"
    over = [r for r in calls if r["from_role"] == "HC" and pull(r) >= BAR]
    for k in WHO:
        if by[(k, "calls")]:
            print(f"{k} | {by[(k, 'calls')]} | {pct(by[(k, 'under')], by[(k, 'calls')])} | {pct(by[(k, 'yes')], by[(k, 'calls')])}")
    if over:
        exp = sum(float(r["p_with"]) for r in over)
        print(f"head coach, pull over the bar | {len(over)} | 0% | {pct(sum(r['said'] == 'yes' for r in over), len(over))} (expected {pct(exp, len(over))})")
    print(f"all | {len(calls)} | {pct(sum(pull(r) < BAR for r in calls), len(calls))} | {pct(sum(r['said'] == 'yes' for r in calls), len(calls))}")


def every_search(offers):
    k = Counter()
    for r in offers:
        key = (r["to_level"], job(r["to_role"]))
        k[(key, "calls")] += 1
        k[(key, "under")] += pull(r) < BAR
        k[(key, "yes")] += r["said"] == "yes"
    return k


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
                k[f"head coach from {r['from_level'] if r['from_level'] in ('FBS', 'FCS') else 'below FCS'}"] += 1
                if r["ended"] != "left for another job":
                    k["head coach let go first"] += 1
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
    offers = {name: [r for r in rows(d + "/offers.csv") if r["kind"] == "offer" and int(r["year"]) >= first] for name, d in arms}

    print("## 1. FBS head searches: calls to men in jobs\n")
    for name, _ in arms:
        print(f"### {name}\n")
        fbs_heads(offers[name])
        print()

    print("## 2. Every search: calls to men in jobs, under the bar, yes\n")
    data = {name: every_search(offers[name]) for name, _ in arms}
    keys = sorted({k for name, _ in arms for (k, _x) in data[name]}, key=lambda k: (LEVELS.index(k[0]) if k[0] in LEVELS else 99, JOBS.index(k[1]) if k[1] in JOBS else 9))
    print("search | " + " | ".join(f"{n}: calls, under, yes" for n, _ in arms))
    print("---|" + "---|" * len(arms))
    for key in keys:
        cells = []
        for name, _ in arms:
            k = data[name]
            c = k[(key, "calls")]
            cells.append(f"{c}, {pct(k[(key, 'under')], c)}, {pct(k[(key, 'yes')], c)}")
        print(f"{key[0]} {key[1]} | " + " | ".join(cells))
    print()

    print("## 3. FBS head coach hires by where the man was (real 2021-2025: head coach 49%, assistant 37%, NFL 5%, same school 9.2%)\n")
    for name, d in arms:
        k = hires(d, first)
        t = sum(k[x] for x in ("head coach", "assistant", "NFL", "same school"))
        print(f"{name}: {t} hires; " + ", ".join(f"{x} {k[x]} ({pct(k[x], t)})" for x in ("head coach", "assistant", "NFL", "same school")))
        print(
            f"  head coaches: "
            + ", ".join(f"{x[len('head coach '):]} {k[x]}" for x in ("head coach from FBS", "head coach from FCS", "head coach from below FCS", "head coach let go first"))
        )
    print()

    print("## 4. FBS head coach and coordinator seasons by how they ended (real: about 40% of coordinators a season)\n")
    for name, d in arms:
        s, e = ends(d, first)
        for g in ("head coach", "coordinator"):
            print(
                f"{name} {g}: {s[g]} seasons; ended {pct(e[(g, 'any')], s[g])}: "
                + ", ".join(f"{x} {pct(e[(g, x)], s[g])}" for x in ("left for another job", "fired or let go", "other"))
            )
    print()

    print("## 5. Moves a season, every level\n")
    for name, d in arms:
        v, a = moves(d, first)
        print(f"{name}: voluntary {v:.0f}, after a firing or a gap {a:.0f}")


if __name__ == "__main__":
    main()
