"""How real college leagues rotate their opponents and home sites, 2001-2026.

    python3 -I data/real-world/scripts/league_schedules.py DIR data/real-world crates/afm-engine/src/calendar/data.rs

DIR holds cfb_schedules_YEAR.parquet, 2001 to 2026 (sportsdataverse, CollegeFootballData):
https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfb_schedules

1. Checks league_schedules.csv (written by hand from the sources in its rows): every
   division pair and yearly opponent has to have met in the real season.
2. Writes rivalry_hosts.csv: which side of each listed rivalry hosts in even seasons,
   one row where that changes.
3. Writes league_rotation.json: for league pairs that aren't on the yearly list, how
   many seasons pass between games and how often the host changes.
"""
import collections, csv, glob, json, os, re, sys
import pandas as pd

D, OUT, RIV = sys.argv[1:4]
NAMES = {
    "Miami": "Miami (FL)", "App State": "Appalachian State", "Hawai'i": "Hawaii", "San José State": "San Jose State",
    "UL Monroe": "ULM", "Massachusetts": "UMass", "Florida International": "FIU", "Grambling": "Grambling State",
    "UAlbany": "Albany", "IU Pennsylvania": "IUP", "California (PA)": "PennWest California",
    "Clarion": "PennWest Clarion", "Edinboro": "PennWest Edinboro", "SE Louisiana": "Southeastern Louisiana",
}
LEAGUES = {
    "Mid-American": "MAC", "Conference USA": "CUSA", "American Athletic": "American", "Western Athletic": "WAC",
    "Pennsylvania State Athletic": "PSAC", "Coastal Athletic": "CAA", "Pioneer": "PFL",
}
s = pd.concat([pd.read_parquet(f) for f in sorted(glob.glob(os.path.join(D, "*.parquet")))])
s = s[s.season_type.astype(str).isin(["regular", "2"])]
nm = lambda t: NAMES.get(t, t)
games = collections.defaultdict(lambda: collections.defaultdict(dict))  # league, season, pair: host or None
every = collections.defaultdict(list)
for g in s.itertuples():
    pair = frozenset((nm(g.home_team), nm(g.away_team)))
    host = None if g.neutral_site else nm(g.home_team)
    every[pair].append((g.season, host))
    if g.home_conference == g.away_conference and g.conference_game and "hampionship" not in str(g.notes):
        lg = LEAGUES.get(g.home_conference, g.home_conference)
        if lg and "Independ" not in lg:
            games[lg][g.season].setdefault(pair, host)
members = {lg: {y: set().union(*p) for y, p in ys.items()} for lg, ys in games.items()}

rows = list(csv.DictReader(open(os.path.join(OUT, "league_schedules.csv"))))
yearly = collections.defaultdict(set)  # league, season: pairs that play every year
listed, single = set(), set()
for r in rows:
    if r["kind"] in ("title", "site", "tiebreak"):
        continue
    schools = [x for x in r["schools"].split("; ") if x]
    for y in range(int(r["first"]), int(r["last"] or 2026) + 1):
        k = (r["league"], y)
        (single if r["kind"] == "single" else listed).add(k)
        if r["kind"] in ("division", "annual"):
            yearly[k] |= {frozenset((a, b)) for i, a in enumerate(schools) for b in schools[i + 1:]}
bad = 0
for (lg, y), pairs in sorted(yearly.items()):
    if y == 2020 or y not in games.get(lg, {}):
        continue
    here = members[lg][y]
    miss = [p for p in pairs if p <= here and p not in games[lg][y]]
    bad += len(miss)
    if miss:
        print("not met:", lg, y, "; ".join("-".join(sorted(p)) for p in miss[:8]), len(miss))
print("yearly pairs not met in the real season:", bad, "of", sum(len(p) for p in yearly.values()))

