#!/usr/bin/env python3
"""Writes ../future_games.csv: the opponents FBS schools have published for 2026 and later.

2026 is the season as it was played: every regular season game with an FBS school in it, from the CFBD schedule that
sportsdataverse keeps as a file. From 2027 on it is what the schools have signed and announced: each program's "Future
opponents" tables on Wikipedia, which its editors copy from FBSchedules.com's list for the school and from the leagues'
announcements. A game two schools both list is taken as it stands; where the two differ, the page read later wins, and
the few that neither settles are in SETTLED with their reason.

    python3 -I future_games.py pages <pages.json>          fetch the pages (about ten minutes, Wikipedia sets the pace)
    python3 -I future_games.py read <pages.json> <cfb_schedules_2026.parquet>

The schedule file: github.com/sportsdataverse/sportsdataverse-data, release `cfb_schedules`.
"""
import collections, csv, json, os, re, subprocess, sys, time, urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.dirname(HERE)
AGENT = "sports-schedule-research/1.0"
INDEX = "List of NCAA Division I FBS football programs"

NAMES = {
    "Miami": "Miami (FL)", "App State": "Appalachian State", "Hawai'i": "Hawaii", "San José State": "San Jose State",
    "UL Monroe": "ULM", "Louisiana–Monroe": "ULM", "Massachusetts": "UMass", "Florida International": "FIU",
    "Grambling": "Grambling State", "UAlbany": "Albany", "SE Louisiana": "Southeastern Louisiana", "McNeese State": "McNeese",
    "Long Island University": "LIU", "Long Island": "LIU", "Cal": "California", "Ole Miss": "Ole Miss", "Mississippi": "Ole Miss",
    "USF": "South Florida", "UNC": "North Carolina", "Southeast Missouri": "Southeast Missouri State", "UT Martin": "UT Martin",
    "Southern Methodist": "SMU", "Tennessee–Martin": "UT Martin", "Pitt": "Pittsburgh", "Connecticut": "UConn", "Central Florida": "UCF",
}
schools = {
    r["name"]: (r["division"], r["conference"])
    for f in ("colleges", "colleges_lower")
    for r in csv.DictReader(open(f"{DATA}/{f}.csv"))
}
fbs = {n for n, v in schools.items() if v[0] == "FBS"}


def key(s):
    return re.sub(r"[^a-z&()]", "", s.lower().replace("é", "e").replace("ʻ", "").replace("&amp;", "&"))


KEYS = {key(n): n for n in schools}
KEYS.update({key(a): b for a, b in NAMES.items() if b in schools})


def school(s):
    """The school a page's title or label names, with or without its nickname."""
    words = s.replace("&nbsp;", " ").split()
    for n in range(len(words), 0, -1):
        k = key(" ".join(words[:n]))
        if k in KEYS and not (n < len(words) and words[n] in ("State", "Tech", "A&M", "Poly", "College", "Southern")):
            return KEYS[k]
    return None


# ---------------------------------------------------------------- the pages


def fetch(path):
    pages = json.load(open(path)) if os.path.exists(path) else {}

    def get(params):
        url = "https://en.wikipedia.org/w/api.php?" + urllib.parse.urlencode(params)
        for _ in range(30):
            out = subprocess.run(["curl", "-s", "--compressed", "-A", AGENT, "-m", "120", "-i", url], capture_output=True, text=True).stdout
            head, _, body = out.rpartition("\r\n\r\n")
            if re.search(r"^HTTP/\S+ 200", head, re.M) and body.startswith("{"):
                time.sleep(3)
                return json.loads(body)
            wait = re.search(r"retry-after: (\d+)", head, re.I)
            time.sleep(int(wait[1]) + 2 if wait else 30)
        raise SystemExit("Wikipedia gave no answer")

    def texts(titles):
        titles = [t for t in titles if t not in pages]
        for i in range(0, len(titles), 50):
            ask = {"action": "query", "prop": "revisions", "rvprop": "content|timestamp", "rvslots": "main", "format": "json",
                   "formatversion": 2, "redirects": 1, "maxlag": 5, "titles": "|".join(titles[i : i + 50])}
            more = {}
            while True:
                d = get({**ask, **more})
                for p in d["query"]["pages"]:
                    if "revisions" in p:
                        r = p["revisions"][0]
                        pages[p["title"]] = (r["timestamp"], r["slots"]["main"]["content"])
                json.dump(pages, open(path, "w"))
                if "continue" not in d:
                    break
                more = d["continue"]

    texts([INDEX])
    texts(sorted(set(re.findall(r"\[\[([^\]|]+ football)(?:\||\]\])", pages[INDEX][1]))))


