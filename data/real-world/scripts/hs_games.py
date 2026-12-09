"""Real high school games from MaxPreps: what winners and losers do in a game
(engine gaps topic F, item 9).

One polite read of www.maxpreps.com (2026-12-08): an honest user agent, one
request at a time about 4.5 seconds apart, every page kept in a cache so a
rerun asks for nothing it already has, robots.txt followed (no /scores/ or
/contest/ pages), and the read stops on any refusal or block page.

What it reads:
1. The site's own list of 2026 varsity football teams (the five
   Teams-Boys-Varsity-Football-Fall-2026-2027 sitemaps, 17,228 team pages).
2. A seeded random sample of those teams: each one's schedule page (its games
   and scores, its team size, its season's points for and against) and its
   varsity roster page (how many players it lists).
3. Each played game's Stats tab, which carries both teams' totals as each
   school's own statistician entered them (MaxPreps keeps no drives, first
   downs or penalties).

A team's line counts only when its own entries hold every touchdown its score
needs (kicks and conversions may be missing) and at least 15 plays: a school
that typed in only some players would otherwise read short. Giveaways are read
from the other team's defensive entries (picks and fumble recoveries), since
lost fumbles are rarely typed in on offense; a sack is a run in high school
books, so plays are runs plus passes.

Usage: python3 hs_games.py CACHE_DIR SEED TEAMS > hs_games.json
Writes CACHE_DIR/hs_games_rows.csv too: one row per team line (no names).
"""
import csv, gzip, hashlib, json, math, os, random, re, statistics as st, subprocess, sys, time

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
    tc = pp.get("teamContext") or {}
    d = tc.get("data") or {}
    ov = ((tc.get("standingsData") or {}).get("overallStanding")) or {}
    games = []
    for c in pp.get("contests") or []:
        # Positional rows: c[0] the two sides, c[1] the game, c[11] its date,
        # c[18] its page, c[21] its kind, c[29] the site's one-line account.
        sides = [{"id": t[1], "result": t[5], "score": t[6]} for t in c[0]]
        games.append({"id": c[1], "date": c[11], "url": c[18], "kind": c[21], "desc": c[29] or "", "sides": sides})
    return {"school": d.get("teamId"), "state": d.get("stateCode"), "size": d.get("teamSize"),
            "points": ov.get("points"), "against": ov.get("pointsAgainst"), "record": ov.get("overallWinLossTies"),
            "games": games}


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
    """Each side's totals by table: {team id: {'Offense/Passing': {column: value}}}."""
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


def line(tables):
    """One team's game from its own entries, or None."""
    if not tables:
        return None
    g = lambda t, k: num((tables.get(t) or {}).get(k))
    ra, pa = g("Offense/Rushing", "RushingNum"), g("Offense/Passing", "PassingAtt")
    if not (ra or pa):
        return None
    td = sum(g("Scoring/Touchdowns", k) or 0 for k in ("RushingTDNum", "ReceivingTDNum", "FumbleReturnedTDNum",
                                                         "IntReturnedTDNum", "PuntReturnedTDNum", "KickoffReturnedTDNum"))
    if td == 0:
        td = (g("Offense/Rushing", "RushingTDNum") or 0) + (g("Offense/Passing", "PassingTD") or 0)
    kicks_kept = any(g(t, k) is not None for t, k in (("Special Teams/Kickoffs", "KickoffNum"), ("Special Teams/Punts", "PuntNum"),
                                                       ("Special Teams/Kickoff and Punt Returns", "KickoffReturnNum"),
                                                       ("Special Teams/Kickoff and Punt Returns", "PuntReturnNum")))
    return {"runs": ra or 0, "run_yards": g("Offense/Rushing", "RushingYards") or 0,
            "passes": pa or 0, "completions": g("Offense/Passing", "PassingComp") or 0,
            "pass_yards": g("Offense/Passing", "PassingYards") or 0, "picks_thrown": g("Offense/Passing", "PassingInt") or 0,
            "td": td, "off_td": (g("Scoring/Touchdowns", "RushingTDNum") or g("Offense/Rushing", "RushingTDNum") or 0)
            + (g("Scoring/Touchdowns", "ReceivingTDNum") or g("Offense/Passing", "PassingTD") or 0),
            "fg_made": g("Scoring/PATs and Field Goals", "FGMade") or 0,
            "fg_tries": g("Scoring/PATs and Field Goals", "FGAttempted") or 0,
            "safeties": g("Scoring/Points", "Safeties") or 0,
            "punts": (g("Special Teams/Punts", "PuntNum") or 0) if kicks_kept else None,
            "def_picks": g("Defense/Defensive Statistics", "INTs") or 0,
            "def_recoveries": g("Defense/Defensive Statistics", "FumbleRecoveries") or 0,
            "def_sacks": g("Defense/Sacks", "Sacks") or 0}


