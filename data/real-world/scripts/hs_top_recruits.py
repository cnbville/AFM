"""Where the best high school players play: the ESPN 300 by high school
(engine gaps topic F, item 10's real side).

Reads one saved ESPN 300 page (www.espn.com, college football recruiting,
player rankings, view rn300, class 2026, read 2026-12-08) and, for a base
rate, the MaxPreps 2026 varsity football team list (the five
Teams-Boys-Varsity-Football-Fall-2026-2027 sitemaps that hs_games.py keeps in
its cache).

It counts how many high schools the 300 come from, how many schools hold two
or more, the schools with the most, and the share at schools whose names read
as private (a name test: Academy, Catholic, Christian, Prep, Saint and the
like; it misses private schools with plain names, such as Sierra Canyon), with
the same test on every MaxPreps team as the base rate. A boy spread at random
over the 14,269 schools with 11-player football would share a school with
another of the 300 about three times in a class.

Usage: python3 hs_top_recruits.py ESPN300_2026.html MAXPREPS_CACHE_DIR > hs_top_recruits.json
"""
import collections, gzip, hashlib, html, json, os, random, re, sys

PRIVATE = re.compile(r"(^|-)(academy|catholic|prep|preparatory|christian|st|saint|jesuit|bishop|cardinal|episcopal|lutheran|"
                     r"country-day|day-school|archbishop|notre-dame|de-la-salle|mater-dei|servite|baptist|hebrew|holy|"
                     r"our-lady|sacred-heart|trinity|bosco|gorman|cathedral|marist|salesian|mount-carmel|mt-carmel|loyola|"
                     r"xavier|gonzaga|benedictine|calvary|covenant|grace|seminary|homeschool|home-school|classical|"
                     r"parochial|chaminade|madonna)(-|$)")


def slug(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


page = open(sys.argv[1], encoding="utf-8", errors="replace").read()
boys = []
for row in re.findall(r'<tr class="(?:odd|even)[^"]*"[^>]*>(.*?)</tr>', page, re.S):
    cells = [c.strip() for c in html.unescape(re.sub(r"<[^>]+>", "|", row)).split("|") if c.strip()]
    cells = [c for c in cells if c not in ("Video", "Scouts Report")]
    if len(cells) >= 5 and cells[0].isdigit():
        boys.append({"rank": int(cells[0]), "home": cells[3], "school": cells[4]})

schools = collections.Counter((b["school"], b["home"].split(",")[-1].strip()) for b in boys)
multi = {k: v for k, v in schools.items() if v >= 2}
private = lambda b: bool(PRIVATE.search(slug(b["school"])))

teams = []
for i in range(1, 6):
    url = f"https://www.maxpreps.com/Teams-Boys-Varsity-Football-Fall-2026-2027-{i}-Sitemap.xml"
    path = os.path.join(sys.argv[2], hashlib.sha1(url.encode()).hexdigest() + ".html.gz")
    with gzip.open(path, "rt", encoding="utf-8") as f:
        teams += re.findall(r"<loc>https://www\.maxpreps\.com/([a-z]{2})/[^/]+/([^/]+)/football/</loc>", f.read())
teams = [t for t in teams if t[0] != "ps"]
states = collections.Counter(b["home"].split(",")[-1].strip() for b in boys)

# The world's rule today, for comparison: each boy at a school drawn at random
# inside his state (MaxPreps' team list as the state's schools), 2,000 draws.
per_state = collections.Counter(t[0].upper() for t in teams)
rng = random.Random(2026)
draws = []
for _ in range(2000):
    shared = 0
    for st, k in states.items():
        if st.upper() in per_state:
            seats = collections.Counter(rng.randrange(per_state[st.upper()]) for _ in range(k))
            shared += sum(1 for v in seats.values() if v >= 2)
    draws.append(shared)
draws.sort()

print(json.dumps({
    "source": "ESPN 300, class of 2026 (www.espn.com recruiting player rankings, read 2026-12-08); base rate: MaxPreps' "
              "2026 varsity football team list (17,228 team pages, 8-man and 6-man teams included)",
    "note": "Private means the school's name reads as private (see the script); it undercounts private schools with plain names.",
    "recruits": len(boys),
    "high_schools": len(schools),
    "schools_with_2_plus": len(multi),
    "recruits_at_schools_with_2_plus": sum(multi.values()),
    "most_at_one_school": [{"school": k[0], "state": k[1], "recruits": v} for k, v in schools.most_common(9)],
    "private_name_share": round(sum(map(private, boys)) / len(boys), 3),
    "private_name_share_top_100": round(sum(map(private, [b for b in boys if b["rank"] <= 100])) / 100, 3),
    "maxpreps_teams": len(teams),
    "maxpreps_private_name_share": round(sum(1 for t in teams if PRIVATE.search(t[1])) / len(teams), 3),
    "by_state_top_8": states.most_common(8),
    "random_in_state_schools_with_2_plus": {"mean": round(sum(draws) / len(draws), 1),
                                             "p95": draws[int(0.95 * len(draws))]},
}, indent=1))