# ---------------------------------------------------------------- a page's tables


def clean(x):
    x = re.sub(r"<!--.*?-->", "", x, flags=re.S)
    x = re.sub(r"<ref\b(?:[^>/]|/(?!>))*/>", "", x)
    x = re.sub(r"<ref\b[^>]*>(?:(?!<ref\b).){0,6000}?</ref>", "", x, flags=re.S)
    return re.sub(r"\{\{(?:efn|refn|cite)[^{}]*(?:\{\{[^{}]*\}\}[^{}]*)*\}\}", "", x)


def split_attrs(c):
    """A cell's attributes and its text: they part at the first bar outside a template or a link."""
    deep = 0
    for i, ch in enumerate(c):
        deep += {"{": 1, "[": 1, "}": -1, "]": -1}.get(ch, 0)
        if ch == "|" and deep == 0:
            return ("", c) if "[[" in c[:i] else (c[:i], split_attrs(c[i + 1:])[1])
    return "", c


def grid(table):
    """The table's rows with every cell that spans rows or columns repeated where it reaches."""
    out, held = [], {}
    for part in re.split(r"\n\s*\|-[^\n]*", table):
        cells = []
        for line in re.split(r"\n(?=\s*[|!{])", part):
            line = line.strip()
            head = re.search(r"\{\{College(?:Primary|Secondary)Header(.*?)\}\}", line, re.S)
            if head:
                cells = [(1, 1, a.strip()) for a in head[1].split("|")[1:] if "=" not in a]
                continue
            if not line or line[0] not in "|!" or line.startswith("|+"):
                continue
            for c in re.split(r"\|\||!!", line[1:]):
                attrs, body = split_attrs(c)
                span = lambda k: int((re.search(k + r"\s*=\s*\"?\s*(\d+)", attrs) or [0, 1])[1])
                cells.append((span("rowspan"), span("colspan"), body.strip()))
        if not cells:
            continue
        row, k = [], 0
        while cells or k in held:
            if k in held:
                left, body = held.pop(k)
                row.append(body)
                if left > 1:
                    held[k] = (left - 1, body)
                k += 1
                continue
            down, across, body = cells.pop(0)
            for _ in range(across):
                row.append(body)
                if down > 1:
                    held[k] = (down - 1, body)
                k += 1
        out.append(row)
    return out


def year(c):
    m = re.match(r"^\s*'*\s*(20[23]\d)\s*'*(?: season)?\s*$", c)
    return int(m[1]) if m else None


NEUTRAL = re.compile(r"Stadium|Bowl\b|Dome|Field\b|Arlington|Charlotte\b, |, [A-Z]{2}\b")


def games(c, away):
    """The opponents in a cell: (school, site), site H, A or N (N: it names a place)."""
    c = re.sub(r"\{\{small\|(.*?)\}\}", r"\1", c.replace("'''", "").replace("''", "").replace("&nbsp;", " "))
    c = re.sub(r"</?small>|</?center>", "", c)
    links = []

    def keep(m):
        links.append((m[1].strip(), (m[2] or m[1]).strip()))
        return f"\x00{len(links) - 1}\x01"

    c = re.sub(r"\[\[([^\]|]+)(?:\|([^\]]*))?\]\]", keep, c)
    out = []
    # "at: Indiana, Iowa": the word goes for the whole list.
    road = bool(re.match(r"^\s*(at|@):", c)) or None
    many = len(re.findall(r",(?![^(]*\))", c)) + 1
    named = sum(school(re.sub(r"\x00(\d+)\x01", lambda m: links[int(m[1])][1], q).strip().removeprefix("at ")) is not None for q in re.split(r",(?![^(]*\))", c))
    for q in re.split(r"<br ?/?>|,(?![^(]*\))|\n", c) if many > 1 and named == many or named > 1 else re.split(r"<br ?/?>|\n", c) if c.count("\x00") > 1 else [c]:
        q = re.sub(r"<br ?/?>", " ", q).strip()
        plain = re.sub(r"\x00(\d+)\x01", lambda m: links[int(m[1])][1], q)
        pre = re.match(r"^(?:\(?(?:Aug|Sept?|Oct|Nov|August|September|October|November)\.? \d+(?:st|nd|rd|th)?\)?[,:]?\s*)?(at:? |@ ?|vs\.? |v\. )?\s*", plain)
        rest = plain[pre.end():]
        opp = None
        for m in re.finditer(r"\x00(\d+)\x01", q):
            t, s = links[int(m[1])]
            if "football" in t.lower():
                name = re.sub(r"^\d{4} ", "", re.sub(r" (?:college )?football.*$", "", t))
                opp = {"Miami RedHawks": "Miami (OH)", "Miami Redhawks": "Miami (OH)", "Miami Hurricanes": "Miami (FL)"}.get(name) or school(name) or school(s)
                break
        else:
            name = re.sub(r"[*†‡^#]+", " ", re.split(r"\((?!OH|FL)|<|\s\d+/\d+| •", rest)[0]).strip()
            opp = school(name) if name and not NEUTRAL.search(name) else None
        if not opp:
            continue
        place = NEUTRAL.search(rest) is not None
        there = road if road is not None else (pre[1] or "").strip(" :").lower() in ("at", "@") or away
        out.append((opp, "N" if place else "A" if there else "H", rest.strip()))
    return out


