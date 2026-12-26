"""Where real award winners and season leaders were drafted, for how much a
man's college production counts on draft boards (`world/production.rs`,
`production_check`).

python3 -I scripts/production_draft.py DIR

DIR holds the wikitext of Wikipedia's award pages (`Fred_Biletnikoff_Award.txt`
and the rest) and of every draft's page 2005-2026 (`2017_NFL_draft.txt`). The
season leaders come from `college_players.json` (`leaders.by_season`) and the
Heisman's top ten from `award_votes.json`. Writes `production_draft.json`:
for each group the share taken in round 1, rounds 2-3, rounds 4-7 and not at
all, and every man with his season and pick, so any row can be checked.
"""

import json
import re
import statistics
import sys
import unicodedata
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
PAGES = Path(sys.argv[1])
FIRST, LAST = 2004, 2025

# The world gives these eight awards and the Heisman.
AWARDS = {
    "Davey O'Brien Award": "Davey_O'Brien_Award",
    "Doak Walker Award": "Doak_Walker_Award",
    "Biletnikoff Award": "Fred_Biletnikoff_Award",
    "John Mackey Award": "John_Mackey_Award",
    "Outland Trophy": "Outland_Trophy",
    "Butkus Award": "Butkus_Award",
    "Jim Thorpe Award": "Jim_Thorpe_Award",
    "Lou Groza Award": "Lou_Groza_Award",
}
LEADERS = {
    "passing yards": "passingYards",
    "passing touchdowns": "passingTouchdowns",
    "rushing yards": "rushingYards",
    "rushing touchdowns": "rushingTouchdowns",
    "receiving yards": "receivingYards",
    "receptions": "receptions",
    "interceptions": "def_int",
}
# Men the two sources call by different names.
ALIAS = {"cameronward": "camward", "manteo": "mantiteo", "joshallen": "joshhinesallen"}


def norm(name):
    name = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode().lower()
    name = re.sub(r"\(.*?\)", "", name)
    name = re.sub(r"\b(jr|sr|ii|iii|iv|v)\b\.?", "", name)
    return re.sub(r"[^a-z]", "", name)


def drafts():
    out = {}
    for year in range(FIRST + 1, LAST + 2):
        text = (PAGES / f"{year}_NFL_draft.txt").read_text()
        rows = {}
        for m in re.finditer(r"\{\{NFLDraft-row(.*?)\n", text):
            field = lambda k: (re.search(r"\|\s*" + k + r"\s*=\s*([^|}]*)", m.group(1)) or [None, ""])[1].strip()
            pick = re.sub(r"\D", "", field("picknum"))
            if pick:
                rows.setdefault(norm(field("first") + " " + field("last")), []).append(
                    (int(pick), field("collegelink") or field("college"))
                )
        assert len(rows) > 240, (year, len(rows))
        out[year] = rows
    return out


def winners(page):
    text = (PAGES / f"{page}.txt").read_text()
    text = re.sub(r"<ref[^>]*/>", "", text)
    text = re.sub(r"<ref.*?</ref>", "", text, flags=re.S)
    out = {}
    for row in re.split(r"\n\|-", text):
        m = re.match(r"[^\n]*\n[|!][^\n]*?\b(20[0-2]\d)\b", row)
        if not m or not FIRST <= int(m.group(1)) <= LAST or int(m.group(1)) in out:
            continue
        for p in re.finditer(r"\{\{\s*sortname\s*\|([^|}]*)\|([^|}]*)|\[\[([^\]|]*)(?:\|[^\]]*)?\]\]", row[m.end():], re.I):
            name = f"{p[1]} {p[2]}" if p[1] is not None else re.sub(r"\s*\(.*", "", p[3])
            if p[1] is None and re.search(r"football|season|team|award|trophy|university|file:|pandemic", p[3], re.I):
                if not re.search(r"\((american|gridiron|wide|line|run|quarter|defen|offen|corner|safety|kicker|tight)", p[3], re.I):
                    continue
            out[int(m.group(1))] = name.strip()
            break
    return out


DRAFTS = drafts()


def pick(name, season):
    """His draft and pick, in the five drafts after the season."""
    key = ALIAS.get(norm(name), norm(name))
    for year in range(season + 1, min(season + 6, LAST + 2)):
        if key in DRAFTS[year]:
            return year, DRAFTS[year][key][0][0]
    return None


def group(rows):
    """Shares by round of the men whose draft has come: a 2025 season's man
    not yet taken may still be in school."""
    men = []
    for season, name in sorted(rows):
        got = pick(name, season)
        if got is None and season == LAST:
            continue
        men.append([season, name, *(got or (None, None))])
    picks = [m[3] for m in men if m[3]]
    share = lambda f: round(100 * sum(1 for m in men if f(m[3])) / len(men), 1)
    return {
        "n": len(men),
        "round_1": share(lambda p: p and p <= 32),
        "rounds_2_3": share(lambda p: p and 33 <= p <= 100),
        "rounds_4_7": share(lambda p: p and p > 100),
        "undrafted": share(lambda p: p is None),
        "median_pick": statistics.median(picks) if picks else None,
        "men": men,
    }


groups = {award: group(winners(page).items()) for award, page in AWARDS.items()}
heisman = json.loads((HERE / "award_votes.json").read_text())["heisman"]
place = lambda a, b: [(int(y), v[k][0]) for y, v in heisman.items() for k in range(a, min(b, len(v)))]
groups["Heisman Trophy"] = group(place(0, 1))
groups["Heisman, second and third"] = group(place(1, 3))
groups["Heisman, fourth to tenth"] = group(place(3, 10))
leaders = json.loads((HERE / "college_players.json").read_text())["leaders"]["by_season"]
for name, key in LEADERS.items():
    rows = [(int(y), [m[0] for m in v.get(key, [])]) for y, v in leaders.items()]
    groups[f"{name}, first"] = group([(y, n) for y, v in rows for n in v[:1]])
    groups[f"{name}, second and third"] = group([(y, n) for y, v in rows for n in v[1:3]])

out = {
    "what": "Where award winners and FBS season leaders were drafted: percent taken in round 1 (picks 1-32), "
    "rounds 2-3 (33-100), rounds 4-7 and undrafted, with every man (season, name, draft, pick).",
    "seasons": [FIRST, LAST],
    "read": "2026-12-24",
    "sources": [
        "https://en.wikipedia.org/wiki/Fred_Biletnikoff_Award and the seven other award pages",
        "https://en.wikipedia.org/wiki/2025_NFL_draft and every draft page 2005-2026",
        "award_votes.json (Heisman), college_players.json (season leaders, ESPN)",
    ],
    "groups": groups,
}
text = json.dumps(out, ensure_ascii=False, indent=1)
# One man a line.
text = re.sub(r"\[\n\s+(\d{4}),\n\s+(\"[^\n]*\"),\n\s+(\S+),\n\s+(\S+)\n\s+\]", r"[\1, \2, \3, \4]", text)
(HERE / "production_draft.json").write_text(text + "\n")
for name, g in groups.items():
    print(f"{name:40} {g['n']:4} {g['round_1']:5} {g['rounds_2_3']:5} {g['rounds_4_7']:5} {g['undrafted']:5}  median {g['median_pick']}")
