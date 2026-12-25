#!/usr/bin/env python3
"""Builds ../college_athletics.csv: what each real Division I department
spends, what a year at the school costs, and the sum its university gives.

    python3 -I college_athletics.py table <folder>      # the real columns
    python3 -I college_athletics.py given <rows.csv>... # the `given` column

`table` reads, from <folder>:
- sports.csv: the Department of Education's Equity in Athletics (EADA) rows by
  school and sport, 2015-2019, as TidyTuesday republished them
  (github.com/rfordatascience/tidytuesday, data/2022/2022-03-29).
- tuition_cost.csv: tuition, room and board by school, 2018-19 (TidyTuesday,
  data/2020/2020-03-10, from the Chronicle of Higher Education).
- wp/*.txt: the raw text of Wikipedia's conference pages, whose "Athletic
  department revenue by school" tables carry EADA's total expenses for 2023-24
  or 2024-25.

`given` reads the opening books of a world built on this code
(`AFM_SPREAD_CSV=<rows.csv> finance_check ...`) and sets each Group of 5 and
FCS university's own yearly sum, student fees counted: its real spending less
what the world's books say a school like it earns.
"""
import collections
import csv
import glob
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
COLLEGES = os.path.join(HERE, "..", "colleges.csv")
OUT = os.path.join(HERE, "..", "college_athletics.csv")
FIELDS = ["name", "kind", "spent", "spent_from", "in_state_cost", "out_of_state_cost", "given"]
POWER = {"SEC", "Big Ten", "Big 12", "ACC"}
# The books' index of college money (`finance::data::college_index`).
INDEX = {"2023-24": 0.95, "2024-25": 1.0}

