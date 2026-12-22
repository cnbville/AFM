"""Every head coach change a season below the FBS by why, and where each
replacement came from: the FCS, Division II, Division III and the NAIA.

Reads the same Wikipedia season pages as `coach_firings_lower.py` (saved as
PAGE_YEAR.txt, `https://en.wikipedia.org/w/index.php?title=PAGE&action=raw`,
one page every few seconds; a 3,352-byte page is Wikipedia's error page,
fetch it again) and the same years: the FCS 2012-2025 without 2014 and 2020,
Divisions II and III 2022-2025, the NAIA 2023-2025. Team counts come from
`coach_firings_lower.json`.

Why a coach left, from the Reason cell: forced (the FBS script's words),
hired elsewhere ("Hired", "Accepted", "Named", "Left for", "Took"), retired,
resigned, or other. Where his replacement came from, from the Previous
position cell: a head coach elsewhere (college, so the move chains), the same
school's staff, an assistant at another college, a high school, the NFL or
another league, or not given. Interims' rows are left out, as in the firing
tables.

Usage: python3 -I coach_changes_lower.py WIKI_DIR LOWER_JSON OUT_JSON
"""

import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coach_firings as cf  # noqa: E402

PAGES = {
    "fcs": ("NCAA_Division_I_FCS_football_season", [2012, 2013, 2015, 2016, 2017, 2018, 2019, 2021, 2022, 2023, 2024, 2025]),
    "d2": ("NCAA_Division_II_football_season", [2022, 2023, 2024, 2025]),
    "d3": ("NCAA_Division_III_football_season", [2022, 2023, 2024, 2025]),
    "naia": ("NAIA_football_season", [2023, 2024, 2025]),
}
HIRED = ("hired", "accepted", "named", "left for", "took", "became", "promoted")
HS = ("high school", " hs", "hs (", "academy", "prep")


def rows(text):
    """(school, coach, reason, replacement, previous) for each change."""
    m = re.search(r"\n==\s*Coaching changes\s*==", text)
    if not m:
        return
    i = m.start() + 1
    end = text.find("\n==", text.find("\n", i) + 1)
    while end > 0 and text[end : end + 3] == "\n==" and text[end + 3] == "=":
        end = text.find("\n==", end + 3)
    block = text[i : end if end > 0 else len(text)]
    for t in re.finditer(r"\{\|(.*?)\n\|\}", block, flags=re.S):
        table = t.group(1)
        head = [h.strip().lower() for h in re.findall(r"^!\s*(?:[^|\n]*\|)?([^\n]*)$", table, flags=re.M)]
        want = ["team", "outgoing", "reason", "replacement", "previous"]
        idx = []
        for w in want:
            hit = [k for k, h in enumerate(head) if w in h or (w == "team" and h.startswith("school"))]
            idx.append(hit[0] if hit else None)
        if None in idx[:4]:
            continue
        for chunk in table.split("\n|-")[1:]:
            body = chunk.strip()
            if not body or body.startswith("!"):
                continue
            body = re.sub(r"^\|\|?", "", body)
            cells = [cf.clean(c) for c in re.split(r"\|\||\n\s*\|", body)]
            if len(cells) > max(k for k in idx if k is not None):
                yield [cells[k] if k is not None else "" for k in idx]


def plain(cell):
    return cf.LINK.sub(lambda m: m.group(2) or m.group(1), cell).strip().lower()


def why(reason):
    r = plain(reason)
    if any(k in r for k in cf.FORCED):
        return "forced"
    if r.startswith(HIRED) or any(f" {k} " in f" {r} " for k in ("hired",)):
        return "hired elsewhere"
    if "retire" in r:
        return "retired"
    if "resign" in r or "stepped down" in r or "step down" in r:
        return "resigned"
    return "other"


def came_from(prev, school):
    p = plain(prev)
    if not p:
        return "not given"
    if school and school in p:
        return "same school"
    if "nfl" in p or "cfl" in p or "ufl" in p or "xfl" in p or "usfl" in p:
        return "pro"
    if any(k in p for k in HS):
        return "high school"
    if "head coach" in p and "assistant head coach" not in p and "associate head coach" not in p:
        return "college head coach"
    return "college assistant"


def main():
    wiki, lower, out = sys.argv[1:4]
    teams = json.load(open(lower))["divisions"]
    res = {}
    for div, (page, years) in PAGES.items():
        n_teams = {y["year"]: y["teams"] for y in teams[div]["years"]}
        whys, froms, n = {}, {}, 0
        for y in years:
            f = os.path.join(wiki, f"{page}_{y}.txt")
            text = open(f).read()
            seen = set()
            for school, coach, reason, repl, prev in rows(text):
                school_name = plain(cf.shown(school)[0])
                c = plain(coach)
                if "interim" in c or (school_name, c) in seen:
                    continue
                seen.add((school_name, c))
                k = why(reason)
                whys[k] = whys.get(k, 0) + 1
                if "interim" not in plain(repl):
                    g = came_from(prev, school_name)
                    froms[g] = froms.get(g, 0) + 1
            n += n_teams.get(y) or (96 if div == "naia" else 0)
        total = sum(whys.values())
        res[div] = {
            "team_seasons": n,
            "changes": total,
            "change_share": round(total / n, 4),
            "why": {k: {"n": v, "share": round(v / n, 4)} for k, v in sorted(whys.items())},
            "replacement_from": {k: {"n": v, "of_hires": round(v / sum(froms.values()), 3)} for k, v in sorted(froms.items())},
        }
    json.dump(
        {
            "source": "Wikipedia season pages' Coaching changes tables (Reason and Previous position), read 2026-12-22; "
            "team counts from coach_firings_lower.json",
            "note": "Shares are of team seasons; replacement_from is of the replacements named (interims left out).",
            "divisions": res,
        },
        open(out, "w"),
        indent=1,
    )


if __name__ == "__main__":
    main()
