"""Real high school kicking, returns and ball security from MaxPreps (the high
school scoring lane, engine gaps topic F).

The same polite read as `hs_games.py` (an honest user agent, one request at a
time about 4.5 seconds apart, every page cached so a rerun asks for nothing it
already has, robots.txt followed, no /scores/ or /contest/ pages, and the read
stops on any refusal or block page), over the same seeded sample of 2026
varsity teams: each played 11-player game's Stats tab, both teams' tables as
each school's statistician entered them. Run it with the cache directory
`hs_games.py` used and it reads nothing new.

What it keeps, from the tables a school filled in (a table counts only where
its count column is filled):
- Kickoffs: kicks, yards, touchbacks (the kicking team's table).
- Punts: punts, yards, inside the 20.
- Returns: kickoff and punt returns and their yards.
- PAT kicks and field goals made and tried, and the longest field goal.
- Offensive fumbles and the share of them lost (of the fumbles a school
  entered: a school that leaves out fumbles its offense kept reads high).
  No fumbles a team game: the table shows up mostly in games with one, so
  its average reads high; `hs_games.json`'s giveaways less the picks is the
  count to use.
- Touchdowns by kind (fumble and interception returns, punt and kickoff
  returns), from a team line whose own entries hold every touchdown its
  score needs (as `hs_games.py` keeps them), so a missing table reads as
  none only where the score says there were none.
- Blocked punts and kicks a team game, on the same whole lines where the
  school entered the defense's table (a floor: a school may leave the field
  empty).

Usage: python3 hs_special_teams.py CACHE_DIR SEED TEAMS > hs_special_teams.json
"""
import gzip, hashlib, json, os, random, re, subprocess, sys, time

UA = "AFM-data-research/1.0 (https://github.com/cnbville/AFM; football sim research)"
BASE = "https://www.maxpreps.com"
DELAY = 4.0
CACHE = sys.argv[1]
SEED, TEAMS = int(sys.argv[2]), int(sys.argv[3])
os.makedirs(CACHE, exist_ok=True)
_last = [0.0]
asked = [0]


class Blocked(Exception):
    pass


def fetch(url):
    path = os.path.join(CACHE, hashlib.sha1(url.encode()).hexdigest() + ".html.gz")
    if os.path.exists(path):
        with gzip.open(path, "rt", encoding="utf-8", errors="replace") as f:
            return f.read()
    tmp = os.path.join(CACHE, "download.tmp")
    for attempt in range(4):
        wait = _last[0] + DELAY + random.uniform(0, 1) - time.time()
        if wait > 0:
            time.sleep(wait)
        r = subprocess.run(["curl", "-sS", "-L", "--max-time", "60", "-A", UA, "-o", tmp, "-w", "%{http_code}", url],
                           capture_output=True, text=True)
        _last[0] = time.time()
        asked[0] += 1
        code = r.stdout.strip()
        if code == "200":
            body = open(tmp, encoding="utf-8", errors="replace").read()
            low = body[:20000].lower()
            if any(w in low for w in ("captcha", "access denied", "attention required", "are you a robot")):
                raise Blocked(url)
            with gzip.open(path, "wt", encoding="utf-8") as f:
                f.write(body)
            return body
        if code in ("401", "403"):
            raise Blocked(f"HTTP {code} at {url}")
        if code == "404":
            return ""
        time.sleep(10 * 2 ** attempt)
    raise RuntimeError(f"gave up on {url}")


def next_data(html):
    m = re.search(r'<script id="__NEXT_DATA__"[^>]*>(.*?)</script>', html, re.S)
    return json.loads(m.group(1))["props"]["pageProps"] if m else None


def schedule(html):
    pp = next_data(html)
    if not pp:
        return None
    d = (pp.get("teamContext") or {}).get("data") or {}
    games = []
    for c in pp.get("contests") or []:
        sides = [{"id": t[1], "score": t[6]} for t in c[0]]
        games.append({"id": c[1], "url": c[18], "kind": c[21], "sides": sides})
    return {"size": d.get("teamSize"), "games": games}


