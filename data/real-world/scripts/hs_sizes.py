"""Builds data/real-world/hs_sizes.csv: how many students the real public high
schools that play 11-player football have, by state and town.

Inputs (downloaded by hand, passed as arguments):
1. The federal census of public schools (NCES Common Core of Data, 2025-26,
   final 1a: directory and students by grade), as one DuckDB file:
   https://huggingface.co/datasets/Nason/nces-ccd-database (nces_ccd.duckdb).
2. The 2022-23 directory with each school's latitude and longitude, from the
   Urban Institute's copy of the same census:
   https://huggingface.co/datasets/samyakbayar/us-public-schools
   (us_public_schools.csv). Only the places are read.
3. A folder with MaxPreps' own list of 2026 varsity football teams, its five
   Teams-Boys-Varsity-Football-Fall-2026-2027-N-Sitemap.xml files (17,239
   teams: state, town and school in each address).

Run from the repository root (needs the duckdb package):
  python3 -I data/real-world/scripts/hs_sizes.py nces_ccd.duckdb us_public_schools.csv <folder>

A team is matched to a public school by name in its own town, then by name
within 25 miles, then by any telling word of the name within 20 miles; a team
whose name says it is private never matches a school elsewhere. A school's
students are grades 9 to 12 (three grades times 4/3 where the ninth grade has
its own campus). Left out: virtual and adult schools, Texas's charters (its
team list names every charter, football or not), and each state's smallest
schools, the share of its programs the NFHS survey counts in 6-, 8- and
9-player football (`hs_participation.csv`). Texas's six-man
schools are the ones under 105 students (UIL).

Columns: state, town (as in `hs_towns.csv`; empty when that table lacks it),
school (only for a state's named top programs in `hs_states.csv`), students.
"""

import collections
import csv
import glob
import math
import os
import re
import statistics
import sys

import duckdb

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
DATA = os.path.join(ROOT, "data", "real-world")

# Words that don't tell one school from another.
PLAIN = set(
    "high school hs h s sch senior sr jr junior schools of the and secondary jshs shs jhs hi middle at for charter public area co "
    "county comm community comp comprehensive unit consolidated cons elem elementary campus m ms academy acad".split()
)
SHORT = dict(mt="mount", ft="fort", saint="st", cnty="county", co="county", n="north", s="south", e="east", w="west", no="north",
             so="south", ctr="center", twp="township", cen="central", jct="junction")
PRIVATE = set(
    "christian catholic saint st prep preparatory academy lutheran jesuit bishop baptist episcopal adventist homeschool methodist "
    "parochial bible faith archbishop cardinal".split()
)
COMMON = {"north", "south", "east", "west", "central", "early", "college", "valley", "park"}
UIL_SIX_MAN = 105


def words(s):
    s = s.lower().replace("&", " and ").replace("'", "").replace(".", " ").replace("-", " ").replace("/", " ")
    s = re.sub(r"\b(sr|jr|senior|junior)? ?h ?s\b", " high ", s)
    s = re.sub(r"\bj ?s ?h ?s\b", " high ", s)
    return re.sub(r"[^a-z0-9 ]", " ", s).split()


def town_key(s):
    return tuple(SHORT.get(x, x) for x in words(s or ""))


def name_key(s):
    k = town_key(s)
    return tuple(x for x in k if x not in PLAIN) or k


def rows(path):
    with open(path, encoding="utf-8") as f:
        return list(csv.DictReader(f))


