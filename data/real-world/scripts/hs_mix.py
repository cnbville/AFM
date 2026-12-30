"""Builds data/real-world/hs_mix.csv: who goes to the high schools a town's
football players come from, by race, for every town in `hs_towns.csv`.

Inputs (the first two are `hs_sizes.py`'s, downloaded by hand):
1. The federal census of public schools (NCES Common Core of Data, 2025-26,
   final 1a), as one DuckDB file:
   https://huggingface.co/datasets/Nason/nces-ccd-database (nces_ccd.duckdb).
2. The 2022-23 directory with each school's latitude and longitude:
   https://huggingface.co/datasets/samyakbayar/us-public-schools
   (us_public_schools.csv). Only the places are read.

Run from the repository root (needs the duckdb package):
  python3 -I data/real-world/scripts/hs_mix.py nces_ccd.duckdb us_public_schools.csv

The schools are the ones that play 11-player football, `hs_sizes.csv`'s rows,
each found again in the census by its students (the same count, in its own
town where the row names one). A school's mix is its boys in grades 9 to 12.
A town whose own school is not on that list takes the nearest one in its
state, the consolidated school its boys most likely go to.

Columns: state, town, school (only for a state's named top programs), then
white, Black, Hispanic, Asian and Pacific Islander boys per 1,000 (two or
more races, Native American and unknown left out).
"""

import collections
import csv
import importlib.util
import math
import os
import sys

import duckdb

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.dirname(HERE)
GROUPS = {
    "White": 0,
    "Black or African American": 1,
    "Hispanic/Latino": 2,
    "Asian": 3,
    "Native Hawaiian or Other Pacific Islander": 4,
}
GRADES = "('Grade 9', 'Grade 10', 'Grade 11', 'Grade 12')"


def sizes_script():
    spec = importlib.util.spec_from_file_location("hs_sizes", os.path.join(HERE, "hs_sizes.py"))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def rows(name):
    with open(os.path.join(DATA, name), newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f))


def miles(a, b):
    x = (a[1] - b[1]) * 69 * math.cos(math.radians((a[0] + b[0]) / 2))
    return math.hypot((a[0] - b[0]) * 69, x)


def main():
    census, places = sys.argv[1:3]
    key = sizes_script().town_key
    towns = rows("hs_towns.csv")
    known = {(t["state"], key(t["town"])): t["town"] for t in towns}
    db = duckdb.connect(census, read_only=True)
    schools = db.execute(
        """select s.ncessch, s.lstate, s.sch_name, s.lcity, s.mcity,
        coalesce(sum(m.student_count) filter (where m.grade = 'Grade 9'), 0),
        coalesce(sum(m.student_count) filter (where m.grade = 'Grade 10'), 0),
        coalesce(sum(m.student_count) filter (where m.grade in ('Grade 11', 'Grade 12')), 0)
        from schools s join membership_by_grade m using (ncessch)
        where 'Yes' in (s.g_10_offered, s.g_11_offered, s.g_12_offered) group by all order by s.ncessch"""
    ).fetchall()
    # Each school by its state and its students, counted as hs_sizes.py does.
    by_size = collections.defaultdict(list)
    for sid, st, name, at, mail, g9, g10, rest in schools:
        if any(x in name.lower() for x in ("virtual", "online", "adult", "cyber")):
            continue
        n = round((g10 + rest) * 4 / 3) if g9 < 0.3 * g10 else g9 + g10 + rest
        by_size[st, int(n)].append((sid, {known.get((st, key(at)), ""), known.get((st, key(mail)), "")}))
    boys = collections.defaultdict(lambda: [0] * 5)
    everyone = collections.defaultdict(lambda: [0] * 5)
    for sid, race, sex, n in db.execute(
        f"""select ncessch, race_ethnicity, sex, sum(student_count) from membership
        where grade in {GRADES} and total_indicator like 'Category Set A%' and student_count is not null group by all"""
    ).fetchall():
        if race in GROUPS and sex in ("Male", "Female"):
            everyone[sid][GROUPS[race]] += n
            if sex == "Male":
                boys[sid][GROUPS[race]] += n
    where = {}
    with open(places, newline="", encoding="utf-8") as f:
        for r in csv.DictReader(f):
            try:
                where[r["ncessch"].zfill(12)] = (float(r["latitude"]), float(r["longitude"]))
            except ValueError:
                pass

    own, named, by_state, used = collections.defaultdict(list), [], collections.defaultdict(list), set()
    lost = 0
    for r in rows("hs_sizes.csv"):
        st, town = r["state"], r["town"]
        left = [x for x in by_size[st, int(r["students"])] if x[0] not in used]
        here = [x for x in left if town in x[1] and town] or [x for x in left if not town and x[1] == {""}] or left
        if not here:
            lost += 1
            continue
        sid = here[0][0]
        used.add(sid)
        mix = boys[sid] if sum(boys[sid]) else everyone[sid]
        if not sum(mix):
            lost += 1
            continue
        mix = [round(1000 * x / sum(mix)) for x in mix]
        if r["school"]:
            named.append((st, town, r["school"], mix))
            continue
        if town:
            own[st, town].append(mix)
        if sid in where:
            by_state[st].append((where[sid], sid, mix))
    out, borrowed = [], []
    for t in towns:
        st, town = t["state"], t["town"]
        mixes = own.get((st, town))
        if not mixes and by_state[st]:
            at = (float(t["lat"]), float(t["lon"]))
            near = min(by_state[st], key=lambda x: (miles(at, x[0]), x[1]))
            borrowed.append(miles(at, near[0]))
            mixes = [near[2]]
        out += [(st, town, "", m) for m in mixes or []]
    with open(os.path.join(DATA, "hs_mix.csv"), "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["state", "town", "school", "white", "black", "hispanic", "asian", "pacific"])
        for st, town, school, m in sorted(named + out, key=lambda r: (r[0], r[2] == "", r[1])):
            w.writerow([st, town, school, *m])
    borrowed.sort()
    print(f"{len(out)} rows for {len(towns)} towns, {len(named)} named schools, {lost} schools without a mix")
    print(f"{len(borrowed)} towns read the nearest school, {borrowed[len(borrowed) // 2]:.0f} miles off in the middle,"
          f" {borrowed[int(0.9 * len(borrowed))]:.0f} for the farthest tenth")


if __name__ == "__main__":
    main()
