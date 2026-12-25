"""Which colleges below the FBS changed league or level, dropped football or
started it, 2005-2026, with the rate a season at each level.

Reads each division's Wikipedia season pages ("YEAR NCAA Division I FCS
football season", "... I-AA ..." for 2005, "... Division II ...", "...
Division III ...", "YEAR NAIA football season" and "YEAR junior college
football season"), whose "Conference changes and new programs" tables list
who came from where, and "List of community college football programs", whose
former programs carry their last season. Each page is saved as its title
with underscores and `.txt`, the page's wikitext
(`https://en.wikipedia.org/w/index.php?title=TITLE&action=raw`), a few
seconds apart.

A move on two pages (the level it left and the one it joined, or a school
that waited a season as an independent) counts once. Tables start late at
the lower levels: Division III's whole from 2015, the NAIA's from 2019, the
junior colleges' only 2023 and 2026, so each rate is read over the seasons
its pages cover. LIU Post's team joining LIU Brooklyn's is not a stop.

Usage: python3 -I small_college_moves.py PAGES_DIR OUT_CSV OUT_JSON
"""

import collections
import csv
import json
import os
import re
import sys

LEVELS = ["FCS", "D2", "NAIA", "D3", "JUCO"]
PAGES = {
    "FCS": ["NCAA_Division_I_FCS", "NCAA_Division_I-AA"],
    "D2": ["NCAA_Division_II"],
    "D3": ["NCAA_Division_III"],
    "NAIA": ["NAIA"],
    "JUCO": ["junior_college"],
}
FIRST, LAST = 2005, 2026
# The seasons whose league moves a level's pages list whole.
COVERED = {
    "FCS": range(2005, 2027),
    "D2": range(2005, 2027),
    "D3": range(2015, 2027),
    "NAIA": range(2019, 2027),
    "JUCO": (2023, 2026),
}
# Football programs in 2026 (`colleges.csv`, `colleges_lower.csv`).
TEAMS = {"FCS": 128, "D2": 160, "NAIA": 96, "D3": 244, "JUCO": 113}
MARKS = [
    ("FBS", r"FBS\b|\(I-A\)|Division I-A\b"),
    ("JUCO", r"NJCAA|Junior college|JUCO|CCCAA|KJCCC|MACCC|MACJC|SWJCFC|ICCAC"),
    ("NAIA", r"NAIA"),
    ("D3", r"D-?III\b|D–III|Division III|\(DIII"),
    ("D2", r"D-?II\b|D–II\b|Division II\b|\(DII\)"),
    ("FCS", r"FCS|I-AA|Division I\)|D-I\)|NCAA Division I\b|D–I\)"),
    ("other", r"USCAA|CIS|U Sports|No affiliation|Sprint|NCCAA only"),
]
GONE = re.compile(
    r"closed|dropped|suspended|No program|No team|shut down|acquired|discontinu|Combined|hiatus|merged", re.I
)
NEW = re.compile(r"new program|No program|No team|revived|returning|restarted|established|hiatus", re.I)
# First words too common to tell two schools apart alone.
COMMON = {"north", "south", "st", "saint", "west", "east", "central", "texas", "new", "southern", "northern", "western"}


def clean(s):
    s = re.sub(r"<ref[^>/]*/>", "", s)
    s = re.sub(r"<ref.*?</ref>", "", s, flags=re.S)
    s = re.sub(r"<!--.*?-->", "", s, flags=re.S)
    s = re.sub(r"\{\{efn.*?\}\}", "", s, flags=re.S)
    s = re.sub(r"<br\s*/?>", " ", s)
    s = re.sub(r"\[\[(?:[^|\]]*\|)?([^\]]*)\]\]", r"\1", s)
    s = re.sub(r"'''?", "", s)
    return re.sub(r"\{\{abbr\|([^|}]*)[^}]*\}\}", r"\1", s)


def cells(row):
    out = []
    for line in row.strip("\n").split("\n"):
        line = line.strip()
        if not line.startswith("|") or line[1:2] in ("-", "}", "+"):
            continue
        for c in re.split(r"\|\|", line[1:]):
            span = 1
            m = re.match(r'^\s*((?:rowspan|colspan|style|align|class|scope|width)\s*=\s*"?[^|]*?"?\s*)+\|', c)
            if m:
                k = re.search(r'rowspan\s*=\s*"?(\d+)', m.group(0))
                span = int(k.group(1)) if k else 1
                c = c[m.end() :]
            out.append((c.strip(), span))
    return out


def table_rows(text):
    """The first three cells of every row of the pages' change tables."""
    parts = re.split(r"^(==+)\s*(.*?)\s*==+\s*$", clean(text), flags=re.M)
    for i in range(1, len(parts), 3):
        head = parts[i + 1]
        if not re.search(r"change|new program|membership", head, re.I) or re.search("coach|rule", head, re.I):
            continue
        for tab in re.findall(r"\{\|.*?\n\|\}", parts[i + 2], flags=re.S):
            carry = {}
            for r in re.split(r"\n\|-[^\n]*", tab)[1:]:
                cs, vals, k, j = cells(r), [], 0, 0
                while j < 4 and (k < len(cs) or j in carry):
                    if j in carry and carry[j][1] > 0:
                        v, n = carry[j]
                        vals.append(v)
                        carry[j] = (v, n - 1)
                        j += 1
                        continue
                    if k >= len(cs):
                        break
                    v, span = cs[k]
                    k += 1
                    if span > 1:
                        carry[j] = (v, span - 1)
                    vals.append(v)
                    j += 1
                if len(vals) >= 3:
                    yield [re.sub(r"\s+", " ", re.sub(r"[+†‡*]+$", "", v)).strip() for v in vals[:3]]