def page(title, text):
    """(school, the day its list was read, {(season, opponent): (site, text)}, the seasons listed by table)."""
    me = {"Miami Hurricanes": "Miami (FL)", "Miami RedHawks": "Miami (OH)"}.get(title) or school(title)
    if me not in fbs:
        return None
    x = clean(text)
    found, seasons, days = {}, set(), []
    heads = list(re.finditer(r"^(=+)([^=\n]+)=+[^\n]*$", x, re.M))
    for i, h in enumerate(heads):
        if not re.search(r"future|upcoming", h[2], re.I) or re.search(r"stadium|hall|facilit", h[2], re.I):
            continue
        end = next((g.start() for g in heads[i + 1:] if len(g[1]) <= len(h[1])), len(x))
        s = x[h.start():end]
        months = "January February March April May June July August September October November December".split()
        for d in re.finditer(r"([A-Z][a-z]+) (\d+), (20\d\d)", s[:1500]):
            if d[1] in months:
                days.append((int(d[3]), months.index(d[1]) + 1, int(d[2])))
        days += [tuple(int(v) for v in d.groups()) for d in re.finditer(r"\{\{as of\|(20\d\d)\|(\d+)\|(\d+)", s, re.I)]

        def take(y, cells):
            seasons.add((y, "future" in h[2].lower() and i))
            for o, site, what in cells:
                if o != me:
                    found[(y, o)] = (site, what)

        for t in re.finditer(r"\{\|(.*?)\n\|\}", s, re.S):
            away = bool(re.search(r"(?:Away|Road)[^\n]*\n*\s*$", s[max(0, t.start() - 60):t.start()]))
            cols = kinds = None
            for r in grid(t[1]):
                ys = [year(c) for c in r]
                if sum(y is not None for y in ys) >= 2 and len(set(ys)) > 1 or len(r) == 1 and ys[0]:
                    cols = ys
                elif cols:
                    away = {"away": True, "home": False}.get(r[0].lower().strip(" '"), away)
                    for y, c in zip(cols, r):
                        if y:
                            take(y, games(c, away))
                elif ys[0]:
                    side = lambda k: (kinds or [""] * 99)[k].lower() if k < len(kinds or [""] * 99) else ""
                    whole = " ".join(re.sub(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", r"\1", c) for c in r[1:])
                    for k, c in enumerate(r[1:], 1):
                        got = games(c, "away" in side(k) or "road" in side(k))
                        # A table with a column for the place says there where the game is.
                        if "site" in " ".join(kinds or []).lower() or "stadium" in " ".join(kinds or []).lower():
                            got = [(o, q, whole) for o, q, _ in got]
                        take(ys[0], got)
                else:
                    kinds = r
        for m in re.finditer(r"\{\{CFB schedule entry(.*?)\n\s*\}\}", s, re.S):
            at = re.findall(r"^=+[^=\n]*(20[23]\d)[^=\n]*=+", s[: m.start()], re.M)
            f = {a.strip(): b.strip() for a, b in re.findall(r"\|\s*([\w/ ]+?)\s*=([^\n]*)", m[1])}
            link = re.search(r"team=([^|}]+)", f.get("opponent", ""))
            if not at:
                continue
            opp = [("Miami (FL)" if "Miami Hurr" in link[1] else school(link[1]), "", "")] if link else games(f.get("opponent", ""), False)
            where = re.sub(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", r"\1", f.get("site_stadium", "") + ", " + f.get("site_cityst", ""))
            site = "N" if f.get("neutral") == "y" else "A" if f.get("away") == "y" else "H"
            take(int(at[-1]), [(o, site, where) for o, _, _ in opp if o])
    return me, max(days, default=(0, 0, 0)), found, seasons


# ---------------------------------------------------------------- the list


# Neutral sites, from the pages' own footnotes and place columns: (town, state, stadium).
VEGAS = ("Las Vegas", "NV", "Allegiant Stadium")
CHARLOTTE = ("Charlotte", "NC", "Bank of America Stadium")
ARLINGTON = ("Arlington", "TX", "AT&T Stadium")
JACKSONVILLE = ("Jacksonville", "FL", "EverBank Stadium")
SITES = {
    (2026, "Auburn", "Baylor"): ("Atlanta", "GA", "Mercedes-Benz Stadium"),
    (2026, "Louisville", "Ole Miss"): ("Nashville", "TN", "Nissan Stadium"),
    (2026, "North Carolina", "TCU"): ("Dublin", "Ireland", "Aviva Stadium"),
    (2026, "Virginia", "West Virginia"): CHARLOTTE,
    (2026, "Notre Dame", "Wisconsin"): ("Green Bay", "WI", "Lambeau Field"),
    (2026, "Navy", "Notre Dame"): ("Foxborough", "MA", "Gillette Stadium"),
    (2026, "Arizona State", "Kansas"): ("London", "England", "Wembley Stadium"),
    (2026, "Central Michigan", "Eastern Michigan"): ("Detroit", "MI", "Ford Field"),
    (2026, "Florida", "Georgia"): ("Atlanta", "GA", "Mercedes-Benz Stadium"),
    (2027, "Florida", "Georgia"): ("Tampa", "FL", "Raymond James Stadium"),
    (2028, "Florida", "Georgia"): JACKSONVILLE,
    (2029, "Florida", "Georgia"): JACKSONVILLE,
    (2027, "Houston", "LSU"): ("Houston", "TX", "NRG Stadium"),
    (2027, "Miami (FL)", "Utah"): VEGAS,
    (2027, "Miami (OH)", "Nebraska"): ("Kansas City", "MO", "Arrowhead Stadium"),
    (2027, "Montana State", "North Dakota State"): VEGAS,
    (2027, "Notre Dame", "Stanford"): ("Inglewood", "CA", "SoFi Stadium"),
    (2027, "Notre Dame", "Wake Forest"): CHARLOTTE,
    (2027, "Oklahoma", "SMU"): ARLINGTON,
    (2027, "Pittsburgh", "Wisconsin"): ("Dublin", "Ireland", "Aviva Stadium"),
    (2027, "Texas Tech", "USC"): VEGAS,
    (2028, "BYU", "Oregon State"): VEGAS,
    (2028, "Florida State", "Georgia"): ("Nashville", "TN", "New Nissan Stadium"),
    (2028, "Tennessee", "West Virginia"): CHARLOTTE,
    (2029, "Appalachian State", "East Carolina"): CHARLOTTE,
    (2029, "LSU", "SMU"): ARLINGTON,
    (2030, "Arkansas", "Texas Tech"): VEGAS,
    (2030, "Baylor", "Louisiana Tech"): ("Shreveport", "LA", "Independence Stadium"),
    (2031, "Virginia Tech", "Wisconsin"): CHARLOTTE,
    (2032, "Virginia", "West Virginia"): CHARLOTTE,
    **{(y, "Oklahoma", "Texas"): ("Dallas", "TX", "Cotton Bowl") for y in range(2026, 2030)},
    # Army and Navy's sites through 2032 are on Navy's page.
    (2026, "Army", "Navy"): ("East Rutherford", "NJ", "MetLife Stadium"),
}
# Home sites the pages name a stadium for without "at": who hosts.
HOSTS = {
    (2027, "Washington", "Washington State"): "Washington State",
    (2029, "Tennessee", "Washington"): "Tennessee",
    (2031, "Notre Dame", "Washington"): "Notre Dame",
    (2028, "California", "UCLA"): "California",
    (2032, "Florida State", "Notre Dame"): "Notre Dame",
}
# Listed by one school whose list carries no date, and gone from the other's list of 18 December 2026.
CALLED_OFF = {(2028, "Arizona State", "Florida"), (2031, "Arizona State", "Florida")}
# League opponents used: the seasons a league had announced by December 2026. The ACC's 2028-2030 lists are from
# before it went to nine games, so they are left out.
ANNOUNCED = {("SEC", 2027), ("SEC", 2028), ("SEC", 2029), ("Big Ten", 2027), ("Big Ten", 2028), ("Big 12", 2027), ("ACC", 2027)}
LEAGUE_GAMES = 9


def league(a, b):
    ca, cb = schools[a][1], schools[b][1]
    return ca if a in fbs and b in fbs and ca == cb and "Independent" not in ca and {a, b} != {"Army", "Navy"} else None


def season_2026(path):
    import pyarrow.parquet as pq

    met = set()  # The Pac-12's eight schools met one opponent twice; the game plays a pair once a season.
    cols = ["start_date", "season_type", "neutral_site", "conference_game", "home_team", "away_team", "notes"]
    for g in sorted(pq.read_table(path, columns=cols).to_pylist(), key=lambda g: str(g["start_date"])):
        a, b = KEYS.get(key(g["home_team"])), KEYS.get(key(g["away_team"]))
        if g["season_type"] != "regular" or "Championship" in (g["notes"] or "") or not {a, b} & fbs:
            continue
        if not a or not b:
            print("no school:", g["home_team"], g["away_team"])
            continue
        if frozenset((a, b)) in met:
            continue
        met.add(frozenset((a, b)))
        yield 2026, a, b, bool(g["conference_game"]), "played"


def later(pages):
    """2027 on: (season, home, away, league game, whose list) from every school's page."""
    lists = {}
    for title, (_, text) in sorted(pages.items()):
        got = page(title.removesuffix(" football"), text) if title.endswith(" football") else None
        if got and got[2]:
            lists[got[0]] = got
    ends = {}  # The last season a school's own list of signed games reaches.
    full = collections.Counter()  # A school's league games on its own list.
    for me, (_, _, found, _) in lists.items():
        for y, o in found:
            if league(me, o):
                full[(me, y)] += 1
            else:
                ends[me] = max(ends.get(me, 0), y)
    pairs = collections.defaultdict(dict)
    for me, (_, _, found, _) in lists.items():
        for (y, o), (site, text) in found.items():
            if 2027 <= y <= 2037:
                pairs[(y, *sorted((me, o)))][me] = site
    for (y, a, b), said in sorted(pairs.items()):
        lg = league(a, b)
        if (y, a, b) in CALLED_OFF:
            continue
        if lg and (lg, y) not in ANNOUNCED:
            # Signed before the two shared a league, or a yearly rival's: the league decides.
            continue
        if len(said) == 1:
            (me, site), = said.items()
            you = b if me == a else a
            if lg and full[(you, y)] >= LEAGUE_GAMES:
                print("dropped, not on the other's full league list:", y, me, site, you)
                continue
            # A newer list that reaches that season without the game: it was called off.
            if not lg and you in lists and lists[you][1] > lists[me][1] and ends.get(you, 0) >= y and lists[me][1] != (0, 0, 0):
                print("dropped, not on the newer list:", y, me, site, you)
                continue
            source = "one"
        else:
            source = "both"
        key3 = (y, a, b)
        me, site = next(((m, s) for m, s in sorted(said.items()) if s == "A"), next(iter(sorted(said.items()))))
        home = (b if me == a else a) if site == "A" else me
        if len(said) == 2 and sorted(said.values()) != ["A", "H"] and key3 not in SITES and key3 not in HOSTS and {a, b} != {"Army", "Navy"}:
            print("unsettled:", y, a, b, said)
        if site == "N" and key3 not in SITES:
            print("no site:", key3)
        home = HOSTS.get(key3, home)
        yield y, home, a if home == b else b, lg is not None, source


def read(pages, parquet):
    rows = list(season_2026(parquet)) + list(later(json.load(open(pages))))
    with open(f"{DATA}/future_games.csv", "w", newline="") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(["season", "home", "away", "league", "town", "state", "stadium", "listed_by"])
        for y, home, away, lg, source in sorted(rows):
            place = SITES.get((y, *sorted((home, away))), ("", "", ""))
            out.writerow([y, home, away, int(lg), *place, source])
    print(collections.Counter((r[0], "league" if r[3] else "signed") for r in rows))


if __name__ == "__main__":
    if sys.argv[1] == "pages":
        fetch(sys.argv[2])
    else:
        read(sys.argv[2], sys.argv[3])