def rsc(html):
    parts = []
    for m in re.finditer(r"self\.__next_f\.push\((\[.*?\])\)</script>", html, re.S):
        try:
            a = json.loads(m.group(1))
        except ValueError:
            continue
        if len(a) > 1 and isinstance(a[1], str):
            parts.append(a[1])
    return "".join(parts)


def game_stats(html):
    s = rsc(html)
    i = s.find('"statsByTeamId":')
    if i < 0:
        return {}
    obj, _ = json.JSONDecoder().raw_decode(s, i + len('"statsByTeamId":'))
    out = {}
    for tid, t in (obj or {}).items():
        if not t:
            continue
        tables = {}
        for g in t.get("groups") or []:
            for sg in g.get("subgroups") or []:
                cols = (sg.get("stats") or {}).get("columns") or []
                tables[g["name"] + "/" + sg["name"]] = {c["name"]: c.get("overallValue") for c in cols if c.get("columnType") == 0}
        out[tid] = tables
    return out


def num(v):
    try:
        return float(v) if v not in (None, "") else None
    except ValueError:
        return None


pages = []
for i in range(1, 6):
    pages += re.findall(r"<loc>([^<]*)</loc>", fetch(f"{BASE}/Teams-Boys-Varsity-Football-Fall-2026-2027-{i}-Sitemap.xml"))
home = sorted(u for u in pages if re.fullmatch(r"https://www\.maxpreps\.com/[a-z]{2}/[^/]+/[^/]+/football/", u)
              and u.split("/")[3] != "ps")
sample = random.Random(SEED).sample(home, TEAMS)
games = {}
try:
    for t in sample:
        s = schedule(fetch(t + "schedule/") or "")
        if not s:
            continue
        for g in s["games"]:
            if g["kind"] != "Game" or len(g["sides"]) != 2 or any(x["score"] is None for x in g["sides"]) or not g["url"]:
                continue
            if g["id"] not in games:
                url = g["url"] + ("&" if "?" in g["url"] else "?") + "tab=Stats"
                g["stats"] = game_stats(fetch(url))
                g["size"] = s["size"]
                games[g["id"]] = g
except Blocked as e:
    print("stopped, refused:", e, file=sys.stderr)
print(f"pages asked for this run: {asked[0]}", file=sys.stderr)

sums = {}


def add(k, v, n=1.0):
    a = sums.setdefault(k, [0.0, 0.0])
    a[0] += v
    a[1] += n


TD_KINDS = ("FumbleReturnedTDNum", "IntReturnedTDNum", "PuntReturnedTDNum", "KickoffReturnedTDNum")
lines = 0
for g in games.values():
    if g["size"] != 11 or g["sides"][0]["score"] == g["sides"][1]["score"]:
        continue
    for side in g["sides"]:
        t = g["stats"].get(side["id"])
        if not t:
            continue
        G = lambda tab, k: num((t.get(tab) or {}).get(k))
        lines += 1
        ko = G("Special Teams/Kickoffs", "KickoffNum")
        if ko:
            kyd = G("Special Teams/Kickoffs", "KickoffYards")
            if kyd:
                add("kickoff_yards", kyd, ko)
            add("kickoff_touchbacks", G("Special Teams/Kickoffs", "KickoffTouchbacks") or 0.0, ko)
        pn = G("Special Teams/Punts", "PuntNum")
        if pn:
            pyd = G("Special Teams/Punts", "PuntYards")
            if pyd:
                add("punt_yards", pyd, pn)
            add("punt_inside_20", G("Special Teams/Punts", "PuntInside20") or 0.0, pn)
        for kind in ("Kickoff", "Punt"):
            n = G("Special Teams/Kickoff and Punt Returns", kind + "ReturnNum")
            y = G("Special Teams/Kickoff and Punt Returns", kind + "ReturnYards")
            if n and y is not None:
                add(kind.lower() + "_return_yards", y, n)
        pa = G("Scoring/PATs and Field Goals", "PATKickingAtt")
        if pa:
            add("pat_kick_made", G("Scoring/PATs and Field Goals", "PATKickingMade") or 0.0, pa)
        fa = G("Scoring/PATs and Field Goals", "FGAttempted")
        if fa:
            add("field_goals_made", G("Scoring/PATs and Field Goals", "FGMade") or 0.0, fa)
        fl = G("Scoring/PATs and Field Goals", "FGLong")
        if fl:
            add("longest_field_goal", fl)
        of = G("Offense/Offensive Fumbles and Pancake Blocks", "OffensiveFumbles")
        ol = G("Offense/Offensive Fumbles and Pancake Blocks", "OffensiveFumblesLost")
        if of:
            add("fumbles_lost_share", ol or 0.0, of)
        # Whole lines: every touchdown the score needs is in the team's own
        # entries (as hs_games.py), so the kinds read true even when zero.
        td = sum(G("Scoring/Touchdowns", k) or 0 for k in ("RushingTDNum", "ReceivingTDNum") + TD_KINDS)
        fg = G("Scoring/PATs and Field Goals", "FGMade") or 0
        sf = G("Scoring/Points", "Safeties") or 0
        base = 6 * td + 3 * fg + 2 * sf
        runs = (G("Offense/Rushing", "RushingNum") or 0) + (G("Offense/Passing", "PassingAtt") or 0)
        if runs >= 15 and base <= side["score"] <= base + 2 * td + 2:
            add("whole_lines", 1.0, 0.0)
            for k in TD_KINDS:
                add(k, G("Scoring/Touchdowns", k) or 0.0)
            if t.get("Defense/Defensive Statistics"):
                add("blocked_punts", G("Defense/Defensive Statistics", "BlockedPunts") or 0.0)
                add("blocked_field_goals", G("Defense/Defensive Statistics", "BlockedFG") or 0.0)