def level(cell, page):
    return next((name for name, mark in MARKS if re.search(mark, cell)), page)


def words(name):
    return re.sub(r"[^a-z ]", "", name.lower().replace("&", "and").replace("–", " ").replace("-", " ")).split()


def same(a, b):
    a, b = words(a), words(b)
    if a[:1] != b[:1]:
        return False
    return a[0] not in COMMON or a[:2] == b[:2]


def season_pages(folder):
    rows = []
    for d, names in PAGES.items():
        for y in range(FIRST, LAST + 1):
            for n in names:
                path = os.path.join(folder, f"{y}_{n}_football_season.txt")
                if not os.path.exists(path):
                    continue
                for school, a, b in table_rows(open(path, encoding="utf-8").read()):
                    # The ASUN and the WAC playing as one league for a
                    # season is no move.
                    joint = re.search(r"Challenge", a) and re.search(r"Challenge|ASUN|WAC", b)
                    if joint or d == "FCS" and re.search(r"WAC.?ASUN|ASUN.?WAC", a + b) or "Combined athletics" in b:
                        continue
                    if NEW.search(a):
                        rows.append((y, "start", school, "", a, level(b, d), b))
                    elif GONE.search(b):
                        kind = "close" if re.search("closed|shut|acquired", b, re.I) else "drop"
                        rows.append((y - 1, kind, school, level(a, d), a, "", b))
                    else:
                        la, lb = level(a, d), level(b, d)
                        kind = "league" if la == lb else "level"
                        rows.append((y, kind, school, la, a, lb, b))
    return rows


def community(folder):
    """The junior colleges' stops, from the list of former programs."""
    path = os.path.join(folder, "List_of_community_college_football_programs.txt")
    text = open(path, encoding="utf-8").read()
    text = clean(text[text.index("== Former junior college") :])
    for r in re.split(r"\n\|-[^\n]*", text):
        vals = [c for c, _ in cells(r)]
        if len(vals) < 6 or not re.match(r"\d{4}$", vals[4]):
            continue
        last, what = int(vals[4]), vals[5]
        if last >= FIRST and re.search("dropped|closed|merged", what, re.I):
            yield (last, "close" if "closed" in what else "drop", vals[0], "JUCO", "", "", what)


def main(folder, out_csv, out_json):
    rows = [r for r in season_pages(folder) if not (r[1] in ("drop", "close") and r[3] == "JUCO")]
    rows += list(community(folder))
    kept = []
    for r in sorted(rows, key=lambda r: (r[0], r[1], r[2])):
        near = 0 if r[1] == "league" else 2
        twice = any(
            q[1] == r[1] and q[3] == r[3] and q[5] == r[5] and abs(q[0] - r[0]) <= near and same(q[2], r[2])
            for q in kept
        )
        if not twice:
            kept.append(r)
    with open(out_csv, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["season", "kind", "school", "from_level", "from", "to_level", "to"])
        w.writerows(kept)

    def count(f, seasons):
        return round(sum(1 for r in kept if r[0] in seasons and f(r)) / len(list(seasons)), 2)

    whole, late = range(FIRST, LAST + 1), range(LAST - 9, LAST + 1)
    ended, ended_late = range(FIRST, LAST), range(LAST - 10, LAST)
    out = {
        "source": "Wikipedia's season pages by division 2005-2026 (conference changes and new programs) and its "
        "list of community college football programs, read 2026-12-25 by scripts/small_college_moves.py",
        "teams_2026": TEAMS,
        "by_level": {},
        "between_levels": {},
    }
    for d in LEVELS:
        stop = lambda r, d=d: r[1] in ("drop", "close") and r[3] == d  # noqa: E731
        out["by_level"][d] = {
            "league_moves_a_season": count(lambda r, d=d: r[1] == "league" and r[3] == d, COVERED[d]),
            "league_seasons_read": f"{min(COVERED[d])}-{max(COVERED[d])}" if d != "JUCO" else "2023 and 2026",
            "stops_a_season": count(stop, ended),
            "stops_a_season_2016_2025": count(stop, ended_late),
            "of_them_closed_2016_2025": count(lambda r, d=d: r[1] == "close" and r[3] == d, ended_late),
            "stops_a_team_season_2016_2025": round(count(stop, ended_late) / TEAMS[d], 4),
        }
    pairs = collections.Counter((r[3], r[5]) for r in kept if r[1] == "level" and "other" not in (r[3], r[5]))
    for (a, b), n in sorted(pairs.items(), key=lambda x: -x[1]):
        at = lambda r, a=a, b=b: r[1] == "level" and (r[3], r[5]) == (a, b)  # noqa: E731
        out["between_levels"][f"{a} to {b}"] = {
            "count": n,
            "a_season": count(at, whole),
            "a_season_2017_2026": count(at, late),
        }
    total = sum(v["stops_a_season_2016_2025"] for v in out["by_level"].values())
    out["stops_a_season_2016_2025"] = round(total, 2)
    with open(out_json, "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1)
        f.write("\n")
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main(*sys.argv[1:4])
