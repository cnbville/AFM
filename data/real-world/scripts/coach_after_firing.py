"""What a fired head coach does next: every FBS head coach forced out in the
2010-2023 seasons (`coach_firings.json`) and every NFL one let go after the
2008-2023 seasons, read from the coaching jobs in his Wikipedia infobox. How
many seasons he sat out, and the first job he took: head coach, coordinator,
position coach, off the field (analyst, quality control, consultant, adviser)
and at which level. Television isn't in an infobox, so a man on the air reads
as sitting out; his article's text says whether he was (`television`, a strict
read that misses a few, so a floor).

PAGES_JSON maps each coach's name to his page's wikitext
(`https://en.wikipedia.org/wiki/Special:Export`, POST `pages` with 40 names a
request and `curonly=1`; redirects and "(American football)" pages followed).
GAMES_CSV is nflverse's `nfldata/data/games.csv`, whose head coaches by game
give the NFL's stints; interims and the men who left on their own (`LEFT`) are
taken out by hand.

Usage: python3 -I coach_after_firing.py PAGES_JSON GAMES_CSV FIRINGS_JSON OUT_JSON
"""

import collections
import csv
import json
import re
import sys

POWER = [
    "alabama", "arkansas", "auburn", "florida", "georgia", "kentucky", "lsu", "mississippi state", "missouri",
    "ole miss", "south carolina", "tennessee", "texas a m", "vanderbilt", "arizona", "arizona state", "california",
    "colorado", "oregon", "oregon state", "stanford", "ucla", "usc", "utah", "washington", "washington state",
    "baylor", "iowa state", "kansas", "kansas state", "oklahoma", "oklahoma state", "tcu", "texas", "texas tech",
    "west virginia", "illinois", "indiana", "iowa", "maryland", "michigan", "michigan state", "minnesota",
    "nebraska", "northwestern", "ohio state", "penn state", "purdue", "rutgers", "wisconsin", "boston college",
    "clemson", "duke", "florida state", "georgia tech", "louisville", "miami", "nc state", "north carolina",
    "notre dame", "pittsburgh", "syracuse", "virginia", "virginia tech", "wake forest",
]
NFL = re.compile("Cardinals|Falcons|Ravens|Bills|Panthers|Bears|Bengals|Browns|Cowboys|Broncos|Lions|Packers|Texans|Colts|"
                 "Jaguars|Chiefs|Raiders|Chargers|Rams|Dolphins|Vikings|Patriots|Saints|Giants|Jets|Eagles|Steelers|"
                 "49ers|Seahawks|Buccaneers|Titans|Redskins|Commanders|Washington Football Team")
MOVED = {"OAK": "LV", "SD": "LAC", "STL": "LA"}
# Interims, and men who retired, resigned or were traded: (last season, coach).
INTERIM = {"Jim Haslett", "Perry Fewell", "Eric Studesville", "Mel Tucker", "Aaron Kromer", "Joe Vitt",
           "Gregg Williams", "Bill Callahan", "Darrell Bevell", "Rich Bisaccia", "Jay Rosburg", "Jeff Saturday"}
LEFT = {(2008, "Tony Dungy"), (2008, "Mike Holmgren"), (2011, "Todd Bowles"), (2013, "Wade Phillips"),
        (2014, "Tony Sparano"), (2014, "Doug Marrone"), (2015, "Pat Shurmur"), (2016, "Anthony Lynn"),
        (2016, "Gary Kubiak"), (2017, "Steve Spagnuolo"), (2017, "Bruce Arians"), (2018, "Joe Philbin"),
        (2020, "Romeo Crennel"), (2021, "Bruce Arians"), (2021, "Sean Payton"), (2021, "Jon Gruden"),
        (2022, "Steve Wilks")}


def shown(s):
    s = re.sub(r"<ref[^>]*/>|<ref.*?</ref>|<!--.*?-->", "", s, flags=re.S)
    s = re.sub(r"\{\{NFL ?Year\|(\d+)\|?(\d*)[^}]*\}\}", lambda m: m[1] + ("–" + m[2] if m[2] else ""), s, flags=re.I)
    s = re.sub(r"\{\{(?:nfly|cfby?|cfb link)\|(\d+)[^}]*\}\}", r"\1", s, flags=re.I)
    s = re.sub(r"\[\[(?:[^|\]]*\|)?([^\]]*)\]\]", r"\1", s)
    return re.sub(r"<br[^>]*>", " ", s)