def ratio(k, nd=3):
    a = sums.get(k)
    return round(a[0] / a[1], nd) if a and a[1] else None


def count(k):
    a = sums.get(k)
    return int(a[1]) if a else 0


whole = sums.get("whole_lines", [0, 0])[0]
out = {
    "source": "MaxPreps (www.maxpreps.com), the 2026 season, read 2026-12-09: the same seeded random sample as hs_games.json "
              "(seed %d, %d teams), each played 11-player game's Stats tab (both teams' tables as each school's statistician "
              "entered them)" % (SEED, TEAMS),
    "note": "A rate counts only the tables a school filled in (n is the kicks, returns, tries or fumbles behind it). "
            "Kickoff yards are the statistician's (to where the ball was fielded or downed). Touchdown kinds count only "
            "team lines whose own entries hold every touchdown the score needs, and blocked kicks only those of them with the "
            "defense's table (a floor; MaxPreps' blocked field goals may hold blocked PATs too). The share of fumbles lost is of the "
            "fumbles a school entered (high if it leaves out the ones its offense kept).",
    "eleven_player_team_lines": lines,
    "kickoff_average": {"yards": ratio("kickoff_yards", 1), "kicks": count("kickoff_yards")},
    "kickoff_touchback_share": {"share": ratio("kickoff_touchbacks"), "kicks": count("kickoff_touchbacks")},
    "punt_average": {"yards": ratio("punt_yards", 1), "punts": count("punt_yards")},
    "punt_inside_20_share": {"share": ratio("punt_inside_20"), "punts": count("punt_inside_20")},
    "kickoff_return_average": {"yards": ratio("kickoff_return_yards", 1), "returns": count("kickoff_return_yards")},
    "punt_return_average": {"yards": ratio("punt_return_yards", 1), "returns": count("punt_return_yards")},
    "pat_kick_share_made": {"share": ratio("pat_kick_made"), "tries": count("pat_kick_made")},
    "field_goal_share_made": {"share": ratio("field_goals_made"), "tries": count("field_goals_made")},
    "longest_field_goal_average": {"yards": ratio("longest_field_goal", 1), "team_games": count("longest_field_goal")},
    "fumbles_lost_share": {"share": ratio("fumbles_lost_share"), "fumbles": count("fumbles_lost_share")},
    "whole_team_lines": int(whole),
    "a_whole_team_game": {k: round(sums.get(k, [0, 0])[0] / whole, 3) if whole else None for k in TD_KINDS},
    "blocked_a_team_game": {"punts": ratio("blocked_punts"), "field_goals": ratio("blocked_field_goals"),
                            "team_games": count("blocked_punts")},
}
print(json.dumps(out, indent=1))
