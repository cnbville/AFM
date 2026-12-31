"""How often high school passers are really sacked (MaxPreps, 2026 season).

`hs_games.json` says 1.08 a team game. That is what the other school's
statistician typed in, and a school that kept no defense leaves the box empty,
which was read as no sacks. This reads the same seeded sample of teams
(`hs_games.py`, seed 9) and keeps, beside each offense, how much of the
opponent's defense was typed in at all.

    python3 -I hs_sacks.py read <cache folder> [teams]
    python3 -I hs_sacks.py sum  <cache folder> <out.json>

`read` asks for one page about every 4.5 seconds, keeps every page and stops at
the first refusal. On 2026-12-31 the site refused (HTTP 403) after 270 pages,
so the counts rest on 193 of the sample's games, 168 of them with stats. Don't
run it again to get the rest. `sum` works on what is kept.
"""
import gzip
import hashlib
import json
import os
import random
import re
import statistics as st
import subprocess
import sys
import time

UA = "football-stats-research/1.0"
BASE = "https://www.maxpreps.com"
DELAY = 4.0
CACHE = sys.argv[2]
SEED = 9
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


def after(s, key):
    """The JSON value written after a key in a page's data, or None."""
    i = s.find(f'"{key}":')
    if i < 0:
        return None
    try:
        return json.JSONDecoder().raw_decode(s, i + len(key) + 3)[0]
    except ValueError:
        return None


def schedule(html):
    """A team's games: the site's newer page keeps them in its streamed data."""
    s = rsc(html)
    games = []
    for c in after(s, "contests") or []:
        # Positional rows: c[0] the two sides, c[1] the game, c[18] its page,
        # c[21] its kind.
        sides = [{"id": t[1], "score": t[6]} for t in c[0]]
        games.append({"id": c[1], "url": c[18], "kind": c[21], "sides": sides})
    return {"size": after(s, "teamSize"), "games": games}


def read(teams):
    os.makedirs(CACHE, exist_ok=True)
    pages = []
    for i in range(1, 6):
        pages += re.findall(r"<loc>([^<]*)</loc>", fetch(f"{BASE}/Teams-Boys-Varsity-Football-Fall-2026-2027-{i}-Sitemap.xml"))
    home = sorted(u for u in pages if re.fullmatch(r"https://www\.maxpreps\.com/[a-z]{2}/[^/]+/[^/]+/football/", u)
                  and u.split("/")[3] != "ps")
    sample = random.Random(SEED).sample(home, teams)

    games = {}
    try:
        for t in sample:
            s = schedule(fetch(t + "schedule/") or "")
            for g in s["games"]:
                if s["size"] != 11 or g["kind"] != "Game" or len(g["sides"]) != 2 or not g["url"] or g["id"] in games:
                    continue
                if any(x["score"] is None for x in g["sides"]):
                    continue
                url = g["url"] + ("&" if "?" in g["url"] else "?") + "tab=Stats"
                g["stats"] = game_stats(fetch(url))
                games[g["id"]] = g
    except Blocked as e:
        print("stopped, refused:", e, file=sys.stderr)
    print(f"pages asked for this run: {asked[0]}", file=sys.stderr)
    with open(os.path.join(CACHE, "sack_games.json"), "w") as f:
        json.dump(list(games.values()), f)


def lines():
    """One row an offense: its passes and runs, and what the defense opposite
    typed in (None where the school left the box empty)."""
    def n(t, table, col):
        try:
            return float((t.get(table) or {}).get(col))
        except (TypeError, ValueError):
            return None

    rows = []
    for g in json.load(open(os.path.join(CACHE, "sack_games.json"))):
        a, b = g["sides"]
        for me, op in ((a, b), (b, a)):
            o, d = (g["stats"] or {}).get(me["id"]), (g["stats"] or {}).get(op["id"])
            if not o or not d:
                continue
            passes = n(o, "Offense/Passing", "PassingAtt") or 0
            runs = n(o, "Offense/Rushing", "RushingNum") or 0
            # An offense with fewer plays than this wasn't kept.
            if passes + runs < 15:
                continue
            rows.append({
                "won": me["score"] > op["score"], "passes": passes, "plays": passes + runs,
                "sacks": n(d, "Defense/Sacks", "Sacks") or 0, "tackles": n(d, "Defense/Tackles", "TotalTackles") or 0,
                "losses": n(d, "Defense/Tackles", "TacklesForLoss") or 0,
                "to_tackle": runs + (n(o, "Offense/Passing", "PassingComp") or 0),
            })
    return rows


def group(rows):
    m = lambda k, r=rows: st.mean(x[k] for x in r)
    rng, many = random.Random(1), []
    for _ in range(2000):
        x = [rng.choice(rows) for _ in rows]
        many.append((m("sacks", x), m("sacks", x) / (m("sacks", x) + m("passes", x))))
    span = lambda i: [round(sorted(b[i] for b in many)[k], 3) for k in (50, -50)]
    return {
        "team_games": len(rows), "sacked": round(m("sacks"), 2), "sacked_95": span(0),
        "sack_rate": round(m("sacks") / (m("sacks") + m("passes")), 3), "sack_rate_95": span(1),
        "passes": round(m("passes"), 1), "plays": round(m("plays"), 1),
        "no_sack": round(st.mean(x["sacks"] == 0 for x in rows), 2),
    }


def summary(out):
    rows = lines()
    kept = [r for r in rows if r["tackles"] >= 0.7 * r["to_tackle"]]
    full = [r for r in rows if r["tackles"] >= 0.9 * r["to_tackle"] and r["losses"]]
    d = {
        "source": "MaxPreps game stats, 11-man varsity, 2026 season (scripts/hs_sacks.py), read 2026-12-31",
        "note": "Times sacked a team game, by how much of the opponent's defense its school typed in. A sack is on "
                "the defense's sheet only, and an empty box is no count. The real number is the lines where the "
                "defense was kept: hs_games.json's 1.08 reads empty boxes as zero.",
        "every_line": group(rows),
        "defense_left_empty": group([r for r in rows if not r["tackles"]]),
        "tackles_on_7_plays_in_10": group(kept),
        "tackles_on_9_plays_in_10_and_losses_kept": group(full),
        "winners": group([r for r in full if r["won"]]),
        "losers": group([r for r in full if not r["won"]]),
    }
    with open(out, "w") as f:
        json.dump(d, f, indent=1)
        f.write("\n")


if sys.argv[1] == "read":
    read(int(sys.argv[3]) if len(sys.argv) > 3 else 68)
else:
    summary(sys.argv[3])