# colleges.csv's names where the words don't settle the match (None: the
# source doesn't have the school).
EADA = {
    "Air Force": None, "Army": None, "Navy": None, "Chicago State": None, "East Texas A&M": None,
    "Lindenwood": None, "LIU": None, "St. Thomas (MN)": None, "Stonehill": None, "Tarleton State": None,
    "Utah Tech": None, "UTRGV": None, "Mercyhurst": None, "New Haven": None, "West Florida": None,
    "West Georgia": None,
    "Alabama A&M": "Alabama A & M University",
    "Arizona State": "Arizona State University-Tempe",
    "Bowling Green": "Bowling Green State University-Main Campus",
    "BYU": "Brigham Young University-Provo",
    "Cal Poly": "California Polytechnic State University-San Luis Obispo",
    "Charlotte": "University of North Carolina at Charlotte",
    "Colorado": "University of Colorado Boulder",
    "Florida A&M": "Florida Agricultural and Mechanical University",
    "Georgia Tech": "Georgia Institute of Technology-Main Campus",
    "Houston Christian": "Houston Baptist University",
    "Illinois": "University of Illinois at Urbana-Champaign",
    "Indiana": "Indiana University-Bloomington",
    "Louisiana": "University of Louisiana at Lafayette",
    "LSU": "Louisiana State University and Agricultural & Mechanical College",
    "Maryland": "University of Maryland-College Park",
    "Miami (FL)": "University of Miami",
    "Michigan": "University of Michigan-Ann Arbor",
    "Missouri": "University of Missouri-Columbia",
    "Missouri State": "Missouri State University-Springfield",
    "Nebraska": "University of Nebraska-Lincoln",
    "Nevada": "University of Nevada-Reno",
    "North Carolina": "University of North Carolina at Chapel Hill",
    "North Carolina A&T": "North Carolina A & T State University",
    "Northwestern State": "Northwestern State University of Louisiana",
    "Oklahoma": "University of Oklahoma-Norman Campus",
    "Penn": "University of Pennsylvania",
    "Penn State": "Pennsylvania State University-Main Campus",
    "Prairie View A&M": "Prairie View A & M University",
    "Rutgers": "Rutgers University-New Brunswick",
    "South Carolina": "University of South Carolina-Columbia",
    "Southern": "Southern University and A & M College",
    "Tennessee": "The University of Tennessee-Knoxville",
    "Tennessee Tech": "Tennessee Technological University",
    "Texas": "The University of Texas at Austin",
    "Texas A&M": "Texas A & M University-College Station",
    "ULM": "University of Louisiana at Monroe",
    "Virginia Tech": "Virginia Polytechnic Institute and State University",
    "Washington": "University of Washington-Seattle Campus",
    "Wisconsin": "University of Wisconsin-Madison",
}
COST = {
    "Air Force": None, "Army": None, "Navy": None,
    "Alabama A&M": "Alabama Agricultural and Mechanical University",
    "Albany": "SUNY University at Albany",
    "Boston College": "Boston College",
    "Buffalo": "SUNY University at Buffalo",
    "Cal Poly": "California Polytechnic State University: San Luis Obispo",
    "Central Connecticut": "Central Connecticut State University",
    "Charlotte": "University of North Carolina at Charlotte",
    "Colorado": "University of Colorado Boulder",
    "East Texas A&M": "Texas A&M University-Commerce",
    "Florida": "University of Florida",
    "Florida A&M": "Florida Agricultural and Mechanical University",
    "Georgia State": "Georgia State University",
    "Georgia Tech": "Georgia Institute of Technology",
    "Hawaii": "University of Hawaii at Manoa",
    "Houston Christian": "Houston Baptist University",
    "Idaho": "University of Idaho",
    "Illinois": "University of Illinois at Urbana-Champaign",
    "Indiana": "Indiana University Bloomington",
    "LIU": "LIU Post",
    "Louisiana": "University of Louisiana at Lafayette",
    "LSU": "Louisiana State University and Agricultural and Mechanical College",
    "Maryland": "University of Maryland: College Park",
    "Miami (FL)": "University of Miami",
    "Minnesota": "University of Minnesota: Twin Cities",
    "Missouri": "University of Missouri: Columbia",
    "NC State": "North Carolina State University",
    "Nebraska": "University of Nebraska - Lincoln",
    "Nevada": "University of Nevada: Reno",
    "North Carolina": "University of North Carolina at Chapel Hill",
    "North Carolina A&T": "North Carolina Agricultural and Technical State University",
    "Ohio State": "Ohio State University: Columbus Campus",
    "Oklahoma": "University of Oklahoma",
    "Ole Miss": "University of Mississippi",
    "Penn": "University of Pennsylvania",
    "Penn State": "Penn State University Park",
    "Rhode Island": "University of Rhode Island",
    "Sam Houston": "Sam Houston State University",
    "South Carolina": "University of South Carolina: Columbia",
    "Southern": "Southern University and Agricultural and Mechanical College",
    "Southern Illinois": "Southern Illinois University Carbondale",
    "St. Thomas (MN)": "University of St. Thomas",
    "Stony Brook": "SUNY University at Stony Brook",
    "Tennessee": "University of Tennessee: Knoxville",
    "Tennessee Tech": "Tennessee Technological University",
    "Texas": "University of Texas at Austin",
    "UConn": "University of Connecticut",
    "ULM": "University of Louisiana at Monroe",
    "UT Martin": "University of Tennessee: Martin",
    "Utah Tech": "Dixie State University",
    "UTRGV": "University Of Texas Rio Grande Valley",
    "Virginia Tech": "Virginia Polytechnic Institute and State University",
    "Wisconsin": "University of Wisconsin-Madison",
}
WIKI = {
    "Air Force": "United States Air Force Academy",
    "California": "University of California, Berkeley",
    "Colorado State": "Colorado State University",
    "Fresno State": "California State University, Fresno",
    "Georgia Tech": "Georgia Institute of Technology",
    "Hawaii": "University of Hawaiʻi at Mānoa",
    "Louisiana": "University of Louisiana at Lafayette",
    "LSU": "Louisiana State University",
    "Miami (FL)": "University of Miami",
    "Miami (OH)": "Miami University",
    "Missouri": "University of Missouri",
    "NC State": "North Carolina State University",
    "Nevada": "University of Nevada, Reno",
    "North Carolina": "University of North Carolina",
    "San Jose State": "San José State University",
    "Tennessee": "University of Tennessee",
    "Texas A&M": "Texas A&M University",
    "UC Davis": "University of California, Davis",
    "ULM": "University of Louisiana at Monroe",
    "UMass": "University of Massachusetts Amherst",
    "UNLV": "University of Nevada, Las Vegas",
    "Utah Tech": "Utah Tech University",
    "UTEP": "University of Texas at El Paso",
    "UTSA": "University of Texas at San Antonio",
    "Virginia Tech": "Virginia Polytechnic Institute and State University",
}
# The FCS schools a conference page names in full.
WIKI_FCS = {
    "East Texas A&M", "Houston Christian", "Incarnate Word", "Lamar", "McNeese", "Nicholls", "Northwestern State",
    "Southeastern Louisiana", "Stephen F. Austin", "UC Davis", "Utah Tech", "UTRGV",
}
SHORT = {
    "BYU": "Brigham Young", "FIU": "Florida International", "LSU": "Louisiana State", "Miami (OH)": "Miami Oxford",
    "NC State": "North Carolina State Raleigh", "Ole Miss": "Mississippi", "SMU": "Southern Methodist",
    "TCU": "Texas Christian", "UAB": "Alabama Birmingham", "UCF": "Central Florida", "UCLA": "California Los Angeles",
    "UConn": "Connecticut", "UMass": "Massachusetts Amherst", "UNLV": "Nevada Las Vegas",
    "USC": "Southern California", "UTEP": "Texas El Paso", "UTSA": "Texas San Antonio",
    "VMI": "Virginia Military Institute", "California": "California Berkeley",
}
NOISE = {"university", "of", "the", "at", "and", "main", "campus", "college", "in", "a", "city"}


