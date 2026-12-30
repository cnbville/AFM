"""Reads two arms of `character_check world` beside each other: what the
markets make of how a man works, with and without teams hearing it.

python3 -I tools/character/read.py <off folder> <on folder>
"""
import csv
import math
import os
import sys


def rows(folder, name):
    with open(os.path.join(folder, name)) as f:
        return list(csv.DictReader(f))


def mean(xs):
    return sum(xs) / len(xs) if xs else float("nan")


def thirds(men, key):
    """The bottom, middle and top third by how they work."""
    xs = sorted(key(m) for m in men)
    if len(xs) < 9:
        return None
    a, b = xs[len(xs) // 3], xs[2 * len(xs) // 3]
    return a, b


def slope(men, y, xs):
    """Least squares of y on xs (each a function of a man) with a constant."""
    k = len(xs) + 1
    m = [[0.0] * k for _ in range(k)]
    v = [0.0] * k
    for r in men:
        x = [1.0] + [f(r) for f in xs]
        for i in range(k):
            v[i] += x[i] * y(r)
            for j in range(k):
                m[i][j] += x[i] * x[j]
    for i in range(k):
        p = max(range(i, k), key=lambda r: abs(m[r][i]))
        m[i], m[p], v[i], v[p] = m[p], m[i], v[p], v[i]
        if abs(m[i][i]) < 1e-12:
            return [float("nan")] * k
        for r in range(i + 1, k):
            f = m[r][i] / m[i][i]
            v[r] -= f * v[i]
            for c in range(i, k):
                m[r][c] -= f * m[i][c]
    out = [0.0] * k
    for i in reversed(range(k)):
        out[i] = (v[i] - sum(m[i][c] * out[c] for c in range(i + 1, k))) / m[i][i]
    return out


def show(name, off, on, cells):
    print(f"\n{name}")
    print(f"  {'':34}{'before':>12}{'now':>12}")
    for label, f in cells:
        print(f"  {label:34}{f(off):>12}{f(on):>12}")


def by_work(men, value, fmt="{:.2f}", cut=None):
    a, b = cut
    w = lambda m: float(m["work"])
    parts = [[m for m in men if w(m) < a], [m for m in men if a <= w(m) < b], [m for m in men if w(m) >= b]]
    return " / ".join(fmt.format(value(p)) for p in parts)


def slope_of(both, spread, pay="apy"):
    """What a spread of work adds to the same man's pay, this arm over that."""
    x = [float(r[0]["work"]) / spread for r in both]
    y = [math.log(float(r[1][pay]) / float(r[0][pay])) for r in both]
    mx, my = mean(x), mean(y)
    sxx = sum((u - mx) ** 2 for u in x)
    b = sum((u - mx) * (v - my) for u, v in zip(x, y)) / sxx
    off = math.sqrt(mean([(v - my - b * (u - mx)) ** 2 for u, v in zip(x, y)]) / sxx)
    print(f"  per spread of work {100 * b:+.1f}% (give or take {100 * off:.1f}); everybody {100 * my:+.1f}%")


def same(name, a, b, pay, spread, floor):
    """The same men paid in both arms."""
    a, b = [{m["id"]: m for m in x if float(m[pay]) > floor} for x in (a, b)]
    both = [(a[i], b[i]) for i in sorted(a) if i in b]
    if len(both) < 30:
        return
    print(f"  {len(both)} {name} paid in both arms:")
    slope_of(both, spread, pay)


def main():
    folders = sys.argv[1:3]
    work = lambda m: float(m["work"])
    over = lambda m: float(m["overall"])

    # Free agency: new deals of note, by the third a man works in.
    pros = [rows(f, "pros.csv") for f in folders]
    kinds = {"PracticeSquad", "Rookie", "Undrafted", "Future", "none"}
    for title, ok in [
        ("Pros who signed a new deal", lambda m: True),
        ("... to stay at their club", lambda m: m["was"] == m["club"]),
        ("... with another club", lambda m: m["was"] != m["club"]),
    ]:
        print(f"\n{title}")
        for name, men in zip(("before", "now"), pros):
            deals = [m for m in men if int(m["signed"]) > 0 and m["kind"] not in kinds and float(m["apy"]) > 0 and ok(m)]
            if len(deals) < 30:
                continue
            y = lambda m: math.log(float(m["apy"]))
            b = slope(deals, y, [work, over, lambda m: float(m["age"]), lambda m: m["pos"] == "QB"])
            big = [m for m in deals if float(m["apy"]) > 5e6]
            print(
                f"  {name:8} {len(deals)} deals, {sum(float(m['apy']) for m in deals) / 1e6:.0f}M a year, "
                f"{len(big)} over 5M; pay per spread of work {100 * (math.exp(3.4 * b[1]) - 1):+.1f}%, "
                f"mean work {mean([work(m) for m in deals]):.2f}, overall {mean([over(m) for m in deals]):.1f}"
            )
    # The same man in both arms.
    a, b = [{m["id"]: m for m in x if int(m["signed"]) > 0 and float(m["apy"]) > 2e6} for x in pros]
    both = [(a[i], b[i]) for i in a if i in b]
    if both:
        cut = thirds([x for x, _ in both], work)
        ratio = lambda p: math.exp(mean([math.log(float(y["apy"]) / float(x["apy"])) for x, y in both if x in p])) - 1
        men = [x for x, _ in both]
        print(f"\nThe same {len(both)} men over 2M in both arms, pay now against before (works least / middle / most):")
        print("  " + by_work(men, lambda p: 100 * ratio(p), "{:+.1f}%", cut))
        slope_of(both, 3.4)
    for name, men in zip(("before", "now"), pros):
        away = [m for m in men if m["signed"] != "0" and m["kind"] not in kinds]
        good = [m for m in men if over(m) >= 74 and int(m["club"]) < 0]
        print(
            f"  {name:8} mean work: stayed {mean([work(m) for m in away if m['was'] == m['club']]):.2f}, "
            f"moved {mean([work(m) for m in away if m['was'] != m['club'] and int(m['club']) >= 0]):.2f}; "
            f"{len(good)} men of 74 and up without a club, work {mean([work(m) for m in good]):.2f}"
        )

    trades = [rows(f, "trades.csv") for f in folders]
    print("\nTrades")
    for name, men in zip(("before", "now"), trades):
        print(f"  {name:8} {len(men)} trades, mean work of the men {mean([work(m) for m in men]):.2f}, overall {mean([over(m) for m in men]):.1f}")

    # The portal.
    portal = [rows(f, "portal.csv") for f in folders]
    print("\nThe portal")
    for name, men in zip(("before", "now"), portal):
        men = [m for m in men if m["returned"] == "0"]
        landed = [m for m in men if int(m["to"]) >= 0]
        p4 = [m for m in landed if m["to"] == "0"]
        up = [m for m in landed if int(m["to"]) < int(m["from"])]
        down = [m for m in landed if int(m["to"]) > int(m["from"])]
        paid = [m for m in landed if float(m["nil"]) > 1000 and int(m["to"]) <= 1]
        b = slope(paid, lambda m: math.log(float(m["nil"])), [work, over]) if len(paid) > 30 else [0, 0]
        print(
            f"  {name:8} {len(men)} entrants, {len(landed)} landed; mean work: no school "
            f"{mean([work(m) for m in men if int(m['to']) < 0]):.2f}, down {mean([work(m) for m in down]):.2f}, "
            f"up {mean([work(m) for m in up]):.2f}, Power Four {mean([work(m) for m in p4]):.2f} ({len(p4)}); "
            f"FBS pay per spread of work {100 * (math.exp(3.5 * b[1]) - 1):+.1f}%"
        )

    here = [[m for m in x if int(m["to"]) in (0, 1) and m["returned"] == "0"] for x in portal]
    same("transfers to the FBS", here[0], here[1], "nil", 3.5, 1000)
    a, b = [{m["id"]: int(m["to"]) for m in x if m["returned"] == "0"} for x in portal]
    men = {m["id"]: m for m in portal[0]}
    moved = [(i, a[i], b[i]) for i in sorted(a) if i in b and a[i] != b[i] and min(a[i], b[i]) >= 0]
    for name, ok in (("a higher level now", lambda x, y: y < x), ("a lower one", lambda x, y: y > x)):
        ws = [work(men[i]) for i, x, y in moved if ok(x, y)]
        print(f"  the same man lands at {name}: {len(ws)}, mean work {mean(ws):.2f}")

    # Kept, and recruits by the level that got them.
    coll = [rows(f, "college.csv") for f in folders]
    print("\nKeep offers (FBS)")
    for name, men in zip(("before", "now"), coll):
        kept = [m for m in men if m["kind"] == "Keep" and int(m["tier"]) <= 1 and float(m["nil"]) > 1000]
        if len(kept) > 30:
            b = slope(kept, lambda m: math.log(float(m["nil"])), [work, over])
            print(f"  {name:8} {len(kept)} men, {sum(float(m['nil']) for m in kept) / 1e6:.0f}M, per spread of work {100 * (math.exp(3.5 * b[1]) - 1):+.1f}%")
    kept = [[m for m in x if m["kind"] == "Keep" and int(m["tier"]) <= 1] for x in coll]
    same("men kept", kept[0], kept[1], "nil", 3.5, 1000)
    a, b = [{m["id"]: m for m in x if m["was"] == "-1"} for x in coll]
    for name, ok in (("a higher level now", lambda x, y: y < x), ("a lower one", lambda x, y: y > x)):
        ws = [work(a[i]) for i in sorted(a) if i in b and ok(int(a[i]["tier"]), int(b[i]["tier"]))]
        print(f"  the same recruit goes to {name}: {len(ws)}, mean work {mean(ws):.2f}")
    print("\nRecruits who have a school, mean work by level (Power Four / rest of FBS / FCS / below / junior college), 3 stars and 2")
    for name, men in zip(("before", "now"), coll):
        for s in ("4", "3", "2"):
            new = [m for m in men if m["was"] == "-1" and m["stars"] == s]
            print(f"  {name:8} {s} stars: " + " / ".join(f"{mean([work(m) for m in new if m['tier'] == str(t)]):.2f} ({sum(m['tier'] == str(t) for m in new)})" for t in range(5)))


main()
