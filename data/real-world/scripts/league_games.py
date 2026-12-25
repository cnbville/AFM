"""How many league games each real college league's members play, by year.

    python3 -I data/real-world/scripts/league_games.py SCHEDULES PAGES data/real-world

SCHEDULES holds cfb_schedules_YEAR.parquet, 2001 to 2026 (sportsdataverse, CollegeFootballData):
https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfb_schedules
PAGES holds Wikipedia's season pages with the league standings, 1984 to 2020, as
YEAR_DIVISION.html (fbs, fcs, d2, d3, naia1, naia2), such as
https://en.wikipedia.org/wiki/1995_NCAA_Division_II_football_season

Writes league_games.csv. The game's default is 8, or one game against every other member
in a league of fewer than nine: only the seasons that differ from it get a row, each with
the count most members really played (the mean where they were split).
A league where everybody met everybody keeps the default. The schedules come
first, the standings where they have no league games. Title games don't count. 2020 is left
to its neighbours, since the game plays it as a full season, except the ACC, whose ten
games came with Notre Dame's one season in it. HAND holds what a count can't say.
"""
import collections, csv, glob, html, os, re, sys, unicodedata
import pandas as pd

SCHED, PAGES, OUT = sys.argv[1:4]
CFBD = "cfb_schedules (sportsdataverse, CFBD)"
WIKI = "Wikipedia season pages, league standings"
HAND = [
    ["FBS", "ACC", 2020, 2020, 10, "", "https://theacc.com/news/2020/7/29/general-acc-announces-plans-for-fall-2020-sports-competition.aspx"],
    ["FBS", "ACC", 2026, 2026, 9, "Boston College; Clemson; Florida State; Georgia Tech; North Carolina",
     "https://www.espn.com/college-football/story/_/id/47324492 and cfb_schedules 2026"],
    ["FBS", "ACC", 2027, 2027, 9, "Clemson", "https://www.foxcarolina.com/2026/09/16/clemson-footballs-2027-conference-opponents-announced/"],
    ["FBS", "ACC", 2028, None, 9, "", "https://www.espn.com/college-football/story/_/id/47324492 (17 members: one a year plays eight)"],
]
SAME = {
    "ulmonroe": "ulm", "mississippi": "olemiss", "southernmississippi": "southernmiss", "massachusetts": "umass",
    "floridainternational": "fiu", "grambling": "gramblingstate", "louisianastate": "lsu", "iupennsylvania": "iup",
    "indianapa": "iup", "appstate": "appalachianstate", "southerncalifornia": "usc", "centralflorida": "ucf",
    "texaselpaso": "utep", "selouisiana": "southeasternlouisiana",
}


def key(s):
    s = unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode().lower()
    s = re.sub(r"\bno\. \d+\b", "", re.sub(r"^.*'>", "", s))
    s = re.sub(r"[$#+^*%]+| [xy]+$", "", re.sub(r"\bst\.? ", "saint ", s.strip()))
    s = re.sub(r"[^a-z0-9]", "", s)
    s = s[:-2] if s.endswith("xy") else s
    return SAME.get(s, s)


# Every program's league by season, as the game has it: its history, else its league today.
league = collections.defaultdict(lambda: collections.defaultdict(set))
known = collections.defaultdict(set)
for r in csv.DictReader(open(os.path.join(OUT, "college_history.csv"))):
    for y in range(int(r["first_season"]), int(r["last_season"] or 2026) + 1):
        league[r["division"], r["conference"]][y].add(key(r["name"]))
        known[r["name"]].add(y)
for f in ("colleges.csv", "colleges_lower.csv"):
    for r in csv.DictReader(open(os.path.join(OUT, f))):
        for y in range(1984, 2027):
            if y not in known[r["name"]]:
                league[r["division"], r["conference"]][y].add(key(r["name"]))