def number(v):
    try:
        return float(v)
    except ValueError:
        return 0.0


def words(name):
    return [t for t in re.sub(r"[^a-z ]", " ", name.lower().replace("&", "")).split() if t not in NOISE]


def closest(name, state, pool):
    """The pool's name in that state sharing the most words."""
    a, best = set(words(SHORT.get(name, name))), None
    for (other, st) in pool:
        b = set(words(other))
        same = len(a & b)
        if st != state or not same:
            continue
        score = same / len(a) + 0.5 * same / len(b)
        if best is None or score > best[0]:
            best = (score, other)
    return best and best[1]


def wiki(folder):
    out = {}
    for path in sorted(glob.glob(os.path.join(folder, "wp", "*.txt"))):
        for m in re.finditer(r"\{\|.*?\n\|\}", open(path).read(), re.S):
            table = m.group(0)
            if "total expenses" not in table.lower():
                continue
            year = re.search(r"(20\d\d)[–-](\d\d)", table)
            for row in re.split(r"\n\|-.*", table):
                who = re.search(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", row)
                money = re.findall(r"\$([\d,]{7,})", row)
                if who and len(money) >= 2:
                    out[who.group(1)] = (float(money[1].replace(",", "")), f"{year.group(1)}-{year.group(2)}")
    return out


def table(folder):
    eada = {}
    for x in csv.DictReader(open(os.path.join(folder, "sports.csv"))):
        if x["classification_name"].startswith("NCAA Division I-") and x["year"] in ("2017", "2018", "2019"):
            years = eada.setdefault((x["institution_name"], x["state_cd"]), collections.defaultdict(float))
            years[x["year"]] += number(x["total_exp_menwomen"])
    cost = {
        (x["name"], x["state_code"]): x
        for x in csv.DictReader(open(os.path.join(folder, "tuition_cost.csv")))
        if x["degree_length"] == "4 Year"
    }
    pages = wiki(folder)
    rows = []
    for c in csv.DictReader(open(COLLEGES)):
        if c["division"] not in ("FBS", "FCS"):
            continue
        name, state = c["name"], c["state"]
        e = EADA[name] if name in EADA else closest(name, state, eada)
        years = [v for v in eada.get((e, state), {}).values() if v > 1e6]
        t = cost.get((COST[name] if name in COST else closest(name, state, cost), state))
        fbs = c["division"] == "FBS"
        page = None
        if fbs or name in WIKI_FCS:
            page = pages.get(name) or pages.get(WIKI.get(name))
            if not page and e:
                a = set(words(e))
                near = [k for k in pages if words(k) and set(words(k)) <= a and len(set(words(k))) >= len(a) - 1]
                near = [k for k in near if ("State" in k) == ("State" in e)]
                near = [k for k in near if set(words(k)) == a] or near
                page = pages[near[0]] if len(near) == 1 else None
        rows.append({
            "name": name,
            "group": "power" if c["conference"] in POWER else c["division"],
            "sports": sum(years) / len(years) if years else 0.0,
            "page": page,
            "cost": t,
        })
    # A school with no recent total: its sports' spending in 2017-19 times
    # how far the total stands above it at the schools of its level that
    # have both (the schools that moved up to the FBS since for a new one).
    def today(r):
        return r["page"][0] / INDEX[r["page"][1]]

    def ratio(rs):
        return statistics.median(today(r) / r["sports"] for r in rs if r["page"] and r["sports"])

    lift = {g: ratio([r for r in rows if r["group"] == g]) for g in ("power", "FBS", "FCS")}
    movers = {"Delaware", "Jacksonville State", "James Madison", "Kennesaw State", "Sam Houston"}
    lift["mover"] = ratio([r for r in rows if r["name"] in movers])
    print("total over the sports' 2017-19 spending:", {k: round(v, 2) for k, v in lift.items()})
    san_diego = next(r for r in rows if r["name"] == "San Diego State")
    air_force = next(r for r in rows if r["name"] == "Air Force")
    with open(OUT, "w", newline="") as f:
        out = csv.DictWriter(f, FIELDS, lineterminator="\n")
        out.writeheader()
        for r in rows:
            t = r["cost"]
            spent, source = 0.0, ""
            if r["name"] == "Oregon State":
                # Its 2023-24 books held the old Pac-12's last payouts, so it
                # reads as the richest school of its new league.
                spent, source = today(san_diego), "San Diego State's"
            elif r["page"]:
                spent, source = today(r), r["page"][1]
            elif r["name"] in ("Army", "Navy"):
                spent, source = today(air_force), "Air Force's"
            elif r["sports"]:
                k = "mover" if r["name"] in ("Missouri State", "Sacramento State") else r["group"]
                spent, source = r["sports"] * lift[k], "2017-19 scaled"
            kind = "academy" if r["name"] in ("Air Force", "Army", "Navy") else t["type"].lower() if t else ""
            out.writerow({
                "name": r["name"],
                "kind": kind,
                "spent": round(spent) if spent else "",
                "spent_from": source,
                "in_state_cost": round(number(t["in_state_total"])) if t else "",
                "out_of_state_cost": round(number(t["out_of_state_total"])) if t else "",
                "given": "",
            })


def given(*paths):
    """A university gives, its students' fees counted, what its department
    spends past what it earns; the middle of the worlds given, since a world
    draws its own basketball money."""
    earns = collections.defaultdict(list)
    for path in paths:
        for x in csv.DictReader(open(path)):
            if x["tier"] in ("1", "2"):
                earns[x["school"]].append((float(x["earned"]) - float(x["fees"])) / float(x["index"]))
    rows = list(csv.DictReader(open(OUT)))
    for r in rows:
        mine = earns.get(r["name"].replace(",", " "))
        r["given"] = round(max(float(r["spent"]) - statistics.median(mine), 0.0)) if mine and r["spent"] else ""
    with open(OUT, "w", newline="") as f:
        out = csv.DictWriter(f, FIELDS, lineterminator="\n")
        out.writeheader()
        out.writerows(rows)
    v = sorted(r["given"] for r in rows if r["given"] != "")
    print(len(v), "universities, median", statistics.median(v), "from", v[0], "to", v[-1])


if __name__ == "__main__":
    {"table": table, "given": given}[sys.argv[1]](*sys.argv[2:])