def whole(l, score):
    """Its entries hold every touchdown its score needs, and a game's plays."""
    if l is None or l["runs"] + l["passes"] < 15:
        return False
    base = 6 * l["td"] + 3 * l["fg_made"] + 2 * l["safeties"]
    return base <= score <= base + 2 * l["td"] + 2


def mean(xs):
    xs = [x for x in xs if x is not None]
    return round(sum(xs) / len(xs), 2) if xs else None


def share(xs, f):
    return round(sum(1 for x in xs if f(x)) / len(xs), 3) if xs else None


# 1. The sample.
pages = []
for i in range(1, 6):
    pages += re.findall(r"<loc>([^<]*)</loc>", fetch(f"{BASE}/Teams-Boys-Varsity-Football-Fall-2026-2027-{i}-Sitemap.xml"))
home = sorted(u for u in pages if re.fullmatch(r"https://www\.maxpreps\.com/[a-z]{2}/[^/]+/[^/]+/football/", u)
              and u.split("/")[3] != "ps")
sample = random.Random(SEED).sample(home, TEAMS)

# 2. Schedules, rosters and each played game's Stats tab.
teams, games = [], {}
try:
    for t in sample:
        s = schedule(fetch(t + "schedule/") or "")
        if not s:
            continue
        roster = next_data(fetch(t + "roster/") or "") or {}
        s["roster"] = (roster.get("countData") or {}).get("athleteCount")
        teams.append(s)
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

# 3. Scores of every played game, by team size.
scores = {}
for size in sorted({g["size"] for g in games.values() if g["size"]}):
    gs = [g for g in games.values() if g["size"] == size]
    dec = [g for g in gs if g["sides"][0]["score"] != g["sides"][1]["score"]]
    w = [max(x["score"] for x in g["sides"]) for g in dec]
    l = [min(x["score"] for x in g["sides"]) for g in dec]
    m = [a - b for a, b in zip(w, l)]
    playoff = [g for g in dec if "playoff" in g["desc"].lower()]
    scores[f"{size}_man"] = {
        "games": len(gs), "ties": len(gs) - len(dec), "playoff_games": len(playoff),
        "winner_points": mean(w), "loser_points": mean(l), "points_per_team_game": mean(w + l),
        "margin_mean": mean(m), "margin_median": st.median(m) if m else None,
        "decided_by_8_or_less": share(m, lambda x: x <= 8), "decided_by_28_plus": share(m, lambda x: x >= 28),
        "decided_by_35_plus": share(m, lambda x: x >= 35), "loser_shut_out": share(l, lambda x: x == 0),
        "winner_points_sd": round(st.pstdev(w), 1) if len(w) > 1 else None,
        "loser_points_sd": round(st.pstdev(l), 1) if len(l) > 1 else None}

# 4. Team lines, 11-man games only.
rows = []
for g in games.values():
    if g["size"] != 11 or g["sides"][0]["score"] == g["sides"][1]["score"]:
        continue
    a, b = g["sides"]
    la, lb = line(g["stats"].get(a["id"])), line(g["stats"].get(b["id"]))
    wa, wb = whole(la, a["score"]), whole(lb, b["score"])
    for me, my, ok, them, their, their_ok in ((a, la, wa, b, lb, wb), (b, lb, wb, a, la, wa)):
        if not ok:
            continue
        r = dict(my)
        r.update({"game": g["id"], "date": g["date"][:10], "kind": "playoff" if "playoff" in g["desc"].lower() else "regular",
                  "won": int(me["score"] > them["score"]), "points": me["score"], "points_against": them["score"],
                  "margin": abs(me["score"] - them["score"]), "both_kept": int(their_ok),
                  "plays": my["runs"] + my["passes"], "yards": my["run_yards"] + my["pass_yards"],
                  "giveaways": their["def_picks"] + their["def_recoveries"] if their_ok else None,
                  "sacked": their["def_sacks"] if their_ok else None})
        rows.append(r)
cols = ["game", "date", "kind", "won", "points", "points_against", "margin", "both_kept", "plays", "runs", "run_yards",
        "passes", "completions", "pass_yards", "yards", "picks_thrown", "giveaways", "sacked", "punts", "td", "off_td",
        "fg_tries", "fg_made", "safeties"]
with open(os.path.join(CACHE, "hs_games_rows.csv"), "w", newline="") as f:
    w = csv.DictWriter(f, fieldnames=cols, extrasaction="ignore")
    w.writeheader()
    w.writerows(rows)