def main():
    census, places, sitemaps = sys.argv[1:4]
    schools = duckdb.connect(census, read_only=True).execute("""
        select s.ncessch, s.lstate, s.sch_name, s.lcity, s.mcity, s.sch_type_text, s.charter_text,
          coalesce(sum(m.student_count) filter (where m.grade = 'Grade 9'), 0),
          coalesce(sum(m.student_count) filter (where m.grade = 'Grade 10'), 0),
          coalesce(sum(m.student_count) filter (where m.grade in ('Grade 11', 'Grade 12')), 0)
        from schools s join membership_by_grade m using (ncessch)
        where 'Yes' in (s.g_10_offered, s.g_11_offered, s.g_12_offered) group by all order by s.ncessch""").fetchall()
    csv.field_size_limit(10**7)
    pos = {}
    for r in rows(places):
        if r["latitude"] and r["longitude"]:
            pos[r["ncessch"].zfill(12)] = (float(r["latitude"]), float(r["longitude"]))

    towns, where = {}, {}
    for r in rows(os.path.join(DATA, "hs_towns.csv")):
        k = (r["state"], town_key(r["town"]))
        towns[k], where[k] = r["town"], (float(r["lat"]), float(r["lon"]))
    around = collections.defaultdict(list)
    by_state = collections.defaultdict(list)
    for id_, st, name, city, mail, kind, charter, g9, g10, rest in schools:
        if re.search(r"virtual|online|adult|cyber", name.lower()):
            continue
        # A ninth grade on its own campus still counts for its school.
        n = round((g10 + rest) * 4 / 3) if g9 < 0.3 * g10 else g9 + g10 + rest
        if not n:
            continue
        cities = {town_key(city), town_key(mail)}
        if id_ in pos:
            for c in cities:
                around[(st, c)].append(pos[id_])
        by_state[st].append(dict(id=id_, name=name, key=name_key(name), cities=cities, city=city, n=n,
                                 regular=kind == "Regular School", charter=charter == "Yes"))
    for k, v in around.items():
        where.setdefault(k, (statistics.median(x[0] for x in v), statistics.median(x[1] for x in v)))

    def miles(st, town, s):
        a, b = where.get((st, town)), pos.get(s["id"]) or where.get((st, town_key(s["city"])))
        if not a or not b:
            return None
        return math.hypot((a[0] - b[0]) * 69, (a[1] - b[1]) * 69 * math.cos(math.radians(a[0])))

    def private(slug, s=None):
        return any(p in slug and not (s and p in words(s["name"])) for p in PRIVATE)

    teams = set()
    for f in sorted(glob.glob(os.path.join(sitemaps, "*.xml"))):
        teams |= set(re.findall(r"<loc>https://www.maxpreps.com/([a-z]{2})/([^/]+)/([^/]+)/football/", open(f, encoding="utf-8").read()))
    found, left = {}, []
    for st, city, slug in sorted(teams):
        st, raw = st.upper(), slug.split("-")
        town, name = town_key(city), name_key(slug.replace("aandm", "a and m"))
        best = None
        for s in by_state[st]:
            k, same = s["key"], town in s["cities"]
            if name[: len(k)] == k:
                q = len(k) + 0.5
            elif same and len(k) > len(town) and k[: len(town)] == town and name[: len(k) - len(town)] == k[len(town):]:
                q = len(k) - len(town)
            elif same and name[: len(town)] == town and name[len(town): len(town) + len(k)] == k:
                q = len(k)
            elif len(k) > 1 and k[-1] == name[0] and len(name[0]) > 3:
                q = 1
            elif same and len(k) > 1 and k[:-1] == name[: len(k) - 1]:
                q = len(k) - 1
            elif same and len(name[0]) > 4 and name[0] in k[1:3]:
                q = 0.6
            else:
                continue
            if not same:
                d = miles(st, town, s)
                if private(raw, s) or d is None or d > (25 if q > 1 else 12):
                    continue
            score = (same, q, s["regular"], s["n"], s["id"])
            if best is None or score > best[0]:
                best = (score, s)
        if best:
            found.setdefault(best[1]["id"], (st, town, best[1]))
        else:
            left.append((st, town, raw, set(name)))
    for st, town, raw, name in left:
        best = None
        for s in [] if private(raw) else by_state[st]:
            hit = [x for x in s["key"] if x in name and len(x) > 3 and x not in town and x not in COMMON]
            if not hit or s["id"] in found or not s["regular"] or s["n"] < UIL_SIX_MAN:
                continue
            d = miles(st, town, s)
            if d is not None and d <= 20 and (best is None or (len(hit), -d, s["id"]) > best[0]):
                best = ((len(hit), -d, s["id"]), s)
        if best:
            found[best[1]["id"]] = (st, town, best[1])

    survey = {r["state"]: r for r in rows(os.path.join(DATA, "hs_participation.csv"))}
    out = []
    for r in rows(os.path.join(DATA, "hs_states.csv")):
        st = r["state"].strip()
        mine = sorted(((s["n"], town, s) for t, town, s in found.values() if t == st), key=lambda x: (x[0], x[2]["id"]))
        if st == "TX":
            mine = [x for x in mine if x[0] >= UIL_SIX_MAN and not x[2]["charter"] and x[2]["regular"]]
        else:
            small, eleven = int(survey[st]["small_sided_schools"]), int(survey[st]["schools_11"])
            mine = mine[round(len(mine) * small / (small + eleven)):]
        # The named top programs, by name in their own town first.
        named = {}
        for part in r["top_5_powerhouses"].split(";"):
            m = re.match(r"\s*(.*?)\s*\((.*)\)\s*$", part)
            if not m:
                continue
            k, town = name_key(m[1]), town_key(m[2])
            hits = [x for x in mine if x[2]["key"] == k and (x[1] == town or town in x[2]["cities"])]
            if hits and not private(words(m[1]), hits[-1][2]):
                named[hits[-1][2]["id"]] = m[1]
        for n, town, s in mine:
            place = towns.get((st, town)) or next((towns[(st, c)] for c in sorted(s["cities"]) if (st, c) in towns), "")
            out.append((st, place, named.get(s["id"], ""), n))
    out.sort(key=lambda x: (x[0], x[1], -x[3], x[2]))
    with open(os.path.join(DATA, "hs_sizes.csv"), "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["state", "town", "school", "students"])
        w.writerows(out)
    print(len(teams), "teams;", len(found), "public schools matched;", len(out), "written")


if __name__ == "__main__":
    main()