def years(when):
    y = [int(x) for x in re.findall(r"(?:19|20)\d\d", when)]
    if not y:
        return None
    return y[0], y[-1] if len(y) > 1 else 2026 if re.search(r"present|[–-]\s*\)?\s*$", when) else y[0]


def jobs(text):
    """The infobox's coaching jobs: (first year, last year, as shown)."""
    found = collections.defaultdict(dict)
    for m in re.finditer(r"\|\s*coach_?(years?|team)_?(\d+)\s*=\s*(.*?)(?=\n\s*\||\n\}\})", text, flags=re.S):
        found[int(m[2])][m[1][0]] = m[3]
    out = []
    for _, d in sorted(found.items()):
        y = years(shown(d.get("y", "")))
        if y:
            out.append((*y, shown(d.get("t", "")).strip()))
    if out:
        return out
    m = re.search(r"\|\s*(?:past_?coaching|pastcoaching)\s*=(.*?)(?=\n\s*\|\s*\w+\s*=|\n\}\})", text, flags=re.S)
    # A club with several posts lists them under it (`{{ubl|...`): one entry.
    listed = re.sub(r"\{\{(?:ubl|unbulleted list|plainlist)\s*\|?", " ", shown(m[1]) if m else "", flags=re.I)
    team = ""
    for line in re.split(r"\n\s*\*+", listed):
        p = re.search(r"\(([^()]*(?:19|20)\d\d[^()]*)\)", line)
        if not p:
            continue
        before, role = line[: p.start()].strip(), re.sub(r"[|}*]", " ", line[p.end():]).strip()
        if role:
            team = before
        elif re.search(r"coach|coordinator|assistant|analyst|consult|advis", before, flags=re.I) and team:
            before, role = team, before
            # The club's own line held only the years: this post says it.
            if out and out[-1][2] == f"{team} ()":
                out.pop()
        else:
            team = before
        out.append((*years(p[1]), f"{before} ({role})"))
    return out


def kind(job):
    """What a job is: off the field, head coach, coordinator or position."""
    m = re.search(r"\(([^()]*)\)?\s*$", job)
    role = (m[1] if m else "").lower()
    if role in ("fl", "oh"):
        role = ""
    if re.search(r"analyst|\bo\.?a\b|\bd\.?a\b|d?qc\b|quality|consult|advis|special ass|assistant to|\bga\b|adv\."
                 r"|senior (off|def|foot|ass)|senior.*assistant$|personnel|offensive assistant", role):
        if not re.search(r"coordinator|& .*coach", role):
            return "off the field"
    if not role or re.search(r"^(interim )?head coach|^hc\b", role):
        return "head coach"
    if re.search(r"\bco-?[od]c\b|\b[od]c\b|\bstc\b|coordinator", role):
        return "coordinator"
    return "position coach"


def level(job):
    if NFL.search(job) and "Louisville" not in job:
        return "NFL"
    return "high school" if re.search(r"\bHS\b|Academy|High|Delhi|UMS", job) else "college or other"


def name(cell):
    m = re.search(r"sortname\|([^|]*)\|([^|}]*)", cell)
    return f"{m[1]} {m[2]}" if m else cell.split("| ")[-1]


def born(text):
    m = re.search(r"birth[ _-]?date[^{\n]*\{\{[^}]*?(\d{4})\|\d+\|\d+", text, flags=re.I)
    m = m or re.search(r"birth[^\n]*?(19\d\d)", text, flags=re.I)
    return int(m[1]) if m else None


# A sentence that puts him on the air: the work, and who for.
AIR = re.compile(r"\b(color|studio|television|tv|radio|broadcast\w*|commentat\w*|game|college football|football|nfl)\b"
                 r"[^.]{0,40}\b(analyst|commentator|broadcaster|announcer)\b|\bbroadcast(er|ing)\b", re.I)
NETWORK = re.compile(r"ESPN|Fox Sports|\bFox\b|CBS|NBC|\bABC\b|NFL Network|SEC Network|Big Ten Network|ACC Network|"
                     r"Pac-12 Network|Longhorn Network|Sirius|Westwood One|\bradio\b|television|Stadium")


