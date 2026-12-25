#!/usr/bin/env python3
"""What the real leagues below the FBS are made of (2026).

A conditional logit: each school's own league against every other league at
its level, by the mean miles to the members, the doublings of size apart from
the average member past the first, and the share of members of the other kind
(a private college among state colleges or the reverse). Prints each weight
in miles: how much farther a school rides to be among its own. Read by the
sizes in `crates/afm-engine/src/world/lower/mod.rs` (`other_size`,
`other_kind`, against `FAR` over `reach`).

Reads colleges.csv, colleges_lower.csv, state_colleges.csv and hs_towns.csv
in the folder above and the campuses listed in the engine's `world/geo.rs`.
Run: python3 -I data/real-world/scripts/league_fit.py
"""
import collections
import csv
import math
import pathlib
import re

HERE = pathlib.Path(__file__).resolve().parent
DATA = HERE.parent
GEO = HERE.parents[2] / "crates/afm-engine/src/world/geo.rs"
LEVELS = ("FCS", "D2", "NAIA", "D3")
# Leagues with a rule of their own for who gets in (`closed_league`, `kin`):
# they say nothing of what the others weigh.
OWN_RULE = {"Ivy", "PFL", "Patriot", "SWAC", "MEAC", "CIAA", "SIAC", "NESCAC", "WIAC"}


def rows(name):
    with open(DATA / name, newline="") as f:
        return list(csv.DictReader(f))


def places():
    at = {(r["state"], r["town"]): (float(r["lat"]), float(r["lon"])) for r in rows("hs_towns.csv")}
    listed = re.findall(r'\("([A-Z]{2})", "([^"]+)", (-?[\d.]+), (-?[\d.]+)\)', GEO.read_text())
    at.update({(s, town): (float(a), float(b)) for s, town, a, b in listed})
    return at


def miles(a, b):
    p1, p2 = math.radians(a[0]), math.radians(b[0])
    dl = math.radians(b[1] - a[1])
    h = math.sin((p2 - p1) / 2) ** 2 + math.cos(p1) * math.cos(p2) * math.sin(dl / 2) ** 2
    return 2 * 3959.0 * math.asin(math.sqrt(h))


def schools():
    at = places()
    public = {r["name"] for r in rows("state_colleges.csv")}
    out = []
    for r in rows("colleges.csv") + rows("colleges_lower.csv"):
        where = at.get((r["state"], r["city"]))
        if r["division"] not in LEVELS or where is None or "Independent" in r["conference"]:
            continue
        if r["conference"] in OWN_RULE:
            continue
        size = math.log2(max(200.0, float(r["enrollment"] or 2000)))
        kind = "State" in r["name"] or r["name"] in public
        out.append((r["division"], r["conference"], where, size, kind))
    return out


def choices(all_schools, levels):
    """For each school, the three reads of every league at its level and the
    place of its own among them."""
    out = []
    for level in levels:
        leagues = collections.defaultdict(list)
        for s in all_schools:
            if s[0] == level:
                leagues[s[1]].append(s)
        for me in (s for s in all_schools if s[0] == level):
            reads, own = [], None
            for name, members in leagues.items():
                them = [q for q in members if q is not me]
                if len(them) < 3:
                    continue
                if name == me[1]:
                    own = len(reads)
                n = len(them)
                apart = max(0.0, abs(me[3] - sum(q[3] for q in them) / n) - 1.0)
                other = sum(q[4] != me[4] for q in them) / n
                reads.append((sum(miles(me[2], q[2]) for q in them) / n / 100.0, apart, other))
            if own is not None:
                out.append((reads, own))
    return out


def solve(a, b):
    """The small linear system a x = b, by elimination."""
    n = len(b)
    m = [row[:] + [b[i]] for i, row in enumerate(a)]
    for i in range(n):
        k = max(range(i, n), key=lambda j: abs(m[j][i]))
        m[i], m[k] = m[k], m[i]
        for j in range(n):
            if j != i:
                f = m[j][i] / m[i][i]
                m[j] = [x - f * y for x, y in zip(m[j], m[i])]
    return [m[i][n] / m[i][i] for i in range(n)]


def logit(groups):
    """The weights and their standard errors (Newton's method)."""
    k = 3
    b = [0.0] * k
    for _ in range(40):
        grad = [0.0] * k
        info = [[1e-9 * (i == j) for j in range(k)] for i in range(k)]
        for reads, own in groups:
            u = [sum(x * y for x, y in zip(b, r)) for r in reads]
            top = max(u)
            p = [math.exp(x - top) for x in u]
            total = sum(p)
            p = [x / total for x in p]
            mean = [sum(q * r[i] for q, r in zip(p, reads)) for i in range(k)]
            for i in range(k):
                grad[i] += reads[own][i] - mean[i]
                for j in range(k):
                    info[i][j] += sum(q * r[i] * r[j] for q, r in zip(p, reads)) - mean[i] * mean[j]
        step = solve(info, grad)
        b = [x + y for x, y in zip(b, step)]
        if max(abs(x) for x in step) < 1e-9:
            break
    unit = [[float(i == j) for i in range(k)] for j in range(k)]
    return b, [math.sqrt(solve(info, unit[i])[i]) for i in range(k)]


def main():
    all_schools = schools()
    for levels in [(x,) for x in LEVELS] + [LEVELS]:
        groups = choices(all_schools, levels)
        b, se = logit(groups)
        print(
            f"{', '.join(levels)}: {len(groups)} schools; 100 miles {b[0]:.2f} ({se[0]:.2f}), "
            f"a doubling of size past the first {b[1]:.2f} ({se[1]:.2f}), all members of the other kind "
            f"{b[2]:.2f} ({se[2]:.2f}); in miles: a doubling {100 * b[1] / b[0]:.0f}, the other kind {100 * b[2] / b[0]:.0f}"
        )


if __name__ == "__main__":
    main()