# The title games: each real one between the teams its league's rule sends.
rule = lambda kind, lg, y: [r for r in rows if r["kind"] == kind and r["league"] == lg and int(r["first"]) <= y <= int(r["last"] or 2026)]
last = collections.defaultdict(list)
for g in s.itertuples():
    if g.home_conference == g.away_conference:
        last[LEAGUES.get(g.home_conference, g.home_conference), g.season].append((str(g.start_date)[:10], g))
finals = {}
for k, v in last.items():
    # The files before 2022 don't name it: the one league game on the season's last date.
    end = max(d for d, _ in v)
    named = [g for _, g in v if "hampionship" in str(g.notes)] or [g for d, g in v if d == end and d[5:] >= "12-01"]
    if len(named) == 1:
        finals[k] = {(nm(g.home_team), nm(g.away_team), bool(g.neutral_site)) for g in named}
right = 0
for lg in sorted({r["league"] for r in rows if r["kind"] == "title"}):
    for y in range(2001, 2027):
        real, title = finals.get((lg, y)), rule("title", lg, y)
        if y == 2020 or not real and not title:
            continue
        if not real or not title:
            if y >= 2022:
                print("title game:", lg, y, "real" if real else "listed", "only", real or "")
            continue
        for a, b, neutral in real:
            side = [next((d["name"] for d in rule("division", lg, y) if t in d["schools"].split("; ")), None) for t in (a, b)]
            ok = title[0]["name"] != "divisions" or None not in side and side[0] != side[1]
            # The files mark a neutral site from 2008.
            ok = ok and (y < 2008 or neutral == bool(rule("site", lg, y)))
            right += ok
            if not ok:
                print("title game:", lg, y, a, b, side, "neutral" if neutral else "campus")
print("real title games as the rules say:", right, "of", sum(len(v) for (lg, y), v in finals.items() if y != 2020 and rule("title", lg, y)))

src = open(RIV).read()
riv = re.findall(r'r!\("([^"]+)", "([^"]+)", "[^\n]*?(?:, "(\w\w)", "[^"]+")?\),\n', src)
with open(os.path.join(OUT, "rivalry_hosts.csv"), "w", newline="") as f:
    w = csv.writer(f, lineterminator="\n")
    w.writerow(["a", "b", "first", "even_host"])
    for a, b, neutral in riv:
        if neutral:
            continue
        last = None
        for y, host in sorted(every.get(frozenset((a, b)), []), key=lambda x: x[0]):
            if host is None or y == 2020:
                continue
            even = "a" if (host == a) == (y % 2 == 0) else "b"
            if even != last:
                w.writerow([a, b, "" if last is None else y, even])
            last = even

out = {}
for lg, ys in sorted(games.items()):
    big = {y for y in ys if len(members[lg][y]) >= 10}
    waits, flips = collections.Counter(), [0, 0]
    met = collections.defaultdict(list)
    for y in sorted(ys):
        for p, h in ys[y].items():
            met[p].append((y, h))
    longest = {}
    for p, l in met.items():
        for (y0, h0), (y1, h1) in zip(l, l[1:]):
            span = range(y0, y1 + 1)
            if 2020 in span or not all(p <= members[lg].get(y, set()) for y in span):
                continue
            if h0 and h1:
                flips[h0 != h1] += 1
            if y1 in big and p not in yearly[(lg, y1)]:
                waits[y1 - y0] += 1
    if sum(waits.values()) >= 40:
        out[lg] = {"waits": {str(k): waits[k] for k in sorted(waits)}, "host_changes": round(flips[1] / max(1, sum(flips)), 3)}
json.dump({"source": "sportsdataverse cfb_schedules 2001-2026 (CFBD); scripts/league_schedules.py",
           "note": "Leagues of 10 or more. waits: seasons between two league games of a pair that isn't on the league's yearly list, both schools in the league all along, 2020 left out. host_changes: share of all league pairs' next games at the other school.",
           "leagues": out}, open(os.path.join(OUT, "league_rotation.json"), "w"), indent=1)
for lg, v in out.items():
    print(lg, v)
