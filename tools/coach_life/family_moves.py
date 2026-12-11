"""Coach life lane CL7's world measure: how many fewer AI coaches move to
another state once their families pull on the move.

Reads two `family_check` folders built on one seed, the world with the
family pull (`on`) and without it (`AFM_FAMILY_PULL=off`), and the real FBS
head coach hires (`data/real-world/coach_moves.json`, from
`data/real-world/scripts/fbs_coach_moves.py`). Prints:
1. the offers: how many cross state lines, what the family weighs on them,
   and the answers it turned (each world reads its own offers both ways);
2. the moves: voluntary moves a season, to another state and within one,
   with and without the pull, and the staffs that follow a new head coach;
3. who moves: the share of coach-seasons that end in a move to another
   state, by the oldest child at home;
4. FBS head coach hires by where the man was: the world against real.

Usage: python3 -I family_moves.py ON_DIR OFF_DIR [REAL_JSON] [FIRST_SEASON]
"""

import csv
import json
import math
import os
import sys
from collections import Counter, defaultdict


def rows(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def pct(a, b):
    return f"{100 * a / b:5.1f}%" if b else "   - "


def cross(r, a="from_state", b="to_state"):
    """A move that takes the family to another state (both states known)."""
    return bool(r[a]) and bool(r[b]) and r[a] != r[b]


def offers(arm, path, first):
    rs = [r for r in rows(path) if int(r["year"]) >= first]
    off = [r for r in rs if r["kind"] == "offer"]
    fol = [r for r in rs if r["kind"] == "follow"]
    out = {}
    for name, group in (("offer", off), ("follow", fol)):
        xs = [r for r in group if cross(r)]
        fam = [float(r["family"]) for r in xs]
        some = [f for f in fam if f < 0]
        p_with = sum(float(r["p_with"]) for r in xs)
        p_without = sum(float(r["p_without"]) for r in xs)
        yes = sum(r["said"] == "yes" for r in xs)
        # The answers the family turned, read on each world's own rolls: in the
        # world with the pull, a no that would have been a yes without it (a
        # pull pushed under the bar counts its chance without); in the world
        # without, a yes it would have made a no.
        turned = 0.0
        at_bar = 0.0
        parts = Counter()
        for r in xs:
            pw, po, u, said = float(r["p_with"]), float(r["p_without"]), float(r["roll"]), r["said"]
            if r["kind"] == "follow":
                t = po - pw  # no roll kept: the expected count
            elif arm == "on":
                t = po if said == "bar" else (1.0 if said == "no" and u < po else 0.0)
            else:
                t = 1.0 if said == "yes" and (pw == 0.0 or u >= pw) else 0.0
            if t > 0:
                turned += t
                at_bar += t if (said == "bar" or pw == 0.0) else 0.0
                for p in r["parts"].split():
                    parts[p] += t
        out[name] = dict(
            n=len(group),
            cross=len(xs),
            with_family=len(some),
            mean_family=sum(fam) / len(fam) if fam else 0.0,
            mean_rest=sum(float(r["rest"]) for r in xs) / len(xs) if xs else 0.0,
            p_with=p_with,
            p_without=p_without,
            yes=yes,
            turned=turned,
            at_bar=at_bar,
            parts=parts,
            said=Counter(r["said"] for r in xs),
        )
    return out


def moves(path, first):
    """Voluntary moves (left for another job, hired the same cycle) by season."""
    by = defaultdict(Counter)
    fbs = Counter()
    fbs_from = Counter()
    for r in rows(path):
        s = int(r["season"])
        if s < first:
            continue
        vol = r["ended"] == "left for another job" and r["gap"] == "0" and r["moved"] == "1"
        if vol:
            if r["to_level"] == "Other" or r["from_level"] == "Other":
                by[s]["other league"] += 1
            elif cross(r):
                by[s]["other state"] += 1
            else:
                by[s]["same state"] += 1
        elif r["moved"] == "1":
            by[s]["after a firing"] += 1
        # FBS head coach hires, in-house promotions included (the real table's
        # "same school").
        if r["to_level"] == "FBS" and r["to_role"] == "HC" and (r["moved"] == "1" or r["from_role"] != "HC"):
            if r["from_level"] == "Other":
                continue
            if r["moved"] == "0":
                kind = "same school"
            elif r["from_level"] == "NFL":
                kind = "NFL"
            elif r["from_role"] == "HC":
                kind = "head coach"
            else:
                kind = "assistant"
            fbs[kind] += 1
            fbs_from[kind] += cross(r)
    return by, fbs, fbs_from


def seasons(path, first):
    """Coach-seasons and moves to another state by the oldest child at home."""
    n = Counter()
    left = Counter()
    for r in rows(path):
        if int(r["season"]) < first or r["level"] == "Other":
            continue
        k = int(r["oldest_kid"])
        group = (
            "junior or senior (16-17)"
            if k in (16, 17)
            else "sophomore (15)"
            if k == 15
            else "starts high school (14)"
            if k == 14
            else "younger children only"
            if 0 <= k < 14
            else "none at home"
        )
        for g in (group, "all"):
            n[g] += 1
            left[g] += r["left"] == "1"
    return n, left


def main():
    on, off = sys.argv[1], sys.argv[2]
    here = os.path.dirname(os.path.abspath(__file__))
    real_path = sys.argv[3] if len(sys.argv) > 3 else os.path.join(here, "../../data/real-world/coach_moves.json")
    first = int(sys.argv[4]) if len(sys.argv) > 4 else 0
    arms = {"on": on, "off": off}

    print("## 1. Offers across state lines (each world read both ways)\n")
    for arm, d in arms.items():
        o = offers(arm, os.path.join(d, "offers.csv"), first)
        for kind in ("offer", "follow"):
            x = o[kind]
            print(
                f"{arm:>3} {kind:>6}: {x['n']} weighed, {x['cross']} to another state; "
                f"family weighs on {pct(x['with_family'], x['cross'])} of them, mean {x['mean_family']:+.4f} "
                f"(rest of the pull {x['mean_rest']:+.4f}); expected yes {x['p_with']:.0f} with the family, "
                f"{x['p_without']:.0f} without ({pct(x['p_without'] - x['p_with'], x['p_without'])} fewer); "
                f"said yes {x['yes']}; family turned {x['turned']:.0f} ({x['at_bar']:.0f} by pushing the pull under the bar)"
            )
            if x["parts"]:
                tot = sum(x["parts"].values())
                print("       turned with: " + ", ".join(f"{p} {100 * v / tot:.0f}%" for p, v in x["parts"].most_common()))
            print(f"       answers: {dict(x['said'])}")
    print()

    print("## 2. Voluntary moves a season (left for another job, hired the same cycle)\n")
    res = {}
    for arm, d in arms.items():
        res[arm] = moves(os.path.join(d, "moves.csv"), first)
    keys = ["other state", "same state", "other league", "after a firing"]
    seas = sorted(set(res["on"][0]) | set(res["off"][0]))
    print("season | " + " | ".join(f"{k} on/off" for k in keys))
    for s in seas:
        print(f"{s} | " + " | ".join(f"{res['on'][0][s][k]}/{res['off'][0][s][k]}" for k in keys))
    for k in keys + ["share other state"]:
        vals = {}
        for arm in arms:
            if k == "share other state":
                v = [res[arm][0][s]["other state"] / max(1, res[arm][0][s]["other state"] + res[arm][0][s]["same state"]) for s in seas]
            else:
                v = [res[arm][0][s][k] for s in seas]
            m = sum(v) / len(v)
            sd = math.sqrt(sum((x - m) ** 2 for x in v) / max(1, len(v) - 1))
            vals[arm] = (m, sd)
        (m1, s1), (m0, s0) = vals["on"], vals["off"]
        se = math.sqrt((s1**2 + s0**2) / len(seas))
        fmt = (lambda x: f"{100 * x:.1f}%") if k == "share other state" else (lambda x: f"{x:.1f}")
        print(f"mean {k}: on {fmt(m1)}, off {fmt(m0)}, on - off {fmt(m1 - m0)} (season-to-season noise of the gap {fmt(se)})")
    print()

    print("## 3. Coach-seasons that end in a move to another state, by the oldest child at home\n")
    for arm, d in arms.items():
        res[arm + "_s"] = seasons(os.path.join(d, "years.csv"), first)
    groups = ["junior or senior (16-17)", "sophomore (15)", "starts high school (14)", "younger children only", "none at home", "all"]
    for g in groups:
        (n1, l1), (n0, l0) = (res["on_s"][0][g], res["on_s"][1][g]), (res["off_s"][0][g], res["off_s"][1][g])
        r1, r0 = l1 / max(1, n1), l0 / max(1, n0)
        se = math.sqrt(r1 * (1 - r1) / max(1, n1) + r0 * (1 - r0) / max(1, n0))
        rel = f"{100 * (r1 - r0) / r0:+.0f}%" if r0 else "-"
        print(f"{g:>26}: on {l1}/{n1} = {100 * r1:.2f}%, off {l0}/{n0} = {100 * r0:.2f}%, change {rel} (noise of the gap {100 * se:.2f} points)")
    print()

    print("## 4. FBS head coach hires: from another state, world against real\n")
    real = json.load(open(real_path))["summary"]
    print(f"real (cycles 2021-2025): {real['other_state']}/{real['hires']} = {100 * real['share_other_state']:.1f}%")
    for k, v in real["by_previous_post"].items():
        print(f"   {k:>12}: {v['other_state']}/{v['hires']} = {100 * v['share']:.0f}% (share of hires {100 * v['hires'] / real['hires']:.0f}%)")
    for arm in arms:
        _, fbs, fbs_from = res[arm]
        tot, tc = sum(fbs.values()), sum(fbs_from.values())
        print(f"world {arm}: {tc}/{tot} = {pct(tc, tot)}")
        for k in ["NFL", "assistant", "head coach", "same school"]:
            print(f"   {k:>12}: {fbs_from[k]}/{fbs[k]} = {pct(fbs_from[k], fbs[k])} (share of hires {pct(fbs[k], tot)})")


if __name__ == "__main__":
    main()