def on_air(text, season):
    """Whether his article has him on television or radio after `season`."""
    body = re.sub(r"<ref[^>]*?/>|<ref.*?</ref>|\{\{[^{}]*\}\}", " ", text, flags=re.S)
    last = []
    for x in re.split(r"(?<=[.!?])\s+|\n", body):
        # A sentence without a year is in the last one named.
        last = years = [int(y) for y in re.findall(r"\b(?:19|20)\d\d\b", x)] or last[-1:]
        if AIR.search(x) and NETWORK.search(x) and years and season <= max(years) and min(years) <= season + 4:
            return True
    return False


def read(pages, men):
    rows = []
    for season, team, who in men:
        text = pages.get(who)
        if not text:
            continue
        later = sorted((j for j in jobs(text) if j[0] > season), key=lambda j: j[0])
        b = born(text)
        row = {"season": season, "team": team, "coach": who, "age": season - b if b else None, "out": None, "next": None}
        if later:
            row.update(out=later[0][0] - season - 1, next=re.sub(r"[{}*|]", "", later[0][2]).strip(),
                       kind=kind(later[0][2]), level=level(later[0][2]))
        if row["out"] != 0:
            row["television"] = on_air(text, season)
        rows.append(row)
    return rows


def table(rows):
    n = len(rows)
    share = lambda k: {"men": k, "share": round(k / n, 3)}
    at_once = [r for r in rows if r["out"] == 0]
    return {
        "men": n,
        "back_the_next_season": share(len(at_once)),
        "out_one_season": share(sum(r["out"] == 1 for r in rows)),
        "out_two_or_more_and_back": share(sum((r["out"] or 0) >= 2 for r in rows)),
        "not_back": share(sum(r["out"] is None for r in rows)),
        "next_season": {k: share(c) for k, c in collections.Counter(r["kind"] for r in at_once).most_common()},
    }


def main():
    pages_json, games, firings, out = sys.argv[1:5]
    pages = json.load(open(pages_json, encoding="utf-8"))
    fbs = [(e["season"], e["school"], name(e["coach"])) for e in json.load(open(firings))["events"]
           if e["kind"] == "forced" and e["season"] <= 2023]
    stints = collections.defaultdict(set)
    for r in csv.DictReader(open(games)):
        if r["result"]:
            for s in ("home", "away"):
                stints[r[s + "_coach"], MOVED.get(r[s + "_team"], r[s + "_team"])].add(int(r["season"]))
    nfl = sorted((max(y), t, c) for (c, t), y in stints.items()
                 if 2008 <= max(y) <= 2023 and c not in INTERIM and (max(y), c) not in LEFT)
    college, pro = read(pages, fbs), read(pages, nfl)
    sat = [r for r in college + pro if r["out"] != 0]
    res = {
        "source": "Wikipedia infoboxes' coaching jobs (read 2026-12-23), coach_firings.json, nflverse games.csv; "
                  "scripts/coach_after_firing.py",
        "note": "out = full seasons between the one he was let go in and his next job; television reads as out (`television`: his article puts him on the air within four years); "
                "men of the 2023 season may still come back",
        "fbs": table(college),
        "fbs_power": table([r for r in college if r["team"] in POWER]),
        "fbs_group_of_5": table([r for r in college if r["team"] not in POWER]),
        "nfl": table(pro),
        "by_age": {k: table([r for r in college + pro if r["age"] and lo <= r["age"] < hi])
                   for k, lo, hi in (("under 45", 0, 45), ("45-54", 45, 55), ("55-59", 55, 60), ("60 and over", 60, 99))},
        "television": {"sat_out": len(sat), "on_air": sum(r["television"] for r in sat)},
        "men": college + pro,
    }
    with open(out, "w", encoding="utf-8") as f:
        json.dump(res, f, indent=1, ensure_ascii=False)
        f.write("\n")
    for k in ("fbs", "fbs_power", "fbs_group_of_5", "nfl"):
        print(k, json.dumps(res[k]))
    for k, v in res["by_age"].items():
        print(k, json.dumps(v))


if __name__ == "__main__":
    main()
