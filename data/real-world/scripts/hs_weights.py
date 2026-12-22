#!/usr/bin/env python3
"""What high school football players weigh, by position (hs_weights.json).

Two reads, both of what a school or service lists (a listing runs a few
pounds over the scale), kept only as counts, means and spreads: no player's
name or line is written anywhere.
  1. MaxPreps varsity rosters: a seeded random sample of the site's 2026
     varsity football teams, each team's roster page (one request about
     every 4.5 seconds, generic user agent, every page cached so a rerun asks
     for nothing it already has, robots.txt followed).
  2. The ESPN 300, classes of 2023 to 2026 (www.espn.com).

Usage: python3 -I hs_weights.py <cache folder> <out.json>
"""
import collections, glob, hashlib, html, json, os, random, re, statistics as st, subprocess, sys, time

UA = "football-research-script/1.0"
SITEMAP = "https://www.maxpreps.com/Teams-Boys-Varsity-Football-Fall-2026-2027-1-Sitemap.xml"
ESPN = "https://www.espn.com/college-sports/football/recruiting/playerrankings/_/view/rn300/class/%d"
SEED, TEAMS, YEARS = 2212, 110, (2023, 2024, 2025, 2026)
SPOT = {"T": "OT", "LT": "OT", "RT": "OT", "OT": "OT", "OG": "IOL", "G": "IOL", "C": "IOL", "OL": "OL", "DT": "DT",
        "NT": "DT", "NG": "DT", "DE": "EDGE", "LB": "LB", "ILB": "LB", "MLB": "LB", "OLB": "LB", "CB": "CB", "S": "S",
        "FS": "S", "SS": "S", "WR": "WR", "RB": "RB", "HB": "RB", "TE": "TE", "QB": "QB"}


def get(cache, url, name):
    path = os.path.join(cache, name)
    if not os.path.exists(path):
        r = subprocess.run(["curl", "-sS", "-L", "--max-time", "60", "-A", UA, "-o", path, "-w", "%{http_code}", url],
                           capture_output=True, text=True)
        if r.stdout.strip() in ("401", "403"):
            os.path.exists(path) and os.remove(path)
            sys.exit("refused: " + url)
        time.sleep(4 + random.random())
    return open(path, errors="replace").read()


def cells(row):
    return [re.sub(r"<[^>]+>", "", c).strip() for c in re.findall(r"<td[^>]*>(.*?)</td>", row, re.S)]


def line(v):
    return {"n": len(v), "mean": round(st.mean(v), 1), "sd": round(st.pstdev(v), 1)}


def main():
    cache, out = sys.argv[1], sys.argv[2]
    teams = sorted(set(re.findall(r"<loc>(https://www\.maxpreps\.com/[a-z]{2}/[^/]+/[^/]+/football/)roster/</loc>",
                                  get(cache, SITEMAP, "s1"))))
    varsity, with_weights = collections.defaultdict(list), 0
    for t in random.Random(SEED).sample(teams, TEAMS):
        page = get(cache, t + "roster/", hashlib.sha1(t.encode()).hexdigest())
        found = 0
        for row in re.findall(r"<tr.*?</tr>", page[page.find("<tbody"):page.find("</tbody>")], re.S):
            td = cells(row)
            w = next((int(re.match(r"\d+", c)[0]) for c in td[4:] if re.fullmatch(r"\d{2,3}( ?lbs?\.?)?", c)), None)
            grade = next((c for c in td if c in ("Fr.", "So.", "Jr.", "Sr.")), None)
            spot = SPOT.get(td[3].split(",")[0].strip()) if len(td) > 3 else None
            if w is None or not 90 < w < 450:
                continue
            found += 1
            if spot and grade in ("Jr.", "Sr."):
                varsity[spot, grade].append(w)
        with_weights += found > 0
    top = collections.defaultdict(list)
    for y in YEARS:
        for row in re.findall(r'<tr class="(?:odd|even)[^"]*"[^>]*>(.*?)</tr>', get(cache, ESPN % y, "espn%d" % y), re.S):
            c = [x.strip() for x in html.unescape(re.sub(r"<[^>]+>", "|", row)).split("|") if x.strip()]
            i = next((i for i, x in enumerate(c) if re.fullmatch(r"\d'\s*\d+''", x)), None)
            pos = [x for x in c[2:i] if re.fullmatch(r"[A-Z\-]{1,6}", x)][:1] if i else []
            if pos and i + 1 < len(c) and c[i + 1].isdigit():
                top[pos[0]].append(int(c[i + 1]))
    order = ["QB", "RB", "WR", "TE", "OT", "IOL", "OL", "EDGE", "DT", "LB", "CB", "S"]
    json.dump({
        "source": "MaxPreps 2026 varsity football rosters (www.maxpreps.com) and the ESPN 300 (www.espn.com), read 2026-12-22",
        "note": "Listed weights in pounds, as schools and ESPN write them. A roster's first position counts; OL is a "
                "lineman listed with no spot. Spots as each source writes them for the ESPN 300.",
        "teams_sampled": TEAMS, "teams_with_weights": with_weights,
        "varsity": {p: {"juniors": line(varsity[p, "Jr."]), "seniors": line(varsity[p, "Sr."])}
                    for p in order if varsity[p, "Jr."] and varsity[p, "Sr."]},
        "espn_300_classes": list(YEARS),
        "espn_300": {p: line(v) for p, v in sorted(top.items()) if len(v) >= 5},
    }, open(out, "w"), indent=1)
    open(out, "a").write("\n")


main()