met = collections.defaultdict(lambda: collections.defaultdict(list))
real = collections.defaultdict(set)
home = collections.defaultdict(dict)
for f in sorted(glob.glob(os.path.join(SCHED, "*.parquet"))):
    s = pd.read_parquet(f)
    for g in s[s.season_type.astype(str).isin(["regular", "2"])].itertuples():
        if g.home_conference == g.away_conference and g.conference_game and "hampionship" not in str(g.notes):
            a, b = key(g.home_team), key(g.away_team)
            real[g.season, g.home_conference] |= {a, b}
            home[g.season][a] = home[g.season][b] = g.home_conference
            met[g.season][a].append(b)
            met[g.season][b].append(a)

clean = lambda x: re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", re.sub(r"(?s)<style.*?</style>|<sup.*?</sup>", "", x)))).strip()
standings = collections.defaultdict(list)
for f in sorted(glob.glob(os.path.join(PAGES, "*.html"))):
    text, year = open(f).read(), int(os.path.basename(f)[:4])
    for m in re.finditer(r'<table class="standings-box"', text):
        table = {}
        for r in re.findall(r"(?s)<tr.*?</tr>", text[m.start():text.find("</table>", m.start())]):
            c = [clean(x) for x in re.findall(r"(?s)<t[dh][^>]*>(.*?)</t[dh]>", r)]
            i = 1
            while i < len(c) and not c[i]:
                i += 1
            record = []
            while i < len(c) and c[i]:
                record += [int(c[i])] if c[i].isdigit() else []
                i += 1
            if len(record) >= 2:
                table[key(c[0])] = sum(record[:3])
        if table:
            standings[year].append(table)

rows = list(HAND)
for (division, name), years in sorted(league.items()):
    if "Independent" in name:
        continue
    count = {}
    for y in sorted(years):
        here = years[y]
        if y == 2020 or len(here) < 3:
            continue
        played = {t: len(v) for t in here if (v := met[y].get(t)) and len(here & set(v)) >= 0.6 * len(v)}
        size, source = len(real[y, home[y][next(iter(played))]]) if played else 0, CFBD
        if len(played) < 0.6 * len(here):
            best = max(standings[y], key=lambda t: len(here & set(t)), default={})
            played, size, source = {t: best[t] for t in here if t in best}, sum(g > 0 for g in best.values()), WIKI
            if len(played) < 0.6 * len(here):
                continue
        c = collections.Counter(played.values())
        top = max(c, key=lambda g: (c[g], g))
        if 2 * c[top] < len(played):
            top = round(sum(played.values()) / len(played))
        if top >= size - 1 and top < 8:
            top = 8  # everybody met everybody: the default does it with the members the game has
        count[y] = (top, min(top, len(here) - 1) != min(8, len(here) - 1), source)
    run = None
    for y in sorted(count) + [None]:
        games, odd, source = count.get(y, (0, False, ""))
        if run and (y is None or games != run[2]):
            if run[4]:
                rows.append([division, name, run[0], run[4] if run[1] < 2026 else None, run[2], "", "; ".join(sorted(run[3]))])
            run = None
        if y and not run and odd:
            run = [y, y, games, {source}, y]
        elif y and run:
            run[1] = y
            run[3].add(source)
            run[4] = y if odd else run[4]

hand = {(r[0], r[1], y) for r in HAND for y in range(r[2], (r[3] or 2026) + 1)}
rows = HAND + [r for r in rows[len(HAND):] if not all((r[0], r[1], y) in hand for y in range(r[2], (r[3] or 2026) + 1))]
rank = ["FBS", "FCS", "D2", "D3", "NAIA", "JUCO"]
rows.sort(key=lambda r: (rank.index(r[0]), r[1], r[2]))
with open(os.path.join(OUT, "league_games.csv"), "w", newline="") as f:
    w = csv.writer(f, lineterminator="\n")
    w.writerow(["division", "league", "first", "last", "games", "one_fewer", "source"])
    w.writerows(rows)
print(len(rows), "rows")