def side(rs):
    if not rs:
        return None
    tot = lambda k: sum(r[k] for r in rs)
    plays = tot("plays")
    ends = [r for r in rs if r["punts"] is not None and r["giveaways"] is not None]
    return {"team_games": len(rs), "points": mean([r["points"] for r in rs]), "plays": mean([r["plays"] for r in rs]),
            "runs": mean([r["runs"] for r in rs]), "passes": mean([r["passes"] for r in rs]),
            "pass_share": round(tot("passes") / plays, 3), "yards": mean([r["yards"] for r in rs]),
            "run_yards": mean([r["run_yards"] for r in rs]), "pass_yards": mean([r["pass_yards"] for r in rs]),
            "yards_a_play": round(tot("yards") / plays, 2), "yards_a_carry": round(tot("run_yards") / tot("runs"), 2),
            "yards_a_pass": round(tot("pass_yards") / tot("passes"), 2),
            "completion": round(tot("completions") / tot("passes"), 3), "points_a_play": round(tot("points") / plays, 3),
            "touchdowns": mean([r["td"] for r in rs]), "field_goal_tries": mean([r["fg_tries"] for r in rs]),
            "giveaways": mean([r["giveaways"] for r in rs]), "picks_thrown": mean([r["picks_thrown"] for r in rs]),
            "pick_rate": round(tot("picks_thrown") / tot("passes"), 3), "sacked": mean([r["sacked"] for r in rs]),
            "punts": mean([r["punts"] for r in rs]),
            "drive_ends_counted": mean([r["off_td"] + r["fg_tries"] + r["punts"] + r["giveaways"] for r in ends]),
            "drive_ends_team_games": len(ends)}


def split(rs):
    return {"winners": side([r for r in rs if r["won"]]), "losers": side([r for r in rs if not r["won"]])}


paired = [r for r in rows if r["both_kept"]]
lines = {"paired_games": split(paired), "every_whole_line": split(rows),
         "by_margin": {"8_or_less": split([r for r in paired if r["margin"] <= 8]),
                       "9_to_27": split([r for r in paired if 9 <= r["margin"] <= 27]),
                       "28_plus": split([r for r in paired if r["margin"] >= 28])},
         "regular_season": split([r for r in paired if r["kind"] == "regular"]),
         "playoffs": split([r for r in paired if r["kind"] == "playoff"])}

# 5. How far apart the sampled teams stand over their seasons, and their rosters.
eleven = [t for t in teams if t["size"] == 11]
season = []
for t in eleven:
    ms = []
    for g in t["games"]:
        if g["kind"] != "Game" or len(g["sides"]) != 2 or any(x["score"] is None for x in g["sides"]):
            continue
        mine = [x for x in g["sides"] if x["id"] == t["school"]]
        other = [x for x in g["sides"] if x["id"] != t["school"]]
        if mine and other:
            ms.append(mine[0]["score"] - other[0]["score"])
    if len(ms) >= 5:
        season.append({"margin": sum(ms) / len(ms), "var": st.pvariance(ms), "n": len(ms), "roster": t["roster"]})
spread = None
if len(season) > 2:
    sd_seen = st.pstdev([s["margin"] for s in season])
    luck = sum(s["var"] / s["n"] for s in season) / len(season)
    with_roster = [s for s in season if s["roster"]]
    r = None
    if len(with_roster) > 2:
        xs, ys = [s["roster"] for s in with_roster], [s["margin"] for s in with_roster]
        mx, my_ = sum(xs) / len(xs), sum(ys) / len(ys)
        sxy = sum((x - mx) * (y - my_) for x, y in zip(xs, ys))
        r = round(sxy / math.sqrt(sum((x - mx) ** 2 for x in xs) * sum((y - my_) ** 2 for y in ys)), 2)
    rosters = sorted(s["roster"] for s in with_roster)
    q = lambda p: rosters[min(len(rosters) - 1, int(p * len(rosters)))]
    spread = {"teams": len(season), "season_margin_sd": round(sd_seen, 1),
              "season_margin_sd_without_game_luck": round(math.sqrt(max(0.0, sd_seen ** 2 - luck)), 1),
              "varsity_roster_teams": len(rosters), "varsity_roster_p10": q(0.1), "varsity_roster_median": q(0.5),
              "varsity_roster_p90": q(0.9), "roster_with_season_margin_r": r}

sizes = {}
for t in teams:
    sizes[str(t["size"])] = sizes.get(str(t["size"]), 0) + 1

print(json.dumps({
    "source": "MaxPreps (www.maxpreps.com), the 2026 season, read 2026-12-08: a seeded random sample of the site's "
              "2026 varsity football teams (seed %d, %d teams), each team's schedule and roster pages and every played "
              "game's Stats tab (both teams' totals as each school's statistician entered them)" % (SEED, TEAMS),
    "note": "Scores cover every played game of the sampled teams. Team lines count only a team whose own entries hold every "
            "touchdown its score needs; 'paired_games' are games where both teams' lines count. Giveaways and sacks are read "
            "from the other side's defence. MaxPreps keeps no drives: 'drive_ends_counted' is touchdowns, field goal tries, "
            "punts and giveaways, a floor that leaves out turnovers on downs and the ends of halves. Schools that keep stats "
            "lean to bigger programs, so the lines' sample is compared with all games' scores.",
    "teams_by_size": sizes,
    "scores": scores,
    "team_lines_11_man": lines,
    "season_spread_11_man": spread,
}, indent=1))
